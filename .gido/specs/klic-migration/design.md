---
template: gido/design
version: 2.0.0
format: architecture
---

# KLIC Migration Design

> Spec: klic-migration
> Version: 1.0.0
> Created: 2026-04-05

## Architecture Overview

### System Context (Mermaid)

```mermaid
graph LR
    subgraph Source["Source Systems"]
        S1[(Oracle/MS-SQL)]
        S2[(PostgreSQL/MySQL)]
        S3[/Files CSV/JSON/]
    end

    subgraph CDC["CDC Layer (Debezium)"]
        DEB[Debezium Connectors]
        KAF[(Apache Kafka)]
    end

    subgraph Migration["Migration System"]
        EXT[Extractor]
        TRF[Transformer]
        LOD[Loader]
        VAL[Validator]
        CTL[Controller]
    end

    subgraph Target["Target Systems"]
        T1[(PostgreSQL/MySQL)]
        T2[(Oracle/MS-SQL)]
    end

    subgraph State["State Management"]
        STDB[(PostgreSQL<br/>State Store)]
    end

    subgraph Monitor["Monitoring"]
        DASH[React Dashboard]
        LOG[(Audit Logs)]
    end

    S1 --> EXT
    S2 --> EXT
    S3 --> EXT
    S1 --> DEB
    S2 --> DEB
    DEB --> KAF
    KAF --> TRF
    EXT --> TRF
    TRF --> LOD
    LOD --> T1
    LOD --> T2
    LOD --> VAL
    VAL --> CTL
    CTL --> STDB
    CTL --> DASH
    CTL --> LOG
```

### File Migration Architecture (fpsync + fpart)

```mermaid
graph TB
    subgraph Source["Source Storage"]
        SRC[/Source Files<br/>1TB+/]
    end

    subgraph FPSync["fpsync + fpart Engine"]
        FPART[fpart<br/>파일 분할]
        FPS[fpsync<br/>병렬 동기화]
        POOL[Worker Pool<br/>N개 rsync 프로세스]
    end

    subgraph Target["Target Storage"]
        TGT[/Target Files/]
    end

    subgraph Control["Control Layer"]
        CTL[Migration Controller]
        STATE[(State Store)]
    end

    SRC --> FPART
    FPART --> FPS
    FPS --> POOL
    POOL --> TGT
    CTL --> FPS
    CTL --> STATE
```

**fpsync/fpart 구성:**

```bash
# fpart: 파일을 크기순 정렬하여 청크 생성
fpart -n 10000 -f ./filelist.txt /source/path

# fpsync: 병렬 rsync 실행 (기본 8개 워커)
fpsync -n 8 -v /source/path/ /target/path/

# 대역폭 제한 + 진행률 표시
fpsync -n 8 -bw 100M -P /source/ /target/
```

**성능 튜닝 파라미터:**

| 파라미터 | 설명 | 권장값 |
|----------|------|--------|
| `-n` | 병렬 워커 수 | CPU 코어 수 |
| `-bw` | 대역폭 제한 | 네트워크 상황에 따라 |
| `-f` | 파일당 청크 크기 | 100MB ~ 1GB |
| `-P` | 진행률 표시 | 필수 |

### Component Diagram (Mermaid)

```mermaid
graph TB
    subgraph CLI["CLI Layer"]
        CMD[klic-migrate CLI]
    end

    subgraph Core["Core Layer"]
        CTL[MigrationController]
        EXM[ExtractorManager]
        TRM[TransformerManager]
        LDM[LoaderManager]
        VAM[ValidatorManager]
    end

    subgraph Extractors["Extractors"]
        EXDB[DBExtractor]
        EXFILE[FileExtractor]
    end

    subgraph Transformers["Transformers"]
        TRTYP[TypeTransformer]
        TRMAP[MappingTransformer]
        TRCUS[CustomTransformer]
    end

    subgraph Loaders["Loaders"]
        LDDB[DBLoader]
        LDFILE[FileLoader]
    end

    subgraph Validators["Validators"]
        VACNT[CountValidator]
        VACHK[ChecksumValidator]
        VASMP[SampleValidator]
    end

    subgraph Storage["Storage"]
        QUEUE[(Job Queue)]
        STATE[(State Store)]
        LOG[(Audit Log)]
    end

    CMD --> CTL
    CTL --> EXM
    CTL --> TRM
    CTL --> LDM
    CTL --> VAM
    EXM --> EXDB
    EXM --> EXFILE
    TRM --> TRTYP
    TRM --> TRMAP
    TRM --> TRCUS
    LDM --> LDDB
    LDM --> LDFILE
    VAM --> VACNT
    VAM --> VACHK
    VAM --> VASMP
    CTL --> QUEUE
    CTL --> STATE
    CTL --> LOG
```

---

## Data Model

### ERD (Mermaid)

```mermaid
erDiagram
    MIGRATION_JOB ||--o{ EXTRACTION_TASK : has
    MIGRATION_JOB ||--o{ TRANSFORMATION_TASK : has
    MIGRATION_JOB ||--o{ LOADING_TASK : has
    MIGRATION_JOB ||--o{ VALIDATION_TASK : has
    MIGRATION_JOB ||--o{ CHECKPOINT : has
    MIGRATION_JOB ||--o{ AUDIT_LOG : generates

    MIGRATION_JOB {
        uuid id PK
        string name
        string source_type
        string target_type
        enum status
        timestamp started_at
        timestamp completed_at
        json config
    }

    EXTRACTION_TASK {
        uuid id PK
        uuid job_id FK
        string source_table
        int total_rows
        int extracted_rows
        enum status
        timestamp started_at
        timestamp completed_at
    }

    TRANSFORMATION_TASK {
        uuid id PK
        uuid job_id FK
        string rule_name
        int input_rows
        int output_rows
        int error_rows
        enum status
    }

    LOADING_TASK {
        uuid id PK
        uuid job_id FK
        string target_table
        int loaded_rows
        int failed_rows
        enum status
    }

    VALIDATION_TASK {
        uuid id PK
        uuid job_id FK
        string validator_type
        json result
        boolean passed
    }

    CHECKPOINT {
        uuid id PK
        uuid job_id FK
        string phase
        json state
        timestamp created_at
    }

    AUDIT_LOG {
        uuid id PK
        uuid job_id FK
        string action
        json details
        timestamp created_at
    }
```

### Entities (TypeScript)

```typescript
interface MigrationJob {
  id: string;
  name: string;
  sourceType: 'oracle' | 'mssql' | 'postgresql' | 'mysql' | 'file';
  targetType: 'postgresql' | 'mysql' | 'oracle' | 'mssql';
  status: 'pending' | 'running' | 'paused' | 'completed' | 'failed' | 'rolled_back';
  config: MigrationConfig;
  startedAt?: Date;
  completedAt?: Date;
  createdAt: Date;
  updatedAt: Date;
}

interface MigrationConfig {
  source: ConnectionConfig;
  target: ConnectionConfig;
  tables: TableMapping[];
  batchSize: number;
  parallelWorkers: number;
  validationRules: ValidationRule[];
}

interface TableMapping {
  sourceTable: string;
  targetTable: string;
  columnMappings: ColumnMapping[];
  transformations?: TransformationRule[];
}

interface ColumnMapping {
  sourceColumn: string;
  targetColumn: string;
  typeConverter?: string;
}

interface Checkpoint {
  id: string;
  jobId: string;
  phase: 'extraction' | 'transformation' | 'loading' | 'validation';
  state: Record<string, unknown>;
  createdAt: Date;
}
```

### Database Schema (SQL)

```sql
CREATE TABLE migration_jobs (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(255) NOT NULL,
  source_type VARCHAR(50) NOT NULL,
  target_type VARCHAR(50) NOT NULL,
  status VARCHAR(50) NOT NULL DEFAULT 'pending',
  config JSONB NOT NULL,
  started_at TIMESTAMP,
  completed_at TIMESTAMP,
  created_at TIMESTAMP DEFAULT NOW(),
  updated_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE checkpoints (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  job_id UUID REFERENCES migration_jobs(id),
  phase VARCHAR(50) NOT NULL,
  state JSONB NOT NULL,
  created_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE audit_logs (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  job_id UUID REFERENCES migration_jobs(id),
  action VARCHAR(100) NOT NULL,
  details JSONB,
  created_at TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_jobs_status ON migration_jobs(status);
CREATE INDEX idx_checkpoints_job ON checkpoints(job_id);
CREATE INDEX idx_logs_job ON audit_logs(job_id);
```

---

## API Design

### CLI Commands

| Command | Description | Auth |
|---------|-------------|------|
| `klic-migrate init` | Initialize migration config | No |
| `klic-migrate run` | Execute migration | Yes |
| `klic-migrate status` | Check migration status | Yes |
| `klic-migrate validate` | Run validation | Yes |
| `klic-migrate rollback` | Rollback migration | Yes |
| `klic-migrate resume` | Resume paused migration | Yes |

### CLI Examples

```bash
# Initialize migration config
klic-migrate init --source oracle --target postgresql --output migration.yaml

# Run migration
klic-migrate run --config migration.yaml

# Check status
klic-migrate status --job-id <uuid>

# Validate
klic-migrate validate --job-id <uuid>

# Rollback
klic-migrate rollback --job-id <uuid>

# Resume
klic-migrate resume --job-id <uuid>
```

### REST API (Optional Dashboard)

| Method | Path | Description | Auth |
|--------|------|-------------|------|
| POST | /api/v1/jobs | Create migration job | Yes |
| GET | /api/v1/jobs | List jobs | Yes |
| GET | /api/v1/jobs/:id | Get job details | Yes |
| POST | /api/v1/jobs/:id/start | Start job | Yes |
| POST | /api/v1/jobs/:id/pause | Pause job | Yes |
| POST | /api/v1/jobs/:id/resume | Resume job | Yes |
| POST | /api/v1/jobs/:id/rollback | Rollback job | Yes |
| GET | /api/v1/jobs/:id/progress | Get progress | Yes |
| GET | /api/v1/jobs/:id/logs | Get logs | Yes |

---

## Sequence Diagrams

### Full Migration Flow (Mermaid)

```mermaid
sequenceDiagram
    participant CLI as CLI
    participant CTL as Controller
    participant EXT as Extractor
    participant TRF as Transformer
    participant LOD as Loader
    participant VAL as Validator
    participant SRC as Source DB
    participant TGT as Target DB
    participant ST as State Store

    CLI->>CTL: run(config)
    CTL->>ST: create_job()
    CTL->>EXT: extract(source)

    loop Batch Processing
        EXT->>SRC: SELECT batch
        SRC-->>EXT: rows
        EXT->>ST: save_checkpoint()
        EXT->>TRF: transform(rows)
        TRF-->>EXT: transformed_rows
        TRF->>ST: save_checkpoint()
        EXT->>LOD: load(target, rows)
        LOD->>TGT: INSERT batch
        TGT-->>LOD: success
        LOD->>ST: save_checkpoint()
    end

    CTL->>VAL: validate()
    VAL->>SRC: count(*)
    SRC-->>VAL: source_count
    VAL->>TGT: count(*)
    TGT-->>VAL: target_count
    VAL-->>CTL: validation_result

    alt Validation Passed
        CTL->>ST: job_completed()
        CTL-->>CLI: success
    else Validation Failed
        CTL->>LOD: rollback()
        LOD->>TGT: DELETE migrated
        CTL->>ST: job_rolled_back()
        CTL-->>CLI: failed + rollback
    end
```

### Zero-Downtime Sync (Mermaid)

```mermaid
sequenceDiagram
    participant APP as Application
    participant SRC as Source DB
    participant CDC as CDC
    participant SYNC as Sync Worker
    participant TGT as Target DB

    Note over APP,TGT: Phase 1: Initial Migration
    SYNC->>SRC: SELECT all data
    SRC-->>SYNC: initial_data
    SYNC->>TGT: INSERT all data
    TGT-->>SYNC: success

    Note over APP,TGT: Phase 2: CDC Sync
    APP->>SRC: UPDATE data
    SRC-->>CDC: change_event
    CDC->>SYNC: push change
    SYNC->>TGT: apply change
    TGT-->>SYNC: success

    Note over APP,TGT: Phase 3: Cutover
    SYNC->>CDC: stop capture
    CDC-->>SYNC: final_batch
    SYNC->>TGT: apply final
    APP->>TGT: switch traffic
```

---

## State Diagrams

### Migration Job Status (Mermaid)

```mermaid
stateDiagram-v2
    [*] --> pending: Job Created
    pending --> running: Start
    running --> paused: Pause
    paused --> running: Resume
    running --> completed: Success
    running --> failed: Error
    failed --> running: Retry
    failed --> rolled_back: Rollback
    completed --> [*]
    rolled_back --> [*]
```

---

## Security Design

### Authentication

- Method: API Key or OAuth 2.0
- Key Storage: Environment variables or secure vault

### Authorization

| Role | Permissions |
|------|-------------|
| Admin | Full access, rollback |
| Operator | Run, status, validate |
| Viewer | Status only |

### Data Protection

- Transport: TLS 1.2+
- Sensitive Data: Masking/Encryption
- Credentials: Secure vault storage
- Audit: Full operation logging

---

## Technology Stack

| Layer | Technology | Version | 비고 |
|-------|------------|---------|------|
| **CLI** | Rust (clap) | 1.75+ | 고성능, async |
| **Runtime** | tokio | 1.x | 비동기 런타임 |
| **DB Drivers** | sqlx | 0.7+ | PostgreSQL, MySQL |
| | oracle | 0.5+ | Oracle DB |
| | tiberius | 0.12+ | MS-SQL |
| **CDC** | Debezium | 2.x | 변경 데이터 캡처 |
| **Message Queue** | Apache Kafka | 3.x | CDC 이벤트 스트림 |
| **State Store** | PostgreSQL | 15+ | 체크포인트, 잡 상태 |
| **File Migration** | fpsync + fpart | 1.x | 병렬 파일 동기화 |
| **File Transfer** | rsync | 3.x | 파일 전송 엔진 |
| **Dashboard** | React + TypeScript | 18+ / 5.x | 웹 UI |
| **Dashboard Framework** | Vite + Tailwind | 5.x / 4.x | 빌드/스타일 |

---

## Traceability

| Requirement | Design Component |
|-------------|------------------|
| G-SFR-EXT-001 | Extractor, DBExtractor, FileExtractor |
| G-SFR-TRF-001 | Transformer, TypeTransformer |
| G-SFR-LOD-001 | Loader, DBLoader |
| G-SFR-ZDT-001 | CDC, Sync Worker |
| G-SFR-VAL-001 | Validator, CountValidator, ChecksumValidator |
| G-SFR-ZDT-002 | CDC, Sync Worker |
| G-PER-THR-001 | BatchProcessor, ParallelWorkers |

---

## Open Questions

- [x] ~~CDC 구현 방식 (Debezium vs Custom)?~~ → **Debezium + Kafka** 확정
- [ ] 대용량 파일 전송을 위한 S3/오브젝트 스토리지 활용 여부?
- [ ] 마이그레이션 기간 구체화 필요
- [ ] Kafka 클러스터 구성 (단일/클러스터)?
- [ ] Debezium Connector 배포 방식 (Kafka Connect Standalone/Distributed)?

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | 2026-04-05 | | Initial design |

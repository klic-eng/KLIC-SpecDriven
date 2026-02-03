# {{spec_id}}: Technical Design

---
spec_id: "{{spec_id}}"
phase: "design"
version: "1.0.0"
created_at: "{{date}}"
updated_at: "{{date}}"

# 자동화용 컴포넌트 테이블
components:
  - { id: COMP-001, name: CoreService, type: service, status: pending }
  - { id: COMP-002, name: Config, type: config, status: pending }
  - { id: COMP-003, name: Storage, type: storage, status: pending }

# 파일 매핑
file_mapping:
  - { component: COMP-001, path: "src/{{spec_id}}/service.rs" }
  - { component: COMP-002, path: "src/{{spec_id}}/config.rs" }
  - { component: COMP-003, path: "src/{{spec_id}}/storage.rs" }

# 의존성
dependencies:
  external: []
  internal: []
---

## 1. Architecture Overview (아키텍처 개요)

### 1.1 시스템 컨텍스트

[시스템의 전체 맥락과 외부 시스템과의 관계]

```mermaid
graph TB
    User[사용자]
    System[{{spec_id}}]
    External[외부 시스템]

    User --> System
    System --> External
```

### 1.2 고수준 설계

```
┌─────────────────────────────────────────────────────────────┐
│                      Presentation Layer                      │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐          │
│  │     CLI     │  │   Web UI    │  │     API     │          │
│  └─────────────┘  └─────────────┘  └─────────────┘          │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      Business Layer                          │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐          │
│  │  Service A  │  │  Service B  │  │  Service C  │          │
│  └─────────────┘  └─────────────┘  └─────────────┘          │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      Data Layer                              │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐          │
│  │   Storage   │  │    Cache    │  │   External  │          │
│  └─────────────┘  └─────────────┘  └─────────────┘          │
└─────────────────────────────────────────────────────────────┘
```

---

## 2. Component Design (컴포넌트 설계)

### 2.1 핵심 컴포넌트

```mermaid
classDiagram
    class CoreService {
        +config: Config
        +execute(input: Input): Result
    }

    class Config {
        +settings: Settings
        +load(): Config
        +validate(): bool
    }

    class Storage {
        +read(id: string): Data
        +write(data: Data): void
    }

    CoreService --> Config
    CoreService --> Storage
```

### 2.2 컴포넌트 설명

| ID | 컴포넌트 | 책임 | 의존성 |
|----|----------|------|--------|
| COMP-001 | CoreService | 핵심 비즈니스 로직 | Config, Storage |
| COMP-002 | Config | 설정 로드 및 검증 | 없음 |
| COMP-003 | Storage | 데이터 영속화 | 없음 |

---

## 3. Data Model (데이터 모델)

### 3.1 엔티티 설계

```mermaid
erDiagram
    Entity {
        string id PK
        string name
        datetime created_at
        datetime updated_at
    }

    RelatedEntity {
        string id PK
        string entity_id FK
        string value
    }

    Entity ||--o{ RelatedEntity : has
```

### 3.2 데이터 스키마

```rust
// Rust 예시
#[derive(Debug, Serialize, Deserialize)]
pub struct Entity {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

---

## 4. API Design (API 설계)

### 4.1 CLI 인터페이스 (해당 시)

```bash
# 기본 사용법
gido {{command}} [options]

# 옵션
--option1 <value>    # 옵션 1 설명
--option2            # 플래그 설명
-v, --verbose        # 상세 출력
```

### 4.2 REST API (해당 시)

```yaml
# GET /api/resource
Response:
  status: 200
  body:
    data: Entity[]
    total: number

# POST /api/resource
Request:
  body:
    name: string
Response:
  status: 201
  body:
    id: string
```

### 4.3 내부 API

```rust
/// 핵심 서비스 트레이트
pub trait Service {
    fn execute(&self, input: Input) -> Result<Output, Error>;
}
```

---

## 5. Flow Design (플로우 설계)

### 5.1 메인 플로우

```mermaid
sequenceDiagram
    participant User
    participant CLI
    participant Service
    participant Storage

    User->>CLI: 명령 실행
    CLI->>Service: 요청 전달
    Service->>Storage: 데이터 조회
    Storage-->>Service: 데이터 반환
    Service-->>CLI: 결과 반환
    CLI-->>User: 출력
```

### 5.2 에러 플로우

```mermaid
sequenceDiagram
    participant User
    participant CLI
    participant Service

    User->>CLI: 잘못된 명령
    CLI->>Service: 요청 전달
    Service-->>CLI: 에러 반환
    CLI-->>User: 에러 메시지 출력
```

---

## 6. Directory Structure (디렉토리 구조)

```
src/
├── {{spec_id}}/
│   ├── mod.rs              # 모듈 진입점
│   ├── service.rs          # 핵심 서비스
│   ├── config.rs           # 설정 로드
│   ├── types.rs            # 타입 정의
│   └── error.rs            # 에러 타입
├── commands/
│   └── {{command}}.rs      # CLI 명령어
└── tests/
    └── {{spec_id}}/
        ├── unit/           # 단위 테스트
        └── integration/    # 통합 테스트
```

---

## 7. Technology Decisions (기술 결정)

| 결정 | 선택 | 대안 | 선택 이유 |
|------|------|------|-----------|
| 언어 | Rust | Go, Python | 성능, 타입 안전성 |
| 프레임워크 | Axum | Actix, Warp | 간결함, 타입 안전성 |
| 직렬화 | serde | 수동 구현 | 생태계, 성능 |

---

## 8. Security Considerations (보안 고려사항)

| 위협 | 완화 방안 |
|------|-----------|
| 입력 인젝션 | 입력 검증 및 이스케이프 |
| 민감 정보 노출 | 로그 필터링, 암호화 |

---

## 9. Performance Considerations (성능 고려사항)

| 지표 | 목표 | 측정 방법 |
|------|------|-----------|
| 응답 시간 | < 200ms (p95) | 벤치마크 |
| 메모리 | < 256MB | 프로파일링 |
| 처리량 | > 100 req/s | 부하 테스트 |

---

## 10. Requirements Traceability Matrix (RTM)

### 10.1 RTM 개요

본 섹션은 요구사항 ID로부터 설계 문서, 구현 코드, 테스트까지의 추적성을 보장하기 위한 매트릭스이다.

### 10.2 추적 매트릭스

| 요구사항 ID | 설계 문서 | 코드 위치 | 테스트 | 상태 |
|------------|----------|----------|--------|------|
| G-SFR-001 | design.md#컴포넌트설계 | src/{{spec_id}}/service.rs | tests/{{spec_id}}/service_test.rs | 🔄 |
| G-SFR-002 | design.md#컴포넌트설계 | src/{{spec_id}}/config.rs | tests/{{spec_id}}/config_test.rs | 🔄 |
| G-INR-001 | design.md#API설계 | src/{{spec_id}}/api.rs | tests/{{spec_id}}/api_test.rs | 🔄 |
| G-DAR-001 | design.md#데이터모델 | src/{{spec_id}}/models.rs | tests/{{spec_id}}/models_test.rs | 🔄 |
| G-SER-001 | design.md#보안고려 | src/{{spec_id}}/security.rs | tests/{{spec_id}}/security_test.rs | 🔄 |
| G-USR-UI-001 | design.md#UI설계 | src/{{spec_id}}/ui.rs | tests/{{spec_id}}/ui_test.rs | 🔄 |
| G-TER-UNIT-001 | design.md#테스트전략 | tests/{{spec_id}}/unit/ | - | 🔄 |

### 10.3 추적성 지표

| 항목 | 값 | 목표 | 상태 |
|------|------|------|------|
| 전체 요구사항 수 | TBD | - | - |
| RTM 엔트리 수 | TBD | 100% | 🔄 |
| 요구사항-코드 연결 | TBD | 90% | 🔄 |
| 요구사항-테스트 연결 | TBD | 80% | 🔄 |

### 10.4 매핑 규칙

1. **요구사항 → 설계**: requirements.md의 각 요구사항은 design.md의 해당 섹션에 매핑
2. **설계 → 코드**: design.md의 각 섹션은 실제 코드 파일 경로로 매핑
3. **코드 → 테스트**: 각 코드 파일은 대응하는 테스트 파일로 매핑
4. **상태 추적**: 각 매핑은 현재 상태(✅ 완료, 🔄 진행 중, ⏸️ 예정, ❌ 미완료) 표시

### 10.5 추적성 보증 절차

1. **요구사항 작성 시**: G-SFR-XXX 형식의 ID 부여
2. **설계 작성 시**: 해당 요구사항 ID를 design.md 섹션에 명시
3. **구현 시**: 코드 주석에 요구사항 ID 언급 (`// G-SFR-001: ...`)
4. **테스트 작성 시**: 테스트 함수명에 요구사항 ID 포함 (`fn test_g_sfr_001_...()`)

---

## 11. 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | {{date}} | 초안 작성 | {{author}} |

---

## 12. 검토 및 승인

| 항목 | 검토자 | 날짜 | 상태 |
|------|--------|------|------|
| 요구사항 검토 | [이름] | [날짜] | ⏸️ 예정 |
| 설계 검토 | [이름] | [날짜] | ⏸️ 예정 |
| 보안 검토 | [이름] | [날짜] | ⏸️ 예정 |
| 최종 승인 | [이름] | [날짜] | ⏸️ 예정 |

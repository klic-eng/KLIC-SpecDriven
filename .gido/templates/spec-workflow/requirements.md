# Spec Workflow - 스펙 워크플로우 통합

---
spec_id: "spec-workflow"
version: "1.0.0"
title: "스펙 워크플로우 통합"
title_en: "Unified Spec Workflow"
tier: "rfp"
status: draft
priority: critical
created_at: "2026-01-25"
updated_at: "2026-01-26"

# 자동화용 요구사항 테이블
requirements:
  functional:
    - { id: G-SFR-NEW-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-NEW-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-NEW-003, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-NEW-004, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-NEW-005, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-CONV-001, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-CONV-002, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-CONV-003, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-CONV-004, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-CONV-005, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-RFP-001, tier: Product, priority: MUST, status: pending }
    - { id: G-SFR-RFP-002, tier: Product, priority: MUST, status: pending }
    - { id: G-SFR-RFP-003, tier: Product, priority: SHOULD, status: pending }
    - { id: G-SFR-RFP-004, tier: Product, priority: SHOULD, status: pending }
    - { id: G-SFR-RFP-005, tier: Product, priority: SHOULD, status: pending }
    - { id: G-SFR-ENT-001, tier: RFP, priority: MUST, status: pending }
    - { id: G-SFR-ENT-002, tier: RFP, priority: SHOULD, status: pending }
    - { id: G-SFR-ENT-003, tier: RFP, priority: MUST, status: pending }
    - { id: G-SFR-ENT-004, tier: RFP, priority: SHOULD, status: pending }
    - { id: G-SFR-ENT-005, tier: RFP, priority: MAY, status: pending }
  interface:
    - { id: G-INR-CLI-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-INR-CLI-002, tier: Core, priority: MUST, status: pending }
    - { id: G-INR-CLI-003, tier: Product, priority: MUST, status: pending }
    - { id: G-INR-CLI-004, tier: RFP, priority: MUST, status: pending }
    - { id: G-INR-CLI-005, tier: Core, priority: MUST, status: pending }
    - { id: G-INR-CLI-006, tier: Product, priority: SHOULD, status: pending }
  data:
    - { id: G-DAR-MAP-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-TIER-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-STRUCT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-STRUCT-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-OUT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-OUT-002, tier: Core, priority: SHOULD, status: pending }
    - { id: G-DAR-OUT-003, tier: Product, priority: SHOULD, status: pending }
  constraint:
    - { id: G-COR-CONST-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-COR-CONST-002, tier: Core, priority: MUST, status: pending }
    - { id: G-COR-SIZE-001, tier: Core, priority: SHOULD, status: pending }
    - { id: G-COR-SIZE-002, tier: Product, priority: SHOULD, status: pending }
    - { id: G-COR-LANG-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-COR-LANG-002, tier: Core, priority: SHOULD, status: pending }
  security:
    - { id: G-SER-AI-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SER-AI-002, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SER-AI-003, tier: Product, priority: MAY, status: pending }
    - { id: G-SER-PII-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SER-PII-002, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SER-PII-003, tier: Product, priority: MAY, status: pending }
  performance:
    - { id: G-PER-NEW-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-PER-CONV-001, tier: Core, priority: SHOULD, status: pending }
    - { id: G-PER-RFP-001, tier: Product, priority: SHOULD, status: pending }
  maintenance:
    - { id: G-MNR-SYNC-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-MNR-SYNC-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-MNR-SYNC-003, tier: Core, priority: MUST, status: pending }
    - { id: G-MNR-SYNC-010, tier: Core, priority: MUST, status: pending }
    - { id: G-MNR-SYNC-011, tier: Core, priority: SHOULD, status: pending }
    - { id: G-MNR-SYNC-012, tier: Product, priority: MAY, status: pending }
    - { id: G-MNR-SCHEMA-001, tier: Product, priority: SHOULD, status: pending }
    - { id: G-MNR-SCHEMA-002, tier: Product, priority: SHOULD, status: pending }
    - { id: G-MNR-SCHEMA-003, tier: RFP, priority: MAY, status: pending }

# 메타데이터
tags: ["spec", "workflow", "create", "convert", "analyze", "rfp"]
estimation:
  complexity: "high"
  scope: "large"
quality_gates:
  test_coverage: 80
  lint_pass: true
related_files:
  - "src/core/spec/"
  - ".gido/specs/"
---

## 1. 개요

### 1.1 배경

GIDO 스펙 작성은 티어(MVP/Core/Product/RFP)에 따라 필요한 워크플로우가 다름. 단일 진입점에서 티어별로 적절한 플로우를 선택해야 함.

### 1.2 목표

- 티어별 차별화된 스펙 워크플로우
- 1줄 요구 → 3개 산출물 자동 생성
- 외부 명세서/RFP 변환 지원

### 1.3 티어별 플로우 개요

```
┌─────────────────────────────────────────────────────────────┐
│                    gido spec <command>                       │
├─────────────────────────────────────────────────────────────┤
│  🟢 MVP      │ new "요구사항"     → 3개 파일 기본 생성       │
│  🔵 Core     │ + convert file.md → 외부 명세서 변환         │
│  🟡 Product  │ + analyze rfp.pdf → RFP 분석/추출            │
│  🔴 RFP      │ + batch + 자동분류 + 품질검증                │
└─────────────────────────────────────────────────────────────┘
```

---

## 2. 티어별 워크플로우

### 2.1 🟢 MVP 티어: 기본 스펙 생성

```mermaid
flowchart LR
    A[사용자 1줄 입력] --> B[AI 요구사항 확장]
    B --> C[12-카테고리 분류]
    C --> D[requirements.md]
    C --> E[design.md]
    C --> F[tasks.md]
```

**명령어**: `gido spec new "기능 설명"`

### 2.2 🔵 Core 티어: 외부 문서 변환

```mermaid
flowchart LR
    A[외부 명세서] --> B[형식 감지]
    B --> C[파싱]
    C --> D[카테고리 매핑]
    D --> E[GIDO 3파일 생성]
```

**명령어**: `gido spec convert input.md`

### 2.3 🟡 Product 티어: RFP 분석

```mermaid
flowchart LR
    A[RFP/제안요청서] --> B[텍스트 추출]
    B --> C[요구사항 식별]
    C --> D[우선순위 판단]
    D --> E[GIDO 스펙 생성]
```

**명령어**: `gido spec analyze rfp.pdf`

### 2.4 🔴 RFP 티어: 엔터프라이즈

```mermaid
flowchart LR
    A[다중 문서] --> B[일괄 처리]
    B --> C[교차 검증]
    C --> D[품질 리포트]
    D --> E[승인 워크플로우]
```

**명령어**: `gido spec batch ./docs/ --validate`

---

## 3. 기능 요구사항 (G-SFR-*)

### 3.1 MVP: 기본 스펙 생성

🟢 **[G-SFR-NEW-001]** MVP
WHEN 사용자가 `gido spec new "설명"`을 실행하면, 시스템은 **MUST** 3개 파일(requirements.md, design.md, tasks.md)을 생성해야 한다

🟢 **[G-SFR-NEW-002]** MVP
WHEN 1줄 요구사항이 입력되면, 시스템은 **MUST** AI를 통해 상세 요구사항으로 확장해야 한다

🟢 **[G-SFR-NEW-003]** MVP
WHEN 요구사항이 확장되면, 시스템은 **MUST** 12-카테고리로 자동 분류해야 한다

🟢 **[G-SFR-NEW-004]** MVP
WHEN 스펙이 생성되면, 시스템은 **MUST** 4-티어 마커(MVP/Core/Product/RFP)를 자동 부여해야 한다

🟢 **[G-SFR-NEW-005]** MVP
WHEN `--tier` 옵션이 지정되면, 시스템은 **MUST** 해당 티어까지의 요구사항만 생성해야 한다

### 3.2 Core: 외부 문서 변환

🔵 **[G-SFR-CONV-001]** Core+
WHEN `gido spec convert file`을 실행하면, 시스템은 **MUST** 외부 문서를 GIDO 형식으로 변환해야 한다

🔵 **[G-SFR-CONV-002]** Core+
WHEN 외부 문서가 입력되면, 시스템은 **MUST** 문서 형식을 자동 감지해야 한다

🔵 **[G-SFR-CONV-003]** Core+
시스템은 **MUST** 다음 입력 형식을 지원해야 한다:
- Markdown (.md)
- Word (.docx)
- 텍스트 (.txt)

🔵 **[G-SFR-CONV-004]** Core+
WHEN 외부 요구사항이 감지되면, 시스템은 **SHOULD** 12-카테고리로 자동 매핑해야 한다

🔵 **[G-SFR-CONV-005]** Core+
WHEN RFC 2119 키워드(MUST/SHOULD/MAY)가 없으면, 시스템은 **SHOULD** 문맥 기반으로 우선순위를 추론해야 한다

### 3.3 Product: RFP 분석

🟡 **[G-SFR-RFP-001]** Product+
WHEN `gido spec analyze rfp.pdf`를 실행하면, 시스템은 **MUST** PDF에서 텍스트를 추출해야 한다

🟡 **[G-SFR-RFP-002]** Product+
WHEN RFP 문서가 입력되면, 시스템은 **MUST** 요구사항 섹션을 자동 식별해야 한다

🟡 **[G-SFR-RFP-003]** Product+
WHEN 요구사항이 식별되면, 시스템은 **SHOULD** 필수/권장/선택을 판단해야 한다

🟡 **[G-SFR-RFP-004]** Product+
WHEN RFP 분석이 완료되면, 시스템은 **SHOULD** 누락 가능성 있는 요구사항을 제안해야 한다

🟡 **[G-SFR-RFP-005]** Product+
시스템은 **SHOULD** 다음 RFP 형식을 지원해야 한다:
- PDF (.pdf)
- HWP (.hwp) - 한컴오피스
- Excel (.xlsx) - 요구사항 매트릭스

### 3.4 RFP 티어: 엔터프라이즈

🔴 **[G-SFR-ENT-001]** RFP
WHEN `gido spec batch ./docs/`를 실행하면, 시스템은 **MUST** 디렉토리 내 모든 문서를 일괄 처리해야 한다

🔴 **[G-SFR-ENT-002]** RFP
WHEN 여러 문서가 처리되면, 시스템은 **SHOULD** 중복 요구사항을 감지하고 병합해야 한다

🔴 **[G-SFR-ENT-003]** RFP
WHEN `--validate` 옵션이 지정되면, 시스템은 **MUST** 요구사항 간 충돌을 검사해야 한다

🔴 **[G-SFR-ENT-004]** RFP
WHEN 분석이 완료되면, 시스템은 **SHOULD** 품질 리포트(커버리지, 완성도)를 생성해야 한다

🔴 **[G-SFR-ENT-005]** RFP
시스템은 **MAY** 승인 워크플로우(검토 → 승인 → 확정)를 지원할 수 있다

---

## 4. 인터페이스 요구사항 (G-INR-*)

### 4.1 CLI 인터페이스

🟢 **[G-INR-CLI-001]** MVP
시스템은 **MUST** 다음 CLI 명령어를 제공해야 한다:
```bash
gido spec new <description>           # MVP: 새 스펙 생성
gido spec new <description> --tier mvp  # 특정 티어까지만
```

🔵 **[G-INR-CLI-002]** Core+
시스템은 **MUST** 다음 CLI 명령어를 추가 제공해야 한다:
```bash
gido spec convert <file>              # Core: 외부 문서 변환
gido spec convert <file> --format srs # 형식 힌트
```

🟡 **[G-INR-CLI-003]** Product+
시스템은 **MUST** 다음 CLI 명령어를 추가 제공해야 한다:
```bash
gido spec analyze <file>              # Product: RFP 분석
gido spec analyze <file> --extract    # 요구사항만 추출
```

🔴 **[G-INR-CLI-004]** RFP
시스템은 **MUST** 다음 CLI 명령어를 추가 제공해야 한다:
```bash
gido spec batch <dir>                 # RFP: 일괄 처리
gido spec batch <dir> --validate      # 교차 검증 포함
```

🔵 **[G-INR-CLI-005]** Core+
시스템은 **MUST** 다음 동기화 CLI 명령어를 제공해야 한다:
```bash
gido spec check <id>                  # 동기화 상태 확인
gido spec refresh <id>                # outdated 파일 재생성
gido spec refresh <id> --all          # 전체 재생성 (주의: 수동 수정 손실)
```

🟡 **[G-INR-CLI-006]** Product+
시스템은 **SHOULD** 다음 마이그레이션 CLI 명령어를 제공해야 한다:
```bash
gido spec migrate <id>                # 단일 스펙 마이그레이션
gido spec migrate --all               # 전체 스펙 마이그레이션
gido spec migrate --dry-run           # 미리보기
gido spec refresh <id> --merge        # 병합 시도
```

---

## 5. 데이터 요구사항 (G-DAR-*)

### 5.1 카테고리 매핑 규칙

🟢 **[G-DAR-MAP-001]** MVP
시스템은 **MUST** 다음 키워드 → 카테고리 매핑을 지원해야 한다:

```toml
[classification.keywords]
G-SFR = ["기능", "수행", "처리", "생성", "삭제", "조회"]
G-DAR = ["데이터", "저장", "형식", "스키마", "DB", "테이블"]
G-INR = ["API", "연동", "인터페이스", "프로토콜", "통신"]
G-COR = ["제약", "호환", "환경", "브라우저", "버전"]
G-PER = ["성능", "응답시간", "처리량", "TPS", "지연"]
G-SER = ["보안", "인증", "암호화", "권한", "접근제어"]
G-TER = ["테스트", "검증", "커버리지", "QA"]
G-ACR = ["접근성", "장애인", "스크린리더", "WCAG"]
G-OPR = ["운영", "배포", "모니터링", "로그", "알림"]
G-MNR = ["유지보수", "업데이트", "마이그레이션"]
G-USR = ["사용자", "UX", "UI", "경험", "편의성"]
G-SUR = ["지속가능", "확장", "스케일", "아키텍처"]
```

### 5.2 티어 추론 규칙

🟢 **[G-DAR-TIER-001]** MVP
시스템은 **MUST** 다음 규칙으로 티어를 자동 추론해야 한다:

```toml
[tier_inference]
# 키워드 기반
mvp = ["필수", "반드시", "MUST", "핵심", "기본"]
core = ["권장", "SHOULD", "중요", "표준"]
product = ["선택", "MAY", "추가", "고급", "확장"]
rfp = ["엔터프라이즈", "대규모", "규정", "컴플라이언스"]

# 카테고리 기반 기본값
[tier_inference.category_default]
G-SFR = "mvp"      # 기능은 기본 MVP
G-SER = "core"     # 보안은 기본 Core
G-ACR = "product"  # 접근성은 기본 Product
G-SUR = "rfp"      # 지속가능성은 기본 RFP
```

### 5.3 GIDO 설치 구조

🟢 **[G-DAR-STRUCT-001]** MVP
시스템은 **MUST** 다음 디렉토리 구조로 설치되어야 한다:
```
.gido/                          # gido init 시 생성
├── config/                     # 설정 파일
│   ├── preferences.toml        # 사용자 설정
│   ├── constitution.toml       # 프로젝트 규칙
│   └── skills.toml             # 스킬 설정
├── specs/                      # 스펙 문서 (구 .specs/)
│   ├── README.md               # 분류 체계 가이드
│   └── {spec-id}/              # 개별 스펙
│       ├── requirements.md     # 12-카테고리 요구사항
│       ├── design.md           # 아키텍처, 다이어그램
│       └── tasks.md            # 구현 체크리스트
├── guidelines/                 # 코딩 가이드라인
├── modules/                    # 메인/서브 모듈
├── cache/                      # 캐시 (gitignore)
└── CHANGELOG.md                # 변경 이력
```

🟢 **[G-DAR-STRUCT-002]** MVP
시스템은 **MUST** 개발 환경에서 `.gido-dev/` 디렉토리를 사용해야 한다:
- 개발: `.gido-dev/`
- 프로덕션: `.gido/`

### 5.4 산출물 구조

🟢 **[G-DAR-OUT-001]** MVP
시스템은 **MUST** 다음 디렉토리 구조로 산출물을 생성해야 한다:
```
.gido/specs/{spec-id}/
├── requirements.md   # 12-카테고리 요구사항
├── design.md         # 아키텍처, 다이어그램
└── tasks.md          # 구현 체크리스트
```

🔵 **[G-DAR-OUT-002]** Core+
WHEN 외부 문서를 변환하면, 시스템은 **SHOULD** 원본 매핑 정보를 포함해야 한다:
```yaml
# requirements.md 내
source:
  file: "original-srs.md"
  line: 45
  original_text: "시스템은 사용자 인증을 제공해야 한다"
```

🟡 **[G-DAR-OUT-003]** Product+
WHEN RFP를 분석하면, 시스템은 **SHOULD** 분석 리포트를 추가 생성해야 한다:
```
.specs/{spec-id}/
├── requirements.md
├── design.md
├── tasks.md
└── analysis-report.md  # RFP 분석 결과
```

---

## 6. 제약 요구사항 (G-COR-*)

### 6.1 헌법 준수 (필수)

🟢 **[G-COR-CONST-001]** MVP
시스템은 **MUST** GIDO 헌법 v2.3의 모든 CRITICAL 규칙을 준수해야 한다

🔵 **[G-COR-CONST-002]** Core+
WHEN AI 기능을 사용하면, 시스템은 **MUST** 한국 AI 기본법 제10장을 준수해야 한다

### 6.2 파일 크기 제한

🔵 **[G-COR-SIZE-001]** Core+
시스템은 **SHOULD** 단일 입력 파일 10MB 이하를 처리해야 한다

🟡 **[G-COR-SIZE-002]** Product+
시스템은 **SHOULD** PDF 파일 100페이지 이하를 처리해야 한다

### 6.3 언어 지원

🟢 **[G-COR-LANG-001]** MVP
시스템은 **MUST** 한국어 요구사항을 처리해야 한다

🔵 **[G-COR-LANG-002]** Core+
시스템은 **SHOULD** 영어 요구사항을 처리해야 한다

---

## 7. 보안 요구사항 (G-SER-*)

### 7.1 AI 투명성 (필수)

🟢 **[G-SER-AI-001]** MVP
WHEN AI가 요구사항을 확장/분류하면, 시스템은 **MUST** AI 생성 표시를 메타데이터에 포함해야 한다:
```yaml
generated_by: "AI"
ai_assisted: true
```

🔵 **[G-SER-AI-002]** Core+
WHEN AI가 콘텐츠를 생성하면, 시스템은 **SHOULD** 투명성 메타데이터를 포함해야 한다:
```yaml
ai_metadata:
  model: "{model_name}"
  timestamp: "{ISO8601}"
  confidence: 0.95
```

🟡 **[G-SER-AI-003]** Product+
시스템은 **MAY** AI 생성 콘텐츠에 비가시 워터마크를 삽입할 수 있다

### 7.2 개인정보 보호 (필수)

🟢 **[G-SER-PII-001]** MVP
WHEN 외부 문서(RFP/명세서)를 AI에 전달하면, 시스템은 **MUST** PII 경고를 표시해야 한다:
```
⚠️ 경고: 외부 문서에 개인정보/기밀정보가 포함되어 있을 수 있습니다.
   AI 처리 전 민감 정보를 제거하거나 마스킹하세요.
```

🔵 **[G-SER-PII-002]** Core+
시스템은 **SHOULD** `--mask` 옵션으로 민감 정보 자동 마스킹을 제공해야 한다:
- 이메일 주소 → `***@***.***`
- 전화번호 → `***-****-****`
- 주민번호 패턴 → `******-*******`

🟡 **[G-SER-PII-003]** Product+
WHEN `--no-ai` 옵션이 지정되면, 시스템은 **MAY** AI 없이 로컬 파싱만 수행할 수 있다

---

## 8. 성능 요구사항 (G-PER-*)

🟢 **[G-PER-NEW-001]** MVP
시스템은 **MUST** `spec new` 명령을 10초 이내에 완료해야 한다

🔵 **[G-PER-CONV-001]** Core+
시스템은 **SHOULD** 1MB 문서 변환을 30초 이내에 완료해야 한다

🟡 **[G-PER-RFP-001]** Product+
시스템은 **SHOULD** 50페이지 PDF 분석을 60초 이내에 완료해야 한다

---

## 9. 동기화 요구사항 (G-MNR-*)

### 8.1 변경 감지

🟢 **[G-MNR-SYNC-001]** MVP
WHEN requirements.md가 수정되면, 시스템은 **MUST** 연관 문서(design.md, tasks.md)의 동기화 상태를 추적해야 한다

🟢 **[G-MNR-SYNC-002]** MVP
시스템은 **MUST** 각 산출물에 source_hash 메타데이터를 포함해야 한다:
```yaml
---
source: requirements.md
source_hash: "abc123"
last_sync: "2026-01-25"
sync_status: "ok|outdated|conflict"
---
```

🔵 **[G-MNR-SYNC-003]** Core+
WHEN `gido spec check <id>`를 실행하면, 시스템은 **MUST** 동기화 상태를 표시해야 한다:
```
→ requirements.md: OK
→ design.md: OK
→ tasks.md: OUTDATED (requirements 변경됨)
```

### 8.2 동기화 복구

🔵 **[G-MNR-SYNC-010]** Core+
WHEN `gido spec refresh <id>`를 실행하면, 시스템은 **MUST** outdated 파일을 재생성해야 한다

🔵 **[G-MNR-SYNC-011]** Core+
WHEN 재생성 시 수동 수정 내용이 있으면, 시스템은 **SHOULD** 백업 후 재생성해야 한다:
```
→ tasks.md.bak 생성
→ tasks.md 재생성
```

🟡 **[G-MNR-SYNC-012]** Product+
WHEN `--merge` 옵션이 지정되면, 시스템은 **MAY** 기존 내용과 병합을 시도할 수 있다

### 8.3 분류 체계 변경 대응

🟡 **[G-MNR-SCHEMA-001]** Product+
WHEN 분류 체계(12-카테고리)가 변경되면, 시스템은 **SHOULD** 마이그레이션 스크립트를 제공해야 한다

🟡 **[G-MNR-SCHEMA-002]** Product+
WHEN `gido spec migrate --all`을 실행하면, 시스템은 **SHOULD** 전체 스펙을 새 분류 체계로 변환해야 한다

🔴 **[G-MNR-SCHEMA-003]** RFP
시스템은 **MAY** 분류 체계 버전을 추적하고 자동 마이그레이션을 지원할 수 있다:
```yaml
schema_version: "2.0"  # 12-카테고리, 4-티어
```

---

## 10. 수락 기준

### 🟢 MVP 티어
- [ ] `gido spec new "로그인 기능"` 실행 시 3개 파일 생성
- [ ] 12-카테고리 자동 분류 동작
- [ ] 4-티어 마커 자동 부여
- [ ] `--tier mvp` 옵션 동작
- [ ] AI 생성 표시 메타데이터 포함 (G-SER-AI-001)
- [ ] 외부 문서 처리 시 PII 경고 표시 (G-SER-PII-001)

### 🔵 Core 티어
- [ ] `gido spec convert srs.md` 동작
- [ ] 문서 형식 자동 감지
- [ ] 키워드 기반 카테고리 매핑
- [ ] 원본 매핑 정보 포함
- [ ] `gido spec check` 동기화 상태 확인
- [ ] `gido spec refresh` outdated 파일 재생성

### 🟡 Product 티어
- [ ] `gido spec analyze rfp.pdf` 동작
- [ ] PDF 텍스트 추출
- [ ] 요구사항 섹션 자동 식별
- [ ] 분석 리포트 생성
- [ ] `gido spec migrate` 분류 체계 마이그레이션
- [ ] `gido spec refresh --merge` 병합 동작

### 🔴 RFP 티어
- [ ] `gido spec batch ./docs/` 동작
- [ ] 중복 요구사항 감지
- [ ] 요구사항 충돌 검사
- [ ] 품질 리포트 생성

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-01-25 | 초안 작성 - 통합 워크플로우 | GIDO |
| 1.1.0 | 2026-01-25 | 동기화/마이그레이션 요구사항 추가 | GIDO |
| 1.2.0 | 2026-01-25 | 헌법 준수 요구사항 추가 (G-COR-CONST, G-SER-AI, G-SER-PII) | GIDO |

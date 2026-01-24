---
name: reverse
description: 레거시 역추출 - 코드/바이너리에서 EARS 스펙 자동 생성
disable-model-invocation: true
argument-hint: "<scan|binary|review|approve|finalize|languages> [options]"
---

# GIDO Reverse - 레거시 역추출

레거시 코드베이스 또는 바이너리에서 EARS 형식의 requirements.md를 자동 생성합니다.

## 워크플로우

```
┌─────────┐    ┌─────────┐    ┌─────────┐    ┌──────────┐
│  scan   │───▶│ review  │───▶│ approve │───▶│ finalize │
│ binary  │    │         │    │         │    │          │
└─────────┘    └─────────┘    └─────────┘    └──────────┘
    ▼               ▼              ▼               ▼
.specs/legacy/   Draft 검토    상태 변경     .specs/{name}/
```

---

## 명령어

### 1. 소스 코드 스캔

```bash
/gido:reverse scan <path> [options]

# 옵션
--name <name>           # 생성할 스펙 이름 (기본: 디렉토리명)
--output <dir>          # 출력 디렉토리 (기본: .specs/legacy/)
--min-confidence <0-1>  # 최소 신뢰도 (기본: 0.5)
--verbose               # 상세 출력
```

**예시:**
```bash
/gido:reverse scan src/
/gido:reverse scan src/auth --name auth-system --min-confidence 0.7
/gido:reverse scan . --output .specs/analysis/ --verbose
```

**지원 언어:**
| 언어 | 정확도 | 분석기 |
|------|--------|--------|
| Rust | 100% | syn (native AST) |
| Python | 95% | tree-sitter |
| TypeScript | 95% | tree-sitter |
| JavaScript | 95% | tree-sitter |
| Go | 95% | tree-sitter |
| Java | 95% | tree-sitter |

**분석 대상:**
- 함수/메서드 시그니처
- 구조체/클래스 정의
- 트레이트/인터페이스
- 열거형
- 문서 주석 (doc comments)

---

### 2. 바이너리 분석

```bash
/gido:reverse binary <file> [options]

# 기본 옵션
--name <name>     # 생성할 스펙 이름
--output <dir>    # 출력 디렉토리
--verbose         # 상세 출력

# 정보 표시
--strings         # 문자열 추출
--imports         # 임포트 함수 표시
--exports         # 익스포트 함수 표시
--sections        # 섹션 정보 표시
--all             # 전체 정보 (위 4개 모두)

# 리포트 생성
--graph           # Mermaid 그래프 리포트 (.md)
--pdf             # PDF 리포트 (mmdc 필요)

# Rizin 고급 분석 (rizin 설치 필요)
--rizin           # Rizin 사용 (고급 분석)
--no-rizin        # Rizin 미사용 강제
--cfg <target>    # CFG 생성 (주소 또는 함수명)
--disasm <addr>   # 디스어셈블리 (예: 0x1000)
--hexdump <spec>  # 헥스 덤프 (예: 0x1000:64)
--xrefs <addr>    # 크로스 레퍼런스 조회
--format <fmt>    # 출력 형식 (dot, mermaid, json)
```

**예시:**
```bash
# 기본 분석
/gido:reverse binary ./target/release/myapp --all

# 스펙 생성
/gido:reverse binary ./app.exe --name win-app --output .specs/binary/

# 그래프 리포트
/gido:reverse binary ./main --graph --pdf

# Rizin 고급 분석
/gido:reverse binary ./app --rizin --cfg main --format dot
/gido:reverse binary ./app --disasm 0x1000:50 --verbose
/gido:reverse binary ./app --hexdump 0x4000:128
/gido:reverse binary ./app --xrefs 0x1234
```

**지원 포맷:**
| 포맷 | 정확도 | 분석기 |
|------|--------|--------|
| ELF (Linux) | 70% | goblin |
| PE/PE+ (Windows) | 70% | goblin |
| Mach-O (macOS) | 70% | goblin |

**디스어셈블리 아키텍처:**
- x86, x86_64, ARM, ARM64 (capstone)

---

### 3. 스펙 리뷰

```bash
/gido:reverse review [name]

# 전체 스펙 목록
/gido:reverse review

# 특정 스펙 상세 리뷰
/gido:reverse review auth-system
```

**출력 예시:**
```
📝 Reverse Spec Review
═══════════════════════════════════════════════

  스펙               요구사항   신뢰도       상태
  ─────────────────────────────────────────────────
  auth-system             15      85%        📋
  user-service             8      72%        📋
  api-gateway             23      90%        ✅

  → 상세 리뷰: gido reverse review <spec-name>
```

---

### 4. 스펙 승인

```bash
/gido:reverse approve <name>
```

**예시:**
```bash
/gido:reverse approve auth-system
```

스펙 상태를 `draft` → `approved`로 변경합니다.

---

### 5. 스펙 최종 확정

```bash
/gido:reverse finalize [name]

# 특정 스펙 확정
/gido:reverse finalize auth-system

# 승인된 모든 스펙 확정
/gido:reverse finalize
```

확정된 스펙은 `.specs/legacy/{name}/` → `.specs/{name}/`으로 이동됩니다.

---

### 6. 지원 언어 목록

```bash
/gido:reverse languages
```

**출력 예시:**
```
🔧 Supported Languages
═══════════════════════════════════════════════

  📝 소스 코드 분석
  언어            정확도              분석기
  ──────────────────────────────────────────────────
  Rust             100%     syn (native AST)
  Python            95%     tree-sitter
  TypeScript        95%     tree-sitter
  JavaScript        95%     tree-sitter
  Go                95%     tree-sitter
  Java              95%     tree-sitter

  ✅ 지원 확장자: go, java, js, py, rs, ts

  🔬 바이너리 분석
  포맷            정확도              분석기
  ──────────────────────────────────────────────────
  ELF              70%     goblin
  PE/PE+           70%     goblin
  Mach-O           70%     goblin

  ✅ 디스어셈블리: x86, x86_64, ARM, ARM64 (capstone)
```

---

## 출력 구조

```
.specs/
├── legacy/                      # 역추출 결과 (임시)
│   └── {spec-name}/
│       ├── requirements.md      # EARS 형식 스펙
│       ├── metadata.json        # 분석 메타데이터
│       └── binary-analysis.json # 바이너리 분석 시
│
└── {spec-name}/                 # 확정된 스펙 (finalize 후)
    └── requirements.md
```

---

## 생성되는 스펙 형식

```markdown
---
name: auth-system
version: 1.0.0
status: draft
source: auto-reverse
confidence: 85%
generated_at: 2026-01-24T12:00:00Z
analyzed_files:
  - src/auth/login.rs
  - src/auth/jwt.rs
---

# auth-system Requirements

## Functional Requirements

**REQ-001** [MUST] _(confidence: 90%)_
> WHEN a user provides valid email and password
> THE SYSTEM SHALL authenticate and return a JWT token

**REQ-002** [SHOULD] _(confidence: 75%)_
> WHEN authentication fails
> THE SYSTEM SHOULD return an appropriate error message

## Non-Functional Requirements

**NFR-001** [MUST]
> THE SYSTEM SHALL complete authentication within 500ms
```

---

## 신뢰도 기준

| 신뢰도 | 의미 | 권장 조치 |
|--------|------|-----------|
| ≥80% | 높음 | 즉시 사용 가능 |
| 60-79% | 중간 | 검토 권장 |
| <60% | 낮음 | 수동 수정 필요 |

---

## 스펙 상태

| 상태 | 아이콘 | 설명 |
|------|--------|------|
| draft | 📋 | 초기 생성 (편집 가능) |
| reviewed | 📝 | 리뷰 완료 |
| approved | ✅ | 승인됨 |
| finalized | 🎯 | 최종 확정 (정식 스펙) |

---

## 전체 워크플로우 예시

### 소스 코드 역추출

```bash
# 1. 스캔
/gido:reverse scan src/auth --name auth-system --verbose

# 2. 리뷰 (생성된 스펙 확인)
/gido:reverse review auth-system

# 3. 필요시 수동 수정
# vi .specs/legacy/auth-system/requirements.md

# 4. 승인
/gido:reverse approve auth-system

# 5. 최종 확정
/gido:reverse finalize auth-system

# 6. TDD 구현
/gido:amen auth-system
```

### 바이너리 역추출

```bash
# 1. 기본 분석
/gido:reverse binary ./target/release/app --all

# 2. 그래프 리포트 생성
/gido:reverse binary ./app --graph --pdf --name app-analysis

# 3. 고급 분석 (Rizin)
/gido:reverse binary ./app --rizin --cfg main --format dot

# 4. 리뷰 및 확정
/gido:reverse review app-analysis
/gido:reverse approve app-analysis
/gido:reverse finalize app-analysis
```

---

## 제외 경로

스캔 시 자동으로 제외되는 디렉토리:
- `node_modules`, `.git`, `target`, `dist`, `build`
- `__pycache__`, `.pytest_cache`, `.mypy_cache`
- `vendor`, `.cargo`, `.rustup`

---

## 의존성

### 필수
- gido CLI (Rust)

### 선택적
| 도구 | 용도 | 설치 |
|------|------|------|
| rizin | 고급 바이너리 분석 | `apt install rizin` / `brew install rizin` |
| mmdc | PDF 리포트 생성 | `npm install -g @mermaid-js/mermaid-cli` |
| graphviz | DOT → PDF 변환 | `apt install graphviz` |

---

## 관련 명령어

| 명령어 | 설명 |
|--------|------|
| `/gido:spec` | 새 스펙 작성 |
| `/gido:amen` | TDD 기반 구현 |
| `/gido:validate` | 스펙 검증 |
| `/gido:progress` | 진행 현황 |

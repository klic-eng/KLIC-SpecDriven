---
name: gido:check:compliance
description: GIDO 헌법 제9장과 한국 AI 기본법 제10장 준수 여부를 확인할 때 사용
cli_command: gido check compliance <action> [path]
category: check
arguments:
  - name: action
    description: 수행할 작업 (check, pii, deepfake, scan, project, report, constitution)
    required: false
    type: string
  - name: path
    description: 검사할 파일 또는 디렉토리
    required: false
    type: string
  - name: --chapter9
    description: GIDO 개발 원칙(제9장)만 검사
    required: false
    type: boolean
  - name: --chapter10
    description: 한국 AI 기본법(제10장)만 검사
    required: false
    type: boolean
  - name: --strict
    description: 엄격 모드 (경고를 오류로 처리)
    required: false
    type: boolean
  - name: --verbose
    description: 상세 출력
    required: false
    type: boolean
examples:
  - command: gido check compliance project
    description: 전체 프로젝트 준수 검사
  - command: gido check compliance pii src/user/
    description: 사용자 디렉토리 PII 스캔
  - command: gido check compliance constitution . --strict
    description: 엄격 모드 전체 헌법 검사
related:
  - gido:check:quality
  - gido:check:security
  - gido:verify
workflows:
  - name: "준수 검사 워크플로우"
    steps:
      - gido:code:create
      - gido:check:compliance
      - gido:check:security
      - gido:verify
---

# /gido:check:compliance - 헌법 준수 검증

## 개요

GIDO 헌법 v3.0 (제9장: 개발 원칙) 및 한국 AI 기본법 2026 (제10장: AI 윤리 및 안전) 준수 여부를 확인합니다.

**핵심 원칙**: 커밋 전 준수 확인. 준수하지 않는 코드는 머지하지 마세요.

## 사용 시점

**다음 경우에 사용:**
- 기능 구현 후
- 풀 리퀘스트 생성 전
- CI/CD 파이프라인의 품질 게이트로
- 사용자 데이터(PII) 처리 시
- AI 생성 콘텐츠 사용 시
- 배포 전

**다음 경우에 사용하지 마세요:**
- 단순 테스트 실행 (테스트 러너 직접 사용)
- 코드 품질만 확인 (대신 `/gido:check:quality` 사용)
- 보안만 확인 (대신 `/gido:check:security` 사용)

## CLI 명령어

```bash
gido check compliance <action> [path] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `action` | string | 아니요 | 작업: check, pii, deepfake, scan, project, report, constitution |
| `path` | string | 아니요 | 검사할 파일 또는 디렉토리 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--chapter9` | flag | 제9장(GIDO 개발)만 검사 | false |
| `--chapter10` | flag | 제10장(한국 AI법)만 검사 | false |
| `--strict` | flag | 경고를 오류로 처리 | false |
| `--verbose` | flag | 상세 출력 | false |

## 준수 범위

### 제9장: GIDO 개발 원칙

| 규칙 ID | 설명 | 심각도 |
|---------|-------------|----------|
| **K-TDD-001** | 프로덕션 코드 전 테스트 작성 | CRITICAL |
| **K-TDD-002** | 테스트 없이 머지 금지 | CRITICAL |
| **K-SPEC-001** | 스펙에 있는 기능만 구현 | CRITICAL |
| **K-SPEC-002** | EARS + RFC 2119 표기법 사용 | HIGH |
| **K-SEC-001** | 하드코딩된 시크릿 금지 | CRITICAL |
| **K-QUAL-001** | 순환 복잡도 < 10 | HIGH |
| **K-QUAL-002** | DRY 원칙 - 중복 최소화 | MEDIUM |

### 제10장: 한국 AI 기본법 (KLAW)

| 규칙 ID | 설명 | 심각도 |
|---------|-------------|----------|
| **KLAW-001** | PII(개인정보) 보호 | ABSOLUTE |
| **KLAW-002** | 딥페이크 감지 및 라벨링 | CRITICAL |
| **KLAW-003** | AI 생성 콘텐츠 워터마크 | HIGH |
| **KLAW-004** | AI 출력 편향성 필터링 | HIGH |
| **KLAW-005** | 고영향 AI 위험 평가 | CRITICAL |
| **KLAW-020** | 딥페이크 레드존 - 명시적 라벨링 | ABSOLUTE |
| **KLAW-024** | AI 입력에 ID 번호 금지 | ABSOLUTE |
| **KLAW-029** | AI 입력에 의료 데이터 금지 | ABSOLUTE |

## 작업

| 작업 | 설명 | 사용 사례 |
|--------|-------------|----------|
| `check` | 단일 파일 검사 | 빠른 파일 검증 |
| `pii` | PII 스캔 | 개인정보 찾기 |
| `deepfake` | 딥페이크 스캔 | 합성 콘텐츠 위험 감지 |
| `scan` | 디렉토리 스캔 | 다중 파일 검사 |
| `project` | 전체 프로젝트 | 전체 준수 감사 |
| `report` | 보고서 생성 | 문서화, PR |
| `constitution` | 전체 검증 | 모든 장 검사 |

## 사용 예시

### 프로젝트 전체 검사

```bash
gido check compliance project
```

**출력:**
```markdown
## 준수 검사: 프로젝트

### 제9장: GIDO 개발 원칙
✅ K-TDD-001: 코드 전 테스트 작성됨
✅ K-TDD-002: 테스트 커버리지 ≥ 80%
✅ K-SPEC-001: 스펙 기반 구현
✅ K-SEC-001: 하드코딩된 시크릿 없음

### 제10장: 한국 AI 기본법
✅ KLAW-001: PII 보호 준수
✅ KLAW-002: 딥페이크 콘텐츠 없음
⚠️ KLAW-003: AI 콘텐츠 워터마크 권장

### 점수: 95/100
### 결과: ✅ 통과 (3개 경고)
```

### PII 스캔

```bash
gido check compliance pii src/user/
```

다음을 스캔합니다:
- 주민등록번호
- 여권번호
- 계좌/카드 번호
- 이름이 포함된 연락처 정보
- 의료 기록

### 딥페이크 검사

```bash
gido check compliance deepfake media/
```

다음을 확인합니다:
- 합성 미디어 감지
- AI 생성 라벨링
- 동의 검증
- 워터마크 존재

### 헌법 검증

```bash
# 전체 검사 (두 장 모두)
gido check compliance constitution .

# 제9장만 (GIDO 개발)
gido check compliance constitution . --chapter9

# 제10장만 (한국 AI법)
gido check compliance constitution . --chapter10

# 엄격 모드
gido check compliance constitution . --strict --verbose
```

### 보고서 생성

```bash
gido check compliance report my-feature --output compliance-report.md
```

PR 첨부용 상세 준수 보고서를 생성합니다.

## 심각도 수준

| 수준 | 아이콘 | 조치 | 설명 |
|-------|------|--------|-------------|
| ABSOLUTE | 🔴 | 영구 차단 | 절대 금지 |
| CRITICAL | 🚨 | 차단 | 진행 전 수정 필수 |
| HIGH | ⚠️ | 경고 및 확인 | 수정 권장, 불가시 문서화 |
| MEDIUM | 📝 | 경고 | 개선 권장 |

## PII 감지 패턴

| 패턴 | 예시 | 위험 수준 |
|---------|---------|------------|
| 주민번호 | `\d{2}[0-1]\d[0-3]\d-\d{7}` | ABSOLUTE |
| 여권번호 | `M[A-Z]\d{7}` | ABSOLUTE |
| 계좌번호 | `\d{3}-\d{2}-\d{5}` | ABSOLUTE |
| 카드번호 | `\d{4}-\d{4}-\d{4}-\d{4}` | ABSOLUTE |
| 전화번호+이름 | `김.*010-\d{4}-\d{4}` | CRITICAL |
| 이메일+이름 | `홍.*@.*\.com` | CRITICAL |

## 딥페이크 레드존

**ABSOLUTE 위반:**

1. **KLAW-020**: 실제 인물의 얼굴/목소리 합성 콘텐츠는 반드시 딥페이크임을 명시적으로 라벨링해야 함
2. **KLAW-021**: 실제로 일어나지 않은 일을 "진짜 있었던 일"처럼 꾸민 콘텐츠는 금지됨
3. **KLAW-022**: 얼굴/목소리 합성은 명시적 동의가 필요함
4. **KLAW-023**: 합성하더라도 실제 인물을 특정할 수 없게 하고 오해의 여지가 없도록 명확히 설명해야 함

## CLI 통합

```bash
# 직접 CLI 실행
gido check compliance src/main.rs
gido check compliance scan . --verbose
gido check compliance constitution . --chapter9 --strict
```

## 헌법 준수

검사 중 다음 규칙 확인:

| 규칙 | 심각도 | 확인 |
|------|----------|-------|
| **K-TDD-001** | CRITICAL | 구현 전 테스트 존재 |
| **K-TDD-002** | CRITICAL | 테스트 없이 머지 금지 |
| **K-SPEC-001** | CRITICAL | requirements.md에 있는 기능만 |
| **K-SEC-001** | CRITICAL | 하드코딩된 시크릿 없음 |
| **KLAW-001** | ABSOLUTE | 코드/AI 입력에 PII 없음 |
| **KLAW-020** | ABSOLUTE | 딥페이크 라벨링 |

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:check:quality` | 코드 품질 검사 |
| `/gido:check:security` | 보안 중심 검사 |
| `/gido:verify` | 머지 전 전체 검증 |
| `/gido:code:review` | 준수 검사 후 코드 리뷰 |

## 워크플로우 맥락

```mermaid
graph LR
    A["/gido:code:create"] --> B["/gido:check:compliance"]
    B -->|통과| C["/gido:check:security"]
    B -->|실패| D["위반 수정"]
    C -->|통과| E["/gido:verify"]
    C -->|실패| D
```

## 팁

- **조기 확인**: 개발 중 준수 검사 실행
- **엄격 모드 사용**: CI/CD 품질 게이트용
- **PII 예방**: 개인정보를 AI에 입력하지 마세요
- **딥페이크 주의**: 합성 콘텐츠는 명시적 라벨링 필요
- **예외 문서화**: 경고 수락 사유 기록

## 문제 해결

| 이슈 | 해결책 |
|-------|----------|
| "PII 감지됨" | 개인정보 제거/가리기 |
| "딥페이크 위험" | AI 생성 콘텐츠 라벨 추가 |
| "테스트 없음" | 구현 전 테스트 작성 |
| "스펙 위반" | requirements.md에 없는 기능 제거 |
| "시크릿 하드코딩" | 환경 변수 사용 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 모두 준수함 | 진행 가능 |
| 1 | CRITICAL 위반 | 수정 필수 |
| 2 | HIGH 위반 (엄격 모드) | 수정 또는 문서화 |
| 3 | 파일을 찾을 수 없음 | 경로 확인 |
| 4 | 유효하지 않은 작업 | 유효한 작업 사용 |

## CI/CD 통합

```yaml
# .github/workflows/compliance.yml
name: GIDO 준수 검사
on: [pull_request]
jobs:
  compliance:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: GIDO 준수 검사
        run: |
          cargo install gido
          gido check compliance project --strict
```

## 자율 점검표

커밋 전:
- [ ] 코드나 AI 입력에 PII 없음
- [ ] AI 생성 콘텐츠 라벨링됨
- [ ] 해당 시 딥페이크 콘텐츠 표시됨
- [ ] 코드 전 테스트 작성됨 (K-TDD-001)
- [ ] 테스트 커버리지 ≥ 80% (K-TDD-002)
- [ ] 스펙 기능만 구현됨 (K-SPEC-001)
- [ ] 하드코딩된 시크릿 없음 (K-SEC-001)

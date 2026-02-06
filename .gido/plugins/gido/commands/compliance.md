---
name: gido:compliance
description: 준수 검사 (DEPRECATED - use /gido:check-compliance)
arguments:
  - name: action
    description: "check|pii|deepfake|scan|project|report|constitution"
    required: false
  - name: path
    description: 검사할 파일 또는 디렉토리 경로
    required: false
  - name: --chapter9
    description: 제9장 GIDO 개발 원칙만 검사
    required: false
  - name: --chapter10
    description: 제10장 한국 AI 기본법만 검사
    required: false
  - name: --strict
    description: 엄격 모드 (경고도 실패 처리)
    required: false
  - name: --verbose
    description: 상세 출력
    required: false
---

# /gido:compliance - 준수 검사

> **⚠️ DEPRECATED** (0.3.0에서 제거 예정)
>
> 새로운 명령어를 사용해주세요: **/gido:check-compliance**
>
> CLI: `gido check compliance <file>` (기존: `gido compliance check <file>`)

GIDO Constitution v3.0 및 한국 AI 기본법(2026) 준수 여부를 검사합니다.

## 검사 범위

### 제9장: GIDO 개발 원칙

| 규칙 | 설명 |
|------|------|
| K-TDD-001 | 프로덕션 코드 전 테스트 작성 |
| K-TDD-002 | 테스트 없이 머지 금지 |
| K-SPEC-001 | 스펙 없이 구현 금지 |
| K-SEC-001 | 하드코딩된 시크릿 금지 |

### 제10장: 한국 AI 기본법 (KLAW)

| 조항 | 설명 |
|------|------|
| KLAW-001 | PII(개인정보) 보호 |
| KLAW-002 | 딥페이크 탐지 및 라벨링 |
| KLAW-003 | AI 생성 콘텐츠 워터마크 |
| KLAW-004 | 편향성 필터링 |
| KLAW-005 | 리스크 평가 |

## 액션 목록

| 액션 | 설명 |
|------|------|
| `check` | 단일 파일 검사 |
| `pii` | PII(개인정보) 검사 |
| `deepfake` | 딥페이크 검사 |
| `scan` | 디렉토리 스캔 |
| `project` | 프로젝트 전체 스캔 |
| `report` | 준수 리포트 생성 |
| `constitution` | 헌법 검증 (제9장 + 제10장) |

## 사용 예시

```bash
# 프로젝트 전체 검사
/gido:compliance project

# 특정 경로 스캔
/gido:compliance scan src/

# PII 검사
/gido:compliance pii src/user/

# 헌법 검증 (전체)
/gido:compliance constitution .

# 제9장만 검사 (GIDO 개발 원칙)
/gido:compliance constitution src/ --chapter9

# 제10장만 검사 (한국 AI 기본법)
/gido:compliance constitution src/ --chapter10

# 엄격 모드
/gido:compliance constitution . --strict --verbose

# 리포트 생성
/gido:compliance report my-feature --output compliance-report.md
```

## 출력 형식

```markdown
## 준수 검사 결과

### 제9장: GIDO 개발 원칙
✅ K-TDD-001: 테스트 먼저 작성
✅ K-TDD-002: 테스트 커버리지 확인
✅ K-SPEC-001: 스펙 기반 구현
✅ K-SEC-001: 시크릿 하드코딩 없음

### 제10장: 한국 AI 기본법
✅ KLAW-001: PII 보호 준수
✅ KLAW-002: 딥페이크 라벨링 준수
⚠️ KLAW-003: 워터마크 미적용 (권고)

### 점수: 95/100
### 결과: ✅ PASS
```

## CLI 연동

```bash
# GIDO CLI로 직접 실행
gido compliance check src/main.rs
gido compliance scan . --verbose
gido compliance constitution . --chapter9 --strict
```

## 다음 단계

1. 위반 사항 수정
2. `/gido:verify` - 전체 검증
3. 커밋 및 PR 생성

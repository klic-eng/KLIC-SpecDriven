---
name: 기도:품질
description: TRUST+ 5 프레임워크, 코드 품질, 보안 등 포괄적인 품질 검사를 실행할 때 사용
cli_command: gido quality <action> [options]
category: quality
arguments:
  - name: action
    description: 품질 동작 (trust, check, fix, report, ddd, security)
    required: true
    type: string
  - name: path
    description: 대상 파일 또는 디렉토리
    required: false
    type: string
  - name: --strict
    description: 엄격 모드 (80+ 점수 필요)
    required: false
    type: boolean
  - name: --threshold
    description: 최소 통과 점수 (0-100)
    required: false
    type: number
examples:
  - command: gido quality trust
    description: 스펙 품질 검사 (TRUST+ 5)
  - command: gido quality check src/
    description: 코드 품질 검사 (10개 규칙)
  - command: gido quality report --format html
    description: 품질 보고서 생성
related:
  - gido:check:quality
  - gido:check:compliance
  - gido:check:security
  - gido:quality:report
workflows:
  - name: "품질 워크플로우"
    steps:
      - gido:quality trust
      - gido:quality check
      - gido:quality fix
      - gido:quality report
---

# /gido:quality - 품질 관리 허브

## 개요

TRUST+ 5 프레임워크를 사용한 포괄적인 품질 관리. 스펙 품질, 코드 품질, 보안 분석, 자동 수정을 포함합니다.

**핵심 원칙**: 품질은 측정 가능합니다. TRUST+ 5는 객관적인 품질 지표를 제공합니다.

## 사용 시기

**다음 경우에 사용:**
- 전체 프로젝트 품질 평가
- 품질 게이트 실행
- 품질 보고서 생성
- 코드 이슈 자동 수정
- CI/CD 품질 검사

**다음 경우에 사용하지 마세요:**
- 빠른 스펙 검사 (대신 `gido check spec` 사용)
- 보안 전용 스캔 (대신 `gido check security` 사용)

## CLI 명령어

```bash
gido quality <action> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `action` | string | 예 | 동작: trust, check, fix, report, security |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `path` | string | 대상 파일 또는 디렉토리 | 현재 디렉토리 |
| `--strict` | flag | 통과하려면 80+ 점수 필요 | false |
| `--threshold` | number | 최소 통과 점수 (0-100) | 70 |
| `--format` | string | 출력: text, json, html, markdown | text |
| `--output` | string | 보고서를 파일로 저장 | stdout |
| `--autofix` | flag | 안전한 이슈 자동 수정 | false |

## 품질 동작

### 1. TRUST+ 5 (`trust`)

TRUST+ 5 프레임워크로 스펙 품질 평가:

```bash
gido quality trust
```

**TRUST+ 5 지표:**

| 지표 | 가중치 | 설명 | 계산 |
|--------|--------|-------------|-------------|
| **T_map** (추적 가능성) | 20% | 코드에 매핑된 요구사항 | (매핑됨 / 전체) × 100 |
| **R_syntax** (EARS 구문) | 20% | EARS + RFC 2119 준수 | 구문 점수 |
| **U_std** (표준) | 20% | 템플릿 구조 준수 | 템플릿 준수도 |
| **S_sec** (보안) | 20% | 보안 요구사항 커버리지 | 보안 요구사항 / 전체 |
| **T_cov** (커버리지) | 20% | 테스트 커버리지 및 TDD | (Cov + TDD) / 2 |

**출력:**
```markdown
## TRUST+ 5 품질 점수: 82/100

### 상세 breakdown
| 지표 | 점수 | 가중치 | 가중치 점수 |
|--------|-------|--------|---------|
| T_map (추적 가능성) | 85% | 20% | 17.0 |
| R_syntax (EARS 구문) | 90% | 20% | 18.0 |
| U_std (표준) | 75% | 20% | 15.0 |
| S_sec (보안) | 80% | 20% | 16.0 |
| T_cov (커버리지) | 80% | 20% | 16.0 |
| **전체** | **82%** | **100%** | **82.0** |

### 상태: ✅ 통과 (임계값: 70)

### 권장사항
- 템플릿 구조 사용 개선 (+5% 잠재력)
- 갭에 보안 요구사항 추가 (+10% 잠재력)
```

### 2. 코드 품질 검사 (`check`)

10개 규칙 코드 품질 분석:

```bash
gido quality check src/
```

**품질 규칙:**

| ID | 규칙 | 심각도 | 설명 |
|----|------|----------|-------------|
| Q-001 | 하드코딩된 시크릿 금지 | CRITICAL | 코드 내 시크릿 |
| Q-002 | SQL 인젝션 금지 | CRITICAL | SQL 인젝션 취약점 |
| Q-003 | 명령 인젝션 금지 | CRITICAL | 명령 인젝션 취약점 |
| Q-004 | XSS 금지 | CRITICAL | XSS 취약점 |
| Q-005 | 최대 복잡도 | MEDIUM | 순환 복잡도 ≤ 10 |
| Q-006 | 최대 중첩 | HIGH | 중첩 깊이 ≤ 4 |
| Q-007 | 최대 함수 길이 | HIGH | 함수 길이 ≤ 50줄 |
| Q-008 | 최대 매개변수 | MEDIUM | 매개변수 ≤ 5 |
| Q-009 | TODO/FIXME 금지 | LOW | TODO 주석 존재 |
| Q-010 | 콘솔 로그 금지 | LOW | 디버그 문 존재 |

**출력:**
```markdown
## 코드 품질 검사: src/

### 요약
| 심각도 | 개수 | 상태 |
|----------|-------|--------|
| CRITICAL | 0 | ✅ 통과 |
| HIGH | 2 | ⚠️ 경고 |
| MEDIUM | 5 | ⚠️ 경고 |
| LOW | 12 | ℹ️ 정보 |

### 발견된 이슈

#### CRITICAL (0)
없음

#### HIGH (2)
- Q-006: 최대 중첩 초과
  - src/auth/login.rs:42 - 중첩 깊이: 5 (제한: 4)
  - src/api/handler.rs:78 - 중첩 깊이: 6 (제한: 4)

#### MEDIUM (5)
- Q-008: 너무 많은 매개변수
  - src/services/user.rs:15 - 7개 매개변수 (제한: 5)

### 점수: 75/100
```

### 3. 자동 수정 (`fix`)

안전한 품질 이슈 자동 수정:

```bash
gido quality fix src/
```

**자동 수정 가능 이슈:**

| 이슈 | 수정 | 안전성 |
|-------|-----|--------|
| 콘솔 로그 | 줄 삭제 | ✅ 안전 |
| TODO 주석 | 줄 삭제 | ✅ 안전 |
| 후행 공백 | 자르기 | ✅ 안전 |
| 추가 빈 줄 | 정규화 | ✅ 안전 |

**자동 수정 안됨:**

| 이슈 | 이유 |
|-------|--------|
| 하드코딩된 시크릿 | 보안 위험 |
| SQL 인젝션 | 로직 변경 필요 |
| 높은 복잡도 | 리팩토링 필요 |

**출력:**
```markdown
## 자동 수정: src/

### 수정 완료: 8개 이슈
✅ console.log 제거 (3개)
✅ TODO 주석 제거 (4개)
✅ 후행 공백 제거 (1개)

### 건너뜀: 7개 이슈 (수동 수정 필요)
⚠️ 하드코딩된 시크릿 (2개) - 보안 위험
⚠️ 높은 복잡도 (3개) - 리팩토링 필요
⚠️ SQL 인젝션 (2개) - 로직 변경 필요

### 시운전 모드: 미리보기에 --dry-run 사용
```

### 4. 품질 보고서 (`report`)

포괄적인 품질 보고서 생성:

```bash
gido quality report --format html --output quality-report.html
```

**보고서 섹션:**
- 경영진 요약
- TRUST+ 5 점수
- 코드 품질 분석
- 보안 평가
- 테스트 커버리지
- 권장사항
- 추세 분석

### 5. 보안 스캔 (`security`)

OWASP Top 10 보안 분석:

```bash
gido quality security src/
```

상세 내용은 `/gido:check:security` 참조.

## 워크플로우

```
gido quality trust      → 스펙 품질 검사
         ↓
gido quality check      → 코드 품질 검사
         ↓
gido quality fix        → 안전한 이슈 자동 수정
         ↓
gido quality report     → 보고서 생성
```

## 엄격 모드

```bash
gido quality trust --strict
```

통과하려면 80+ 점수 필요. 임계값 미만 시 코드 1로 종료.

## 사용자 정의 임계값

```bash
gido quality trust --threshold 90
```

사용자 정의 통과 점수 설정 (0-100).

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:check:quality` | 상세 코드 품질 검사 |
| `/gido:check:compliance` | 헌법 준수 |
| `/gido:check:security` | OWASP Top 10 보안 |
| `/gido:quality:report` | 보고서 생성 |

## 팁

- **TRUST+ 우선**: `trust`로 스펙 품질 평가
- **가능한 것 수정**: 자동 수정 가능 이슈에 `fix` 사용
- **보고서 생성**: 문서화에 `report` 사용
- **임계값 설정**: 품질 게이트에 `--threshold` 사용
- **추적 추세**: 개선 측정을 위해 정기 실행

## 문제 해결

| 이슈 | 해결책 |
|-------|----------|
| "임계값 미만 점수" | 이슈 수정 또는 임계값 조정 |
| "이슈를 수정할 수 없음" | 보안/로직은 수동 수정 필요 |
| "보고서 생성 실패" | 출력 디렉토리 권한 확인 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 품질 검사 통과 | 계속 |
| 1 | 품질 검사 실패 | 이슈 수정 |
| 2 | 잘못된 동작 | trust, check, fix, report, security 사용 |
| 3 | 경로를 찾을 수 없음 | 대상 경로 확인 |

## 품질 추세

시간 경과에 따른 품질 추적:

```bash
# 주간 실행
gido quality trust --output weekly/quality-$(date +%Y%m%d).json
```

**추세 분석:**
```
품질 점수 추세
1주차: 65 → 2주차: 72 → 3주차: 78 → 4주차: 82
```

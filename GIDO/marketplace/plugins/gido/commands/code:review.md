---
name: gido:code:review
description: 스펙 준수, TDD 검증, 품질 기준에 대한 코드 검토 시 사용
cli_command: gido code review [path]
category: code
arguments:
  - name: path
    description: 검토할 파일 또는 디렉토리
    required: false
    type: string
  - name: --staged
    description: 스테이징된 변경 사항만 검토
    required: false
    type: boolean
  - name: --strict
    description: 엄격 모드 (경고를 에러로 처리)
    required: false
    type: boolean
examples:
  - command: gido code review src/auth/
    description: 인증 모듈 코드 검토
  - command: gido code review --staged
    description: 스테이징된 변경 사항만 검토
related:
  - gido:code:create
  - gido:verify
  - gido:check:quality
  - superpowers:requesting-code-review
workflows:
  - name: "코드 검토 워크플로우"
    steps:
      - gido:code:create
      - gido:tdd
      - gido:code:review
      - gido:verify
---

# /gido:code:review - 코드 검토

## 개요

구현된 코드를 스펙 준수, TDD 검증, 품질 기준에 대해 검토합니다. 구현이 요구사항과 일치하는지 확인합니다.

**핵심 원칙**: 모든 코드 변경은 머지 전에 검토되어야 합니다.

## 사용 시점

**다음 경우에 사용:**
- 스펙에서 기능 구현 후
- 변경 사항 커밋 전
- 풀 리퀘스트 검토
- 코드 품질 확인 중

**다음 경우에는 사용하지 마세요:**
- 단순히 코드를 볼 때 (대신 에디터 사용)
- 코드 구조 분석 (대신 `/gido:code:analyze` 사용)
- 품질 확인만 (대신 `/gido:check:quality` 사용)

## CLI 명령어

```bash
gido code review [path] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `path` | string | 아니오 | 검토할 파일 또는 디렉토리 (기본값: 모든 변경 사항) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--staged` | flag | 스테이징된 git 변경 사항만 검토 | false |
| `--strict` | flag | 경고를 에러로 처리 | false |

## 검토 카테고리

### 1. 스펙 준수

**검사 항목:**
- ✅ MUST 요구사항 구현됨
- ✅ SHOULD 요구사항 고려됨
- ✅ 스펙 외 추가 기능 없음
- ✅ 코드에 요구사항 매핑됨

**이슈:**
| 심각도 | 설명 | 예시 |
|----------|-------------|---------|
| 🔴 CRITICAL | 누락된 MUST 요구사항 | G-SFR-AUTH-001 미구현 |
| 🟠 HIGH | 스펙 없는 추가 기능 | 스펙에 없는 캐싱 추가 |
| 🟡 MEDIUM | 처리되지 않은 SHOULD | 성능 최적화 건너뜀 |

### 2. TDD 검증

**검사 항목:**
- ✅ 테스트 커버리지 ≥ 80%
- ✅ 모든 테스트 통과
- ✅ 테스트가 요구사항 반영
- ✅ 프로덕션 코드에 테스트 코드 없음

**이슈:**
| 심각도 | 설명 | 예시 |
|----------|-------------|---------|
| 🔴 CRITICAL | 커버리지 80% 미만 | 65% 커버리지 |
| 🔴 CRITICAL | 실패하는 테스트 | 3개 테스트 실패 |
| 🟠 HIGH | 테스트되지 않은 요구사항 | G-SFR-AUTH-002에 테스트 없음 |
| 🟡 MEDIUM | src에 테스트 코드 | main.rs에 테스트 헬퍼 |

### 3. 코드 품질

**검사 항목:**
- ✅ 함수 크기 < 50 라인
- ✅ 파일 크기 < 800 라인
- ✅ 중첩 깊이 < 4 레벨
- ✅ 에러 처리 존재
- ✅ `console.log` 문 없음

**이슈:**
| 심각도 | 임계값 | 예시 |
|----------|----------|---------|
| 🟡 MEDIUM | 함수 > 50 라인 | `process_payment()`가 87 라인 |
| 🟡 MEDIUM | 파일 > 800 라인 | `auth.rs`가 1245 라인 |
| 🟡 MEDIUM | 중첩 > 4 레벨 | 중첩 if가 6 레벨 |
| 🟠 HIGH | 에러 처리 없음 | 확인 없는 `unwrap()` |
| 🟠 HIGH | console.log 발견 | 라인 42에 `console.log("debug")` |

### 4. 보안

**검사 항목:**
- ✅ 하드코딩된 시크릿 없음
- ✅ 입력 검증 존재
- ✅ SQL 인젝션 방지
- ✅ XSS 방지

**이슈:**
| 심각도 | 규칙 | 예시 |
|----------|------|---------|
| 🔴 CRITICAL | **K-SEC-001** | `const API_KEY = "sk-..."` |
| 🔴 CRITICAL | SQL 인젝션 | 쿼리에 사용자 입력 |
| 🟠 HIGH | 입력 검증 누락 | 이메일 검증 안됨 |
| 🟡 MEDIUM | XSS 위험 | sanitize 없이 HTML 렌더링 |

### 5. 헌법 규칙

| 규칙 | 심각도 | 설명 |
|------|----------|-------------|
| **K-TDD-001** | CRITICAL | 코드 전에 테스트 작성 |
| **K-TDD-002** | CRITICAL | 테스트 없이 머지 금지 |
| **K-SPEC-001** | CRITICAL | 스펙 기능만 구현 |
| **K-SEC-001** | CRITICAL | 하드코딩된 시크릿 없음 |

## 사용 예시

### 디렉토리 검토

```bash
gido code review src/auth/
```

**출력:**
```markdown
## 코드 검토: src/auth/

### 스펙 준수
✅ MUST 요구사항: 5/5 구현됨
✅ SHOULD 요구사항: 2/2 처리됨
⚠️ 추가 기능: 1 (캐싱 - 문서화하거나 제거)

### TDD 검증
✅ 테스트 커버리지: 87%
✅ 테스트 통과: 24/24
✅ 테스트가 요구사항 반영: 예

### 코드 품질
✅ 함수 크기: 모두 < 50 라인
✅ 파일 크기: 모두 < 800 라인
⚠️ 중첩: 1곳 > 4 레벨 (auth.rs:142)

### 보안
✅ 하드코딩된 시크릿 없음
✅ 입력 검증: 존재
✅ SQL 인젝션: 보호됨
✅ XSS 보호: 활성화됨

### 이슈 요약
- CRITICAL: 0
- HIGH: 0
- MEDIUM: 2
- LOW: 1

### 전체: ✅ 승인 (3개 사소한 이슈)
```

### 스테이징된 변경 사항 검토

```bash
gido code review --staged
```

커밋을 위해 스테이징된 파일만 검토합니다 (pre-commit 훅에 유용).

### 엄격 모드

```bash
gido code review src/auth/ --strict
```

모든 MEDIUM 이슈를 HIGH로 처리합니다. CI/CD 파이프라인에서 사용.

### 모든 변경 사항 검토

```bash
gido code review
```

프로젝트의 모든 수정된 파일을 검토합니다.

## 이슈 심각도 가이드

### CRITICAL (🔴) - 반드시 수정

머지를 차단합니다. 검토 승인 전에 반드시 수정해야 합니다.

예시:
- 누락된 MUST 요구사항
- 테스트 커버리지 < 80%
- 하드코딩된 시크릿
- 실패하는 테스트

### HIGH (🟠) - 수정해야 함

머지 전에 수정해야 하며, 수정하지 않을 경우 문서화된 정당성이 필요합니다.

예시:
- 입력 검증 누락
- 에러 처리 없음
- 스펙 없는 추가 기능

### MEDIUM (🟡) - 바람직함

개선 권장사항입니다. 정당성이 있으면 연기할 수 있습니다.

예시:
- 함수가 약간 김
- 사소한 코드 중복
- 문서화 누락

### LOW (🔵) - 정보만

관찰 또는 제안사항입니다. 조치가 필요하지 않습니다.

예시:
- 변수 네이밍 제안
- 최적화 기회
- 스타일 선호도

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:code:create` | 스펙에서 코드 생성 |
| `/gido:tdd` | TDD 사이클 실행 |
| `/gido:verify` | 구현 완전성 검증 |
| `/gido:check:quality` | 상세 품질 확인 |
| `/gido:check:security` | 보안 중심 검토 |
| `superpowers:requesting-code-review` | 전체 코드 검토 방법론 |

## 워크플로우 컨텍스트

```mermaid
graph LR
    A["/gido:code:create"] --> B["/gido:tdd"]
    B --> C["/gido:code:review"]
    C -->|✅ 승인| D["/gido:verify"]
    C -->|❌ 거부| B
```

## 팁

- **조기 검토**: TDD 중에 이슈를 발견하고, 나중이 아니라
- **먼저 스펙 확인**: 품질 전에 스펙 준수 확인
- **엄격 모드 사용**: 중요한 기능이나 CI/CD용
- **예외 문서화**: MEDIUM 이슈가 연기된 이유
- **CRITICAL에 집중**: LOW 이슈에 매몰되지 마세요

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "스테이징된 변경 없음" | 먼저 `git add`로 파일 스테이징 |
| "스펙을 찾을 수 없음" | `.gido/specs/{name}/requirements.md` 존재 확인 |
| "커버리지를 계산할 수 없음" | 먼저 `cargo test`로 테스트 실행 |
| "경로를 찾을 수 없음" | 파일/디렉토리 경로가 올바른지 확인 |

## 헌법 준수

검토 시 다음 규칙이 따라지는지 확인하세요:

| 규칙 | 확인 |
|------|-------|
| **K-TDD-001** | 구현 전 테스트 존재 |
| **K-TDD-002** | 테스트 통과 없이 머지 금지 |
| **K-SPEC-001** | requirements.md에 있는 기능만 |
| **K-SEC-001** | 어디에도 하드코딩된 시크릿 없음 |

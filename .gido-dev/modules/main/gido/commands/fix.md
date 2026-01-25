---
name: gido:fix
description: 빌드 오류 또는 버그 수정
arguments:
  - name: --type
    description: 오류 유형 (build, type, runtime, test)
    required: false
  - name: --error
    description: 특정 에러 메시지
    required: false
---

# /gido:fix - 빌드/오류 수정

빌드 오류 또는 버그를 수정합니다.

## 개요

최소 변경으로 빠르게 오류를 수정합니다. 아키텍처 변경 없이 빌드를 정상화합니다.

## 오류 유형

| 유형 | 설명 | 예시 |
|------|------|------|
| `build` | 빌드/컴파일 오류 | Cannot find module |
| `type` | 타입 오류 | Type 'X' is not assignable |
| `runtime` | 런타임 오류 | undefined is not a function |
| `test` | 테스트 실패 | Expected X to equal Y |

## 실행 단계

### 1. 오류 분석

```
오류 유형: build
파일: src/template/renderer.ts:42
메시지: Cannot find module './utils'
```

### 2. 원인 파악

- 파일 누락
- import 경로 오류
- 의존성 미설치
- 타입 불일치

### 3. 최소 수정

```diff
- import { validate } from './utils'
+ import { validate } from '../utils'
```

### 4. 검증

```bash
# 패키지 매니저 우선순위: bun > pnpm > yarn > npm
bun run build  # 또는 pnpm / yarn / npm
bun test       # 또는 pnpm / yarn / npm
```

> **Note**: 프로젝트의 패키지 매니저를 자동 감지합니다 (bun.lockb → pnpm-lock.yaml → yarn.lock → package-lock.json)

## 수정 원칙

⚠️ 반드시 준수:

- **최소 변경**: 오류 수정에 필요한 최소 변경만 적용
- **아키텍처 유지**: 구조 변경 금지
- **테스트 필수**: 수정 후 테스트 실행
- **스펙 준수**: 스펙에 없는 기능 추가 금지

## 출력 형식

```markdown
## 오류 수정 결과

### 분석
- **유형**: build
- **파일**: src/template/renderer.ts:42
- **원인**: import 경로 오류

### 수정 내용
```diff
- import { validate } from './utils'
+ import { validate } from '../utils'
```

### 검증
✅ 빌드: 성공
✅ 테스트: 24/24 통과
✅ 타입 체크: 통과
```

## 사용 예시

```bash
# 자동 오류 감지 및 수정
/gido:fix

# 특정 유형 수정
/gido:fix --type build
/gido:fix --type type

# 특정 에러 메시지로 수정
/gido:fix --error "Cannot find module"
```

## 워크플로우 위임

| 워크플로우 | 위임 대상 |
|-----------|----------|
| 모든 경우 | ECC build-error-resolver 에이전트 |

> 오류 수정은 항상 ECC의 build-error-resolver 에이전트를 사용합니다.

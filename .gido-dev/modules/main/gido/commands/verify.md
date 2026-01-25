---
name: gido:verify
description: 작업 검증 (테스트, 스펙 준수, 커버리지)
arguments:
  - name: feature
    description: 기능명 (예: post-editor)
    required: false
  - name: --quick
    description: 빠른 검증 (테스트만)
    required: false
  - name: --all
    description: 모든 기능 검증
    required: false
---

# /gido:verify - 작업 검증

구현된 작업이 스펙과 품질 기준을 충족하는지 검증합니다.

## 검증 항목

### 1. 테스트 검증

- [ ] 모든 테스트 통과
- [ ] 커버리지 80% 이상
- [ ] 테스트가 요구사항을 반영

### 2. 스펙 준수 검증

- [ ] MUST 요구사항 100% 구현
- [ ] SHOULD 요구사항 확인
- [ ] 스펙에 없는 기능 없음

### 3. 품질 검증

- [ ] 빌드 성공
- [ ] 린트 통과
- [ ] 타입 체크 통과

### 4. Constitution 검증

- [ ] TEST_001: 테스트 먼저 작성됨
- [ ] TEST_002: 테스트 없이 머지 금지
- [ ] SPEC_001: 스펙에 있는 기능만 구현

## 실행 단계

### 1. 테스트 실행

```bash
# 패키지 매니저 우선순위: bun > pnpm > yarn > npm
bun test  # 또는 pnpm / yarn / npm
```

### 2. 커버리지 확인

```bash
bun run test:coverage  # 또는 pnpm / yarn / npm
```

### 3. 스펙 대조

```
.specs/{feature}/requirements.md 와 구현 비교
```

### 4. 빌드 검증

```bash
bun run build      # 또는 pnpm / yarn / npm
bun run lint       # 또는 pnpm / yarn / npm
bun run typecheck  # 또는 pnpm / yarn / npm
```

> **Note**: 프로젝트의 패키지 매니저를 자동 감지합니다 (bun.lockb → pnpm-lock.yaml → yarn.lock → package-lock.json)

## 출력 형식

```markdown
## 검증 결과: post-editor

### 테스트
✅ 테스트 통과: 24/24
✅ 커버리지: 87%
✅ 요구사항 반영: 완료

### 스펙 준수
✅ MUST 요구사항: 5/5 (100%)
✅ SHOULD 요구사항: 2/2 (100%)
✅ 스펙 외 기능: 없음

### 품질
✅ 빌드: 성공
✅ 린트: 통과
✅ 타입 체크: 통과

### Constitution
✅ TEST_001: 준수
✅ TEST_002: 준수
✅ SPEC_001: 준수

### 전체 결과: ✅ PASS

다음 단계: `/gido:review` 로 코드 리뷰 진행
```

## 사용 예시

```bash
# 특정 기능 검증
/gido:verify post-editor

# 빠른 검증 (테스트만)
/gido:verify post-editor --quick

# 모든 기능 검증
/gido:verify --all
```

## 워크플로우 위임

| 워크플로우 | 위임 대상 |
|-----------|----------|
| gsd = true | `sub-modules/workflow/get-shit-done/commands/gsd/verify-work.md` |
| superpowers = true | `sub-modules/workflow/superpowers/` SP verification |
| moai = true | `sub-modules/workflow/moai-adk/.claude/skills/moai-workflow-spec/` |
| 기본 | GIDO 기본 검증 |

## 다음 단계

검증 통과 후:
1. `/gido:review` - 코드 리뷰
2. 커밋 및 PR 생성

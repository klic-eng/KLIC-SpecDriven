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

- 모든 테스트 통과
- 커버리지 80% 이상
- 테스트가 요구사항을 반영

### 2. 스펙 준수 검증

- MUST 요구사항 100% 구현
- SHOULD 요구사항 확인
- 스펙에 없는 기능 없음

### 3. 품질 검증

- 빌드 성공
- 린트 통과
- 타입 체크 통과

### 4. Constitution 검증

- K-TDD-001: 테스트 먼저 작성됨
- K-TDD-002: 테스트 없이 머지 금지
- K-SPEC-001: 스펙에 있는 기능만 구현

## 실행 단계

```bash
# 테스트 실행 (패키지 매니저 자동 감지)
bun test  # 또는 pnpm / yarn / npm

# 커버리지 확인
bun run test:coverage

# 빌드 검증
bun run build && bun run lint && bun run typecheck
```

## 출력 형식

```markdown
## 검증 결과: post-editor

### 테스트
✅ 테스트 통과: 24/24
✅ 커버리지: 87%

### 스펙 준수
✅ MUST 요구사항: 5/5 (100%)
✅ SHOULD 요구사항: 2/2 (100%)

### 품질
✅ 빌드: 성공
✅ 린트: 통과
✅ 타입 체크: 통과

### Constitution
✅ K-TDD-001: 준수
✅ K-TDD-002: 준수
✅ K-SPEC-001: 준수

### 전체 결과: ✅ PASS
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

## 다음 단계

1. `/gido:review` - 코드 리뷰
2. 커밋 및 PR 생성

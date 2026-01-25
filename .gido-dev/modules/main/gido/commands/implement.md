---
name: gido:implement
description: 순차적 구현 실행
arguments:
  - name: feature
    description: 기능명 (예: draft-publish, revision-history)
    required: false
  - name: --task
    description: 특정 태스크부터 시작 (예: 2.1)
    required: false
  - name: --continue
    description: 이전 작업 이어서 진행
    required: false
---

# /gido:implement - 순차적 구현

계획된 태스크를 순차적으로 구현합니다.

## 개요

`/gido:plan`으로 생성된 태스크를 순서대로 실행합니다.

## 실행 단계

### 1. 태스크 로드

```bash
.specs/{feature}/tasks.md 로드
```

### 2. 진행 상황 확인

```markdown
### 현재 진행 상황
- [x] 1.1 데이터 모델 정의
- [x] 1.2 API 스캐폴딩
- [ ] 2.1 로그인 API ← 다음 태스크
- [ ] 2.2 JWT 토큰 생성
```

### 3. TDD 사이클 실행

각 태스크에 대해:

```
┌─────────────────────────────────────┐
│  1. RED: 실패하는 테스트 작성        │
├─────────────────────────────────────┤
│  2. GREEN: 테스트 통과하는 최소 코드 │
├─────────────────────────────────────┤
│  3. REFACTOR: 코드 품질 개선         │
└─────────────────────────────────────┘
```

### 4. 진행 상황 업데이트

```
.specs/{feature}/tasks.md 완료 표시
```

## 출력 형식

```markdown
## 구현 진행: draft-publish

### 현재 태스크: 2.1 초안 저장 API

**요구사항**: DRAFT-001
WHEN 사용자가 콘텐츠를 초안으로 저장하면
THE SYSTEM SHALL 버전을 기록하고 Draft ID를 반환해야 한다 (MUST)

### TDD 진행
1. ✅ RED: 테스트 작성 완료
2. 🔄 GREEN: 구현 중...
3. ⏳ REFACTOR: 대기

### 파일 변경
- src/content/draft.ts (생성)
- src/content/draft.test.ts (생성)
- src/routes/content.ts (수정)

### 다음 단계
구현 완료 후 자동으로 2.2 발행 API로 이동
```

## 사용 예시

```bash
# 처음부터 구현
/gido:implement draft-publish

# 특정 태스크부터 시작
/gido:implement revision-history --task 2.1

# 이어서 구현
/gido:implement --continue
```

## 워크플로우 위임

| 워크플로우 | 위임 대상 |
|-----------|----------|
| gsd = true | `sub-modules/workflow/get-shit-done/get-shit-done/workflows/execute-plan.md` |
| superpowers = true | `sub-modules/workflow/superpowers/commands/execute-plan.md` |
| moai = true | `sub-modules/workflow/moai-adk/.claude/skills/moai-workflow-loop/` |
| 기본 | GIDO 순차 구현 |

## `/gido:amen`과의 차이

| 명령어 | 특징 |
|--------|------|
| `/gido:amen` | 전체 기능 TDD 구현 (자동) |
| `/gido:implement` | 태스크 단위 순차 구현 (대화형) |

## 다음 단계

구현 완료 후:
1. `/gido:verify` - 작업 검증
2. `/gido:review` - 코드 리뷰

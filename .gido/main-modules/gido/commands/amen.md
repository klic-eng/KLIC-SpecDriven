---
name: gido:amen
description: 스펙(기도)을 코드(아멘)로 변환 - TDD 기반 구현
arguments:
  - name: feature
    description: 기능명 (예: post-editor, media-gallery)
    required: false
  - name: --task
    description: 특정 태스크만 구현 (예: 2.1)
    required: false
  - name: --continue
    description: 이전 작업 계속
    required: false
  - name: --dry-run
    description: 실제 코드 작성 없이 계획만 확인
    required: false
---

# /gido:amen - 스펙 기반 TDD 구현

스펙(기도)을 코드(아멘)로 변환합니다. TDD 방식으로 구현합니다.

> **아멘(Amen)** = 코드 생성/구현 (스펙의 실현)

## 개념

```
기도 (Prayer) = 스펙/요구사항  →  작성: /gido:spec
아멘 (Amen)   = 코드 생성/구현  →  실행: /gido:amen
```

## 실행 단계

### 1. 스펙 로드

```bash
.specs/{feature}/requirements.md 로드
.specs/{feature}/tasks.md 로드 (있으면)
```

### 2. 스펙 검증

- `/gido:validate` 자동 실행
- 검증 실패 시 중단 및 안내

### 3. 태스크 분해 (없으면)

- 각 MUST/SHALL 요구사항을 태스크로 분해
- `.specs/{feature}/tasks.md` 생성/업데이트

### 4. TDD 구현

각 태스크에 대해 TDD 사이클 실행:

```
┌─────────────────────────────────────┐
│  1. RED: 실패하는 테스트 작성        │
│     - 요구사항 기반 테스트 케이스    │
│     - 테스트 실행 → 실패 확인        │
├─────────────────────────────────────┤
│  2. GREEN: 테스트 통과하는 최소 코드 │
│     - 가장 단순한 구현               │
│     - 테스트 실행 → 통과 확인        │
├─────────────────────────────────────┤
│  3. REFACTOR: 코드 품질 개선         │
│     - 중복 제거, 명명 개선           │
│     - 테스트 실행 → 여전히 통과      │
└─────────────────────────────────────┘
```

### 5. 검증

- 모든 테스트 통과 확인
- 스펙 준수 확인
- 커버리지 80% 이상

## Constitution 규칙

⚠️ 다음 규칙을 반드시 준수합니다:

- **SPEC_001**: requirements.md에 있는 기능만 구현
- **TEST_001**: 프로덕션 코드 전에 테스트 작성
- **TEST_002**: 테스트 없이 머지 금지

## 출력 형식

```markdown
## 아멘 실행 결과: post-editor

### 태스크 진행
- [x] 1.1 콘텐츠 데이터 모델 (MUST)
- [x] 1.2 API 스캐폴딩 (MUST)
- [x] 2.1 게시글 저장 API (MUST)
- [ ] 2.2 마크다운 파싱 (MUST) ← 진행 중

### TDD 사이클
| 태스크 | RED | GREEN | REFACTOR |
|--------|-----|-------|----------|
| 1.1 | ✅ | ✅ | ✅ |
| 1.2 | ✅ | ✅ | ✅ |
| 2.1 | ✅ | ✅ | ✅ |
| 2.2 | ✅ | 🔄 | - |

### 테스트
- 통과: 12
- 실패: 1
- 커버리지: 78%

### 다음 단계
`/gido:amen --continue` 로 계속
```

## 사용 예시

```bash
# 전체 기능 구현
/gido:amen post-editor

# 특정 태스크만 구현
/gido:amen post-editor --task 2.1

# 이전 작업 계속
/gido:amen --continue

# 계획만 확인 (코드 작성 없이)
/gido:amen media-gallery --dry-run
```

## 워크플로우 위임

| 워크플로우 | 구현 방식 |
|-----------|----------|
| gsd = true | GSD execute-phase |
| superpowers = true | SP execute-plan |
| moai = true | MoAI 2-run |
| 기본 | GIDO 기본 TDD |

## 다음 단계

구현 완료 후:
1. `/gido:verify` - 작업 검증
2. `/gido:review` - 코드 리뷰

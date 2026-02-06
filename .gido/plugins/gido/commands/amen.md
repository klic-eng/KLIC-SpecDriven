---
name: gido:amen
description: 스펙 기반 TDD 구현 (DEPRECATED - use /gido:code-create)
arguments:
  - name: feature
    description: 기능명 (예: post-editor)
    required: false
  - name: --task
    description: 특정 태스크만 구현 (예: 2.1)
    required: false
  - name: --continue
    description: 이전 작업 계속
    required: false
---

# /gido:amen - 스펙 기반 TDD 구현

> **⚠️ DEPRECATED** (0.3.0에서 제거 예정)
>
> 새로운 명령어를 사용해주세요: **/gido:code-create**
>
> CLI: `gido code create <spec>` (기존: `gido amen <spec>`)

스펙(기도)을 코드(아멘)로 변환합니다.

> **아멘(Amen)** = 코드 생성/구현 (스펙의 실현)

## 개념

```
기도 (Prayer) = 스펙/요구사항  →  /gido:spec
아멘 (Amen)   = 코드 생성/구현  →  /gido:amen
```

## 실행 단계

### 1. 스펙 로드 및 검증

```bash
.gido/specs/{feature}/requirements.md 로드
/gido:validate 자동 실행
```

### 2. 태스크 분해

- 각 MUST/SHALL 요구사항을 태스크로 분해
- `.gido/specs/{feature}/tasks.md` 생성

### 3. TDD 구현

```
┌─────────────────────────────────────┐
│  1. RED: 실패하는 테스트 작성        │
├─────────────────────────────────────┤
│  2. GREEN: 테스트 통과하는 최소 코드 │
├─────────────────────────────────────┤
│  3. REFACTOR: 코드 품질 개선         │
└─────────────────────────────────────┘
```

### 4. 검증

- 모든 테스트 통과
- 커버리지 80% 이상

## Constitution 규칙

- **K-SPEC-001**: requirements.md에 있는 기능만 구현
- **K-TDD-001**: 프로덕션 코드 전에 테스트 작성
- **K-TDD-002**: 테스트 없이 머지 금지

## 출력 형식

```markdown
## 아멘 결과: post-editor

### 태스크 진행
- [x] 1.1 콘텐츠 데이터 모델 (MUST)
- [x] 1.2 API 스캐폴딩 (MUST)
- [ ] 2.1 마크다운 파싱 (MUST) ← 진행 중

### TDD 사이클
| 태스크 | RED | GREEN | REFACTOR |
|--------|-----|-------|----------|
| 1.1 | ✅ | ✅ | ✅ |
| 1.2 | ✅ | ✅ | ✅ |
| 2.1 | ✅ | 🔄 | - |

### 테스트
- 통과: 12 / 실패: 1
- 커버리지: 78%
```

## 사용 예시

```bash
# 전체 기능 구현
/gido:amen post-editor

# 특정 태스크만 구현
/gido:amen post-editor --task 2.1

# 이전 작업 계속
/gido:amen --continue
```

## 다음 단계

1. `/gido:verify` - 작업 검증
2. `/gido:review` - 코드 리뷰

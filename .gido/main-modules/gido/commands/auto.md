---
name: gido:auto
description: 완전 자동 실행 (스펙 → 구현 → 검증)
arguments:
  - name: feature
    description: 기능명 (예: category-tree, template-system)
    required: true
  - name: --dry-run
    description: 실제 실행 없이 계획만 확인
    required: false
  - name: --confirm-each
    description: 각 단계마다 확인
    required: false
---

# /gido:auto - 완전 자동 실행

스펙부터 구현, 검증까지 전체 워크플로우를 자동으로 실행합니다.

## 개요

사람의 개입 없이 전체 개발 사이클을 자동화합니다.

## 실행 흐름

```
┌─────────────────────────────────────────────┐
│  1. /gido:validate - 스펙 검증              │
│     ↓                                       │
│  2. /gido:plan - 구현 계획 수립              │
│     ↓                                       │
│  3. /gido:amen - TDD 구현                   │
│     ↓                                       │
│  4. /gido:verify - 작업 검증                │
│     ↓                                       │
│  5. /gido:review - 코드 리뷰                │
│     ↓                                       │
│  6. 완료 보고                               │
└─────────────────────────────────────────────┘
```

## 전제 조건

- `.specs/{feature}/requirements.md` 존재
- 스펙이 EARS + RFC 2119 형식 준수
- 테스트 환경 설정 완료

## 중단 조건

다음 상황에서 자동 실행이 중단됩니다:

1. **스펙 검증 실패**
   - EARS 형식 미준수
   - 모호한 표현 존재

2. **테스트 실패**
   - TDD 사이클 중 테스트 실패
   - 커버리지 미달 (80% 미만)

3. **빌드 실패**
   - 컴파일 에러
   - 타입 에러

4. **Constitution 위반**
   - 스펙에 없는 기능 구현
   - 시크릿 하드코딩

## 출력 형식

```markdown
## 자동 실행 결과: category-tree

### 실행 단계
1. ✅ 스펙 검증 (2.3s)
2. ✅ 계획 수립 (1.5s)
3. ✅ TDD 구현 (45.2s)
4. ✅ 작업 검증 (8.7s)
5. ✅ 코드 리뷰 (12.1s)

### 구현 결과
- 생성된 파일: 8개
- 수정된 파일: 3개
- 테스트 파일: 5개

### 품질 지표
- 테스트 통과: 24/24
- 커버리지: 87%
- 린트 이슈: 0

### 총 소요 시간: 69.8s

### 다음 단계
PR 생성 준비 완료
`git commit` 후 `gh pr create` 실행
```

## 사용 예시

```bash
# 자동 실행
/gido:auto category-tree

# 계획만 확인 (실행 없음)
/gido:auto category-tree --dry-run

# 각 단계 확인
/gido:auto template-system --confirm-each
```

## 워크플로우 위임

| 워크플로우 | 위임 대상 |
|-----------|----------|
| moai = true | MoAI alfred (우선) |
| gsd = true | GSD quick |
| superpowers = true | SP execute-plan --auto |
| 기본 | GIDO 자동 실행 |

> MoAI가 활성화된 경우 MoAI alfred가 우선 사용됩니다.

## 주의사항

⚠️ 자동 실행 전 확인:
- 스펙이 충분히 상세한지 확인
- 테스트 환경이 올바르게 설정되었는지 확인
- 중요한 변경사항은 `--dry-run`으로 먼저 확인
- git 상태 확인 (커밋되지 않은 변경사항)

## 다음 단계

자동 실행 완료 후:
1. 결과 확인
2. 필요시 수동 조정
3. 커밋 및 PR 생성

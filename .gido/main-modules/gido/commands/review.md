---
name: gido:review
description: 코드 리뷰 실행
arguments:
  - name: path
    description: 리뷰할 파일/디렉토리 (예: src/auth/)
    required: false
  - name: --staged
    description: 스테이징된 변경사항만 리뷰
    required: false
---

# /gido:review - 코드 리뷰

구현된 코드를 리뷰합니다.

## 개요

스펙(기도) 준수 여부와 코드 품질을 검토합니다.

## 리뷰 항목

### 1. 스펙 준수 검증

- [ ] requirements.md의 MUST 요구사항 충족
- [ ] SHOULD 요구사항 확인
- [ ] 스펙에 없는 기능 추가 여부

### 2. TDD 검증

- [ ] 테스트 커버리지 80% 이상
- [ ] 모든 테스트 통과
- [ ] 테스트가 요구사항을 반영

### 3. 코드 품질

- [ ] 코딩 스타일 가이드 준수
- [ ] 함수 크기 (<50줄)
- [ ] 파일 크기 (<800줄)
- [ ] 중첩 깊이 (<4레벨)
- [ ] 불변성 패턴 사용
- [ ] 에러 처리 적절
- [ ] 하드코딩된 값 없음
- [ ] console.log 제거

### 4. 보안

- [ ] SEC_001: 하드코딩된 시크릿 없음
- [ ] 입력 검증
- [ ] SQL 인젝션 방지
- [ ] XSS 방지

## 출력 형식

```markdown
## 코드 리뷰 결과

### 스펙 준수
✅ MUST 요구사항: 5/5 충족
✅ SHOULD 요구사항: 2/2 충족
✅ 스펙 외 기능: 없음

### TDD 검증
✅ 테스트 커버리지: 85%
✅ 테스트 통과: 24/24
✅ 요구사항 반영: 완료

### 코드 품질
✅ 스타일 가이드: 준수
⚠️ 보안: 1건 주의
  - auth.ts:42 - 입력 검증 강화 권장
✅ 성능: 이상 없음

### 심각도별 분류
- CRITICAL: 0건 (즉시 수정)
- HIGH: 0건 (머지 전 수정)
- MEDIUM: 1건 (개선 권장)
- LOW: 2건 (참고)

### 권장 사항
1. auth.ts:42 - 입력값 sanitization 추가
2. user.ts:15 - 타입 명시 권장
```

## 사용 예시

```bash
# 전체 리뷰
/gido:review

# 특정 경로 리뷰
/gido:review src/auth/

# 스테이징된 변경사항만
/gido:review --staged
```

## 워크플로우 위임

| 워크플로우 | 위임 대상 |
|-----------|----------|
| 모든 경우 | ECC code-reviewer 에이전트 |

> 코드 리뷰는 항상 ECC의 code-reviewer 에이전트를 사용합니다.

## 다음 단계

리뷰 완료 후:
1. 지적 사항 수정
2. `/gido:verify` - 최종 검증
3. 커밋 및 PR 생성

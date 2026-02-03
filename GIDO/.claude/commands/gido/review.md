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

## 리뷰 항목

### 1. 스펙 준수 검증

- MUST 요구사항 충족
- SHOULD 요구사항 확인
- 스펙에 없는 기능 추가 여부

### 2. TDD 검증

- 테스트 커버리지 80% 이상
- 모든 테스트 통과
- 테스트가 요구사항을 반영

### 3. 코드 품질

- 코딩 스타일 가이드 준수
- 함수 크기 (<50줄)
- 파일 크기 (<800줄)
- 중첩 깊이 (<4레벨)
- 에러 처리 적절
- console.log 제거

### 4. 보안

- K-SEC-001: 하드코딩된 시크릿 없음
- 입력 검증
- SQL 인젝션/XSS 방지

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

### 코드 품질
✅ 스타일 가이드: 준수
⚠️ 보안: 1건 주의
  - auth.ts:42 - 입력 검증 강화 권장

### 심각도별 분류
- CRITICAL: 0건
- HIGH: 0건
- MEDIUM: 1건
- LOW: 2건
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

## 다음 단계

1. 지적 사항 수정
2. `/gido:verify` - 최종 검증
3. 커밋 및 PR 생성

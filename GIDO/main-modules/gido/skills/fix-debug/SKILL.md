---
name: fix-debug
description: 4단계 체계적 디버깅. 근본 원인 분석 및 방어적 수정.
disable-model-invocation: true
argument-hint: "[error-description]"
---

# GIDO Fix Debug - 체계적 디버깅

4단계 근본 원인 분석을 통한 체계적 디버깅을 수행합니다.

## 사용법

```
/gido:fix-debug "TypeError: Cannot read property 'id' of undefined"
/gido:fix-debug --trace      # 스택 트레이스 분석
```

## 4단계 디버깅 프로세스

### Stage 1: 증상 수집

```
- 에러 메시지 정확히 기록
- 재현 단계 문서화
- 환경 정보 수집 (버전, OS 등)
```

### Stage 2: 근본 원인 분석 (Root Cause Tracing)

```
WHY 1: 왜 에러가 발생했는가?
  → undefined 객체에 접근했기 때문

WHY 2: 왜 undefined였는가?
  → API 응답이 null이었기 때문

WHY 3: 왜 API가 null을 반환했는가?
  → 사용자 ID가 잘못되었기 때문

WHY 4: 왜 ID가 잘못되었는가?
  → 입력 검증이 없었기 때문

WHY 5: 근본 원인
  → 입력 검증 누락
```

### Stage 3: 방어적 수정 (Defense in Depth)

```typescript
// 1차 방어: 입력 검증
if (!userId || typeof userId !== 'string') {
  throw new ValidationError('Invalid user ID');
}

// 2차 방어: null 체크
const user = await getUser(userId);
if (!user) {
  throw new NotFoundError('User not found');
}

// 3차 방어: 옵셔널 체이닝
const userName = user?.profile?.name ?? 'Unknown';
```

### Stage 4: 검증

```
- 원래 에러 재현 불가 확인
- 관련 테스트 추가
- 유사 패턴 코드베이스 검색 및 수정
```

## 참조

- [superpowers/systematic-debugging/](../superpowers/systematic-debugging/)

# 구조적 불변성 규칙 (헌법 제13장)

> alex-core-invariants 기반
> 코드의 구조적 무결성을 보장하는 7가지 핵심 원칙

## K-INV-001: 정규소스단일성 (Single Source of Truth)

**정의**: 설정, 정보, 상태는 정확히 한 곳에만 존재해야 한다.

**심각도**: CRITICAL

**금지 패턴**:
```typescript
// ❌ 안됨: config.yaml + database.env에서 동시 설정
// config.yaml
DATABASE_URL=postgres://prod.db

// database.env
DATABASE_URL=mysql://staging.db  // 정규소스 불명확, 값 충돌

// ✅ 좋음: 정규소스는 config.yaml만
// config.yaml
DATABASE_URL=postgres://prod.db

// .env.example
DATABASE_URL=postgres://localhost  // 예시만, 실제 값 아님
```

**검증 기준**:
- 같은 설정 항목이 2개 이상 파일에서 정의되지 않음
- 상수/설정값 정의 위치가 명확함
- import 문으로 정규 소스 경로가 추적 가능함

---

## K-INV-002: 책임분리 (Separation of Concerns / SRP)

**정의**: 한 클래스/모듈은 한 가지 책임만 담당해야 한다.

**심각도**: CRITICAL

**금지 패턴**:
```typescript
// ❌ 안됨: UserService가 4가지 책임 담당
class UserService {
  authenticate(user) { }           // 책임 1: 인증
  authorize(user, resource) { }    // 책임 2: 권한
  logActivity(user, action) { }    // 책임 3: 로깅
  cacheUserData(user) { }          // 책임 4: 캐싱
}

// ✅ 좋음: 책임 분리
class AuthService { authenticate(user) { } }
class AuthzService { authorize(user, resource) { } }
class AuditService { logActivity(user, action) { } }
class CacheService { cacheUserData(user) { } }
```

**검증 기준**:
- 클래스 메서드 개수 ≤ 15개
- 메서드들이 1~2개 도메인 객체만 참조
- cyclomatic complexity ≤ 10

---

## K-INV-003: 일관성 (Consistency)

**정의**: 명명, 인터페이스, API 응답 형식이 일관성 있어야 한다.

**심각도**: HIGH

**금지 패턴**:
```typescript
// ❌ 안됨: 명명 규칙 혼용
getUser()
fetchUserData()
loadUser()
retrieveUserInfo()

// ✅ 좋음: get* 프리픽스로 통일
getUser(id)
getUserById(id)
getUserByEmail(email)
getUserList(filter)
```

**검증 기준**:
- 도메인 객체별 메서드명 프리픽스 일관성 (get*, create*, update*, delete*, is*)
- 에러 응답 구조 일관성 (항상 `{ error: String }` 또는 항상 `{ message: String }`)
- 파라미터 명명 규칙 일관성 (항상 camelCase 또는 항상 snake_case)
- boolean 반환 메서드 이름 일관성 (is*/has*/can*)

---

## K-INV-004: 원자성 (Atomicity)

**정의**: 트랜잭션은 완전히 성공하거나 완전히 실패해야 한다 (부분 상태 금지).

**심각도**: CRITICAL

**금지 패턴**:
```typescript
// ❌ 안됨: DB 업데이트 후 캐시 실패 시 계속 진행
async function updateUser(user) {
  await db.update(user);        // 성공
  await cache.update(user);     // 실패 → 부분 상태 노출!
  // 캐시는 구버전, DB는 신버전 (일관성 깨짐)
}

// ✅ 좋음: try-finally로 일관성 보장
async function updateUser(user) {
  const oldUser = await db.read(user.id);
  try {
    await db.update(user);
    await cache.update(user);
    return user;
  } catch (e) {
    await db.rollback();        // DB 롤백
    await cache.delete(user.id); // 캐시도 정리
    throw e;
  }
}
```

**검증 기준**:
- try-finally 또는 트랜잭션 범위가 명확함
- rollback() / cleanup() 호출이 존재함
- 예외 발생 시 모든 변경사항이 정리됨

---

## K-INV-005: 멱등성 (Idempotency)

**정의**: 같은 요청을 여러 번 처리해도 결과는 동일해야 한다.

**심각도**: HIGH

**금지 패턴**:
```typescript
// ❌ 안됨: createOrder(id) 2회 호출 = 2건 주문
async function createOrder(orderId, items) {
  const order = new Order(generateNewId(), items);  // 매번 새로운 ID!
  await db.insert(order);
  return order;
}
// orderId 파라미터를 무시하고 generateNewId() 사용 → 중복 주문 생성

// ✅ 좋음: 멱등성 보장
async function createOrder(orderId, items) {
  const existing = await db.read(orderId);
  if (existing) return existing;  // 이미 있으면 재사용
  
  const order = new Order(orderId, items);
  await db.insert(order);
  return order;
}
```

**검증 기준**:
- 파라미터로 받은 ID를 generateNewId()로 덮어쓰지 않음
- 중복 요청 시 조회 후 기존 결과 반환
- 부작용(side effects)이 1회만 발생함

---

## K-INV-006: 명시적실패 (Explicit Failover, No Silent Fallback)

**정의**: 실패는 조용히 무시하지 않고 명시적으로 처리해야 한다.

**심각도**: CRITICAL

**금지 패턴**:
```typescript
// ❌ 안됨: 조용한 실패 (아무 일도 일어나지 않음)
try {
  processPayment();
} catch (e) {
  // 예외를 무시하고 계속 진행
}

// ❌ 안됨: 예외를 숨기고 반환
try {
  fetchUserProfile();
} catch (e) {
  return null;  // 실패 이유를 알 수 없음
}

// ❌ 안됨: 예외를 로깅만 하고 계속
try {
  syncDatabase();
} catch (e) {
  console.error(e);  // 로그하지만 호출자에게 알리지 않음
}

// ✅ 좋음: 명시적 처리 (로깅 + 전파)
try {
  processPayment();
} catch (e) {
  logger.error('Payment processing failed', e);
  metrics.increment('payment.failures');
  throw e;  // 호출자에게 알림
}

// ✅ 좋음: 명시적 대체 로직
try {
  return await fetchUserProfile();
} catch (e) {
  logger.warn('Profile fetch failed, using cache', e);
  return await getCachedProfile() || DEFAULT_PROFILE;
}
```

**검증 기준** (alex policy-scan 기반):
- 빈 catch 블록: `catch(e) { }`  ❌
- 조용한 반환: `catch { return null }`  ❌
- 로깅 후 throw: `catch(e) { logger.error(e); throw e; }`  ✅
- 로깅 + 대체: `catch(e) { logger.warn(e); return default; }`  ✅

---

## K-INV-007: 설계우선 (Plan-First, Doc-First)

**정의**: 코드 변경 전 설계 의도를 문서화하고 계획을 세워야 한다.

**심각도**: HIGH

**금지 패턴**:
```
❌ 안됨 (불충분한 문서화):
- PR 설명: "버그 수정"
- commit 메시지: "update"
- 설계 근거 없음

❌ 안됨 (major 변경 무계획):
- API 구조 변경 (POST→PATCH)
- 데이터베이스 마이그레이션
- 인증 방식 변경
→ 사전 설계 문서 없이 구현

✅ 좋음 (명확한 문서화):
- PR 설명: "ADR-2026-001 참고. 멀티테넌트 지원으로 org_id 필드 추가"
- commit 메시지: "feat: add multi-tenancy support (ADR-2026-001)"
- 파일: docs/adr/2026-001-multitenant-architecture.md 제공

✅ 좋음 (계획 우선):
- `gido:brainstorm` 또는 `gido:project:plan` 실행 후 코딩 시작
- 설계 문서: docs/plans/FEATURE-*.md
- 구현 전 팀 리뷰 완료
```

**검증 기준**:
- git commit 메시지 길이 > 10 단어
- major/minor 변경 시 ADR(Architecture Decision Record) 참조
- PR 설명이 상세함 (최소 50글자)
- `gido:brainstorm` 또는 `gido:project:plan` 실행 기록

---

## 검증 예외 처리 (gido-allow-k-inv-*)

정당한 사유가 있을 때 예외 처리 가능:

```typescript
// gido-allow-k-inv-006: webhook 재시도 로직이므로 조용한 실패 허용
try {
  processWebhook();
} catch (e) {
  // 재시도 큐에 추가되므로 명시적 로깅 불필요
  // (호출자는 큐 상태로 성공/실패 판단)
}
```

코드리뷰에서:
```
⚠️ K-INV-006: 조용한 실패
- 위치: webhook.ts:42
- 사유: webhook 재시도 로직 (gido-allow-k-inv-006)
- 판정: ✅ 예외 인정
```

---

## 규칙 우선순위

| 불변성 | CRITICAL | 이유 |
|--------|----------|------|
| K-INV-001 | ✅ | 정규소스 이중화는 돌이킬 수 없는 불일치 야기 |
| K-INV-002 | ✅ | 책임 혼합은 리팩토링 불가능 상태로 진행 |
| K-INV-004 | ✅ | 부분 상태는 데이터 무결성 파괴 |
| K-INV-006 | ✅ | 조용한 실패는 숨겨진 2차 버그 야기 |
| K-INV-003 | ⚠️ | 일관성 위반은 점진적, 단계적 리팩토링 가능 |
| K-INV-005 | ⚠️ | 멱등성 미보장은 운영 단계에서 감지 가능 |
| K-INV-007 | ⚠️ | 설계 미문서화는 나중에 추가 가능 |

---

## Enforcement (위반 처리)

| Severity | Action | gido:code:review 판정 |
|----------|--------|-------------------|
| CRITICAL | block | REQUEST_CHANGES 또는 BLOCK |
| HIGH | warn_and_confirm | REQUEST_CHANGES |
| MEDIUM | warn | 정보성 리포트 |

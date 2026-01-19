# TypeScript 가이드라인

## 규칙 목록

| ID | 규칙 | 심각도 |
|----|------|--------|
| TS_001 | any 타입 사용 금지 | error |
| TS_002 | 인터페이스 대신 타입 별칭 선호 (합성 시) | warning |
| TS_003 | enum 대신 const 객체 사용 | warning |
| TS_010 | 반환 타입 명시 | warning |
| TS_020 | Error 대신 커스텀 에러 클래스 사용 | info |

## 예시

```typescript
// ❌ Bad
function parse(data: any) {}

// ✅ Good
function parse(data: unknown): UserData {}
```

## 타입 정의

```typescript
// 인터페이스 vs 타입
interface User {
  id: string;
  name: string;
}

type UserRole = 'admin' | 'user' | 'guest';

// const 객체 (enum 대신)
const UserRole = {
  ADMIN: 'admin',
  USER: 'user',
  GUEST: 'guest',
} as const;
```

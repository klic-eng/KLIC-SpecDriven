# TypeScript 가이드라인

## 규칙 목록

| ID | 규칙 | 심각도 |
|----|------|--------|
| TS_001 | any 타입 사용 금지 | error |
| TS_002 | 인터페이스 대신 타입 별칭 선호 (합성 시) | warning |
| TS_003 | enum 대신 const 객체 사용 (as const) | warning |
| TS_010 | 반환 타입 명시 | warning |
| TS_011 | 함수 매개변수는 readonly | info |
| TS_020 | Error 대신 커스텀 에러 클래스 사용 | info |
| TS_021 | unknown 타입으로 타입 가드 | info |
| TS_030 | 비동기 함수는 Promise 반환 타입 명시 | warning |

## 타입 안전성

```typescript
// ❌ Bad: any 사용
function parse(data: any): User {
    return data;
}

// ❌ Bad: unknown 없이 사용
function process(data: unknown) {
    return data.name; // 컴파일 에러
}

// ✅ Good: 타입 가드
function process(data: unknown) {
    if (isUser(data)) {
        return data.name; // OK
    }
}

function isUser(data: unknown): data is User {
    return typeof data === 'object' && 'name' in data;
}
```

## 인터페이스 vs 타입

```typescript
// ✅ 인터페이스 (구현 정의)
interface IUserService {
    getUser(id: string): Promise<User>;
    createUser(data: CreateUserDto): Promise<User>;
}

// ✅ 타입 (합성, 유니온)
type UserRole = 'admin' | 'user' | 'guest';
type UserData = User & { role: UserRole };

// ✅ const 객체 (enum 대신)
const UserRole = {
    ADMIN: 'admin',
    USER: 'user',
    GUEST: 'guest',
} as const;

type UserRoleValue = typeof UserRole[keyof typeof UserRole];
```

## 함수 정의

```typescript
// ✅ 명시적 반환 타입
function getUser(id: string): Promise<User> {
    return api.get(`/users/${id}`);
}

// ✅ readonly 매개변수
function updateName(user: User, name: string): User {
    return { ...user, name };
}

// ❌ Bad: 매개변수 수정
function updateNameBad(user: User, name: string): User {
    user.name = name;  // 부작용
    return user;
}
```

## 비동기 처리

```typescript
// ✅ Promise 타입 명시
async function fetchUser(id: string): Promise<User> {
    const response = await fetch(`/api/users/${id}`);
    return response.json();
}

// ✅ 에러 처리
async function getUserSafe(id: string): Promise<User | null> {
    try {
        return await fetchUser(id);
    } catch (e) {
        console.error('Failed to fetch user', e);
        return null;
    }
}
```

## 커스텀 에러

```typescript
// ✅ 커스텀 에러 클래스
class ValidationError extends Error {
    constructor(
        public field: string,
        message: string
    ) {
        super(message);
        this.name = 'ValidationError';
    }
}

// 사용
function validateEmail(email: string): void {
    if (!email.includes('@')) {
        throw new ValidationError('email', 'Invalid email format');
    }
}
```

## 유틸리티 타입

```typescript
// ✅ Partial (업데이트 시)
function updateUser(id: string, data: Partial<User>): Promise<User> {
    return api.patch(`/users/${id}`, data);
}

// ✅ Required (생성 시)
function createUser(data: Required<CreateUserDto>): Promise<User> {
    return api.post('/users', data);
}

// ✅ Pick (특정 필드만)
type UserSummary = Pick<User, 'id' | 'name' | 'email'>;

// ✅ Omit (특정 필드 제외)
type CreateUserDto = Omit<User, 'id' | 'createdAt'>;
```

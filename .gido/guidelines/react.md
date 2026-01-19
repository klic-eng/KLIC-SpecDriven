# React 가이드라인

## 규칙 목록

| ID | 규칙 | 심각도 |
|----|------|--------|
| REACT_001 | 함수형 컴포넌트만 사용 | error |
| REACT_002 | 컴포넌트당 하나의 파일 | warning |
| REACT_010 | useEffect 의존성 배열 완전히 명시 | error |
| REACT_011 | 커스텀 훅은 use로 시작 | error |
| REACT_012 | props는 인터페이스로 정의 | warning |
| REACT_020 | 불필요한 리렌더링 방지 (memo, useMemo, useCallback) | warning |
| REACT_021 | 인라인 함수/객체 금지 | warning |
| REACT_030 | JSX는 모두 닫혀야 함 | error |

## 컴포넌트 구조

```tsx
// ✅ Good: 함수형 컴포넌트
interface UserProfileProps {
    userId: string;
    onUpdate?: () => void;
}

export function UserProfile({ userId, onUpdate }: UserProfileProps) {
    const [user, setUser] = useState<User | null>(null);

    useEffect(() => {
        fetchUser(userId).then(setUser);
    }, [userId]); // ✅ 의존성 명시

    if (!user) return <div>Loading...</div>;

    return (
        <div className="user-profile">
            <h1>{user.name}</h1>
            <button onClick={onUpdate}>Update</button>
        </div>
    );
}
```

## Hooks 규칙

```tsx
// ✅ 커스텀 훅 (use 접두사)
function useUserData(userId: string) {
    const [data, setData] = useState<User | null>(null);
    const [loading, setLoading] = useState(true);

    useEffect(() => {
        fetchUser(userId).then(user => {
            setData(user);
            setLoading(false);
        });
    }, [userId]);

    return { data, loading };
}

// ✅ 사용
function UserProfile({ userId }: { userId: string }) {
    const { data, loading } = useUserData(userId);

    if (loading) return <Spinner />;
    return <div>{data?.name}</div>;
}
```

## 성능 최적화

```tsx
// ❌ Bad: 매 렌더링 시 새로운 함수 생성
function BadComponent({ items }: { items: Item[] }) {
    return (
        <div>
            {items.map(item => (
                <Item key={item.id} onClick={() => handleClick(item.id)} />
            ))}
        </div>
    );
}

// ✅ Good: useCallback 사용
function GoodComponent({ items }: { items: Item[] }) {
    const handleItemClick = useCallback((id: string) => {
        handleClick(id);
    }, []);

    return (
        <div>
            {items.map(item => (
                <Item key={item.id} onClick={handleItemClick} />
            ))}
        </div>
    );
}

// ✅ memo로 불필요한 리렌더링 방지
const ExpensiveComponent = memo(({ data }: { data: Data }) => {
    return <div>{/* expensive rendering */}</div>;
});
```

## 폼 처리

```tsx
// ✅ 폼 상태 관리
function LoginForm() {
    const [email, setEmail] = useState('');
    const [password, setPassword] = useState('');

    const handleSubmit = useCallback((e: FormEvent) => {
        e.preventDefault();
        login({ email, password });
    }, [email, password]);

    return (
        <form onSubmit={handleSubmit}>
            <input
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                required
            />
            <input
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                required
            />
            <button type="submit">Login</button>
        </form>
    );
}
```

## 에러 처리

```tsx
// ✅ Error Boundary
class ErrorBoundary extends Component<
    { children: ReactNode },
    { hasError: boolean }
> {
    constructor(props: { children: ReactNode }) {
        super(props);
        this.state = { hasError: false };
    }

    static getDerivedStateFromError() {
        return { hasError: true };
    }

    render() {
        if (this.state.hasError) {
            return <div>Something went wrong</div>;
        }
        return this.props.children;
    }
}

// 사용
<ErrorBoundary>
    <App />
</ErrorBoundary>
```

## 조건부 렌더링

```tsx
// ✅ 명확한 조건부 렌더링
function UserSection({ user }: { user: User | null }) {
    if (!user) {
        return <div>Please login</div>;
    }

    return (
        <div>
            <h1>Welcome, {user.name}</h1>
            {/* ... */}
        </div>
    );
}

// ✅ 삼항 연산자 (간단한 경우)
function StatusBadge({ status }: { status: 'active' | 'inactive' }) {
    return (
        <span className={status === 'active' ? 'badge-success' : 'badge-warning'}>
            {status}
        </span>
    );
}
```

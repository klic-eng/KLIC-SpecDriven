# React 가이드라인

## 규칙 목록

| ID | 규칙 | 심각도 |
|----|------|--------|
| REACT_001 | 함수형 컴포넌트만 사용 | error |
| REACT_002 | 컴포넌트당 하나의 파일 | warning |
| REACT_010 | useEffect 의존성 배열 완전히 명시 | error |
| REACT_011 | 커스텀 훅은 use로 시작 | error |
| REACT_020 | 불필요한 리렌더링 방지 | warning |

## 예시

```tsx
// ❌ Bad
<Button onClick={() => doSomething()} />

// ✅ Good
<Button onClick={handleClick} />
```

## 커스텀 훅

```typescript
// ✅ Good
function useUserData(userId: string) {
  const [data, setData] = useState<UserData | null>(null);
  // ...
  return data;
}
```

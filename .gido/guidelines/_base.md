# 공통 코드 가이드라인

## 기본 원칙

1. **가독성 최우선**: 코드는 읽기 쉬워야 한다
2. **일관성**: 동일한 패턴은 동일하게 작성
3. **간결성**: 불필요한 코드는 작성하지 않는다

## 네이밍 규칙

| 타입 | 규칙 | 예시 |
|------|------|------|
| 변수 | camelCase | `userName`, `isLoggedIn` |
| 함수 | camelCase | `getUserData()`, `handleSubmit()` |
| 클래스 | PascalCase | `UserService`, `AuthService` |
| 상수 | UPPER_SNAKE_CASE | `MAX_RETRY_COUNT`, `API_BASE_URL` |
| 파일 | kebab-case | `user-service.ts`, `auth-controller.ts` |
| 컴포넌트 | PascalCase | `UserProfile.tsx`, `LoginForm.tsx` |

## 포맷팅

- 들여쓰기: 2스페이스
- 따옴표: 작은따옴표 (`'`)
- 세미콜론: 선택사항 (프로젝트 규칙에 따름)

## 주석

- 함수/클래스 목적은 JSDoc로 작성
- 복잡한 로직에는 설명 주석 추가
- 명백한 코드에는 주석 불필요

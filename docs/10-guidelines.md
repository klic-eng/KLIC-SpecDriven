# 10. 코드 가이드라인

## 17. 코드 가이드라인 시스템 (Code Guidelines)

### 17.1 개요

언어/프레임워크별 베스트 프랙티스를 자동으로 적용한다.

### 17.2 가이드라인 구조

```
# KLIC 테마
.klic/
└── guidelines/
    ├── _base.md              # 공통 가이드라인
    ├── typescript.md         # TypeScript 가이드라인
    ├── python.md             # Python 가이드라인
    ├── react.md              # React 가이드라인
    └── custom/               # 사용자 정의
        └── my-team-rules.md

# GIDO 테마
.gido/
└── guidelines/
    ├── _base.md              # 공통 가이드라인
    ├── typescript.md         # TypeScript 가이드라인
    ├── python.md             # Python 가이드라인
    ├── react.md              # React 가이드라인
    └── custom/               # 사용자 정의
        └── my-team-rules.md
```

### 17.3 TypeScript 가이드라인

| ID | 규칙 | 심각도 |
|----|------|--------|
| TS_001 | any 타입 사용 금지 | error |
| TS_002 | 인터페이스 대신 타입 별칭 선호 (합성 시) | warning |
| TS_003 | enum 대신 const 객체 사용 | warning |
| TS_010 | 반환 타입 명시 | warning |
| TS_020 | Error 대신 커스텀 에러 클래스 사용 | info |

**예시:**
```typescript
// ❌ Bad
function parse(data: any) {}

// ✅ Good
function parse(data: unknown) {}
```

### 17.4 React 가이드라인

| ID | 규칙 | 심각도 |
|----|------|--------|
| REACT_001 | 함수형 컴포넌트만 사용 | error |
| REACT_002 | 컴포넌트당 하나의 파일 | warning |
| REACT_010 | useEffect 의존성 배열 완전히 명시 | error |
| REACT_011 | 커스텀 훅은 use로 시작 | error |
| REACT_020 | 불필요한 리렌더링 방지 | warning |

**예시:**
```tsx
// ❌ Bad
<Button onClick={() => doSomething()} />

// ✅ Good
<Button onClick={handleClick} />
```

### 17.5 Python 가이드라인

| ID | 규칙 | 심각도 |
|----|------|--------|
| PY_001 | 모든 함수에 타입 힌트 사용 | warning |
| PY_002 | Optional 대신 X \| None 사용 | info |
| PY_010 | 함수는 한 가지 일만 수행 | warning |
| PY_020 | bare except 금지 | error |

**예시:**
```python
# ❌ Bad
def add(a, b): return a + b

# ✅ Good
def add(a: int, b: int) -> int: return a + b
```

### 17.6 가이드라인 적용

```
User: 로그인 함수를 작성해줘

Claude: [TypeScript 가이드라인 자동 로드]

        TS_001, TS_010 규칙에 따라 작성합니다.

        interface LoginResult {
          success: boolean;
          token?: string;
          error?: string;
        }

        async function login(
          email: string,
          password: string
        ): Promise<LoginResult> {
          // ...
        }

        적용된 가이드라인:
        - TS_001: any 대신 구체적 타입 사용
        - TS_010: 반환 타입 명시
```

---

[← 내장 스킬](./09-builtin-skills.md) | [목차](../SKILL-DESIGN.md) | [설치 →](./11-installation.md)

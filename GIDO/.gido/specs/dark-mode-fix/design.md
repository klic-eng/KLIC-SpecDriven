---
spec_id: "dark-mode-fix"
version: "1.0.0"
tier: "mvp"
status: "draft"

# 자동화용 테이블
components:
  - { name: ThemeToggle, file: src/components/common/ThemeToggle.tsx }
  - { name: useTheme, file: src/hooks/useTheme.ts }
  - { name: IndexCSS, file: src/index.css }
  - { name: IndexHTML, file: index.html }

file_mapping:
  - { requirement: G-SFR-DARK-001, component: IndexCSS }
  - { requirement: G-SFR-DARK-002, component: ThemeToggle }
  - { requirement: G-SFR-DARK-003, component: useTheme }
  - { requirement: G-UIR-DARK-001, component: ThemeToggle }
  - { requirement: G-UIR-DARK-002, component: IndexHTML }
---

# 웹 대시보드 다크모드 수정 - 기술 설계

> Spec: dark-mode-fix
> Version: 1.0.0
> Created: 2026-02-05

## 1. 아키텍처 개요

### 1.1 현재 상태 (As-Is)

```mermaid
graph TD
    A[사용자] -->|테마 전환| B[ThemeToggle]
    B -->|toggleTheme| C[useTheme Hook]
    C -->|classList.toggle| D[document.documentElement]
    D -->|.dark 클래스| E[Tailwind CSS]

    style D fill:#fca5a5
    style E fill:#fca5a5

    classDef problem fill:#fca5a5,stroke:#dc2626
    class D,E problem
```

**문제점:**
1. Tailwind CSS 4에서 `dark:` 프리픽스가 작동하지 않음
2. `class` 전략이 명시되지 않음 (기본 `media` 전략 사용)
3. 초기 렌더링 시 플래시 발생

### 1.2 목표 상태 (To-Be)

```mermaid
graph TD
    A[사용자] -->|테마 전환| B[ThemeToggle]
    B -->|toggleTheme| C[useTheme Hook]
    C -->|classList.toggle| D[document.documentElement]
    D -->|.dark 클래스| E[Tailwind CSS 4]

    F[index.html] -->|인라인 스크립트| G[초기 테마 설정]
    G -->|classList.add| D

    H[index.css] -->|@variant dark| I[다크모드 전략]
    I --> E

    style D fill:#86efac
    style E fill:#86efac
    style G fill:#86efac
    style I fill:#86efac

    classDef fixed fill:#86efac,stroke:#16a34a
    class D,E,G,I fixed
```

---

## 2. 컴포넌트 설계

### 2.1 ThemeContext (개선 고려)

현재 `useTheme` 훅만 사용 중이나, 플래시 방지를 위해 Context 추가 검토:

```typescript
// src/contexts/ThemeContext.tsx (선택적)
interface ThemeContextValue {
  theme: 'light' | 'dark';
  setTheme: (theme: 'light' | 'dark') => void;
  toggleTheme: () => void;
  isReady: boolean; // SSR/hydration 완료 상태
}
```

### 2.2 useTheme Hook (기존 유지 + 개선)

```typescript
// src/hooks/useTheme.ts
export function useTheme() {
  const [theme, setTheme] = useState<Theme>(() => {
    // localStorage에서 읽기
    const saved = localStorage.getItem('gido-theme') as Theme;
    if (saved) return saved;

    // 시스템 설정 확인
    if (window.matchMedia('(prefers-color-scheme: dark)').matches) {
      return 'dark';
    }
    return 'dark'; // 기본값: 다크 모드
  });

  useEffect(() => {
    // HTML 클래스 업데이트
    document.documentElement.classList.toggle('dark', theme === 'dark');
    // localStorage에 저장
    localStorage.setItem('gido-theme', theme);
  }, [theme]);

  const toggleTheme = () => {
    setTheme(t => t === 'light' ? 'dark' : 'light');
  };

  return { theme, setTheme, toggleTheme };
}
```

### 2.3 ThemeToggle 컴포넌트 (기존 유지)

```typescript
// src/components/common/ThemeToggle.tsx
export function ThemeToggle() {
  const { theme, toggleTheme } = useTheme();

  return (
    <button
      onClick={toggleTheme}
      className="p-2 rounded-lg hover:bg-gray-100 dark:hover:bg-gray-800 transition-colors"
      aria-label={theme === 'dark' ? '라이트 모드로 전환' : '다크 모드로 전환'}
    >
      {theme === 'dark' ? (
        <Sun className="w-5 h-5 text-yellow-500" />
      ) : (
        <Moon className="w-5 h-5 text-gray-600" />
      )}
    </button>
  );
}
```

---

## 3. 핵심 수정 사항

### 3.1 index.css 수정

**변경 전:**
```css
@import "tailwindcss";

/* 커스텀 색상 */
@theme {
  --color-gido-green: #22c55e;
  /* ... */
}
```

**변경 후:**
```css
@import "tailwindcss";

/* Tailwind CSS 4 다크모드 전략 설정 */
@variant dark (&:where(.dark, .dark *));

/* 커스텀 색상 */
@theme {
  --color-gido-green: #22c55e;
  /* ... */
}
```

### 3.2 index.html 수정

**변경 전:**
```html
<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <link rel="icon" type="image/svg+xml" href="/vite.svg" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>web</title>
  </head>
  <body>
    <div id="root"></div>
    <script type="module" src="/src/main.tsx"></script>
  </body>
</html>
```

**변경 후:**
```html
<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <link rel="icon" type="image/svg+xml" href="/vite.svg" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>web</title>
    <!-- 플래시 방지: 초기 테마 설정 -->
    <script>
      (function() {
        const theme = localStorage.getItem('gido-theme') ||
                     (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
        if (theme === 'dark') {
          document.documentElement.classList.add('dark');
        }
      })();
    </script>
  </head>
  <body>
    <div id="root"></div>
    <script type="module" src="/src/main.tsx"></script>
  </body>
</html>
```

---

## 4. 데이터 흐름

### 4.1 테마 초기화 흐름

```mermaid
sequenceDiagram
    participant U as 사용자
    participant H as index.html
    participant S as 인라인 스크립트
    participant LS as localStorage
    participant R as React App
    participant T as useTheme Hook
    participant DOM as document.documentElement

    U->>H: 페이지 접속
    H->>S: 인라인 스크립트 실행
    S->>LS: gido-theme 확인
    alt 저장된 테마 있음
        LS-->>S: 저장된 테마
    else 저장된 테마 없음
        S->>DOM: matchMedia 확인
        DOM-->>S: 시스템 테마
    end
    S->>DOM: .dark 클래스 추가
    H->>R: React 앱 로드
    R->>T: useTheme 호출
    T->>LS: 테마 확인
    LS-->>T: 테마 값
    T->>DOM: 클래스 업데이트 (이미 설정됨)
```

### 4.2 테마 전환 흐름

```mermaid
sequenceDiagram
    participant U as 사용자
    participant B as ThemeToggle
    participant T as useTheme Hook
    participant LS as localStorage
    participant DOM as document.documentElement
    participant C as Tailwind CSS

    U->>B: 토글 버튼 클릭
    B->>T: toggleTheme()
    T->>T: setTheme(dark -> light 또는 light -> dark)
    T->>DOM: classList.toggle('dark')
    DOM->>DOM: .dark 클래스 추가/제거
    T->>LS: localStorage.setItem('gido-theme')
    DOM->>C: dark: 스타일 적용/해제
    C-->>U: UI 업데이트
```

---

## 5. 테스트 전략

### 5.1 단위 테스트

```typescript
// src/hooks/useTheme.test.ts
describe('useTheme', () => {
  it('should load theme from localStorage', () => {
    localStorage.setItem('gido-theme', 'dark');
    const { result } = renderHook(() => useTheme());
    expect(result.current.theme).toBe('dark');
  });

  it('should toggle theme', () => {
    const { result } = renderHook(() => useTheme());
    act(() => {
      result.current.toggleTheme();
    });
    expect(result.current.theme).toBe('light');
  });
});
```

### 5.2 통합 테스트

```typescript
// ThemeToggle.test.tsx
describe('ThemeToggle', () => {
  it('should toggle theme on click', () => {
    render(<ThemeToggle />);
    const button = screen.getByRole('button');
    fireEvent.click(button);
    expect(document.documentElement.classList.contains('dark')).toBe(true);
  });
});
```

---

## 6. 릴리스 체크리스트

- [ ] `index.css`에 `@variant dark` 추가
- [ ] `index.html`에 인라인 스크립트 추가
- [ ] 빌드 후 `dist/index.html` 확인
- [ ] 로컬에서 다크모드 전환 테스트
- [ ] 페이지 새로고침 후 테마 유지 확인
- [ ] 시스템 테마 변경 반영 확인
- [ ] 브라우저 개발자 도구에서 `.dark` 클래스 확인
- [ ] 모든 페이지에서 다크모드 스타일 확인

# G-SFR-WORKLOG: 기술 설계서

## 1. 아키텍처

```
┌─────────────────────────────────────────────────────────┐
│                    Mobile PWA (React)                    │
├─────────────────────────────────────────────────────────┤
│  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐    │
│  │  Login  │  │Dashboard│  │WorklogForm│ │ Settings│    │
│  │  Page   │  │  Page   │  │   Page   │  │  Page  │    │
│  └────┬────┘  └────┬────┘  └────┬────┘  └────┬────┘    │
│       │            │            │            │          │
│  ┌────┴────────────┴────────────┴────────────┴────┐    │
│  │              React Router (v6)                  │    │
│  └─────────────────────┬───────────────────────────┘    │
│                        │                                 │
│  ┌─────────────────────┴───────────────────────────┐    │
│  │           Global State (Context/Zustand)         │    │
│  └─────────────────────┬───────────────────────────┘    │
│                        │                                 │
│  ┌─────────────────────┴───────────────────────────┐    │
│  │              API Service Layer                   │    │
│  │         (Axios + Interceptors)                   │    │
│  └─────────────────────┬───────────────────────────┘    │
├─────────────────────────┼───────────────────────────────┤
│  Service Worker         │  IndexedDB (Offline)          │
│  (Workbox)              │  (Dexie.js)                   │
└─────────────────────────┴───────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────┐
│              Intranet API (https://intra.klic.co.kr/)   │
│                      REST API                            │
└─────────────────────────────────────────────────────────┘
```

## 2. 디렉토리 구조

```
src/
├── components/
│   ├── common/
│   │   ├── Button.tsx
│   │   ├── Input.tsx
│   │   ├── TextArea.tsx
│   │   └── Select.tsx
│   ├── layout/
│   │   ├── BottomNav.tsx
│   │   └── Header.tsx
│   └── worklog/
│       ├── WorklogCard.tsx
│       ├── WorklogForm.tsx
│       └── PhotoUploader.tsx
├── pages/
│   ├── LoginPage.tsx
│   ├── DashboardPage.tsx
│   ├── WorklogFormPage.tsx
│   └── SettingsPage.tsx
├── hooks/
│   ├── useAuth.ts
│   └── useWorklog.ts
├── services/
│   ├── api.ts
│   └── auth.ts
├── store/
│   └── authStore.ts
├── types/
│   └── worklog.ts
└── App.tsx
```

## 3. 컴포넌트 설계

### 3.1 일지 작성 폼 (WorklogFormPage)

```
┌────────────────────────────────────┐
│  ← 뒤로    일지 작성               │  ← Header
├────────────────────────────────────┤
│                                    │
│  📅 2025년 1월 26일 (자동)         │  ← 날짜 (읽기전용)
│                                    │
│  ┌────────────────────────────┐   │
│  │ 제목을 입력하세요...        │   │  ← 제목 Input
│  └────────────────────────────┘   │
│                                    │
│  ┌────────────────────────────┐   │
│  │ 카테고리 선택        ▼     │   │  ← Select
│  └────────────────────────────┘   │
│                                    │
│  ┌────────────────────────────┐   │
│  │                            │   │
│  │ 업무 내용을 입력하세요...   │   │  ← TextArea (큰 영역)
│  │                            │   │
│  │                            │   │
│  │                            │   │
│  └────────────────────────────┘   │
│                                    │
│  ┌──────┐ ┌──────┐ ┌──────┐      │
│  │ 📷+  │ │ img  │ │ img  │      │  ← 사진 첨부
│  └──────┘ └──────┘ └──────┘      │
│                                    │
│  ┌────────────────────────────┐   │
│  │        📝 제출하기          │   │  ← Submit Button
│  └────────────────────────────┘   │
│                                    │
└────────────────────────────────────┘
```

### 3.2 색상 팔레트 (Notion 스타일)

```css
/* Primary Colors */
--white: #FFFFFF;
--gray-50: #FAFAFA;
--gray-100: #F5F5F5;
--gray-200: #E5E5E5;
--gray-300: #D4D4D4;
--gray-400: #A3A3A3;
--gray-500: #737373;
--gray-600: #525252;
--gray-700: #404040;
--gray-800: #262626;
--gray-900: #171717;

/* Accent */
--primary: #2563EB;      /* Blue */
--primary-hover: #1D4ED8;
--success: #22C55E;      /* Green */
--danger: #EF4444;       /* Red */
```

## 4. API 설계

### 4.1 인증 API

```typescript
// POST /api/auth/login
interface LoginRequest {
  employeeId: string;
  password: string;
  rememberMe?: boolean;
}

interface LoginResponse {
  token: string;
  user: {
    id: string;
    name: string;
    department: string;
  };
}
```

### 4.2 일지 API

```typescript
// POST /api/worklogs
interface CreateWorklogRequest {
  title: string;
  category: string;
  content: string;
  photos?: File[];
  date: string; // ISO 8601
}

// GET /api/worklogs?page=1&limit=20
interface WorklogListResponse {
  data: Worklog[];
  total: number;
  page: number;
}
```

## 5. 상태 관리

```typescript
// authStore.ts (Zustand)
interface AuthState {
  user: User | null;
  token: string | null;
  isAuthenticated: boolean;
  login: (credentials: LoginCredentials) => Promise<void>;
  logout: () => void;
}
```

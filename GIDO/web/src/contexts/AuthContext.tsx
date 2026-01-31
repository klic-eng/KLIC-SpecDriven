import { createContext, useContext, useState, useEffect } from 'react';
import type { ReactNode } from 'react';

// Google OAuth 타입 정의
declare global {
  namespace google {
    namespace accounts {
      namespace oauth2 {
        export interface IdTokenResponse {
          credential: string;
          select_by?: string;
        }
      }
    }
  }
}

interface AuthContextType {
  isAuthenticated: boolean;
  user: google.accounts.oauth2.IdTokenResponse | null;
  login: (response: google.accounts.oauth2.IdTokenResponse) => void;
  logout: () => void;
  skipAuth: () => void; // 개발용 인증 건너뛰기
}

const AuthContext = createContext<AuthContextType | undefined>(undefined);

const ALLOWED_DOMAINS = ['klic.co.kr', 'gmail.com']; // 허용된 도메인

export function AuthProvider({ children }: { children: ReactNode }) {
  const [isAuthenticated, setIsAuthenticated] = useState(false);
  const [user, setUser] = useState<google.accounts.oauth2.IdTokenResponse | null>(null);

  useEffect(() => {
    // 세션 스토리지에서 인증 정보 확인
    const storedAuth = sessionStorage.getItem('gido_auth');
    const skippedAuth = sessionStorage.getItem('gido_skip_auth');

    if (storedAuth) {
      try {
        const authData = JSON.parse(storedAuth);
        setIsAuthenticated(true);
        setUser(authData);
      } catch (e) {
        sessionStorage.removeItem('gido_auth');
      }
    } else if (skippedAuth === 'true') {
      // 개발 모드 인증 건너뛰기
      setIsAuthenticated(true);
    }
  }, []);

  const login = (response: google.accounts.oauth2.IdTokenResponse) => {
    // 이메일 도메인 검증
    const payload = parseJwt(response.credential);
    const email = payload.email as string;
    const domain = email.split('@')[1];

    if (!ALLOWED_DOMAINS.includes(domain)) {
      alert(`접근이 허용되지 않은 도메인입니다.\n허용된 도메인: ${ALLOWED_DOMAINS.join(', ')}`);
      return;
    }

    setIsAuthenticated(true);
    setUser(response);
    sessionStorage.setItem('gido_auth', JSON.stringify(response));
  };

  const skipAuth = () => {
    // 개발용 인증 건너뛰기
    setIsAuthenticated(true);
    sessionStorage.setItem('gido_skip_auth', 'true');
  };

  const logout = () => {
    setIsAuthenticated(false);
    setUser(null);
    sessionStorage.removeItem('gido_auth');
    sessionStorage.removeItem('gido_skip_auth');
  };

  return (
    <AuthContext.Provider value={{ isAuthenticated, user, login, logout, skipAuth }}>
      {children}
    </AuthContext.Provider>
  );
}

export function useAuth() {
  const context = useContext(AuthContext);
  if (context === undefined) {
    throw new Error('useAuth must be used within an AuthProvider');
  }
  return context;
}

// JWT 파싱 헬퍼 함수
function parseJwt(token: string) {
  try {
    const base64Url = token.split('.')[1];
    const base64 = base64Url.replace(/-/g, '+').replace(/_/g, '/');
    const jsonPayload = decodeURIComponent(
      atob(base64)
        .split('')
        .map((c) => '%' + ('00' + c.charCodeAt(0).toString(16)).slice(-2))
        .join('')
    );
    return JSON.parse(jsonPayload);
  } catch (e) {
    return {};
  }
}

import { createContext, useCallback, useContext, useState } from 'react';
import type { ReactNode } from 'react';
import { parseJwt } from '../utils/jwt';

// Google OAuth 타입 정의
/* eslint-disable @typescript-eslint/no-namespace */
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
/* eslint-enable @typescript-eslint/no-namespace */

interface AuthContextType {
  isAuthenticated: boolean;
  user: google.accounts.oauth2.IdTokenResponse | null;
  authError: string | null;
  login: (response: google.accounts.oauth2.IdTokenResponse) => boolean;
  logout: () => void;
  skipAuth: () => void; // 개발용 인증 건너뛰기
  clearAuthError: () => void;
}

const AuthContext = createContext<AuthContextType | undefined>(undefined);

const ALLOWED_DOMAINS = ['klic.co.kr', 'gmail.com']; // 허용된 도메인

export function AuthProvider({ children }: { children: ReactNode }) {
  // 동기적으로 sessionStorage에서 인증 상태 복원 (새로고침 시 현재 페이지 유지)
  const [isAuthenticated, setIsAuthenticated] = useState(() => {
    const storedAuth = sessionStorage.getItem('gido_auth');
    const skippedAuth = sessionStorage.getItem('gido_skip_auth');
    if (storedAuth) {
      try {
        JSON.parse(storedAuth);
        return true;
      } catch {
        sessionStorage.removeItem('gido_auth');
        return false;
      }
    }
    return skippedAuth === 'true';
  });
  const [user, setUser] = useState<google.accounts.oauth2.IdTokenResponse | null>(() => {
    const storedAuth = sessionStorage.getItem('gido_auth');
    if (storedAuth) {
      try {
        return JSON.parse(storedAuth);
      } catch {
        return null;
      }
    }
    return null;
  });
  const [authError, setAuthError] = useState<string | null>(null);

  const clearAuthError = useCallback(() => {
    setAuthError(null);
  }, []);

  const login = useCallback((response: google.accounts.oauth2.IdTokenResponse) => {
    // 이메일 도메인 검증
    const payload = parseJwt(response.credential);
    const email = payload?.email;
    if (typeof email !== 'string' || !email.includes('@')) {
      setAuthError('Invalid token: 이메일 정보를 찾을 수 없습니다');
      return false;
    }
    const domain = email.split('@')[1].toLowerCase();

    if (!ALLOWED_DOMAINS.includes(domain)) {
      setAuthError(`접근이 허용되지 않은 도메인입니다. 허용된 도메인: ${ALLOWED_DOMAINS.join(', ')}`);
      return false;
    }

    setAuthError(null);
    setIsAuthenticated(true);
    setUser(response);
    sessionStorage.setItem('gido_auth', JSON.stringify(response));
    return true;
  }, []);

  const skipAuth = useCallback(() => {
    // 개발용 인증 건너뛰기 (localhost에서는 항상 허용)
    const isLocalhost = window.location.hostname === 'localhost' || window.location.hostname === '127.0.0.1';
    if (import.meta.env.PROD && !isLocalhost) {
      console.warn('skipAuth is disabled in production');
      return;
    }
    setAuthError(null);
    setIsAuthenticated(true);
    setUser({ credential: 'dev-token', select_by: 'dev-skip' } as google.accounts.oauth2.IdTokenResponse);
    sessionStorage.setItem('gido_skip_auth', 'true');
  }, []);

  const logout = useCallback(() => {
    setIsAuthenticated(false);
    setUser(null);
    setAuthError(null);
    sessionStorage.removeItem('gido_auth');
    sessionStorage.removeItem('gido_skip_auth');
  }, []);

  return (
    <AuthContext.Provider value={{ isAuthenticated, user, authError, login, logout, skipAuth, clearAuthError }}>
      {children}
    </AuthContext.Provider>
  );
}

// eslint-disable-next-line react-refresh/only-export-components
export function useAuth() {
  const context = useContext(AuthContext);
  if (context === undefined) {
    throw new Error('useAuth must be used within an AuthProvider');
  }
  return context;
}

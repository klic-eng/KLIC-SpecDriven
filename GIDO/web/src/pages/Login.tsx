import { useEffect } from 'react';
import { useLocation, useNavigate } from 'react-router-dom';
import { useAuth } from '../contexts/AuthContext';
import { Database, Shield, Code, X } from 'lucide-react';

// Google OAuth 타입 정의
declare global {
  interface Window {
    google: {
      accounts: {
        id: {
          initialize: (config: {
            client_id: string;
            callback: (response: { credential: string }) => void;
            auto_select?: boolean;
            context?: string;
          }) => void;
          renderButton: (
            element: HTMLElement,
            options: {
              theme?: string;
              size?: string;
              text?: string;
              width?: number;
            }
          ) => void;
        };
      };
    };
  }
}

const GOOGLE_CLIENT_ID = 'YOUR_GOOGLE_CLIENT_ID'; // 본인의 구글 클라이언트 ID로 교체 필요

// 개발 모드 확인
const isDevMode = import.meta.env.DEV || window.location.hostname === 'localhost' || window.location.hostname === '127.0.0.1';

export function Login() {
  const navigate = useNavigate();
  const location = useLocation();
  const { login, skipAuth, authError, clearAuthError } = useAuth();
  const returnPath = `${location.pathname}${location.search}`;

  // 개발 모드에서 자동 인증 건너뛰기
  useEffect(() => {
    if (isDevMode) {
      skipAuth();
      navigate(returnPath || '/');
      return;
    }
  }, [skipAuth, navigate, returnPath]);

  useEffect(() => {
    // 구글 OAuth 스크립트 로드
    const loadGoogleScript = () => {
      // 개발 모드이거나 클라이언트 ID가 설정되지 않은 경우 스킵
      if (isDevMode && GOOGLE_CLIENT_ID === 'YOUR_GOOGLE_CLIENT_ID') {
        return;
      }

      const script = document.createElement('script');
      script.src = 'https://accounts.google.com/gsi/client';
      script.async = true;
      script.defer = true;
      script.onload = initializeGoogleButton;
      document.body.appendChild(script);
    };

    const initializeGoogleButton = () => {
      if (window.google && GOOGLE_CLIENT_ID !== 'YOUR_GOOGLE_CLIENT_ID') {
        window.google.accounts.id.initialize({
          client_id: GOOGLE_CLIENT_ID,
          callback: handleCredentialResponse,
          auto_select: false,
          context: 'signin',
        });

        const buttonElement = document.getElementById('google-signin-button');
        if (buttonElement) {
          window.google.accounts.id.renderButton(
            buttonElement,
            {
              theme: 'filled_blue',
              size: 'large',
              text: 'signin_with',
              width: 300,
            }
          );
        }
      }
    };

    const handleCredentialResponse = (response: { credential: string }) => {
      const loggedIn = login(response as google.accounts.oauth2.IdTokenResponse);
      if (loggedIn) {
        navigate(returnPath || '/');
      }
    };

    loadGoogleScript();
  }, [login, navigate, returnPath]);

  return (
    <div className="min-h-screen bg-gradient-to-br from-gray-50 to-gray-100 dark:from-gray-900 dark:to-gray-800 flex items-center justify-center p-4">
      <div className="absolute inset-0 overflow-hidden">
        <div className="absolute -top-40 -right-40 w-80 h-80 bg-teal-500/10 rounded-full blur-3xl" />
        <div className="absolute -bottom-40 -left-40 w-80 h-80 bg-blue-500/10 rounded-full blur-3xl" />
      </div>

      <div className="relative w-full max-w-md">
        {/* 로고 및 헤더 */}
        <div className="text-center mb-8">
          <div className="min-h-screen bg-gradient-to-br from-gray-50 to-gray-100 dark:from-gray-900 dark:to-gray-800 flex items-center justify-center p-4">
            <Database className="w-10 h-10 text-white" />
          </div>
          <h1 className="text-3xl font-bold text-gray-900 dark:text-white mb-2">
            GIDO
          </h1>
          <p className="text-gray-600 dark:text-gray-400">
            Spec-Driven Development Dashboard
          </p>
        </div>

        {/* 로그인 카드 */}
        <div className="min-h-screen bg-gradient-to-br from-gray-50 to-gray-100 dark:from-gray-900 dark:to-gray-800 flex items-center justify-center p-4">
          <div className="text-center mb-6">
            <div className="min-h-screen bg-gradient-to-br from-gray-50 to-gray-100 dark:from-gray-900 dark:to-gray-800 flex items-center justify-center p-4">
              <Shield className="w-6 h-6 text-blue-600 dark:text-blue-400" />
            </div>
            <h2 className="text-xl font-semibold text-gray-900 dark:text-white mb-2">
              직원 인증이 필요합니다
            </h2>
            <p className="text-sm text-gray-600 dark:text-gray-400">
              회사 구글 계정으로 로그인해주세요
            </p>
          </div>

          {/* 허용된 도메인 안내 */}
          <div className="min-h-screen bg-gradient-to-br from-gray-50 to-gray-100 dark:from-gray-900 dark:to-gray-800 flex items-center justify-center p-4">
            <p className="text-gray-600 dark:text-gray-400">
              <span className="font-semibold">허용된 도메인:</span>
            </p>
            <ul className="text-sm text-blue-700 dark:text-blue-400 mt-2 space-y-1">
              <li>• @klic.co.kr</li>
              <li>• @gmail.com</li>
            </ul>
          </div>

          {authError && (
            <div
              role="alert"
              data-testid="auth-error"
              className="mb-4 flex items-start gap-3 border border-red-200 bg-red-50 px-3 py-2 text-left text-sm text-red-700 dark:border-red-900/50 dark:bg-red-900/20 dark:text-red-300"
            >
              <p className="flex-1">{authError}</p>
              <button
                type="button"
                onClick={clearAuthError}
                className="p-1 text-red-500 hover:text-red-700 dark:text-red-300 dark:hover:text-red-100"
                aria-label="인증 오류 닫기"
              >
                <X className="h-4 w-4" />
              </button>
            </div>
          )}

          {/* 구글 로그인 버튼 */}
          <div className="flex justify-center mb-4">
            {isDevMode && GOOGLE_CLIENT_ID === 'YOUR_GOOGLE_CLIENT_ID' ? (
              <div className="text-center text-sm text-gray-500 dark:text-gray-400">
                <p>구글 클라이언트 ID가 설정되지 않았습니다.</p>
                <p className="mt-1">개발용 버튼을 사용해주세요.</p>
              </div>
            ) : (
              <div id="google-signin-button"></div>
            )}
          </div>

          {/* 개발용 건너뛰기 버튼 */}
          {isDevMode && (
            <div className="mt-4 pt-4 border-t border-gray-200 dark:border-gray-700">
              <div className="flex items-center gap-2 mb-3 text-sm text-gray-500 dark:text-gray-400">
                <Code className="w-4 h-4" />
                <span>개발용</span>
              </div>
              <button
                onClick={skipAuth}
                className="w-full bg-gray-800 hover:bg-gray-900 dark:bg-gray-700 dark:hover:bg-gray-600 text-white py-2.5 rounded-lg text-sm font-medium transition-colors"
               aria-label="button">
                인증 건너뛰기 (개발용)
              </button>
            </div>
          )}

          {/* 도움말 */}
          <div className="mt-6 text-center">
            <p className="text-xs text-gray-500 dark:text-gray-400">
              로그인이 안 되시나요?
              <a href="mailto:admin@klic.co.kr" className="text-teal-600 dark:text-teal-400 hover:underline ml-1">
                관리자에게 문의
              </a>
            </p>
          </div>
        </div>

        {/* 푸터 */}
        <div className="text-center mt-6">
          <p className="text-sm text-gray-500 dark:text-gray-400">
            GIDO v0.1.0 · KLIC Engineering
          </p>
        </div>
      </div>
    </div>
  );
}

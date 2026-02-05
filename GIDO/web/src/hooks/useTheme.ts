import { useState, useEffect } from 'react';

type Theme = 'light' | 'dark';

// 테마 훅
export function useTheme() {
  const [theme, setTheme] = useState<Theme>(() => {
    // localStorage에서 테마 읽기
    const saved = localStorage.getItem('gido-theme') as Theme;
    if (saved) return saved;

    // 시스템 설정 확인 (G-SFR-DARK-003)
    if (window.matchMedia('(prefers-color-scheme: dark)').matches) {
      return 'dark';
    }
    return 'light'; // 시스템이 라이트 모드인 경우 라이트 모드 기본값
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

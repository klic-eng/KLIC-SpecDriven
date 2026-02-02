import { NavLink } from 'react-router-dom';
import { LayoutDashboard, FileText, Scale, RefreshCw, CheckSquare, Shield, GitBranch, Search, ShieldCheck, Sparkles, Network, GitMerge, LogOut, User, Wrench, Bot, MessageCircle } from 'lucide-react';
import clsx from 'clsx';
import { useAuth } from '../../contexts/AuthContext';

const navItems = [
  { to: '/', icon: LayoutDashboard, label: '대시보드' },
  { to: '/specs', icon: FileText, label: '스펙 목록' },
  { to: '/validation', icon: CheckSquare, label: '스펙 검증' },
  { to: '/quality', icon: Shield, label: '품질 분석' },
  { to: '/phases', icon: GitBranch, label: '개발 Phase' },
  { to: '/impact', icon: Network, label: '영향 분석' },
  { to: '/search', icon: Search, label: '검색' },
  { to: '/amen', icon: Sparkles, label: '코드 생성' },
  { to: '/assistant', icon: MessageCircle, label: 'GIDO Assistant' },
  { to: '/llm', icon: Bot, label: 'LLM Console' },
  { to: '/autofix', icon: Wrench, label: 'Auto-Fix' },
  { to: '/constitution', icon: Scale, label: '헌법 준수' },
  { to: '/compliance', icon: ShieldCheck, label: 'AI 준법성' },
  { to: '/sync', icon: RefreshCw, label: '동기화 현황' },
  { to: '/diagram-compare', icon: GitMerge, label: '다이어그램 비교' },
];

export function Sidebar() {
  const { user, logout } = useAuth();

  // JWT에서 이메일 추출
  const getEmail = () => {
    if (!user?.credential) return 'Unknown';
    try {
      const base64Url = user.credential.split('.')[1];
      const base64 = base64Url.replace(/-/g, '+').replace(/_/g, '/');
      const jsonPayload = decodeURIComponent(
        atob(base64)
          .split('')
          .map((c) => '%' + ('00' + c.charCodeAt(0).toString(16)).slice(-2))
          .join('')
      );
      const payload = JSON.parse(jsonPayload);
      return payload.email;
    } catch {
      return 'Unknown';
    }
  };

  const email = getEmail();

  return (
    <aside className="w-56 bg-gray-50 dark:bg-gray-800/50 border-r border-gray-200 dark:border-gray-700 flex flex-col">
      {/* 로고 */}
      <div className="h-16 flex items-center px-4 border-b border-gray-200 dark:border-gray-700">
        <span className="text-xl font-bold bg-gradient-to-r from-green-500 to-blue-500 bg-clip-text text-transparent">
          GIDO
        </span>
        <span className="ml-2 text-sm text-gray-500 dark:text-gray-400">기도북</span>
      </div>

      {/* 네비게이션 */}
      <nav className="flex-1 p-4 space-y-1 overflow-y-auto">
        {navItems.map(({ to, icon: Icon, label }) => (
          <NavLink
            key={to}
            to={to}
            end={to === '/'}
            className={({ isActive }) =>
              clsx(
                'flex items-center gap-3 px-3 py-2.5 rounded-lg transition-colors',
                isActive
                  ? 'bg-blue-500 text-white'
                  : 'text-gray-600 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700'
              )
            }
          >
            <Icon className="w-5 h-5" />
            <span className="font-medium">{label}</span>
          </NavLink>
        ))}
      </nav>

      {/* 사용자 정보 및 로그아웃 */}
      <div className="border-t border-gray-200 dark:border-gray-700">
        {/* 사용자 이메일 */}
        <div className="px-4 py-3 flex items-center gap-2 text-sm">
          <User className="w-4 h-4 text-gray-400" />
          <span className="text-gray-600 dark:text-gray-300 truncate" title={email}>
            {email}
          </span>
        </div>

        {/* 로그아웃 버튼 */}
        <button
          onClick={logout}
          className="w-full flex items-center gap-3 px-4 py-3 text-gray-600 dark:text-gray-300 hover:bg-red-50 dark:hover:bg-red-900/20 hover:text-red-600 dark:hover:text-red-400 transition-colors"
        >
          <LogOut className="w-5 h-5" />
          <span className="font-medium">로그아웃</span>
        </button>

        {/* 버전 정보 */}
        <div className="px-4 py-2">
          <p className="text-xs text-gray-400 dark:text-gray-500">
            GIDO v0.1.0
          </p>
        </div>
      </div>
    </aside>
  );
}

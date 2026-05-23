import { NavLink } from "react-router-dom";
import {
  LayoutDashboard,
  GitBranch,
  ShieldCheck,
  Cpu,
  FolderKanban,
} from "lucide-react";

/**
 * Sidebar — gido-ux-refactor Phase 1
 *
 * fulfills: G-SFR-IA-001 (5뷰 최상위), G-SFR-MIG-001 (v1 제거)
 * 5개 뷰: Overview, Workflow, Quality & Compliance, AI Engines, Projects
 * --sidebar-* 토큰 (4-component.css) 사용.
 */

const NAV_ITEMS = [
  { to: "/", icon: LayoutDashboard, label: "Overview", end: true },
  { to: "/workflow", icon: GitBranch, label: "Workflow", end: false },
  { to: "/quality", icon: ShieldCheck, label: "Quality & Compliance", end: true },
  { to: "/engines", icon: Cpu, label: "AI Engines", end: false },
  { to: "/projects", icon: FolderKanban, label: "Projects", end: false },
] as const;

interface SidebarProps {
  onNavigate?: () => void;
}

export function Sidebar({ onNavigate }: SidebarProps) {
  return (
    <aside
      className="flex flex-col h-full"
      style={{
        width: "14rem",
        backgroundColor: "var(--sidebar-bg)",
        color: "var(--sidebar-fg)",
      }}
    >
      {/* 로고 */}
      <div
        className="h-16 flex items-center px-4 border-b"
        style={{ borderColor: "var(--border-default)" }}
      >
        <span className="text-xl font-bold bg-gradient-to-r from-green-500 to-blue-500 bg-clip-text text-transparent">
          GIDO
        </span>
        <span className="ml-2 text-xs" style={{ color: "var(--text-muted)" }}>
          Operations Center
        </span>
      </div>

      {/* 5뷰 네비게이션 */}
      <nav
        role="navigation"
        aria-label="Main navigation"
        className="flex-1 p-3 space-y-1 overflow-y-auto"
      >
        {NAV_ITEMS.map(({ to, icon: Icon, label, end }) => (
          <NavLink
            key={to}
            to={to}
            end={end}
            onClick={onNavigate}
            className={({ isActive }) =>
              [
                "flex items-center gap-3 px-3 py-2.5 rounded-lg transition-colors text-sm font-medium",
                isActive ? "sidebar-active" : "",
              ].join(" ")
            }
            style={({ isActive }: { isActive: boolean }) => ({
              backgroundColor: isActive
                ? "var(--sidebar-bg-active)"
                : "transparent",
              color: isActive
                ? "var(--sidebar-fg-active)"
                : "var(--sidebar-fg)",
              borderLeft: isActive
                ? "3px solid var(--sidebar-border-active)"
                : "3px solid transparent",
            })}
          >
            <Icon className="w-5 h-5 shrink-0" />
            <span>{label}</span>
          </NavLink>
        ))}
      </nav>

      {/* 버전 */}
      <div
        className="border-t px-4 py-2"
        style={{ borderColor: "var(--border-default)" }}
      >
        <p className="text-xs" style={{ color: "var(--text-muted)" }}>
          GIDO {import.meta.env.VITE_APP_VERSION || "dev"}
        </p>
      </div>
    </aside>
  );
}

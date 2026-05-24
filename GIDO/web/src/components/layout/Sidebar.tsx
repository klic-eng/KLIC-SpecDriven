import { NavLink } from "react-router-dom";
import {
  LayoutDashboard,
  GitBranch,
  ShieldCheck,
  Cpu,
  FolderKanban,
  FileText,
  GitPullRequest,
  BarChart3,
  Network,
  Zap,
  Brain,
  Link2,
  Palette,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";

/**
 * Sidebar — gido-ux-refactor Phase 1
 *
 * fulfills: G-SFR-IA-001 (5뷰 최상위), G-SFR-MIG-001 (v1 제거)
 * 5개 뷰: Overview, Workflow, Quality & Compliance, AI Engines, Projects
 * --sidebar-* 토큰 (4-component.css) 사용.
 */

interface NavItem {
  to: string;
  icon: LucideIcon;
  label: string;
  end?: boolean;
  children?: NavItem[];
}

const NAV_ITEMS: readonly NavItem[] = [
  { to: "/", icon: LayoutDashboard, label: "Overview", end: true },
  {
    to: "/workflow",
    icon: GitBranch,
    label: "Workflow",
    children: [
      { to: "/specs", icon: FileText, label: "Specs" },
      { to: "/workflow", icon: GitBranch, label: "Pipeline", end: true },
      { to: "/workflow/code-review", icon: GitPullRequest, label: "Code Review" },
    ],
  },
  {
    to: "/analyze",
    icon: BarChart3,
    label: "Analysis",
    children: [
      { to: "/web-analysis", icon: BarChart3, label: "Web Analysis" },
      { to: "/workflow/analyze-gap", icon: GitBranch, label: "Gap Analysis" },
      { to: "/copula", icon: Network, label: "Copula Graph" },
    ],
  },
  { to: "/quality", icon: ShieldCheck, label: "Quality & Compliance", end: true },
  {
    to: "/engines",
    icon: Cpu,
    label: "AI Engines",
    children: [
      { to: "/engines/sponte", icon: Zap, label: "Sponte" },
      { to: "/engines/muse", icon: Brain, label: "MUSE" },
      { to: "/engines/copula", icon: Link2, label: "Copula" },
      { to: "/engines/fde", icon: Palette, label: "FDE" },
    ],
  },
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
        {NAV_ITEMS.map((item) => (
          <div key={item.to} className="space-y-1">
            <SidebarLink item={item} onNavigate={onNavigate} />
            {item.children && (
              <div className="ml-5 space-y-1 border-l pl-2" style={{ borderColor: "var(--border-default)" }}>
                {item.children.map((child) => (
                  <SidebarLink key={child.to} item={child} onNavigate={onNavigate} child />
                ))}
              </div>
            )}
          </div>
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

function SidebarLink({
  item,
  onNavigate,
  child = false,
}: {
  item: NavItem;
  onNavigate?: () => void;
  child?: boolean;
}) {
  const Icon = item.icon;

  return (
    <NavLink
      to={item.to}
      end={item.end}
      onClick={onNavigate}
      className={({ isActive }) =>
        [
          "flex items-center gap-3 rounded-lg transition-colors font-medium",
          child ? "px-2 py-1.5 text-xs" : "px-3 py-2.5 text-sm",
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
      <Icon className={child ? "w-4 h-4 shrink-0" : "w-5 h-5 shrink-0"} />
      <span>{item.label}</span>
    </NavLink>
  );
}

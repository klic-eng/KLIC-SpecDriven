import { Link, useLocation } from "react-router-dom";
import {
  LayoutDashboard,
  GitBranch,
  ShieldCheck,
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
import type { ReactNode } from "react";

/**
 * Sidebar — gido-ux-refactor Phase 1
 *
 * fulfills: G-SFR-IA-001 (5뷰 최상위), G-SFR-MIG-001 (v1 제거)
 * 5개 뷰: Overview, Workflow, Quality & Compliance, AI Engines, Projects
 * --sidebar-* 토큰 (4-component.css) 사용.
 */

interface NavItem {
  to: string;
  icon?: LucideIcon;
  label: string;
  end?: boolean;
  children?: NavItem[];
}

const NAV_ITEMS: readonly NavItem[] = [
  { to: "/", icon: LayoutDashboard, label: "Overview", end: true },
  {
    to: "/workflow",
    label: "Workflow",
    children: [
      { to: "/specs", icon: FileText, label: "Specs" },
      { to: "/workflow", icon: GitBranch, label: "Pipeline", end: true },
      { to: "/workflow/code-review", icon: GitPullRequest, label: "Code Review" },
    ],
  },
  {
    to: "/analyze",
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
    label: "AI Engines",
    children: [
      { to: "/engines/sponte", icon: Zap, label: "Sponte" },
      { to: "/engines/muse", icon: Brain, label: "MUSE" },
      { to: "/engines/copula", icon: Link2, label: "Copula" },
      { to: "/engines/fde", icon: Palette, label: "FDE" },
    ],
  },
  { to: "/projects", label: "Projects", end: false },
] as const;

interface SidebarProps {
  onNavigate?: () => void;
}

export function Sidebar({ onNavigate }: SidebarProps) {
  const { pathname } = useLocation();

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
        {NAV_ITEMS.map((item) => {
          const itemActive = isNavItemActive(item, pathname);

          return (
            <div key={item.to} className="space-y-1">
              <SidebarLink
                item={item}
                isActive={itemActive}
                onNavigate={onNavigate}
              />
              {item.children && (
                <SidebarBranchGroup count={item.children.length} isActive={itemActive}>
                  {item.children.map((child) => {
                    const childActive = isNavItemActive(child, pathname);

                    return (
                      <SidebarChildBranch
                        key={child.to}
                        isSelected={childActive}
                      >
                        <SidebarLink
                          item={child}
                          isActive={childActive}
                          onNavigate={onNavigate}
                          child
                        />
                      </SidebarChildBranch>
                    );
                  })}
                </SidebarBranchGroup>
              )}
            </div>
          );
        })}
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

function SidebarBranchGroup({
  children,
  count,
  isActive,
}: {
  children: ReactNode;
  count: number;
  isActive: boolean;
}) {
  const rowHeight = 32;
  const centerX = 5;
  const radius = 6;
  const endX = 24;

  return (
    <div
      className="relative ml-5 py-1"
      data-sidebar-branch-group
      data-state={isActive ? "active" : "idle"}
    >
      <svg
        aria-hidden="true"
        className="absolute left-0 top-1 w-7 overflow-visible"
        data-sidebar-branch-line
        fill="none"
        height={count * rowHeight}
        viewBox={`0 0 28 ${count * rowHeight}`}
        width="28"
      >
        {Array.from({ length: count }, (_, index) => {
          const centerY = rowHeight / 2 + index * rowHeight;
          const startY = index === 0 ? centerY - radius : centerY - rowHeight;

          return (
            <path
              key={index}
              d={`M ${centerX} ${startY} V ${centerY - radius} Q ${centerX} ${centerY} ${centerX + radius} ${centerY} H ${endX}`}
              data-sidebar-branch-path={isActive ? "active" : "idle"}
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth="1.5"
            />
          );
        })}
      </svg>
      {children}
    </div>
  );
}

function SidebarChildBranch({
  children,
  isSelected,
}: {
  children: ReactNode;
  isSelected: boolean;
}) {
  return (
    <div
      className="relative flex h-8 items-center pl-7"
      data-sidebar-branch-item
      data-state={isSelected ? "selected" : "idle"}
    >
      {children}
    </div>
  );
}

function SidebarLink({
  item,
  isActive,
  onNavigate,
  child = false,
}: {
  item: NavItem;
  isActive: boolean;
  onNavigate?: () => void;
  child?: boolean;
}) {
  const Icon = item.icon;

  return (
    <Link
      to={item.to}
      aria-current={isActive ? "page" : undefined}
      data-state={isActive ? "active" : "idle"}
      data-level={child ? "child" : "parent"}
      onClick={onNavigate}
      className={[
        "sidebar-nav-link relative flex items-center gap-3 font-medium",
        child
          ? "rounded-lg px-2 py-1.5 text-xs"
          : "rounded-lg px-3 py-2.5 text-sm",
        isActive ? "sidebar-active" : "",
      ].join(" ")}
      style={{
        backgroundColor: isActive
          ? "var(--sidebar-bg-active)"
          : "transparent",
        color: isActive
          ? "var(--sidebar-fg-active)"
          : "var(--sidebar-fg)",
        ...(child
          ? {}
          : {
              borderLeft: isActive
                ? "3px solid var(--sidebar-border-active)"
                : "3px solid transparent",
            }),
      }}
    >
      {Icon && (
        <Icon className={child ? "w-4 h-4 shrink-0" : "w-5 h-5 shrink-0"} />
      )}
      <span>{item.label}</span>
    </Link>
  );
}

function isNavItemActive(item: NavItem, pathname: string): boolean {
  if (item.children?.length) {
    return (
      pathname === item.to ||
      item.children.some((child) => isNavItemActive(child, pathname))
    );
  }

  if (item.end) {
    return pathname === item.to;
  }

  return pathname === item.to || pathname.startsWith(`${item.to}/`);
}

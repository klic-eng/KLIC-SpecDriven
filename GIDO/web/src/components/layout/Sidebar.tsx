import { Link, useLocation } from "react-router-dom";
import {
  ChevronDown,
  ChevronLeft,
  ChevronRight as ChevronRightIcon,
  ChevronRight,
  Activity,
  BookOpen,
  CodeXml,
  Gauge,
  LayoutDashboard,
  GitBranch,
  ShieldCheck,
  FileText,
  GitPullRequest,
  ChartColumn,
  ServerCog,
  Zap,
  Brain,
  FolderOpen,
  Link2,
  Palette,
  PARENT_HOVER_ATTR,
  type OnLeave,
  type ReducedMotion,
  type Trigger,
} from "lucide-react-motion";
import type { ComponentType, CSSProperties, ReactNode } from "react";
import { useMemo, useState } from "react";
import { useEnginesStatus } from "@/hooks/useEnginesStatus";
import { useProjectMetrics } from "@/hooks/useProjectMetrics";
import { useQualityDashboard } from "@/hooks/useQualityDashboard";
import { useSpecMetrics } from "@/hooks/useSpecMetrics";
import { useWorkflowMetrics } from "@/hooks/useWorkflowMetrics";
import { useWorkflowPipeline } from "@/hooks/useWorkflowPipeline";
import { useSpecFocus } from "@/contexts/SpecFocusContext";
import { useSpec } from "@/hooks/useSpecs";
import { formatPercent } from "@/lib/number-format";

/**
 * Sidebar — gido-ux-refactor Phase 1
 *
 * fulfills: G-SFR-IA-001 (5뷰 최상위), G-SFR-MIG-001 (v1 제거)
 * 5개 뷰: Overview, Workflow, Quality & Compliance, AI Engines, Projects
 * --sidebar-* 토큰 (4-component.css) 사용.
 */

interface SidebarIconProps {
  className?: string;
  style?: CSSProperties;
  "aria-hidden"?: boolean | "true" | "false";
  absoluteStrokeWidth?: boolean;
  duration?: number;
  mode?: "draw" | "signature";
  onLeave?: OnLeave;
  reducedMotion?: ReducedMotion;
  stagger?: number;
  trigger?: Trigger;
}

type SidebarIcon = ComponentType<SidebarIconProps>;

const motionIconGroupProps = {
  [PARENT_HOVER_ATTR]: "",
};

const SIDEBAR_ICON_TONES = {
  dashboard: "#93c5fd",
  workflow: "#86efac",
  analysis: "#fcd34d",
  engines: "#c4b5fd",
  management: "#f9a8d4",
  chrome: "#a7f3d0",
} as const;

type SidebarIconTone = keyof typeof SIDEBAR_ICON_TONES;

const SIDEBAR_ICON_MOTION = {
  absoluteStrokeWidth: true,
  duration: 0.34,
  mode: "signature",
  onLeave: "redraw",
  reducedMotion: "system",
  stagger: 0.045,
  trigger: "parent-hover",
} satisfies Pick<
  SidebarIconProps,
  | "absoluteStrokeWidth"
  | "duration"
  | "mode"
  | "onLeave"
  | "reducedMotion"
  | "stagger"
  | "trigger"
>;

interface NavItem {
  to: string;
  icon?: SidebarIcon;
  collapsedIcon?: SidebarIcon;
  iconTone?: SidebarIconTone;
  label: string;
  badge?: string;
  badgeTone?: "default" | "warning" | "danger" | "success" | "live";
  end?: boolean;
}

interface NavGroup {
  title: string;
  iconTone: SidebarIconTone;
  items: readonly NavItem[];
}

const PRIMARY_NAV_ITEMS: readonly NavItem[] = [
  { to: "/", icon: LayoutDashboard, iconTone: "dashboard", label: "Dashboard", end: true },
] as const;

const NAV_GROUPS: readonly NavGroup[] = [
  {
    title: "Core Workflow",
    iconTone: "workflow",
    items: [
      { to: "/specs", icon: FileText, label: "Spec" },
      { to: "/workflow", icon: GitBranch, label: "Workflow", end: true },
      { to: "/workflow/code-create", icon: CodeXml, label: "Code" },
      { to: "/workflow/code-review", icon: GitPullRequest, label: "Review" },
    ],
  },
  {
    title: "Analysis & Check",
    iconTone: "analysis",
    items: [
      { to: "/web-analysis", icon: ChartColumn, label: "Web" },
      { to: "/quality", icon: ShieldCheck, label: "Quality", end: true },
      { to: "/workflow/gate-check", icon: Gauge, label: "Gate" },
    ],
  },
  {
    title: "AI Engines",
    iconTone: "engines",
    items: [
      { to: "/engines/sponte", icon: Zap, label: "Sponte" },
      { to: "/engines/muse", icon: Brain, label: "MUSE" },
      { to: "/engines/copula", icon: Link2, label: "Copula" },
      { to: "/engines/fde", icon: Palette, label: "FDE UI/UX" },
    ],
  },
  {
    title: "Management",
    iconTone: "management",
    items: [
      { to: "/projects", icon: FolderOpen, label: "Projects", end: true },
      { to: "/projects?tab=guide", icon: BookOpen, label: "Docs" },
      { to: "/settings", icon: ServerCog, label: "Settings" },
      { to: "/settings?panel=system", icon: Activity, label: "System Status" },
    ],
  },
] as const;

interface SidebarProps {
  collapsed?: boolean;
  onCollapsedChange?: (collapsed: boolean) => void;
  onNavigate?: () => void;
}

export function Sidebar({
  collapsed = false,
  onCollapsedChange,
  onNavigate,
}: SidebarProps) {
  const location = useLocation();
  const ToggleIcon = collapsed ? ChevronRightIcon : ChevronLeft;
  const toggleLabel = collapsed ? "Expand sidebar" : "Collapse sidebar";
  const [closedGroups, setClosedGroups] = useState<ReadonlySet<string>>(() => new Set());
  const { data: specMetrics } = useSpecMetrics();
  const { data: workflowMetrics } = useWorkflowMetrics();
  const { data: workflowPipeline } = useWorkflowPipeline();
  const { data: qualityDashboard } = useQualityDashboard();
  const { data: engineStatus } = useEnginesStatus();
  const { data: projectMetrics } = useProjectMetrics();
  const { focusedSpecId, isFocused } = useSpecFocus();
  const { data: focusedSpec } = useSpec(focusedSpecId ?? "");

  const sidebarGroups = useMemo(
    () =>
      NAV_GROUPS.map((group) => ({
        ...group,
        items: group.items.map((item) => ({
          ...item,
          iconTone: item.iconTone ?? group.iconTone,
          ...getBackendBadge(item, {
            specTotal: specMetrics.total,
            workflowActive: workflowMetrics.active_tasks,
            reviewCount: getPipelineCount(workflowPipeline.stages, "code-review"),
            qualityScore: qualityDashboard.quality_score,
            securityIssues: qualityDashboard.defect_rate,
            complianceRate: qualityDashboard.compliance_rate,
            gatePassRate: qualityDashboard.pass_rate,
            projectTotal: projectMetrics.total_projects,
            engineStatus: engineStatus.engines,
          }),
        })),
      })),
    [
      engineStatus.engines,
      projectMetrics.total_projects,
      qualityDashboard.compliance_rate,
      qualityDashboard.defect_rate,
      qualityDashboard.pass_rate,
      qualityDashboard.quality_score,
      specMetrics.total,
      workflowMetrics.active_tasks,
      workflowPipeline.stages,
    ],
  );

  const toggleGroup = (groupId: string) => {
    setClosedGroups((current) => {
      const next = new Set(current);
      if (next.has(groupId)) {
        next.delete(groupId);
      } else {
        next.add(groupId);
      }
      return next;
    });
  };

  return (
    <aside
      data-state={collapsed ? "collapsed" : "expanded"}
      className="group/sidebar relative flex h-full flex-col transition-[width] duration-200"
      style={{
        width: collapsed ? "4.5rem" : "15rem",
        backgroundColor: "var(--sidebar-bg)",
        color: "var(--sidebar-fg)",
      }}
    >
      {/* 로고 */}
      <div
        className={[
          "h-16 flex items-center border-b",
          collapsed ? "justify-center gap-1 px-2" : "justify-between gap-3 px-4",
        ].join(" ")}
        style={{ borderColor: "var(--border-default)" }}
      >
        <div className="min-w-0">
          <div className="flex items-baseline gap-3" data-testid="sidebar-brand">
            <span className="text-xl font-bold bg-gradient-to-r from-green-500 to-blue-500 bg-clip-text text-transparent">
              {collapsed ? "G" : "GIDO"}
            </span>
            {!collapsed && (
              <span className="text-[11px] font-semibold" style={{ color: "var(--text-muted)" }}>
                v2.0.0
              </span>
            )}
          </div>
          {!collapsed && (
            <span className="sr-only">GIDO v2.0.0</span>
          )}
          {isFocused && !collapsed && focusedSpec && (
            <span
              className="block text-[10px] truncate max-w-[120px]"
              style={{ color: "var(--text-muted)" }}
              title={focusedSpec.title}
            >
              {focusedSpec.title}
            </span>
          )}
        </div>
      </div>

      {onCollapsedChange && (
        <button
          type="button"
          aria-label={toggleLabel}
          title={toggleLabel}
          aria-pressed={collapsed}
          data-testid="left-sidebar-toggle"
          onClick={() => onCollapsedChange(!collapsed)}
          className="absolute right-0 top-1/2 z-10 hidden h-9 w-9 translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full border opacity-0 shadow-sm transition-opacity group-hover/sidebar:opacity-100 focus:opacity-100 lg:flex"
          style={{
            backgroundColor: "var(--bg-elevated)",
            borderColor: "var(--border-default)",
            color: "var(--sidebar-fg)",
          }}
          {...motionIconGroupProps}
        >
          <ToggleIcon
            aria-hidden="true"
            className="h-4 w-4"
            style={sidebarIconStyle("chrome", false)}
            {...SIDEBAR_ICON_MOTION}
          />
        </button>
      )}

      {/* 5뷰 네비게이션 */}
      <nav
        role="navigation"
        aria-label="Main navigation"
        className={[
          "flex-1 space-y-1 overflow-y-auto",
          collapsed ? "px-2 py-3" : "p-3",
        ].join(" ")}
      >
        <div className={collapsed ? "space-y-1" : "mb-3 space-y-1"}>
          {PRIMARY_NAV_ITEMS.map((item) => {
            const itemActive = isNavItemActive(item, location.pathname, location.search);
            return (
              <SidebarLink
                key={item.to}
                item={item}
                collapsed={collapsed}
                isActive={itemActive}
                onNavigate={onNavigate}
              />
            );
          })}
        </div>

        {sidebarGroups.map((group) => {
          const groupId = group.title;
          const groupOpen = !closedGroups.has(groupId);

          return (
            <div key={group.title} className="space-y-0.5">
              {!collapsed && (
                <SidebarGroupHeader
                  title={group.title}
                  iconTone={group.iconTone}
                  open={groupOpen}
                  onToggle={() => toggleGroup(groupId)}
                />
              )}
              {collapsed && (
                <div className="space-y-1">
                  {group.items.map((item) => {
                    const itemActive = isNavItemActive(item, location.pathname, location.search);
                    return (
                      <SidebarLink
                        key={item.to}
                        item={item}
                        collapsed={collapsed}
                        isActive={itemActive}
                        onNavigate={onNavigate}
                      />
                    );
                  })}
                </div>
              )}
              {!collapsed && groupOpen && (
                <SidebarBranchGroup
                  count={group.items.length}
                  isActive={group.items.some((item) => isNavItemActive(item, location.pathname, location.search))}
                >
                  {group.items.map((item) => {
                    const itemActive = isNavItemActive(item, location.pathname, location.search);
                    return (
                      <SidebarChildBranch key={item.to} isSelected={itemActive}>
                        <SidebarLink
                          item={item}
                          collapsed={collapsed}
                          isActive={itemActive}
                          onNavigate={onNavigate}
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
  const itemHeight = 32;
  const itemGap = 2;
  const rowPitch = itemHeight + itemGap;
  const svgHeight = count * itemHeight + Math.max(count - 1, 0) * itemGap;
  const centerX = 3;
  const radius = 5;
  const endX = 13;
  const centerYFor = (index: number) => itemHeight / 2 + index * rowPitch;
  const firstCenterY = centerYFor(0);
  const lastCenterY = centerYFor(Math.max(count - 1, 0));

  return (
    <div
      className="relative ml-1.5 pb-0.5 pt-px"
      data-sidebar-branch-group
      data-state={isActive ? "active" : "idle"}
    >
      <svg
        aria-hidden="true"
        className="absolute left-0 top-px w-4 overflow-visible"
        data-sidebar-branch-line
        fill="none"
        height={svgHeight}
        viewBox={`0 0 16 ${svgHeight}`}
        width="16"
      >
        <path
          d={`M ${centerX} ${firstCenterY - radius} V ${lastCenterY - radius}`}
          data-sidebar-branch-trunk={isActive ? "active" : "idle"}
          strokeLinecap="round"
          strokeLinejoin="round"
          strokeWidth="1.5"
        />
        {Array.from({ length: count }, (_, index) => {
          const centerY = centerYFor(index);

          return (
            <path
              key={index}
              d={`M ${centerX} ${centerY - radius} Q ${centerX} ${centerY} ${centerX + radius} ${centerY} H ${endX}`}
              data-sidebar-branch-path={isActive ? "active" : "idle"}
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth="1.5"
            />
          );
        })}
      </svg>
      <div className="space-y-0.5">{children}</div>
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
      className="relative flex h-8 items-center pl-3.5"
      data-sidebar-branch-item
      data-state={isSelected ? "selected" : "idle"}
    >
      {children}
    </div>
  );
}

function SidebarGroupHeader({
  title,
  iconTone,
  open,
  onToggle,
}: {
  title: string;
  iconTone: SidebarIconTone;
  open: boolean;
  onToggle: () => void;
}) {
  const Icon = open ? ChevronDown : ChevronRight;
  const action = open ? "Collapse" : "Expand";
  const buttonLabel = `${action} ${title} menu`;

  return (
    <button
      type="button"
      aria-expanded={open}
      aria-label={buttonLabel}
      title={buttonLabel}
      onClick={onToggle}
      className="flex h-7 w-full items-center justify-between rounded-md px-2 text-[11px] font-semibold uppercase transition-colors hover:bg-white/5"
      style={{ color: "var(--sidebar-fg)" }}
      {...motionIconGroupProps}
    >
      <span className="truncate">{title}</span>
      <Icon
        aria-hidden="true"
        className="h-3.5 w-3.5 shrink-0"
        style={sidebarIconStyle(iconTone, false)}
        {...SIDEBAR_ICON_MOTION}
      />
    </button>
  );
}

function SidebarLink({
  item,
  collapsed,
  isActive,
  onNavigate,
}: {
  item: NavItem;
  collapsed: boolean;
  isActive: boolean;
  onNavigate?: () => void;
}) {
  const Icon = collapsed ? item.icon ?? item.collapsedIcon : item.icon;
  const { focusedSpecId, isFocused } = useSpecFocus();
  const to = isFocused ? withFocusedSpecParam(item.to, focusedSpecId) : item.to;

  return (
    <Link
      to={to}
      aria-label={item.label}
      aria-current={isActive ? "page" : undefined}
      data-state={isActive ? "active" : "idle"}
      data-level="item"
      title={collapsed ? item.label : undefined}
      onClick={onNavigate}
      className={[
        "sidebar-nav-link relative flex min-w-0 flex-1 items-center gap-2 font-medium",
        collapsed
          ? "h-9 justify-center rounded-lg px-0 text-sm"
          : "rounded-lg px-2 py-1.5 text-sm",
        isActive ? "sidebar-active" : "",
      ].join(" ")}
      style={{
        backgroundColor: isActive
          ? "var(--sidebar-bg-active)"
          : "transparent",
        color: isActive
          ? "var(--sidebar-fg-active)"
          : "var(--sidebar-fg)",
        ...(collapsed
          ? {}
          : {
              borderLeft: isActive
                ? "3px solid var(--sidebar-border-active)"
                : "3px solid transparent",
            }),
      }}
      {...motionIconGroupProps}
    >
      {Icon && (
        <Icon
          aria-hidden="true"
          className="h-4 w-4 shrink-0"
          style={sidebarIconStyle(item.iconTone ?? "chrome", isActive)}
          {...SIDEBAR_ICON_MOTION}
        />
      )}
      <span className={collapsed ? "sr-only" : undefined}>{item.label}</span>
      {!collapsed && item.badge && (
        <SidebarBadge value={item.badge} tone={item.badgeTone ?? "default"} />
      )}
    </Link>
  );
}

function SidebarBadge({
  value,
  tone,
}: {
  value: string;
  tone: "default" | "warning" | "danger" | "success" | "live";
}) {
  const styles = {
    default: { backgroundColor: "var(--bg-elevated)", color: "var(--text-muted)" },
    warning: { backgroundColor: "var(--status-warning-bg)", color: "var(--status-warning)" },
    danger: { backgroundColor: "var(--status-danger-bg)", color: "var(--status-danger)" },
    success: { backgroundColor: "var(--status-success-bg)", color: "var(--status-success)" },
    live: { backgroundColor: "var(--status-success)", color: "var(--text-on-brand)" },
  }[tone];

  return (
    <span className="ml-auto rounded px-1.5 py-0.5 text-[10px] font-semibold" style={styles}>
      {value}
    </span>
  );
}

function getBackendBadge(
  item: NavItem,
  data: {
    specTotal: number;
    workflowActive: number;
    reviewCount: number;
    qualityScore: number;
    securityIssues: number;
    complianceRate: number;
    gatePassRate: number;
    projectTotal: number;
    engineStatus: readonly { name: string; status: string }[];
  },
): Pick<NavItem, "badge" | "badgeTone"> {
  switch (item.to) {
    case "/specs":
      return { badge: String(data.specTotal), badgeTone: "default" };
    case "/workflow":
      return { badge: String(data.workflowActive), badgeTone: data.workflowActive > 0 ? "success" : "default" };
    case "/workflow/code-review":
      return { badge: String(data.reviewCount), badgeTone: data.reviewCount > 0 ? "warning" : "default" };
    case "/quality":
      return { badge: formatPercent(normalizePercent(data.qualityScore)), badgeTone: data.qualityScore >= 80 ? "success" : "warning" };
    case "/workflow/gate-check":
      return { badge: formatPercent(normalizePercent(data.gatePassRate)), badgeTone: data.gatePassRate >= 80 ? "success" : "warning" };
    case "/projects":
      return { badge: String(data.projectTotal), badgeTone: "default" };
    default:
      break;
  }

  const engineId = item.to.startsWith("/engines/") ? item.to.split("/").at(-1) : undefined;
  if (engineId) {
    const engine = data.engineStatus.find((entry) => entry.name.toLowerCase() === engineId);
    const online = engine?.status === "running" || engine?.status === "idle";
    return {
      badge: engine?.status === "running" ? "LIVE" : engine?.status === "idle" ? "ON" : "OFF",
      badgeTone: online ? (engine?.status === "running" ? "live" : "success") : "danger",
    };
  }

  return {};
}

function getPipelineCount(stages: readonly { id: string; spec_count: number }[], stageId: string): number {
  return stages.find((stage) => stage.id === stageId)?.spec_count ?? 0;
}

function normalizePercent(value: number): number {
  return value > 100 ? value / 100 : value;
}

function sidebarIconStyle(tone: SidebarIconTone, isActive: boolean): CSSProperties {
  const color = SIDEBAR_ICON_TONES[tone];
  const base = isActive ? "var(--sidebar-fg-active)" : "var(--sidebar-fg)";
  const strength = isActive ? "72%" : "46%";
  return {
    color: `color-mix(in srgb, ${color} ${strength}, ${base})`,
  };
}

function withFocusedSpecParam(to: string, focusedSpecId: string | null): string {
  if (!focusedSpecId) return to;

  const [pathname, query = ""] = to.split("?");
  const params = new URLSearchParams(query);
  params.set("spec", focusedSpecId);
  const nextQuery = params.toString();
  return nextQuery ? `${pathname}?${nextQuery}` : pathname;
}

function isNavItemActive(item: NavItem, pathname: string, search: string): boolean {
  const [itemPath, itemQuery] = item.to.split("?");
  if (itemQuery) {
    return pathname === itemPath && queryContains(search, itemQuery);
  }

  if (pathname === itemPath) {
    return true;
  }

  if (item.end) {
    return pathname === itemPath;
  }
  return pathname === itemPath || pathname.startsWith(`${itemPath}/`);
}

function queryContains(search: string, expectedQuery: string): boolean {
  const current = new URLSearchParams(search);
  const expected = new URLSearchParams(expectedQuery);
  return Array.from(expected.entries()).every(([key, value]) => current.get(key) === value);
}

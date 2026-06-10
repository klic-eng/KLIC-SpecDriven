import { useEffect, useState, createContext, useContext, useRef } from "react";
import { type FormEvent, type ReactNode } from "react";
import { Link, Outlet, useLocation, useNavigate } from "react-router-dom";
import { Sidebar } from "./Sidebar";
import { StatusBar } from "./StatusBar";
import { LanguageToggle } from "./LanguageToggle";
import { Bell, FileText, Menu, Moon, Plus, Search, Settings, Sun, X } from "lucide-react";
import { useEnginesStatus } from "@/hooks/useEnginesStatus";
import { useSpec, useSpecs } from "@/hooks/useSpecs";
import { useI18n } from "@/i18n/I18nProvider";
import { useTheme } from "@/hooks/useTheme";
import { useSpecFocus } from "@/contexts/SpecFocusContext";

const SidebarContext = createContext<{
  open: boolean;
  setOpen: (v: boolean) => void;
}>({ open: false, setOpen: () => {} });

const SIDEBAR_COLLAPSED_KEY = "gido-sidebar-collapsed";

// eslint-disable-next-line react-refresh/only-export-components
export function useSidebar() {
  return useContext(SidebarContext);
}

/**
 * Layout — gido-ux-refactor Phase 1
 *
 * v2 Sidebar (5뷰) + Outlet 구조 유지.
 * --sidebar-*, --bg-base 등 토큰 사용.
 */
export function Layout({ children }: { children?: ReactNode }) {
  const [open, setOpen] = useState(false);
  const [collapsed, setCollapsed] = useState(() => readInitialSidebarCollapsed());
  const { t } = useI18n();

  useEffect(() => {
    try {
      localStorage.setItem(SIDEBAR_COLLAPSED_KEY, collapsed ? "true" : "false");
    } catch {
      // localStorage can be unavailable in restricted browsers.
    }
  }, [collapsed]);

  return (
    <SidebarContext.Provider value={{ open, setOpen }}>
      <a href="#main" className="skip-link sr-only focus:not-sr-only">
        {t("Skip to main content")}
      </a>
      <div
        className="flex flex-col h-screen"
        style={{ backgroundColor: "var(--bg-base)" }}
      >
        {/* 상단: 사이드바 + 콘텐츠 */}
        <div className="flex flex-1 min-h-0">
          {/* Mobile overlay */}
          {open && (
            <div
              className="fixed inset-0 z-30 bg-black/40 lg:hidden"
              onClick={() => setOpen(false)}
            />
          )}

          {/* Sidebar: hidden on mobile unless open, always visible on lg+ */}
          <div
            className={
              "fixed inset-y-0 left-0 z-40 transition-transform duration-200 lg:static lg:translate-x-0 " +
              (open ? "translate-x-0" : "-translate-x-full")
            }
          >
            <Sidebar
              collapsed={collapsed}
              onCollapsedChange={setCollapsed}
              onNavigate={() => setOpen(false)}
            />
          </div>

          {/* Main area */}
          <div className="flex-1 flex flex-col min-w-0">
            {/* Mobile header bar */}
            <div
              className="h-12 flex items-center px-3 border-b lg:hidden"
              style={{
                backgroundColor: "var(--header-bg)",
                borderColor: "var(--header-border)",
              }}
            >
              <button
                onClick={() => setOpen((o) => !o)}
                className="p-2 rounded hover:bg-gray-100 dark:hover:bg-gray-700"
                style={{ color: "var(--header-fg)" }}
                aria-label={t("Open menu")}
              >
                {open ? <X className="w-5 h-5" /> : <Menu className="w-5 h-5" />}
              </button>
              <span className="ml-3 text-lg font-bold bg-gradient-to-r from-green-500 to-blue-500 bg-clip-text text-transparent">
                GIDO
              </span>
              <div className="ml-auto">
                <LanguageToggle />
              </div>
            </div>

            <GlobalHeader />

            <main id="main" className="flex-1 overflow-auto">
              {children ?? <Outlet />}
            </main>
          </div>
        </div>

        {/* 하단: 상태표시줄 (전체 너비) */}
        <StatusBar />
      </div>
    </SidebarContext.Provider>
  );
}

function readInitialSidebarCollapsed() {
  try {
    return localStorage.getItem(SIDEBAR_COLLAPSED_KEY) === "true";
  } catch {
    return false;
  }
}

function GlobalHeader() {
  const { data } = useEnginesStatus();
  const { t } = useI18n();
  const { theme, toggle } = useTheme();
  const { focusedSpecId, isFocused, focusSpec, clearFocus } = useSpecFocus();
  const { data: selectedSpec } = useSpec(focusedSpecId ?? "");
  const { data: specsData } = useSpecs();
  const specs = specsData?.specs ?? [];
  const navigate = useNavigate();
  const location = useLocation();
  const searchInputRef = useRef<HTMLInputElement>(null);
  const engines = data.engines.slice(0, 3);
  const ThemeIcon = theme === "dark" ? Sun : Moon;
  const themeLabel = theme === "dark" ? t("Switch to light mode") : t("Switch to dark mode");
  const focusedSpecTitle =
    selectedSpec?.title ??
    specs.find((spec) => spec.id === focusedSpecId)?.title ??
    focusedSpecId;
  const searchQuery =
    location.pathname === "/search"
      ? new URLSearchParams(location.search).get("q") ?? ""
      : "";

  useEffect(() => {
    const handleShortcut = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        searchInputRef.current?.focus();
        searchInputRef.current?.select();
      }
    };

    window.addEventListener("keydown", handleShortcut);
    return () => window.removeEventListener("keydown", handleShortcut);
  }, []);

  const handleGlobalSearch = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const formData = new FormData(event.currentTarget);
    const query = String(formData.get("global-search") ?? "").trim();

    if (!query) {
      searchInputRef.current?.focus();
      return;
    }

    navigate(`/search?q=${encodeURIComponent(query)}`);
  };

  return (
    <header
      className="hidden lg:flex h-16 items-center gap-4 px-4 border-b shrink-0"
      style={{
        backgroundColor: "var(--header-bg)",
        borderColor: "var(--header-border)",
        color: "var(--header-fg)",
      }}
    >
      <div className="flex items-center gap-1.5">
        {isFocused && focusedSpecId ? (
          <Link
            to={`/specs/${encodeURIComponent(focusedSpecId)}`}
            aria-label={`선택된 스펙 ${focusedSpecTitle}`}
            className="max-w-[220px] truncate rounded-md border px-2 py-1 text-xs font-semibold"
            style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
          >
            {focusedSpecTitle}
          </Link>
        ) : (
          <Link
            to="/projects"
            aria-label="GIDO Platform"
            className="rounded-md border px-2 py-1 text-xs font-semibold"
            style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
          >
            GIDO Platform
          </Link>
        )}
        <div className="flex items-center gap-1.5 rounded-md border px-2 py-1" style={{ borderColor: "var(--border-default)" }}>
          <FileText className="h-3.5 w-3.5 shrink-0" style={{ color: "var(--text-muted)" }} />
          <label className="sr-only" htmlFor="global-spec-select">스펙 선택</label>
          <select
            id="global-spec-select"
            aria-label="스펙 선택"
            className="min-w-[160px] max-w-[280px] bg-transparent text-xs outline-none cursor-pointer"
            style={{ color: "var(--text-primary)" }}
            value={focusedSpecId ?? ""}
            onChange={(e) => {
              if (e.target.value) focusSpec(e.target.value);
              else clearFocus();
            }}
          >
            <option value="">스펙 선택...</option>
            {specs.map((spec) => (
              <option key={spec.id} value={spec.id}>{spec.title}</option>
            ))}
          </select>
          {isFocused && (
            <button
              type="button"
              onClick={clearFocus}
              aria-label={t("스펙 포커스 해제")}
              title={t("스펙 포커스 해제")}
              data-testid="clear-spec-focus"
              className="flex items-center justify-center rounded"
              style={{ color: "var(--text-muted)" }}
            >
              <X className="w-3 h-3" />
            </button>
          )}
        </div>
        <IconLink label={t("Create new project")} to="/projects?create=1" testId="global-create-project-btn">
          <Plus className="w-4 h-4" />
        </IconLink>
      </div>

      <form
        role="search"
        onSubmit={handleGlobalSearch}
        className="flex items-center gap-2 rounded-md border px-3 py-2 flex-1 max-w-xl"
        style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-inset)" }}
      >
        <Search className="w-4 h-4" style={{ color: "var(--text-muted)" }} />
        <input
          key={`${location.pathname}:${location.search}`}
          ref={searchInputRef}
          type="search"
          name="global-search"
          aria-label={t("Global search")}
          defaultValue={searchQuery}
          placeholder={t("Spec, requirement, keyword, file search... (⌘K)")}
          className="min-w-0 flex-1 bg-transparent text-xs outline-none"
          style={{ color: "var(--text-primary)" }}
        />
        <button type="submit" className="sr-only">
          {t("Search")}
        </button>
      </form>

      <div className="ml-auto flex items-center gap-2">
        <LanguageToggle />
        {engines.map((engine) => (
          <span
            key={engine.name}
            className="whitespace-nowrap rounded-md border px-2 py-1 text-xs"
            style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
          >
            {engine.name}
            {" "}
            <span className="ml-1" style={{ color: "var(--status-success)" }}>{t("Active")}</span>
          </span>
        ))}
        <IconButton label={t("Notifications")}><Bell className="w-4 h-4" /></IconButton>
        <IconButton label={themeLabel} onClick={toggle}><ThemeIcon className="w-4 h-4" /></IconButton>
        <IconLink label={t("Settings")} to="/settings"><Settings className="w-4 h-4" /></IconLink>
        <div className="flex items-center gap-2 pl-2">
          <span
            className="w-8 h-8 rounded-full flex items-center justify-center text-sm font-semibold"
            style={{ backgroundColor: "var(--bg-elevated)", color: "var(--text-primary)" }}
          >
            A
          </span>
          <span className="min-w-[92px] text-xs leading-tight">
            <strong style={{ color: "var(--text-primary)" }}>Admin</strong>
            <br />
            <span style={{ color: "var(--text-muted)" }}>{t("Platform Owner")}</span>
          </span>
        </div>
      </div>
    </header>
  );
}

function IconButton({
  label,
  children,
  onClick,
}: {
  label: string;
  children: ReactNode;
  onClick?: () => void;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={onClick}
      className="w-8 h-8 rounded-md border flex items-center justify-center"
      style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
    >
      {children}
    </button>
  );
}

function IconLink({
  label,
  to,
  children,
  testId,
}: {
  label: string;
  to: string;
  children: ReactNode;
  testId?: string;
}) {
  return (
    <Link
      aria-label={label}
      title={label}
      to={to}
      data-testid={testId}
      className="w-8 h-8 rounded-md border flex items-center justify-center"
      style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
    >
      {children}
    </Link>
  );
}

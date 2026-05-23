import { useState, createContext, useContext } from "react";
import { type ReactNode } from "react";
import { Outlet } from "react-router-dom";
import { Sidebar } from "./Sidebar";
import { Menu, X } from "lucide-react";

const SidebarContext = createContext<{
  open: boolean;
  setOpen: (v: boolean) => void;
}>({ open: false, setOpen: () => {} });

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

  return (
    <SidebarContext.Provider value={{ open, setOpen }}>
      <a href="#main" className="skip-link sr-only focus:not-sr-only">
        skip to main content
      </a>
      <div
        className="flex h-screen"
        style={{ backgroundColor: "var(--bg-base)" }}
      >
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
          <Sidebar onNavigate={() => setOpen(false)} />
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
              aria-label="메뉴 열기"
            >
              {open ? <X className="w-5 h-5" /> : <Menu className="w-5 h-5" />}
            </button>
            <span className="ml-3 text-lg font-bold bg-gradient-to-r from-green-500 to-blue-500 bg-clip-text text-transparent">
              GIDO
            </span>
          </div>

          <main id="main" className="flex-1 overflow-auto">
            {children ?? <Outlet />}
          </main>
        </div>
      </div>
    </SidebarContext.Provider>
  );
}

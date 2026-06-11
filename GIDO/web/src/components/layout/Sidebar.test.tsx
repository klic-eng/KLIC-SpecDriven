import { describe, it, expect } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { MemoryRouter, Routes, Route } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { PARENT_HOVER_ATTR } from "lucide-react-motion";
import { Sidebar } from "./Sidebar";
import { SpecFocusProvider } from "@/contexts/SpecFocusContext";

/**
 * T1-5 Sidebar — gido-ux-refactor Phase 1
 *
 * fulfills: G-SFR-IA-001 (5뷰 사이드바), G-SFR-MIG-001 (v1 링크 제거)
 */

function renderAt(path: string) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={qc}>
      <MemoryRouter initialEntries={[path]}>
        <SpecFocusProvider>
          <Routes>
            <Route path="*" element={<Sidebar />} />
          </Routes>
        </SpecFocusProvider>
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

function exactLabel(label: string) {
  return new RegExp(`^${label.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$`, "i");
}

const V2_NAV = [
  { path: "/", label: "Dashboard" },
  { path: "/specs", label: "Spec" },
  { path: "/workflow", label: "Workflow" },
  { path: "/workflow/code-create", label: "Code" },
  { path: "/workflow/code-review", label: "Review" },
  { path: "/web-analysis", label: "Web" },
  { path: "/quality", label: "Quality" },
  { path: "/workflow/gate-check", label: "Gate" },
  { path: "/engines/sponte", label: "Sponte" },
  { path: "/engines/muse", label: "MUSE" },
  { path: "/engines/copula", label: "Copula" },
  { path: "/engines/fde", label: "FDE UI/UX" },
  { path: "/projects", label: "Projects" },
  { path: "/settings", label: "Settings" },
  { path: "/settings?panel=system", label: "System Status" },
  { path: "/projects?tab=guide", label: "Docs" },
] as const;

const BRANCHED_NAV_COUNT = V2_NAV.length - 1;

// v1 경로 — 사이드바에 직접 노출되면 안 됨
const V1_GONE = [
  "/constitution",
  "/sync",
  "/search",
  "/diff",
  "/impact",
  "/muse",
  "/context",
  "/fde",
  "/guide",
];

describe("Sidebar (v2 — 5뷰)", () => {
  it("renders top-level navigation items", () => {
    renderAt("/");
    for (const { label } of V2_NAV) {
      expect(screen.getByRole("link", { name: exactLabel(label) })).toBeTruthy();
    }
  });

  it.each(V2_NAV.map((n) => [n.label, n.path] as const))(
    "contains nav item '%s' → %s",
    (_label, path) => {
      renderAt("/");
      const link = screen.getByRole("link", { name: exactLabel(_label) });
      expect(link).toHaveAttribute("href", path);
    },
  );

  it("marks the active route with aria-current", () => {
    renderAt("/workflow");
    const active = screen.getByRole("link", { name: /^workflow$/i });
    expect(active).toHaveAttribute("aria-current", "page");
    const links = screen.getAllByRole("link");
    const withCurrent = links.filter(
      (l) => l.getAttribute("aria-current") === "page",
    );
    expect(withCurrent.map((link) => link.textContent)).toEqual(["Workflow0"]);
  });

  it("keeps quality sidebar scoped to the quality route when tabs are selected", () => {
    renderAt("/quality?tab=compliance");
    expect(screen.getByRole("link", { name: /^quality$/i })).toHaveAttribute("aria-current", "page");
    ["Security", "Compliance", "Gap", "Impact", "Sync"].forEach((label) => {
      expect(screen.queryByRole("link", { name: exactLabel(label) })).toBeNull();
    });
  });

  it("does not render fallback quality values as sidebar badges", () => {
    renderAt("/");

    const quality = screen.getByRole("link", { name: exactLabel("Quality") });
    const gate = screen.getByRole("link", { name: exactLabel("Gate") });

    expect(quality.textContent).not.toContain("0.0%");
    expect(gate.textContent).not.toContain("0.0%");
  });

  it("marks nested AI engine routes active", () => {
    renderAt("/engines/muse");
    expect(screen.getByRole("link", { name: /muse/i })).toHaveAttribute("aria-current", "page");
  });

  it("renders design-document sidebar groups and badges without the old project card", () => {
    renderAt("/");
    const navigation = screen.getByRole("navigation");

    ["Core Workflow", "Analysis & Check", "AI Engines", "Management"].forEach((group) => {
      expect(screen.getByRole("button", { name: new RegExp(`collapse ${group} menu`, "i") })).toBeTruthy();
    });
    expect(navigation.querySelectorAll("[data-level='item']")).toHaveLength(V2_NAV.length);
    expect(
      navigation.querySelector("[data-sidebar-branch-group]")?.textContent,
    ).not.toContain("Dashboard");
    expect(screen.getAllByText("OFF").length).toBeGreaterThan(0);
    expect(screen.getByTestId("sidebar-brand")).toHaveTextContent("GIDOv2.0.0");
    expect(screen.queryByText("AI-Native Development Platform")).not.toBeInTheDocument();
    expect(screen.queryByText("Production")).not.toBeInTheDocument();
    expect(screen.queryByText(/GIDO\s+dev/i)).not.toBeInTheDocument();
    expect(screen.queryByRole("link", { name: /new project/i })).not.toBeInTheDocument();
  });

  it("renders SVG branch paths for expanded sidebar groups", () => {
    renderAt("/");
    const navigation = screen.getByRole("navigation");

    const branchLines = navigation.querySelectorAll("[data-sidebar-branch-line]");
    expect(branchLines).toHaveLength(4);
    expect(navigation.querySelectorAll("[data-sidebar-branch-path]")).toHaveLength(BRANCHED_NAV_COUNT);
    expect(navigation.querySelectorAll("[data-sidebar-branch-trunk]")).toHaveLength(4);
    expect(branchLines[0]).toHaveAttribute("viewBox", "0 0 16 134");
    expect(branchLines[0].querySelector("[data-sidebar-branch-trunk]")).toHaveAttribute(
      "d",
      "M 3 11 V 113",
    );
    expect(branchLines[0].querySelectorAll("[data-sidebar-branch-path]")[1]).toHaveAttribute(
      "d",
      "M 3 45 Q 3 50 8 50 H 13",
    );
  });

  it("collapses and expands a sidebar menu group", () => {
    renderAt("/");

    expect(screen.getByRole("link", { name: exactLabel("Spec") })).toBeTruthy();

    const coreToggle = screen.getByRole("button", { name: /collapse core workflow menu/i });
    expect(coreToggle).toHaveAttribute("aria-expanded", "true");

    fireEvent.click(coreToggle);

    expect(screen.queryByRole("link", { name: exactLabel("Spec") })).toBeNull();
    expect(screen.getByRole("button", { name: /expand core workflow menu/i })).toHaveAttribute(
      "aria-expanded",
      "false",
    );

    fireEvent.click(screen.getByRole("button", { name: /expand core workflow menu/i }));

    expect(screen.getByRole("link", { name: exactLabel("Spec") })).toBeTruthy();
  });

  it("renders icons before primary sidebar items", () => {
    renderAt("/");

    ["Dashboard", "Workflow", "Quality", "Sponte", "Projects"].forEach((label) => {
      const link = screen.getByRole("link", { name: exactLabel(label) });
      expect(link.querySelector("svg")).toBeTruthy();
    });
  });

  it("uses lucide-react-motion for every sidebar navigation and chrome icon", () => {
    const { container } = render(
      <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
        <MemoryRouter initialEntries={["/"]}>
          <SpecFocusProvider>
            <Routes>
              <Route path="*" element={<Sidebar onCollapsedChange={() => undefined} />} />
            </Routes>
          </SpecFocusProvider>
        </MemoryRouter>
      </QueryClientProvider>,
    );

    for (const { label } of V2_NAV) {
      const link = screen.getByRole("link", { name: exactLabel(label) });
      expect(link).toHaveAttribute(PARENT_HOVER_ATTR, "");
      expect(link.querySelector("svg[data-motion-state]")).toBeTruthy();
    }

    const navIconColors = V2_NAV.map(({ label }) => {
      const icon = screen
        .getByRole("link", { name: exactLabel(label) })
        .querySelector("svg[data-motion-state]");
      return icon?.getAttribute("style") ?? "";
    });
    expect(navIconColors.every((style) => style.includes("color-mix"))).toBe(true);
    expect(new Set(navIconColors).size).toBeGreaterThanOrEqual(5);

    ["Core Workflow", "Analysis & Check", "AI Engines", "Management"].forEach((group) => {
      const button = screen.getByRole("button", { name: new RegExp(`collapse ${group} menu`, "i") });
      expect(button).toHaveAttribute(PARENT_HOVER_ATTR, "");
      expect(button.querySelector("svg[data-motion-state]")).toBeTruthy();
      expect(button.querySelector("svg[data-motion-state]")?.getAttribute("style")).toContain("color-mix");
    });

    const toggle = screen.getByTestId("left-sidebar-toggle");
    expect(toggle).toHaveAttribute(PARENT_HOVER_ATTR, "");
    expect(toggle.querySelector("svg[data-motion-state]")).toBeTruthy();
    expect(toggle.querySelector("svg[data-motion-state]")?.getAttribute("style")).toContain("color-mix");
    expect(container.querySelectorAll("svg[data-motion-state]")).toHaveLength(V2_NAV.length + 5);
  });

  it("supports collapsed icon-only navigation", () => {
    render(
      <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
        <MemoryRouter initialEntries={["/workflow/analyze-gap"]}>
          <SpecFocusProvider>
            <Routes>
              <Route path="*" element={<Sidebar collapsed />} />
            </Routes>
          </SpecFocusProvider>
        </MemoryRouter>
      </QueryClientProvider>,
    );

    const aside = screen.getByRole("navigation").closest("aside");
    expect(aside).toHaveAttribute("data-state", "collapsed");
    expect(aside?.getAttribute("style")).toContain("4.5rem");

    const workflow = screen.getByRole("link", { name: exactLabel("Workflow") });
    expect(workflow.querySelector("svg")).toBeTruthy();
    expect(workflow.querySelector("span")).toHaveClass("sr-only");
    expect(workflow).toHaveAttribute("title", "Workflow");
    expect(screen.queryByText("Core Workflow")).toBeNull();
    expect(screen.queryByText("PROD")).toBeNull();
  });

  it("calls collapsed state callback from the desktop toggle", () => {
    let nextState = false;
    render(
      <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
        <MemoryRouter initialEntries={["/"]}>
          <SpecFocusProvider>
            <Routes>
              <Route
                path="*"
                element={
                  <Sidebar
                    collapsed={false}
                    onCollapsedChange={(collapsed) => {
                      nextState = collapsed;
                    }}
                  />
                }
              />
            </Routes>
          </SpecFocusProvider>
        </MemoryRouter>
      </QueryClientProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: /collapse sidebar/i }));
    expect(nextState).toBe(true);
    expect(screen.getByTestId("left-sidebar-toggle")).toHaveClass("top-1/2");
    expect(screen.getByTestId("left-sidebar-toggle")).toHaveClass("rounded-full");
    expect(screen.getByTestId("left-sidebar-toggle")).toHaveClass("opacity-0");
    expect(screen.getByTestId("left-sidebar-toggle")).toHaveClass("group-hover/sidebar:opacity-100");
  });

  it("marks selected engine item active", () => {
    renderAt("/engines/muse");
    const activeChild = screen.getByRole("link", { name: /muse/i });

    expect(activeChild).toHaveAttribute("data-level", "item");
    expect(activeChild).toHaveAttribute("data-state", "active");
    expect(activeChild).toHaveClass("rounded-lg");
    expect(activeChild).toHaveClass("sidebar-nav-link");
  });

  it("keeps active state scoped to selected sidebar item", () => {
    renderAt("/quality?tab=security");
    expect(screen.getByRole("link", { name: /^quality$/i })).toHaveAttribute(
      "aria-current",
      "page",
    );
    expect(screen.queryByRole("link", { name: /^security$/i })).toBeNull();
  });

  it("does not render any v1 page links", () => {
    renderAt("/");
    const hrefs = screen.getAllByRole("link").map((link) => link.getAttribute("href"));
    V1_GONE.forEach((v1) => {
      expect(hrefs).not.toContain(v1);
    });
  });

  it("uses sidebar design tokens from component layer", () => {
    renderAt("/");
    const aside = screen.getByRole("navigation").closest("aside");
    expect(aside).toBeTruthy();
    const style = getComputedStyle(aside!);
    // 최소 1개 이상 sidebar 토큰이 적용됐는지 확인
    expect(style.getPropertyValue("background-color")).toBeTruthy();
  });

  it("calls onNavigate callback on link click", async () => {
    let called = false;
    render(
      <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
        <MemoryRouter initialEntries={["/"]}>
          <SpecFocusProvider>
            <Routes>
              <Route path="*" element={<Sidebar onNavigate={() => { called = true; }} />} />
            </Routes>
          </SpecFocusProvider>
        </MemoryRouter>
      </QueryClientProvider>,
    );
    const link = screen.getByRole("link", { name: /^workflow$/i });
    link.click();
    expect(called).toBe(true);
  });

  it("preserves the focused spec in sidebar menu links", () => {
    renderAt("/workflow?spec=pay");

    expect(screen.getByRole("link", { name: exactLabel("Quality") })).toHaveAttribute("href", "/quality?spec=pay");
    expect(screen.getByRole("link", { name: exactLabel("Code") })).toHaveAttribute("href", "/workflow/code-create?spec=pay");
    expect(screen.getByRole("link", { name: exactLabel("System Status") })).toHaveAttribute(
      "href",
      "/settings?panel=system&spec=pay",
    );
  });
});

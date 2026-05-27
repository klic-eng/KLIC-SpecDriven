import React from "react";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";
import { DesignSystemPanel } from "./DesignSystemPanel";
import { IaPanel } from "./IaPanel";
import { IssuesPanel } from "./IssuesPanel";
import { OverviewPanel } from "./OverviewPanel";
import { PrototypesPanel } from "./PrototypesPanel";
import { ReportPanel } from "./ReportPanel";
import { ResponsivePanel } from "./ResponsivePanel";
import { ScreensPanel } from "./ScreensPanel";
import { UsabilityPanel } from "./UsabilityPanel";
import { WcagPanel } from "./WcagPanel";

const mockStatus = {
  selected_spec: "G-SPEC-AUTH-001",
  version: "v2.1.0",
  stage: "screen-analysis",
  steps: [
    { id: "select", label: "스펙 선택", status: "complete" },
    { id: "screens", label: "화면 구조 분석", status: "running" },
  ],
};

const mockHooks = vi.hoisted(() => ({
  useWebAnalysisStatus: vi.fn(() => ({ data: mockStatus, isLoading: false, isError: false })),
  useWebAnalysisIa: vi.fn(() => ({
    data: { tree: { name: "Root", children: [{ name: "Dashboard" }] }, depth: 2, page_count: 5 },
    isLoading: false,
    isError: false,
  })),
  useWebAnalysisScreens: vi.fn(() => ({
    data: { screens: [{ id: "SCR-001", name: "로그인", type: "Page", priority: "high", wcag_score: 92, status: "pass" }] },
    isLoading: false,
    isError: false,
  })),
  useWebAnalysisWcag: vi.fn(() => ({
    data: { total: 10, passed: 7, partial: 2, failed: 1, levels: { A: { passed: 3, partial: 1, failed: 0 }, AA: { passed: 4, partial: 1, failed: 1 } } },
    isLoading: false,
    isError: false,
  })),
  useWebAnalysisDesignSystem: vi.fn(() => ({
    data: { consistency_score: 86, checks: [{ name: "색상 토큰", score: 90, status: "pass" }] },
    isLoading: false,
    isError: false,
  })),
  useWebAnalysisUsability: vi.fn(() => ({
    data: { scores: { visibility: 82, consistency: 88 } },
    isLoading: false,
    isError: false,
  })),
  useWebAnalysisResponsive: vi.fn(() => ({
    data: { desktop: { width: 1440, status: "pass" }, tablet: { width: 768, status: "pass" }, mobile: { width: 390, status: "warning" } },
    isLoading: false,
    isError: false,
  })),
  useWebAnalysisIssues: vi.fn(() => ({
    data: { issues: [{ id: "A11Y-1", severity: "critical", title: "대체 텍스트 누락", count: 3 }] },
    isLoading: false,
    isError: false,
  })),
}));

vi.mock("@/hooks/useWebAnalysis", () => mockHooks);

function renderPanel(ui: React.ReactElement) {
  return render(<MemoryRouter>{ui}</MemoryRouter>);
}

describe("WebAnalysis panels", () => {
  it("renders overview status and steps", () => {
    renderPanel(<OverviewPanel />);
    expect(screen.getByText("G-SPEC-AUTH-001")).toBeInTheDocument();
    expect(screen.getByText(/화면 구조 분석/)).toBeInTheDocument();
  });

  it("renders IA tree", () => {
    renderPanel(<IaPanel />);
    expect(screen.getAllByText("Root").length).toBeGreaterThan(0);
    expect(screen.getByText("Dashboard")).toBeInTheDocument();
  });

  it("renders screens table", () => {
    renderPanel(<ScreensPanel />);
    expect(screen.getByText("로그인")).toBeInTheDocument();
    expect(screen.getByText("92.0%")).toBeInTheDocument();
  });

  it("renders WCAG summary", () => {
    renderPanel(<WcagPanel />);
    expect(screen.getByText("전체 항목")).toBeInTheDocument();
    expect(screen.getByText("AA")).toBeInTheDocument();
  });

  it("renders design system checks", () => {
    renderPanel(<DesignSystemPanel />);
    expect(screen.getByText("일관성 점수")).toBeInTheDocument();
    expect(screen.getByText("색상 토큰")).toBeInTheDocument();
  });

  it("renders usability scores", () => {
    renderPanel(<UsabilityPanel />);
    expect(screen.getByText("사용성 평가")).toBeInTheDocument();
    expect(screen.getByText("가시성")).toBeInTheDocument();
  });

  it("renders issues sorted table", () => {
    renderPanel(<IssuesPanel />);
    expect(screen.getByText("대체 텍스트 누락")).toBeInTheDocument();
  });

  it("renders responsive breakpoints", () => {
    renderPanel(<ResponsivePanel />);
    expect(screen.getAllByText("Desktop")[0]).toBeInTheDocument();
    expect(screen.getByText("390px")).toBeInTheDocument();
  });

  it("links prototypes to FDE", () => {
    renderPanel(<PrototypesPanel />);
    expect(screen.getByRole("link", { name: "FDE로 이동" })).toHaveAttribute("href", "/engines/fde");
  });

  it("composes the report from status, wcag, and usability data", () => {
    renderPanel(<ReportPanel />);
    expect(screen.getByText("요약 리포트")).toBeInTheDocument();
    expect(screen.getByText("70.0%")).toBeInTheDocument();
  });
});

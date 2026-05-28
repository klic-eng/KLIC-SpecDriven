import { Routes, Route, Navigate, useLocation } from "react-router-dom";

import { V1_TO_V2 } from "@/redirects";
import Overview from "@/pages/Overview";
import SpecManagement from "@/pages/SpecManagement";
import Workflow from "@/pages/Workflow";
import QualityCompliance from "@/pages/QualityCompliance";
import AiEngines from "@/pages/AiEngines";
import Projects from "@/pages/Projects";
import WebAnalysis from "@/pages/WebAnalysis";
import CopulaGraph from "@/pages/CopulaGraph";
import SettingsPage from "@/pages/Settings";
import { Search as SearchPage } from "@/pages/Search";

/**
 * 5뷰 라우터 — gido-ux-refactor Phase 1
 *
 * fulfills:
 *   - G-SFR-IA-001 (5뷰 최상위 IA)
 *   - G-SFR-IA-002 (V1 28개 페이지 흡수)
 *   - G-SFR-MIG-002 (SPA 내부 <Navigate replace> 308 등가)
 *   - G-UIR-WF-003 (/workflow/:stage 드릴다운)
 *   - G-UIR-PROJ-001 (/projects/:id 진입)
 *
 * 핵심 책임: 라우팅만. 레이아웃/헤더/사이드바는 별도 컴포넌트.
 * K-INV-002 (책임 분리) 준수.
 */

/** v1 정적 경로 → v2 리다이렉트 (쿼리스트링 보존). */
function V1Redirect({ to }: { to: string }) {
  const location = useLocation();
  return <Navigate to={`${to}${location.search}`} replace />;
}

export function AppRouter() {
  const redirectRules = V1_TO_V2.filter((rule) => rule.from !== "/search");

  return (
    <Routes>
      {/* 5뷰 최상위 (G-SFR-IA-001) */}
      <Route path="/" element={<Overview />} errorElement={<ErrorBoundary />}/>
      <Route path="/dashboard" element={<Overview />} errorElement={<ErrorBoundary />}/>
      <Route path="/specs" element={<SpecManagement />} errorElement={<ErrorBoundary />}/>
      <Route path="/specs/:id" element={<SpecManagement />} errorElement={<ErrorBoundary />}/>
      <Route path="/workflow" element={<Workflow />} errorElement={<ErrorBoundary />}/>
      <Route path="/workflow/:stage" element={<Workflow />} errorElement={<ErrorBoundary />}/>
      <Route path="/analyze" element={<WebAnalysis />} errorElement={<ErrorBoundary />}/>
      <Route path="/web-analysis" element={<WebAnalysis />} errorElement={<ErrorBoundary />}/>
      <Route path="/quality" element={<QualityCompliance />} errorElement={<ErrorBoundary />}/>
      <Route path="/engines" element={<AiEngines />} errorElement={<ErrorBoundary />}/>
      <Route path="/engines/copula" element={<CopulaGraph />} errorElement={<ErrorBoundary />}/>
      <Route path="/engines/:engine" element={<AiEngines />} errorElement={<ErrorBoundary />}/>
      <Route path="/copula" element={<CopulaGraph />} errorElement={<ErrorBoundary />}/>
      <Route path="/projects" element={<Projects />} errorElement={<ErrorBoundary />}/>
      <Route path="/projects/:id" element={<Projects />} errorElement={<ErrorBoundary />}/>
      <Route path="/projects/:id/:tab" element={<Projects />} errorElement={<ErrorBoundary />}/>
      <Route path="/settings" element={<SettingsPage />} errorElement={<ErrorBoundary />}/>
      <Route path="/search" element={<SearchPage />} errorElement={<ErrorBoundary />}/>

      {/* V1 정적 경로 리다이렉트 (Navigate replace = 308 등가) */}
      {redirectRules.filter((r) => !r.from.includes(":")).map((rule) => (
        <Route
          key={rule.from}
          path={rule.from}
          element={<V1Redirect to={rule.to} />}
        />
      ))}

      {/* V1 동적 경로 리다이렉트 (per-rule with dynamic params) */}
      {redirectRules.filter((r) => r.from.includes(":")).map((rule) => (
        <Route
          key={rule.from}
          path={rule.from}
          element={<DynamicV1Redirect rule={rule} />}
        />
      ))}

      {/* Catch-all 404 */}
      <Route path="*" element={<NotFound />} />
    </Routes>
  );
}

function ErrorBoundary() {
  return (
    <div data-testid="error-boundary" className="p-6 text-center" style={{ color: "var(--status-danger)" }}>
      <h2 className="text-xl font-semibold">오류가 발생했습니다</h2>
      <p className="text-sm mt-2" style={{ color: "var(--text-muted)" }}>
        예기치 않은 오류가 발생했습니다. 다시 시도해 주세요.
      </p>
    </div>
  );
}

function NotFound() {
  return (
    <div data-testid="not-found" className="p-6 text-center" style={{ color: "var(--text-primary)" }}>
      <h1 className="text-2xl font-semibold">404 — 페이지를 찾을 수 없습니다</h1>
      <p className="text-sm mt-2" style={{ color: "var(--text-muted)" }}>
        요청하신 페이지가 존재하지 않습니다.
      </p>
    </div>
  );
}

/** 동적 세그먼트 보존 리다이렉트. */
function DynamicV1Redirect({
  rule,
}: {
  rule: { from: string; to: string };
}) {
  const location = useLocation();
  // 동적 세그먼트를 직접 추출 — 패턴/실제 경로 동일 위치 토큰 비교
  const patternTokens = rule.from.split("/");
  const actualTokens = location.pathname.split("/");
  const params: Record<string, string> = {};
  patternTokens.forEach((tok, i) => {
    if (tok.startsWith(":")) {
      params[tok.slice(1)] = actualTokens[i] ?? "";
    }
  });

  const target = rule.to.replace(/:([a-zA-Z_][a-zA-Z0-9_]*)/g, (_m, name: string) =>
    params[name] !== undefined ? params[name] : `:${name}`
  );

  return <Navigate to={`${target}${location.search}`} replace />;
}

/**
 * V1 → V2 라우트 리다이렉트 — gido-ux-refactor Phase 1
 *
 * fulfills:
 *   - G-SFR-IA-002 (28개 v1 페이지 흡수 매핑)
 *   - G-SFR-IA-003 (라우트 매핑 표 정규소스)
 *   - G-SFR-MIG-002 (SPA 내부 <Navigate replace>로 한정)
 *
 * 정규소스: docs/route-migration.md §4
 * 동적 세그먼트는 react-router path 표기(`:id`)를 따른다.
 * 본 모듈을 수정할 때는 반드시 route-migration.md를 함께 갱신해야 한다.
 */

export interface RedirectRule {
  /** react-router path pattern (e.g. /specs/:id) */
  from: string;
  /** target with same segment names; query string optional */
  to: string;
}

export const V1_TO_V2: RedirectRule[] = [
  // Spec → Workflow / Project
  // 순서 주의: specific 경로(/steering)가 generic 경로(/:phase)보다 먼저 와야 한다.
  { from: "/specs", to: "/workflow?stage=spec" },
  { from: "/specs/:id/steering", to: "/projects/:id/steering" },
  { from: "/specs/:id/:phase", to: "/projects/:id?phase=:phase" },
  { from: "/specs/:id", to: "/projects/:id" },

  // Compliance / Quality
  { from: "/constitution", to: "/quality?tab=compliance" },
  { from: "/compliance", to: "/quality?tab=compliance" },
  { from: "/sync", to: "/quality?tab=sync-status" },
  { from: "/impact", to: "/quality?tab=impact" },

  // Workflow sub-routes
  { from: "/code-review", to: "/workflow?stage=code-review" },
  { from: "/security-audit", to: "/workflow?stage=security-audit" },
  { from: "/quality-gate", to: "/workflow/gate-check" },

  // Search
  { from: "/search", to: "/projects" },

  // Diff / Impact (per-project)
  { from: "/diff/:id", to: "/projects/:id/diff" },
  { from: "/impact/:id", to: "/projects/:id/impact" },
  { from: "/impact/:id/:phase", to: "/projects/:id/impact?phase=:phase" },

  // AI Engines
  { from: "/amen", to: "/engines/muse" },
  { from: "/fde", to: "/engines/fde" },
  { from: "/muse", to: "/engines/muse" },
  { from: "/muse/patterns", to: "/engines/muse?tab=patterns" },
  { from: "/muse/instincts", to: "/engines/muse?tab=instincts" },
  { from: "/muse/search", to: "/engines/muse?tab=search" },
  { from: "/muse/memory", to: "/engines/muse?tab=memory" },
  { from: "/copula", to: "/engines/copula" },

  // Misc → Projects
  { from: "/context", to: "/projects" },
  { from: "/guide", to: "/projects?tab=guide" },
];

const PARAM_RE = /:([a-zA-Z_][a-zA-Z0-9_]*)/g;

interface CompiledRule {
  rule: RedirectRule;
  matcher: RegExp;
  paramNames: string[];
}

const compiled: CompiledRule[] = V1_TO_V2.map((rule) => {
  const paramNames: string[] = [];
  const escaped = rule.from
    .replace(/[.+*?^${}()|[\]\\]/g, "\\$&")
    .replace(/:([a-zA-Z_][a-zA-Z0-9_]*)/g, (_m, name: string) => {
      paramNames.push(name);
      return "([^/?#]+)";
    });
  return {
    rule,
    matcher: new RegExp(`^${escaped}$`),
    paramNames,
  };
});

/**
 * v1 경로(쿼리 제외)에 매칭되는 v2 경로를 반환한다.
 * 매칭 없으면 null.
 */
export function resolveRedirect(v1Path: string): string | null {
  for (const { rule, matcher, paramNames } of compiled) {
    const match = matcher.exec(v1Path);
    if (!match) continue;

    const params: Record<string, string> = {};
    paramNames.forEach((name, i) => {
      params[name] = match[i + 1];
    });

    return rule.to.replace(PARAM_RE, (_full, name: string) =>
      params[name] !== undefined ? params[name] : `:${name}`
    );
  }
  return null;
}

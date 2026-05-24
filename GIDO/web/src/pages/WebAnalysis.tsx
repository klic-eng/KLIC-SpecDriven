import { useMemo } from "react";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { CircularProgress } from "@/components/charts/CircularProgress";
import { DonutChart } from "@/components/charts/DonutChart";
import { BarChart } from "@/components/charts/BarChart";
import { DataTable, type Column } from "@/components/data-table/DataTable";
import { useQualityDashboard } from "@/hooks/useQualityDashboard";
import { useSpecs } from "@/hooks/useSpecs";
import { useGap } from "@/hooks/useGap";
import { useSync } from "@/hooks/useSync";

interface ScreenRow extends Record<string, unknown> {
  id: string;
  name: string;
  type: string;
  priority: string;
  wcag: number;
  status: string;
}

const SCREEN_COLUMNS: Column<ScreenRow>[] = [
  { key: "id", label: "ID", sortable: true },
  { key: "name", label: "화면명", sortable: true },
  { key: "type", label: "유형", sortable: true },
  { key: "priority", label: "우선순위" },
  { key: "wcag", label: "WCAG 점수", sortable: true },
  { key: "status", label: "상태" },
];

const STEPS = [
  { label: "스펙 선택", status: "완료" },
  { label: "요구사항 매핑", status: "완료" },
  { label: "화면 구조 분석", status: "진행 중" },
  { label: "WCAG 검사", status: "대기" },
  { label: "디자인 평가", status: "대기" },
  { label: "리포트 생성", status: "대기" },
];

const TABS = [
  "개요",
  "정보 구조(IA)",
  "화면 목록",
  "WCAG 2.2",
  "디자인 시스템",
  "사용성 평가",
  "접근성 이슈",
  "컴포넌트 분석",
  "프로토타입",
  "리포트",
];

export default function WebAnalysis() {
  const { data: quality } = useQualityDashboard();
  const { data: specs } = useSpecs();
  const { data: gap } = useGap();
  const { data: sync } = useSync();
  const selected = specs?.specs?.[0];
  const screenCount = Math.max(Math.min(specs?.specs?.length ?? 0, 24), 1);
  const mappedRequirements = selected?.requirements.total ?? quality.total_requirements;
  const overallScore = Math.round((quality.quality_score + quality.compliance_rate + quality.pass_rate) / 3);

  const screens = useMemo<ScreenRow[]>(() => {
    const source = specs?.specs ?? [];
    if (source.length === 0) {
      return [
        { id: "SCR-001", name: "로그인 화면", type: "Page", priority: "높음", wcag: 92, status: "양호" },
        { id: "SCR-002", name: "대시보드", type: "Page", priority: "높음", wcag: 88, status: "양호" },
        { id: "SCR-003", name: "사용자 목록", type: "Page", priority: "중간", wcag: 76, status: "경고" },
      ];
    }
    return source.slice(0, 8).map((spec, index) => ({
      id: `SCR-${String(index + 1).padStart(3, "0")}`,
      name: spec.title,
      type: index % 3 === 0 ? "Modal" : "Page",
      priority: spec.priority === "high" || spec.priority === "critical" ? "높음" : "중간",
      wcag: Math.round(spec.quality_score),
      status: spec.quality_score >= 80 ? "양호" : spec.quality_score >= 65 ? "경고" : "심각",
    }));
  }, [specs]);

  const wcagData = [
    { name: "준수", value: quality.covered_requirements, color: "var(--brand-primary)" },
    { name: "부분 준수", value: Math.max(quality.total_requirements - quality.covered_requirements, 0), color: "var(--status-warning)" },
    { name: "미준수", value: gap?.summary?.missing ?? 0, color: "var(--status-danger)" },
    { name: "해당 없음", value: sync?.orphans?.length ?? 0, color: "var(--text-muted)" },
  ];

  const levelData = [
    { level: "A", pass: 34, partial: 8, fail: 8 },
    { level: "AA", pass: 68, partial: 23, fail: 10 },
    { level: "AAA", pass: 40, partial: 10, fail: 4 },
  ];

  const contrastData = [
    { name: "AA 이상", value: 98, color: "var(--brand-primary)" },
    { name: "AA 미만", value: 38, color: "var(--status-warning)" },
    { name: "A 미만", value: 20, color: "var(--status-danger)" },
  ];

  const topIssues = [
    ["대체 텍스트 누락", "이미지 및 아이콘 12개", "심각"],
    ["색상 대비 부족", "텍스트 대비 8개", "심각"],
    ["키보드 포커스 표시 없음", "포커스 스타일 6개", "경고"],
    ["레이블 연결 오류", "폼 요소 5개", "경고"],
    ["ARIA 속성 누락", "컴포넌트 7개", "경고"],
  ];

  const usability = [
    ["가시성", 82],
    ["일관성", 85],
    ["사용자 제어", 78],
    ["오류 방지", 80],
    ["인지 부하", 75],
    ["유연성", 83],
    ["심미성", 88],
    ["도움말", 70],
  ];

  return (
    <div data-testid="view-root" data-view="web-analysis" className="p-6 space-y-5 overflow-y-auto">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>웹 분석 (Web Analysis)</h1>
          <p className="text-sm mt-1" style={{ color: "var(--text-muted)" }}>스펙을 기반으로 웹/모바일 사용자 경험, 접근성, 디자인 시스템, 정보 구조를 종합 분석합니다.</p>
        </div>
        <div className="flex gap-2">
          {["분석 히스토리", "분석 템플릿", "자동 분석 설정", "+ 새 웹 분석"].map((label) => (
            <button key={label} className="px-3 py-2 rounded border text-xs" style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}>
              {label}
            </button>
          ))}
        </div>
      </div>

      <section className="rounded-lg border p-4" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
        <div className="grid grid-cols-2 xl:grid-cols-6 gap-3">
          {STEPS.map((step, index) => (
            <div key={step.label} className="flex items-center gap-3">
              <span className="w-8 h-8 rounded-full flex items-center justify-center text-xs font-semibold" style={{
                color: "var(--text-primary)",
                backgroundColor: step.status === "완료" ? "var(--status-success)" : step.status === "진행 중" ? "var(--brand-primary)" : "var(--bg-inset)",
              }}>{index + 1}</span>
              <div>
                <div className="text-xs font-semibold" style={{ color: "var(--text-primary)" }}>{step.label}</div>
                <div className="text-xs" style={{ color: "var(--text-muted)" }}>{step.status}</div>
              </div>
            </div>
          ))}
        </div>
      </section>

      <section className="rounded-lg border px-4 py-3 grid grid-cols-2 lg:grid-cols-5 gap-3 text-xs" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)", color: "var(--text-secondary)" }}>
        <div>선택된 스펙: <strong style={{ color: "var(--text-primary)" }}>{selected?.id ?? "G-SPEC-AUTH-001"}</strong></div>
        <div>버전: <strong style={{ color: "var(--text-primary)" }}>v2.1.0</strong></div>
        <div>마지막 업데이트: <strong style={{ color: "var(--text-primary)" }}>{selected?.updated_at ?? "-"}</strong></div>
        <div>매핑된 요구사항: <strong style={{ color: "var(--text-primary)" }}>{mappedRequirements}개</strong></div>
        <div>예상 화면 수: <strong style={{ color: "var(--text-primary)" }}>{screenCount}개</strong></div>
      </section>

      <nav className="flex gap-2 overflow-x-auto" aria-label="Web analysis tabs">
        {TABS.map((tab, index) => (
          <button key={tab} className="px-3 py-2 rounded text-xs whitespace-nowrap" style={{
            backgroundColor: index === 0 ? "var(--brand-primary)" : "var(--bg-surface)",
            color: "var(--text-primary)",
            border: "1px solid var(--border-default)",
          }}>{tab}</button>
        ))}
      </nav>

      <section className="grid grid-cols-2 xl:grid-cols-4 gap-3">
        <KpiCard label="심각 이슈" value={String(topIssues.filter((i) => i[2] === "심각").length)} icon="AlertTriangle" />
        <KpiCard label="경고" value={String(topIssues.filter((i) => i[2] === "경고").length)} icon="ShieldAlert" />
        <KpiCard label="개선 제안" value={String(Math.max(quality.total_requirements - quality.covered_requirements, 0))} icon="Lightbulb" />
        <KpiCard label="통과 항목" value={String(quality.covered_requirements)} icon="CheckCircle" />
      </section>

      <section className="grid grid-cols-1 xl:grid-cols-4 gap-4">
        <div className="rounded-lg border p-4" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
          <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>분석 요약</h2>
          <CircularProgress value={overallScore} label="종합 점수" size={150} />
          <div className="mt-4 space-y-2 text-xs">
            {[
              ["WCAG 2.2 준수율", quality.compliance_rate],
              ["사용성 점수", quality.efficiency],
              ["디자인 일관성", quality.quality_score],
              ["정보 구조 효율", quality.pass_rate],
              ["성능 접근성", quality.on_time_delivery],
            ].map(([label, value]) => (
              <div key={String(label)} className="flex items-center gap-2">
                <span className="w-28" style={{ color: "var(--text-muted)" }}>{label}</span>
                <div className="h-1.5 flex-1 rounded" style={{ backgroundColor: "var(--bg-inset)" }}>
                  <div className="h-full rounded" style={{ width: `${Number(value)}%`, backgroundColor: "var(--brand-primary)" }} />
                </div>
                <span style={{ color: "var(--text-primary)" }}>{Number(value).toFixed(1)}%</span>
              </div>
            ))}
          </div>
        </div>

        <DonutChart data={wcagData} title="WCAG 2.2 준수 현황" height={260} />
        <BarChart
          data={levelData}
          xAxisKey="level"
          bars={[
            { dataKey: "pass", color: "var(--status-success)", name: "준수" },
            { dataKey: "partial", color: "var(--status-warning)", name: "부분 준수" },
            { dataKey: "fail", color: "var(--status-danger)", name: "미준수" },
          ]}
          title="준수 수준 분포"
          height={260}
        />

        <div className="rounded-lg border p-4" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
          <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>주요 접근성 이슈</h2>
          <ul className="space-y-2 text-xs">
            {topIssues.map(([title, detail, severity]) => (
              <li key={title} className="flex items-center justify-between gap-3 rounded border p-2" style={{ borderColor: "var(--border-default)" }}>
                <span><strong style={{ color: "var(--text-primary)" }}>{title}</strong><br /><span style={{ color: "var(--text-muted)" }}>{detail}</span></span>
                <span style={{ color: severity === "심각" ? "var(--status-danger)" : "var(--status-warning)" }}>{severity}</span>
              </li>
            ))}
          </ul>
        </div>
      </section>

      <section className="grid grid-cols-1 xl:grid-cols-3 gap-4">
        <div className="rounded-lg border p-4" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
          <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>정보 구조 (Information Architecture)</h2>
          <div className="grid grid-cols-2 gap-2 text-xs">
            {["대시보드", "사용자 관리", "역할 관리", "권한 관리", "로그 관리"].map((node) => (
              <div key={node} className="rounded border p-2" style={{ borderColor: "var(--border-default)", color: "var(--text-secondary)" }}>{node}</div>
            ))}
          </div>
        </div>
        <div className="xl:col-span-2 rounded-lg border p-4" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
          <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>화면 목록</h2>
          <DataTable columns={SCREEN_COLUMNS} data={screens} pageSize={5} searchable />
        </div>
      </section>

      <section className="grid grid-cols-1 xl:grid-cols-4 gap-4">
        <DonutChart data={contrastData} title="색상 대비 분석" height={220} />
        <div className="xl:col-span-2 rounded-lg border p-4" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
          <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>사용성 평가</h2>
          <div className="grid grid-cols-2 md:grid-cols-4 gap-2">
            {usability.map(([label, value]) => (
              <div key={String(label)} className="rounded border p-3 text-center" style={{ borderColor: "var(--border-default)" }}>
                <div className="text-xs" style={{ color: "var(--text-muted)" }}>{label}</div>
                <div className="text-xl font-semibold" style={{ color: "var(--text-primary)" }}>{value}<span className="text-xs">/100</span></div>
              </div>
            ))}
          </div>
        </div>
        <div className="rounded-lg border p-4" style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}>
          <h2 className="text-sm font-semibold mb-3" style={{ color: "var(--text-primary)" }}>반응형 디자인 검토</h2>
          <table className="w-full text-xs" style={{ color: "var(--text-secondary)" }}>
            <tbody>
              {["레이아웃", "타이포그래피", "터치 영역", "네비게이션"].map((row) => (
                <tr key={row}>
                  <td className="py-1">{row}</td>
                  <td className="text-center" style={{ color: "var(--status-success)" }}>Desktop</td>
                  <td className="text-center" style={{ color: "var(--status-success)" }}>Tablet</td>
                  <td className="text-center" style={{ color: row === "네비게이션" ? "var(--status-warning)" : "var(--status-success)" }}>Mobile</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
}

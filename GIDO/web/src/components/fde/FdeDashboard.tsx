import { useState, useRef, useEffect } from "react";
import type { ComponentProps, ComponentType } from "react";
import {
  Activity,
  ArrowRight,
  Bell,
  Book,
  CheckCircle2,
  ChevronDown,
  Code,
  ExternalLink,
  FileText,
  Folder,
  Laptop,
  Layers,
  LayoutDashboard,
  Monitor,
  Palette,
  Search,
  Settings,
  Smartphone,
  Tablet,
  Terminal,
} from "lucide-react";
import { useFdePrototypes, useFdeBrief } from "@/hooks/useFde";
import { useFdeDesignTokens, useFdeExport, useFdeShare } from "@/hooks/useFde";
import { useEngineConfig } from "@/hooks/useEngineConfig";
import { useEngineLogs } from "@/hooks/useEngineLogs";
import type { EngineConfig, EngineDashboardResponse, EngineLogEntry } from "@/api/engines";
import type { FdeDesignTokensResponse, FdeExportResponse, FdeShareResponse } from "@/api/fde";
import type { FdePrototype } from "@/api/fde";
import { MarkdownRenderer } from "@/components/common/MarkdownRenderer";

interface FdeDashboardProps {
  dashboard: EngineDashboardResponse;
  statusLabel: string;
  onRefresh?: () => void;
}

type PipelineTone = "emerald" | "blue" | "slate";
type LucideIcon = ComponentType<ComponentProps<typeof Activity>>;
type ActionPanel = "settings" | "logs" | "export" | "tokens" | "share" | null;

const STYLE_COLORS = [
  { hex: "#6366F1", name: "Primary" },
  { hex: "#10B981", name: "Success" },
  { hex: "#F59E0B", name: "Warning" },
  { hex: "#EF4444", name: "Danger" },
  { hex: "#6B7280", name: "Neutral" },
  { hex: "#F8FAFC", name: "Surface" },
  { hex: "#1F2937", name: "Canvas" },
];


const COMPONENTS = [
  { label: "Button", kind: "button" },
  { label: "Card", kind: "card" },
  { label: "Input", kind: "input" },
  { label: "Select", kind: "select" },
  { label: "Modal", kind: "modal" },
  { label: "Badge", kind: "badge" },
  { label: "Alert", kind: "alert" },
];

const GATE_ROWS = [
  ["1", "Triage", "서비스 분류", "디자인 트랙/금기 확정"],
  ["1.5", "Domain Guide", "도메인 가이드", "에센스와 시연 포인트"],
  ["2", "Architect", "UX/UI 전략", "화면 구조와 킬러 디테일"],
  ["3", "Palette", "팔레트 선택", "토큰과 문서화 모드"],
  ["4", "Brief", "승인 저장", "APPROVED 마커 포함"],
] as const;

export function FdeDashboard({ dashboard, statusLabel, onRefresh }: FdeDashboardProps) {
  const { data: fdeData, refetch: refetchPrototypes, isFetching: prototypesFetching } = useFdePrototypes();
  const { data: config } = useEngineConfig();
  const { data: logsData, refetch: refetchLogs, isFetching: logsFetching } = useEngineLogs(undefined, "fde", 20);
  const [selectedName, setSelectedName] = useState<string | null>(null);
  const [selectedVariantId, setSelectedVariantId] = useState<string | null>(null);
  const [activePanel, setActivePanel] = useState<ActionPanel>(null);
  const prototypes = fdeData?.prototypes ?? [];
  const selectedPrototype = prototypes.find((proto) => proto.name === selectedName) ?? prototypes[0] ?? null;

  // Resolve effective variant: keep current if still valid, else fall back to first ready variant
  const effectiveVariantId = (() => {
    if (!selectedPrototype) return null;
    const vs = selectedPrototype.variants;
    if (selectedVariantId && vs.find((v) => v.id === selectedVariantId)) return selectedVariantId;
    return vs.find((v) => v.preview_url)?.id ?? vs[0]?.id ?? null;
  })();
  const selectedVariant = selectedPrototype?.variants.find((v) => v.id === effectiveVariantId) ?? null;

  const handleVariantSelect = (name: string, variantId: string) => {
    setSelectedName(name);
    setSelectedVariantId(variantId);
  };
  const selectedPrototypeName = selectedPrototype?.name ?? null;
  const exportQuery = useFdeExport(selectedPrototypeName);
  const tokensQuery = useFdeDesignTokens(selectedPrototypeName);
  const shareQuery = useFdeShare(selectedPrototypeName);
  const prototypeTotal = prototypes.length || metricNumber(dashboard, "프로토타입");
  const variantTotal =
    prototypes.reduce((sum, proto) => sum + proto.variant_count, 0) ||
    metricNumber(dashboard, "Variant");
  const briefTotal =
    prototypes.reduce((sum, proto) => sum + proto.brief_count, 0) ||
    metricNumber(dashboard, "Brief");
  const readyTotal =
    prototypes.reduce((sum, proto) => sum + readyVariantCount(proto), 0) ||
    metricNumber(dashboard, "Ready");
  const briefStage = stageProgress(dashboard, "Brief", briefTotal > 0 ? 100 : 35);
  const designStage = stageProgress(dashboard, "Generate", variantTotal > 0 ? 85 : 48);
  const previewStage = stageProgress(dashboard, "Preview", readyTotal > 0 ? 72 : 24);
  const overallProgress = Math.round((briefStage + designStage + previewStage) / 3);
  const gateRate = variantTotal > 0 ? Math.round((readyTotal / variantTotal) * 100) : overallProgress;

  return (
    <section
      data-testid="engine-detail-panel"
      data-testid-fde="fde-design-studio"
      data-engine="fde"
      className="min-h-full bg-[#060a13] text-slate-300"
    >
      <span data-testid="engine-dashboard-fde" className="sr-only">
        FDE design studio dashboard
      </span>

      <div className="space-y-6 p-4 sm:p-6">
        <FdeHeader
          statusLabel={statusLabel}
          lastActivity={dashboard.last_activity}
          config={config}
          logsFetching={logsFetching}
          onOpenSettings={() => setActivePanel("settings")}
          onOpenLogs={() => {
            setActivePanel("logs");
            void refetchLogs();
          }}
          onRefresh={() => {
            onRefresh?.();
            void refetchPrototypes();
          }}
        />

        <div className="overflow-x-auto pb-2">
          <div className="flex min-w-max items-center gap-3 pr-4">
            <PipelineBlock
              title="요구분석"
              desc="고객 요구사항 및 시나리오 분석"
              status={briefTotal > 0 ? "완료" : "대기"}
              progress={briefStage}
              tone="emerald"
              icon={FileText}
            />
            <ArrowRight className="h-5 w-5 flex-shrink-0 text-blue-500" />
            <PipelineBlock
              title="디자인"
              desc="고객 맞춤형 스타일링 및 시각 디자인"
              status={variantTotal > 0 ? "진행중" : "대기"}
              progress={designStage}
              tone="blue"
              icon={Palette}
            />
            <ArrowRight className="h-5 w-5 flex-shrink-0 text-slate-600" />
            <PipelineBlock
              title="미리보기"
              desc="시연용 실시간 미리보기 및 공유"
              status={readyTotal > 0 ? "준비" : "대기"}
              progress={previewStage}
              tone={readyTotal > 0 ? "emerald" : "slate"}
              icon={Monitor}
            />
          </div>
        </div>

        <div className="grid grid-cols-2 gap-4 md:grid-cols-3 xl:grid-cols-5">
          <KpiCard title="프로토타입 수" value={formatCount(prototypeTotal)} change={`${prototypes.length} workspace`} />
          <KpiCard title="Variant 수" value={formatCount(variantTotal)} change="디자인 대안" />
          <KpiCard title="BRIEF 문서" value={formatCount(briefTotal)} change="요구/의도 문서" />
          <KpiCard title="Preview Ready" value={formatCount(readyTotal)} change="index.html 포함" />
          <KpiCard title="Gate 통과율" value={`${gateRate}%`} change="검증 기준" />
        </div>

        <div className="grid min-h-[820px] grid-cols-1 gap-6 lg:grid-cols-12">
          <StyleGuidePanel
            prototypes={prototypes}
            selectedName={selectedPrototypeName}
            selectedVariantId={effectiveVariantId}
            isLoading={prototypesFetching}
            onSelect={setSelectedName}
            onVariantSelect={handleVariantSelect}
          />
          <PreviewPanel
            selectedPrototype={selectedPrototype}
            selectedVariant={selectedVariant}
            onVariantSelect={(variantId) => handleVariantSelect(selectedPrototype?.name ?? "", variantId)}
            isLoading={prototypesFetching}
            onExport={() => { setActivePanel("export"); void exportQuery.refetch(); }}
            onTokens={() => { setActivePanel("tokens"); void tokensQuery.refetch(); }}
            onComponents={() => { setActivePanel("export"); void exportQuery.refetch(); }}
            onShare={() => { setActivePanel("share"); void shareQuery.refetch(); }}
          />
        </div>

        {/* 하단 보조 행: 액션 패널 + 게이트 */}
        <div className="grid grid-cols-1 gap-6 xl:grid-cols-[minmax(0,1fr)_360px]">
          <BackendActionPanel
            activePanel={activePanel}
            config={config}
            logs={logsData.entries ?? []}
            exportData={exportQuery.data}
            tokensData={tokensQuery.data}
            shareData={shareQuery.data}
            selectedName={selectedPrototypeName}
          />
          <BrainstormGatePanel />
        </div>
      </div>
    </section>
  );
}

function FdeHeader({
  statusLabel,
  lastActivity,
  config,
  logsFetching,
  onOpenSettings,
  onOpenLogs,
  onRefresh,
}: {
  statusLabel: string;
  lastActivity: string | null;
  config: EngineConfig;
  logsFetching: boolean;
  onOpenSettings: () => void;
  onOpenLogs: () => void;
  onRefresh: () => void;
}) {
  return (
    <div className="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
      <div>
        <div className="flex flex-wrap items-center gap-3">
          <span className="sr-only">FDE 디자인 스튜디오</span>
          <h2 className="text-2xl font-bold text-white">
            AI 엔진 - FDE <span data-i18n-skip className="text-lg font-medium text-slate-400">(Frontend Design Engine)</span>
          </h2>
          <span className="inline-flex items-center gap-1.5 rounded border border-emerald-500 bg-emerald-500/20 px-2 py-0.5 text-[10px] font-bold text-emerald-400">
            <span className="h-1.5 w-1.5 rounded-full bg-emerald-400" />
            {statusLabel === "활성" ? "LIVE" : statusLabel}
          </span>
          <code className="rounded border border-blue-500/30 bg-blue-900/20 px-2 py-1 text-xs font-semibold text-blue-300">
            gido:fde:brainstorm
          </code>
        </div>
        <p className="mt-1 text-sm text-slate-400">
          UI 프로토타입 생성, 검증, 미리보기까지 한 화면에서 관리하는 프론트엔드 디자인 엔진입니다.
        </p>
      </div>

      <div className="flex flex-wrap items-center gap-3">
        <button
          onClick={onOpenSettings}
          className="inline-flex items-center gap-2 rounded-lg border border-slate-700 bg-slate-900 px-4 py-2 text-sm font-medium text-slate-200 transition-colors hover:bg-slate-800"
        >
          <Settings className="h-4 w-4" />
          FDE 설정
          <span className="hidden text-xs text-slate-500 lg:inline">{config.model}</span>
        </button>
        <button
          onClick={onOpenLogs}
          className="inline-flex items-center gap-2 rounded-lg border border-slate-700 bg-slate-900 px-4 py-2 text-sm font-medium text-slate-200 transition-colors hover:bg-slate-800"
        >
          <Terminal className={`h-4 w-4 ${logsFetching ? "animate-pulse" : ""}`} />
          엔진 로그
        </button>
        <button
          onClick={onRefresh}
          className="inline-flex items-center gap-2 rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium text-white shadow-[0_0_15px_rgba(37,99,235,0.4)] transition-colors hover:bg-blue-500"
        >
          <Activity className="h-4 w-4" />
          실시간 모니터링
        </button>
        <div className="inline-flex items-center gap-2 rounded-lg border border-slate-700 bg-slate-900 px-4 py-2 text-sm font-medium text-slate-200">
          <span className="text-slate-400">마지막 업데이트</span>
          <span>{formatDateTime(lastActivity)}</span>
          <ChevronDown className="ml-1 h-4 w-4 text-slate-500" />
        </div>
      </div>
    </div>
  );
}

function PipelineBlock({
  title,
  desc,
  status,
  progress,
  tone,
  icon: Icon,
}: {
  title: string;
  desc: string;
  status: string;
  progress: number;
  tone: PipelineTone;
  icon: LucideIcon;
}) {
  const colors = {
    emerald: {
      text: "text-emerald-400",
      bg: "bg-emerald-500",
      border: "border-emerald-500/30",
      fill: "bg-emerald-900/20",
    },
    blue: {
      text: "text-blue-400",
      bg: "bg-blue-500",
      border: "border-blue-500/50",
      fill: "bg-blue-900/20",
    },
    slate: {
      text: "text-slate-400",
      bg: "bg-slate-600",
      border: "border-slate-800",
      fill: "bg-[#111827]",
    },
  }[tone];

  return (
    <div className={`flex min-w-[220px] flex-1 flex-col rounded-xl border p-5 ${colors.border} ${colors.fill}`}>
      <div className="mb-3 flex items-start justify-between">
        <div className="flex items-center gap-2">
          <span className="rounded-lg bg-slate-800/50 p-1.5">
            <Icon className={`h-4 w-4 ${colors.text}`} />
          </span>
          <span className="font-semibold text-slate-200">{title}</span>
        </div>
      </div>
      <div className="mb-6 truncate text-xs text-slate-400">{desc}</div>
      <div className="mt-auto flex items-center gap-3">
        <span className={`min-w-[42px] text-xs font-semibold ${colors.text}`}>{status}</span>
        <div className="h-1.5 flex-1 overflow-hidden rounded-full bg-slate-800">
          <div className={`h-full ${colors.bg}`} style={{ width: `${clampPercent(progress)}%` }} />
        </div>
      </div>
    </div>
  );
}

function KpiCard({ title, value, change }: { title: string; value: string; change: string }) {
  return (
    <div className="flex min-h-[132px] flex-col justify-between rounded-xl border border-slate-800 bg-[#111827] p-5">
      <h3 className="mb-3 text-sm font-medium text-slate-400">{title}</h3>
      <div>
        <div className="mb-2 text-3xl font-bold tracking-tight text-slate-100">{value}</div>
        <div className="flex items-center gap-1.5 text-xs">
          <span className="font-medium text-emerald-400">{change}</span>
          <span className="text-slate-500">FDE</span>
        </div>
      </div>
    </div>
  );
}

const STYLE_TABS = ["프로토타입", "요구분석", "디자인", "컴포넌트", "스타일가이드"] as const;
type StyleTab = (typeof STYLE_TABS)[number];

// ─── DESIGN.md 파서 ───────────────────────────────────────────
// YAML front matter에서 hex 색상을 추출 (name + value + optional description)
function parseDesignColors(yaml: string): { name: string; value: string; desc: string }[] {
  const results: { name: string; value: string; desc: string }[] = [];
  // 패턴: <토큰명>:\n    value: "#HEX"\n    description: "..."
  const re = /^(\s{0,6})([\w-]+):\s*\n\s+value:\s*"(#[0-9A-Fa-f]{3,8})"(?:\s*\n\s+description:\s*"([^"]*)")?/gm;
  let m: RegExpExecArray | null;
  while ((m = re.exec(yaml)) !== null) {
    const indent = m[1].length;
    if (indent > 8) continue; // variants 하위 깊이 제한
    results.push({ name: m[2], value: m[3], desc: m[4] ?? "" });
  }
  return results;
}

// DESIGN.md YAML에서 모든 key: value 토큰 추출 (색상 제외)
// variants.* 섹션에서 variant별 primary 색상 추출
function parseVariantColors(yaml: string): { variant: string; primary: string; accent?: string }[] {
  const out: { variant: string; primary: string; accent?: string }[] = [];
  // variant 블록: "  a:\n    description: ..."
  const variantRe = /^ {2}([a-z]):\s*\n((?:[ \t]+.*\n?)*)/gm;
  let vm: RegExpExecArray | null;
  while ((vm = variantRe.exec(yaml)) !== null) {
    const block = vm[2];
    const primaryMatch = /primary:\s*\n\s+value:\s*"(#[0-9A-Fa-f]+)"/.exec(block);
    const accentMatch = /accent:\s*\n\s+value:\s*"(#[0-9A-Fa-f]+)"/.exec(block);
    if (primaryMatch) {
      out.push({ variant: vm[1], primary: primaryMatch[1], accent: accentMatch?.[1] });
    }
  }
  return out;
}

function StyleGuidePanel({
  prototypes,
  selectedName,
  selectedVariantId,
  isLoading,
  onSelect,
  onVariantSelect,
}: {
  prototypes: FdePrototype[];
  selectedName: string | null;
  selectedVariantId: string | null;
  isLoading: boolean;
  onSelect: (name: string) => void;
  onVariantSelect: (name: string, variantId: string) => void;
}) {
  const [activeTab, setActiveTab] = useState<StyleTab>("프로토타입");

  // 선택된 프로토타입 정보
  const selectedPrototype = prototypes.find((p) => p.name === selectedName) ?? null;
  // 최신 BRIEF 파일명 (날짜순 정렬 → 마지막)
  const latestBrief = selectedPrototype?.briefs.slice().sort().pop() ?? null;
  // BRIEF 내용 fetch
  const { data: briefData, isLoading: briefLoading } = useFdeBrief(
    selectedName ?? "",
    latestBrief ?? ""
  );
  // DESIGN.md fetch (정적 파일)
  const [designMdText, setDesignMdText] = useState<string | null>(null);
  useEffect(() => {
    // eslint-disable-next-line react-hooks/set-state-in-effect
    if (!selectedName) { setDesignMdText(null); return; }
    const url = `/.gido/prototypes/${encodeURIComponent(selectedName)}/DESIGN.md`;
    fetch(url)
      .then((r) => (r.ok ? r.text() : null))
      .then((text) => setDesignMdText(text))
      .catch(() => setDesignMdText(null));
  }, [selectedName]);

  // DESIGN.md 파싱 — ^variants:$ (라인 단위)로 분리해야 meta.variants 오판 방지
  const yamlSection = designMdText?.split(/^---\s*$/m)[1] ?? "";
  const variantsSplitIdx = yamlSection.search(/^variants:\s*$/m);
  const sharedYaml = variantsSplitIdx >= 0 ? yamlSection.slice(0, variantsSplitIdx) : yamlSection;
  const variantSection = variantsSplitIdx >= 0 ? yamlSection.slice(variantsSplitIdx) : "";
  const sharedColors = parseDesignColors(sharedYaml);
  const variantColors = parseVariantColors(variantSection);

  // BRIEF 요약 파싱
  const briefSummary = (() => {
    if (!briefData?.content) return null;
    const c = briefData.content;
    const essence = /##\s*서비스 에센스\s*\n>\s*(.+)/m.exec(c)?.[1]?.trim() ?? "";
    const track = /##?\s*적용 트랙:?\s*(.+)/m.exec(c)?.[1]?.trim() ?? "";
    const variant = /Variant\s+([A-Ca-c])/i.exec(c)?.[1]?.toUpperCase() ?? "";
    const docsMode = /문서화 모드:\s*(\S+)/m.exec(c)?.[1]?.trim() ?? "";
    const screenRows = [...c.matchAll(/\|\s*\d+\s*\|\s*`(\w[\w-]*)`\s*\|\s*(.+?)\s*\|/g)];
    const screens = screenRows.map(m => ({ id: m[1], name: m[2] })).slice(0, 8);
    const features = [...c.matchAll(/^\d+\.\s+(.+)/gm)].map(m => m[1].trim()).slice(0, 6);
    return { essence, track, variant, docsMode, screens, features };
  })();

  const [showBriefModal, setShowBriefModal] = useState(false);

  return (
    <div className="flex flex-col overflow-hidden rounded-xl border border-slate-800 bg-[#111827] lg:col-span-5 xl:col-span-4">
      <div className="flex flex-shrink-0 overflow-x-auto border-b border-slate-800 bg-[#0B1121] px-2">
        {STYLE_TABS.map((tab) => (
          <button
            key={tab}
            onClick={() => setActiveTab(tab)}
            className={`whitespace-nowrap px-5 py-4 text-sm font-medium transition-colors ${
              activeTab === tab
                ? "border-b-2 border-blue-500 text-blue-400"
                : "text-slate-400 hover:text-slate-200"
            }`}
          >
            {tab}
          </button>
        ))}
      </div>

      <div className="flex-1 overflow-y-auto">
        {activeTab === "프로토타입" && (
          <div className="min-h-0 h-full overflow-auto">
            <table className="w-full text-left text-xs">
              <thead className="sticky top-0 bg-[#0B1121] text-slate-500">
                <tr>
                  <th className="px-3 py-2.5 font-medium">프로토타입</th>
                  <th className="px-3 py-2.5 font-medium">Variant (클릭 → 미리보기)</th>
                  <th className="px-3 py-2.5 font-medium">R</th>
                  <th className="px-3 py-2.5 font-medium"></th>
                </tr>
              </thead>
              <tbody>
                {isLoading && (
                  <tr className="border-t border-slate-800">
                    <td colSpan={4} className="px-4 py-6 text-center text-slate-500">불러오는 중...</td>
                  </tr>
                )}
                {!isLoading && prototypes.length === 0 && (
                  <tr className="border-t border-slate-800">
                    <td colSpan={4} className="px-4 py-6 text-center text-slate-500">프로토타입 없음</td>
                  </tr>
                )}
                {!isLoading && prototypes.map((proto) => {
                  const ready = proto.variants.filter((v) => v.preview_url).length;
                  const readyVariant = proto.variants.find((v) => v.preview_url);
                  return (
                    <tr
                      key={proto.name}
                      className={`border-t border-slate-800 transition-colors ${selectedName === proto.name ? "bg-blue-950/30" : "hover:bg-slate-800/30"}`}
                    >
                      <td className="px-3 py-2">
                        <button
                          type="button"
                          onClick={() => onSelect(proto.name)}
                          className={`max-w-[130px] truncate text-left font-medium transition-colors ${selectedName === proto.name ? "text-blue-300" : "text-slate-100 hover:text-blue-300"}`}
                          title={proto.name}
                        >
                          {proto.name}
                        </button>
                      </td>
                      <td className="px-3 py-2">
                        <div className="flex flex-wrap gap-1">
                          {proto.variants.map((v) => (
                            <button
                              key={v.id}
                              type="button"
                              onClick={() => onVariantSelect(proto.name, v.id)}
                              disabled={!v.preview_url}
                              className={`rounded px-2 py-0.5 text-[11px] font-medium transition-colors ${
                                selectedName === proto.name && selectedVariantId === v.id
                                  ? "bg-blue-600 text-white"
                                  : v.preview_url
                                    ? "border border-slate-700 text-slate-300 hover:border-blue-500 hover:text-blue-300"
                                    : "cursor-not-allowed border border-slate-800 text-slate-600"
                              }`}
                            >
                              {v.id.replace("variant-", "")}
                            </button>
                          ))}
                          {proto.variant_count === 0 && <span className="text-slate-600">—</span>}
                        </div>
                      </td>
                      <td className="px-3 py-2">
                        <span className={ready > 0 ? "text-emerald-400" : "text-slate-600"}>{ready}</span>
                      </td>
                      <td className="px-3 py-2">
                        {readyVariant?.preview_url && (
                          <a
                            href={readyVariant.preview_url}
                            target="_blank"
                            rel="noopener noreferrer"
                            className="inline-flex h-6 w-6 items-center justify-center rounded border border-slate-700 text-slate-500 hover:text-slate-200"
                            title="새 탭에서 열기"
                          >
                            <ExternalLink className="h-3 w-3" />
                          </a>
                        )}
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}
        {activeTab === "요구분석" && (
          <div className="flex-1 overflow-y-auto p-4 space-y-3">
            {!selectedName ? (
              <p className="text-xs text-slate-500 text-center pt-8">프로토타입 탭에서 선택하세요</p>
            ) : briefLoading ? (
              <p className="text-xs text-slate-500 text-center pt-8">불러오는 중...</p>
            ) : briefSummary ? (
              <>
                {/* 서비스 에센스 */}
                {briefSummary.essence && (
                  <div className="rounded-lg bg-blue-900/20 border border-blue-800/40 px-3 py-2.5">
                    <div className="text-[10px] font-semibold uppercase tracking-wide text-blue-400 mb-1">서비스 에센스</div>
                    <p className="text-xs text-slate-200 leading-relaxed">{briefSummary.essence}</p>
                  </div>
                )}

                {/* 메타 뱃지 */}
                <div className="flex flex-wrap gap-1.5">
                  {briefSummary.variant && (
                    <span className="rounded bg-slate-700 px-2 py-0.5 text-[11px] text-slate-300">Variant {briefSummary.variant}</span>
                  )}
                  {briefSummary.track && (
                    <span className="rounded bg-slate-700 px-2 py-0.5 text-[11px] text-slate-300 truncate max-w-[180px]" title={briefSummary.track}>{briefSummary.track}</span>
                  )}
                  {briefSummary.docsMode && (
                    <span className="rounded bg-emerald-900/40 border border-emerald-700/40 px-2 py-0.5 text-[11px] text-emerald-400">{briefSummary.docsMode}</span>
                  )}
                </div>

                {/* 화면 구조 */}
                {briefSummary.screens.length > 0 && (
                  <div>
                    <div className="text-[10px] font-semibold uppercase tracking-wide text-slate-500 mb-1.5">화면 구조 ({briefSummary.screens.length}개)</div>
                    <div className="grid grid-cols-2 gap-1">
                      {briefSummary.screens.map((s) => (
                        <div key={s.id} className="rounded bg-slate-800/60 px-2 py-1 text-[11px]">
                          <span className="font-mono text-slate-500 mr-1">{s.id}</span>
                          <span className="text-slate-300">{s.name}</span>
                        </div>
                      ))}
                    </div>
                  </div>
                )}

                {/* 핵심 기능 */}
                {briefSummary.features.length > 0 && (
                  <div>
                    <div className="text-[10px] font-semibold uppercase tracking-wide text-slate-500 mb-1.5">핵심 기능</div>
                    <ul className="space-y-1">
                      {briefSummary.features.map((f, i) => (
                        <li key={i} className="flex gap-1.5 text-[11px] text-slate-400">
                          <span className="text-slate-600 shrink-0">{i + 1}.</span>
                          <span className="truncate" title={f}>{f}</span>
                        </li>
                      ))}
                    </ul>
                  </div>
                )}

                {/* 전체 BRIEF 버튼 */}
                <button
                  onClick={() => setShowBriefModal(true)}
                  className="w-full rounded border border-slate-700 py-2 text-xs text-slate-400 hover:border-slate-500 hover:text-slate-200 transition-colors"
                >
                  전체 BRIEF 보기 ↗
                </button>
              </>
            ) : (
              <p className="text-xs text-slate-500 text-center pt-8">BRIEF 파일이 없습니다</p>
            )}
          </div>
        )}

        {/* 전체 BRIEF 모달 */}
        {showBriefModal && briefData?.content && (
          <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/70"
            onClick={() => setShowBriefModal(false)}
          >
            <div
              className="bg-[#111827] border border-slate-700 w-full max-w-[58rem] max-h-[85vh] flex flex-col mx-4 rounded-xl overflow-hidden"
              onClick={(e) => e.stopPropagation()}
            >
              <div className="flex items-center justify-between px-5 py-3 border-b border-slate-700 shrink-0">
                <div>
                  <span className="font-semibold text-slate-200">{selectedName}</span>
                  <span className="ml-2 text-xs text-slate-500">{latestBrief}</span>
                </div>
                <button onClick={() => setShowBriefModal(false)} className="text-slate-500 hover:text-slate-200 text-lg leading-none px-2">✕</button>
              </div>
              <div className="flex-1 overflow-y-auto p-5">
                <div className="prose prose-invert prose-sm max-w-none">
                  <MarkdownRenderer content={briefData.content} compact />
                </div>
              </div>
            </div>
          </div>
        )}

        {activeTab === "디자인" && (
          <div className="space-y-6 p-5">
            {!selectedName ? (
              <p className="text-xs text-slate-500">프로토타입을 선택하면 디자인 토큰이 표시됩니다</p>
            ) : !designMdText ? (
              /* DESIGN.md 없으면 fallback static */
              <>
                <div>
                  <h4 className="mb-3 text-xs font-semibold text-slate-400 uppercase tracking-wide">컬러 팔레트 (기본)</h4>
                  <div className="flex flex-wrap gap-2">
                    {STYLE_COLORS.map((c) => (
                      <div key={c.hex} className="flex flex-col gap-1">
                        <div className="h-10 w-12 rounded border border-slate-800" style={{ backgroundColor: c.hex }} />
                        <span className="font-mono text-[10px] text-slate-500">{c.hex}</span>
                      </div>
                    ))}
                  </div>
                </div>
                <p className="text-[10px] text-slate-600">DESIGN.md가 없습니다. /gido:fde:brainstorm 실행 후 design-md 모드를 선택하세요.</p>
              </>
            ) : (
              <>
                {/* Variant primary 색상 */}
                {variantColors.length > 0 && (
                  <div>
                    <h4 className="mb-3 text-xs font-semibold text-slate-400 uppercase tracking-wide">Variant 팔레트</h4>
                    <div className="space-y-2">
                      {variantColors.map((vc) => (
                        <div key={vc.variant} className="flex items-center gap-3">
                          <span className="w-16 text-xs font-mono text-slate-400">Variant {vc.variant.toUpperCase()}</span>
                          <div className="flex items-center gap-2">
                            <div className="h-8 w-10 rounded border border-slate-700" style={{ backgroundColor: vc.primary }} />
                            <span className="font-mono text-[11px] text-slate-300">{vc.primary}</span>
                            {vc.accent && (
                              <>
                                <div className="h-8 w-10 rounded border border-slate-700" style={{ backgroundColor: vc.accent }} />
                                <span className="font-mono text-[11px] text-slate-400">{vc.accent} <span className="text-slate-600">accent</span></span>
                              </>
                            )}
                          </div>
                        </div>
                      ))}
                    </div>
                  </div>
                )}
                {/* Shared 시맨틱 색상 */}
                {sharedColors.length > 0 && (
                  <div>
                    <h4 className="mb-3 text-xs font-semibold text-slate-400 uppercase tracking-wide">공유 시맨틱 색상</h4>
                    <div className="flex flex-wrap gap-3">
                      {sharedColors.slice(0, 12).map((c) => (
                        <div key={c.name} className="flex flex-col gap-1">
                          <div className="h-9 w-12 rounded border border-slate-800" style={{ backgroundColor: c.value }} />
                          <span className="text-center font-mono text-[9px] text-slate-500">{c.value}</span>
                          <span className="text-center text-[9px] text-slate-600">{c.name}</span>
                        </div>
                      ))}
                    </div>
                  </div>
                )}
              </>
            )}
          </div>
        )}

        {activeTab === "컴포넌트" && (
          <div className="space-y-6 p-6">
            <div>
              <h4 className="mb-4 text-sm font-semibold text-slate-200">주요 컴포넌트</h4>
              <div className="flex flex-wrap gap-2">
                {COMPONENTS.map((component) => (
                  <div
                    key={component.label}
                    className="flex h-16 w-16 cursor-pointer flex-col items-center justify-center gap-2 rounded-lg border border-slate-800 bg-[#0B1121] transition-colors hover:border-slate-600"
                  >
                    <ComponentGlyph kind={component.kind} />
                    <div className="text-[10px] text-slate-400">{component.label}</div>
                  </div>
                ))}
              </div>
            </div>
            <div>
              <h4 className="mb-3 text-sm font-semibold text-slate-200">컴포넌트 원칙</h4>
              <div className="space-y-2 text-xs text-slate-400">
                {[
                  ["버튼", "min-height 56px / 전체 폭 block / 하단 고정 우선"],
                  ["배지", "거리=녹색, 수당=파란, font 16px bold"],
                  ["탭 아이템", "터치 영역 56px 이상 / 항상 전부 노출"],
                  ["체크박스", "56px 정사각 / 완료 시 색상 애니메이션"],
                  ["폼 인풋", "height 56px / font 20px / 자동 채움 최대화"],
                ].map(([name, rule]) => (
                  <div key={name} className="flex gap-2 rounded border border-slate-800 bg-[#0B1121] px-3 py-2">
                    <span className="shrink-0 font-semibold text-slate-300">{name}</span>
                    <span className="text-slate-500">{rule}</span>
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}

        {activeTab === "스타일가이드" && (
          <div className="space-y-5 p-5">
            {designMdText ? (
              <>
                {/* variant별 CSS 변수 미리보기 */}
                {variantColors.length > 0 && (
                  <div>
                    <h4 className="mb-2 text-xs font-semibold text-slate-400 uppercase tracking-wide">Variant별 :root 변수</h4>
                    <div className="overflow-x-auto rounded border border-slate-800 bg-[#0B1121] p-3 font-mono text-[11px] leading-relaxed text-slate-400">
                      <pre>{variantColors.map((vc) =>
`/* Variant ${vc.variant.toUpperCase()} */
:root {
  --color-primary: ${vc.primary};${vc.accent ? `\n  --color-accent: ${vc.accent};` : ""}
}`).join("\n")}</pre>
                    </div>
                  </div>
                )}
                {/* 공유 토큰 */}
                {sharedColors.length > 0 && (
                  <div>
                    <h4 className="mb-2 text-xs font-semibold text-slate-400 uppercase tracking-wide">공유 색상 변수</h4>
                    <div className="overflow-x-auto rounded border border-slate-800 bg-[#0B1121] p-3 font-mono text-[11px] leading-relaxed text-slate-400">
                      <pre>{":root {\n" + sharedColors.slice(0, 10).map((c) => `  --color-${c.name}: ${c.value};`).join("\n") + "\n}"}</pre>
                    </div>
                  </div>
                )}
                <div>
                  <h4 className="mb-2 text-xs font-semibold text-slate-400 uppercase tracking-wide">DESIGN.md 토큰 매핑</h4>
                  <div className="space-y-1 text-[11px]">
                    {[["colors.*","--color-*"],["typography.scale.*","--font-size-*"],["spacing.touch-target","--touch-target"],["shapes.*","--radius-*"]].map(([f,t]) => (
                      <div key={f} className="flex items-center gap-2 font-mono">
                        <span className="rounded bg-blue-900/30 px-2 py-0.5 text-blue-400">{f}</span>
                        <span className="text-slate-600">→</span>
                        <span className="rounded bg-emerald-900/30 px-2 py-0.5 text-emerald-400">{t}</span>
                      </div>
                    ))}
                  </div>
                </div>
              </>
            ) : (
              <div className="overflow-x-auto rounded-lg border border-slate-800 bg-[#0B1121] p-4 font-mono text-xs leading-relaxed text-slate-400">
                <pre><code>{`:root {
  --color-primary: #6366F1;
  --color-success: #10B981;
  --color-warning: #F59E0B;
  --color-danger:  #EF4444;
  --radius: 8px;
  --touch-target: 56px;
  --bottom-nav: 72px;
}`}</code></pre>
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
}

function ComponentGlyph({ kind }: { kind: string }) {
  if (kind === "button") return <div className="h-3 w-7 rounded bg-blue-500" />;
  if (kind === "card") return <div className="h-4 w-5 rounded bg-white" />;
  if (kind === "select") return <div className="flex h-3 w-7 items-center justify-between rounded border border-slate-500 px-0.5 text-[6px] text-slate-300">▾</div>;
  if (kind === "modal") return <div className="h-4 w-5 rounded border border-slate-500" />;
  if (kind === "badge") return <div className="h-3 w-6 rounded-full bg-slate-700" />;
  if (kind === "alert") {
    return (
      <div className="flex h-4 w-4 items-center justify-center rounded-full border border-red-500">
        <span className="text-[8px] font-bold leading-none text-red-500">!</span>
      </div>
    );
  }
  return <div className="h-3 w-7 rounded border border-slate-500" />;
}

type PreviewViewport = "desktop" | "tablet" | "mobile";
const DESIGN_WIDTHS: Record<PreviewViewport, number> = {
  desktop: 1440,
  tablet: 768,
  mobile: 390,
};

function PreviewPanel({
  selectedPrototype,
  selectedVariant,
  onVariantSelect,
  isLoading,
  onExport,
  onTokens,
  onComponents,
  onShare,
}: {
  selectedPrototype: FdePrototype | null;
  selectedVariant: FdePrototype["variants"][number] | null;
  onVariantSelect: (variantId: string) => void;
  isLoading: boolean;
  onExport: () => void;
  onTokens: () => void;
  onComponents: () => void;
  onShare: () => void;
}) {
  const [viewport, setViewport] = useState<PreviewViewport>("desktop");
  const containerRef = useRef<HTMLDivElement>(null);
  const [containerSize, setContainerSize] = useState({ w: 0, h: 0 });

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const ro = new ResizeObserver(([entry]) => {
      const { width, height } = entry.contentRect;
      setContainerSize({ w: Math.floor(width), h: Math.floor(height) });
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const designWidth = DESIGN_WIDTHS[viewport];
  // scale down to fit container, but never scale UP beyond native size
  const scale = containerSize.w > 0 ? Math.min(containerSize.w / designWidth, 1) : 1;
  // iframe renders at designWidth × iframeH; after scale it fills containerSize.h
  const iframeH = containerSize.h > 0 && scale > 0 ? Math.ceil(containerSize.h / scale) : 900;

  return (
    <div className="flex flex-col overflow-hidden rounded-xl border border-slate-800 bg-[#111827] p-6 lg:col-span-7 xl:col-span-8">
      <div className="mb-3 flex flex-shrink-0 items-center justify-between">
        <div>
          <h3 className="text-lg font-semibold text-white">디자인 미리보기</h3>
          <p className="text-xs text-slate-500">{selectedPrototype?.name ?? "선택된 프로토타입 없음"}</p>
        </div>
        <div className="flex items-center gap-1 rounded-lg border border-slate-800 bg-[#0B1121] p-1">
          {(["desktop", "tablet", "mobile"] as PreviewViewport[]).map((vp) => {
            const Icon = vp === "desktop" ? Laptop : vp === "tablet" ? Tablet : Smartphone;
            return (
              <button
                key={vp}
                onClick={() => setViewport(vp)}
                className={`rounded p-1.5 transition-colors ${viewport === vp ? "bg-slate-800 text-slate-200 shadow-sm" : "text-slate-500 hover:text-slate-300"}`}
                aria-label={`${vp} preview`}
              >
                <Icon className="h-4 w-4" />
              </button>
            );
          })}
        </div>
      </div>

      {/* Variant tabs */}
      {selectedPrototype && selectedPrototype.variants.length > 0 && (
        <div className="mb-3 flex flex-shrink-0 gap-1">
          {selectedPrototype.variants.map((v) => (
            <button
              key={v.id}
              onClick={() => onVariantSelect(v.id)}
              disabled={!v.preview_url}
              className={`rounded px-3 py-1.5 text-xs font-medium transition-colors ${
                selectedVariant?.id === v.id
                  ? "bg-blue-600 text-white"
                  : v.preview_url
                    ? "border border-slate-700 text-slate-300 hover:border-slate-500 hover:text-white"
                    : "cursor-not-allowed border border-slate-800 text-slate-600"
              }`}
            >
              {v.id}
              {!v.preview_url && <span className="ml-1 text-[10px] opacity-60">빌드 필요</span>}
            </button>
          ))}
        </div>
      )}

      <div ref={containerRef} className="relative flex-1 overflow-hidden rounded-xl border border-slate-800 bg-[#1A1F2C] shadow-inner">
        {selectedVariant?.preview_url ? (
          <div
            style={{
              width: containerSize.w || "100%",
              height: containerSize.h || "100%",
              overflow: "hidden",
              display: "flex",
              justifyContent: scale >= 1 ? "center" : "flex-start",
              alignItems: "flex-start",
            }}
          >
            <iframe
              key={`${selectedVariant.id}-${viewport}`}
              title={`${selectedPrototype?.name ?? "FDE"} ${selectedVariant.id} preview`}
              src={selectedVariant.preview_url}
              style={{
                width: designWidth,
                height: iframeH,
                transform: scale < 1 ? `scale(${scale})` : undefined,
                transformOrigin: "top left",
                border: "none",
                flexShrink: 0,
                display: "block",
                backgroundColor: "white",
              }}
            />
          </div>
        ) : (
        <div className="absolute inset-0 flex flex-col gap-6 overflow-y-auto bg-[#0F172A] p-4 text-slate-200 sm:p-6">
          {isLoading ? (
            <div className="flex h-full min-h-[360px] items-center justify-center text-sm text-slate-400">
              프로토타입 데이터를 불러오는 중입니다.
            </div>
          ) : selectedPrototype ? (
          <div className="flex min-h-[600px] gap-6">
            <div className="hidden w-48 flex-shrink-0 flex-col gap-6 sm:flex">
              <div className="flex items-center gap-2 text-lg font-bold text-white">
                <div className="h-6 w-6 rounded bg-indigo-500" />
                B
              </div>
              <div className="space-y-1">
                <PreviewNav icon={LayoutDashboard} label="Dashboard" active />
                <PreviewNav icon={Activity} label="Analytics" />
                <PreviewNav icon={Folder} label="Products" />
                <PreviewNav icon={Book} label="Orders" />
                <PreviewNav icon={FileText} label="Reports" />
                <PreviewNav icon={Settings} label="Settings" />
              </div>
            </div>

            <div className="flex min-w-0 flex-1 flex-col gap-6">
              <div className="flex items-center justify-between rounded-lg border border-slate-700/50 bg-[#1E293B] p-2 px-4">
                <div className="flex items-center gap-2 text-xs text-slate-500">
                  <Search className="h-3.5 w-3.5" />
                  Search anything...
                </div>
                <div className="flex items-center gap-3">
                  <Bell className="h-4 w-4 text-slate-400" />
                  <div className="flex items-center gap-2 border-l border-slate-700 pl-3">
                    <div className="h-6 w-6 rounded-full bg-emerald-500" />
                    <div className="text-xs">
                      <div className="text-slate-200">John Doe</div>
                      <div className="text-[10px] text-slate-500">Admin</div>
                    </div>
                  </div>
                </div>
              </div>

              <h1 className="text-xl font-bold text-white">Overview</h1>

              <div className="grid grid-cols-2 gap-4 2xl:grid-cols-4">
                {[
                  { title: "Total Revenue", value: "$12,345", growth: "+12.5% vs last month" },
                  { title: "Orders", value: "678", growth: "+8.2% vs last month" },
                  { title: "Customers", value: "1,234", growth: "+15.3% vs last month" },
                  { title: "Conversion Rate", value: "2.45%", growth: "+2.1% vs last month" },
                ].map((stat) => (
                  <div key={stat.title} className="rounded-xl bg-white p-4 text-slate-900 shadow-sm">
                    <div className="mb-1 flex items-center gap-1.5 text-[10px] font-medium text-slate-500">
                      <div className="flex h-3 w-3 items-center justify-center rounded bg-indigo-100 text-indigo-500">·</div>
                      {stat.title}
                    </div>
                    <div className="mb-2 text-2xl font-bold">{stat.value}</div>
                    <div className="text-[10px] font-medium text-emerald-500">{stat.growth}</div>
                  </div>
                ))}
              </div>

              <div className="grid min-h-[220px] flex-1 grid-cols-1 gap-6 2xl:grid-cols-3">
                <div className="flex flex-col overflow-hidden rounded-xl bg-white p-4 text-slate-800 2xl:col-span-2">
                  <div className="mb-4 flex items-center justify-between text-xs font-semibold">
                    <span>Revenue Overview</span>
                    <span className="font-normal text-slate-500">This Week ▾</span>
                  </div>
                  <div className="relative mb-4 ml-4 flex-1 border-b border-l border-slate-200">
                    <svg viewBox="0 0 100 40" preserveAspectRatio="none" className="absolute inset-0 h-full w-full pb-2">
                      <path d="M0,35 L10,25 L20,30 L30,20 L40,25 L50,15 L60,25 L70,10 L80,15 L90,5 L100,10" fill="none" stroke="#3b82f6" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
                      <circle cx="90" cy="5" r="2" fill="#3b82f6" />
                    </svg>
                  </div>
                </div>
                <div className="flex flex-col rounded-xl bg-white p-4 text-slate-800">
                  <div className="mb-4 flex items-center justify-between text-xs font-semibold">
                    <span>Top Products</span>
                    <span className="font-normal text-blue-500">View all</span>
                  </div>
                  <div className="mt-2 space-y-3">
                    {["iPhone 15 Pro", "MacBook Air", "AirPods Pro"].map((product, index) => (
                      <div key={product} className="flex items-center justify-between gap-3 text-xs">
                        <div className="flex items-center gap-2">
                          <div className={`${index === 0 ? "h-8 w-6 bg-slate-900" : index === 1 ? "h-6 w-8 border border-slate-300 bg-slate-200" : "h-6 w-6 rounded-full bg-slate-100"} rounded-sm`} />
                          <span className="font-medium text-slate-600">{product}</span>
                        </div>
                        <span className="font-mono text-slate-700">+{12 - index * 3}%</span>
                      </div>
                    ))}
                  </div>
                </div>
              </div>
            </div>
          </div>
          ) : (
            <div className="flex h-full min-h-[360px] flex-col items-center justify-center gap-3 text-center">
              <Monitor className="h-10 w-10 text-slate-600" />
              <div>
                <div className="text-sm font-semibold text-slate-200">프리뷰 가능한 FDE 프로토타입이 없습니다</div>
                <p className="mt-1 text-xs text-slate-500">/api/fde/prototypes 응답에 index.html 포함 variant가 생기면 여기에 iframe으로 연결됩니다.</p>
              </div>
            </div>
          )}
        </div>
        )}
      </div>

      <div className="mt-6 flex-shrink-0">
        <h4 className="mb-3 text-sm font-medium text-slate-400">액션</h4>
        <div className="flex flex-wrap gap-2 text-sm">
          <ActionButton icon={Code} label="코드 내보내기" primary onClick={onExport} disabled={!selectedPrototype} />
          <ActionButton icon={Layers} label="디자인 토큰" onClick={onTokens} disabled={!selectedPrototype} />
          <ActionButton icon={Book} label="컴포넌트 복사" onClick={onComponents} disabled={!selectedPrototype} />
          <ActionButton icon={ExternalLink} label="공유 링크" onClick={onShare} disabled={!selectedPrototype} />
        </div>
      </div>
    </div>
  );
}

function PreviewNav({ icon: Icon, label, active = false }: { icon: LucideIcon; label: string; active?: boolean }) {
  return (
    <div className={`flex items-center gap-2 rounded px-3 py-2 text-xs ${active ? "bg-slate-800/80 text-white" : "text-slate-400"}`}>
      <Icon className="h-3.5 w-3.5" />
      {label}
    </div>
  );
}

function ActionButton({
  icon: Icon,
  label,
  primary = false,
  onClick,
  disabled = false,
}: {
  icon: LucideIcon;
  label: string;
  primary?: boolean;
  onClick: () => void;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      className={`inline-flex min-w-[150px] flex-1 items-center justify-center gap-2 rounded-lg border px-4 py-3 font-medium transition-colors ${
        primary
          ? "border-indigo-500/50 bg-indigo-900/40 text-indigo-300 hover:bg-indigo-900/60"
          : "border-slate-800 bg-[#0B1121] text-slate-300 hover:border-slate-600"
      } disabled:cursor-not-allowed disabled:opacity-45`}
    >
      <Icon className="h-4 w-4" />
      {label}
    </button>
  );
}

function BackendActionPanel({
  activePanel,
  config,
  logs,
  exportData,
  tokensData,
  shareData,
  selectedName,
}: {
  activePanel: ActionPanel;
  config: EngineConfig;
  logs: EngineLogEntry[];
  exportData?: FdeExportResponse;
  tokensData?: FdeDesignTokensResponse;
  shareData?: FdeShareResponse;
  selectedName: string | null;
}) {
  if (!activePanel) return null;

  return (
    <div className="rounded-xl border border-slate-800 bg-[#111827]">
      <div className="flex items-center gap-2 border-b border-slate-800/80 bg-[#161f33]/30 p-4">
        <span className="font-mono text-sm text-slate-500">API.</span>
        <h3 className="font-medium text-slate-200">{actionPanelTitle(activePanel)}</h3>
      </div>
      <div className="space-y-3 p-4 text-xs">
        {activePanel === "settings" && (
          <dl className="space-y-2">
            {[
              ["model", config.model],
              ["temperature", String(config.temperature)],
              ["max_tokens", String(config.max_tokens)],
              ["autonomous_mode", config.autonomous_mode ? "on" : "off"],
            ].map(([label, value]) => (
              <div key={label} className="flex justify-between gap-3">
                <dt className="text-slate-500">{label}</dt>
                <dd className="font-mono text-slate-200">{value}</dd>
              </div>
            ))}
          </dl>
        )}

        {activePanel === "logs" && (
          <div className="max-h-64 space-y-2 overflow-y-auto">
            {logs.length === 0 ? (
              <p className="text-slate-500">/api/engines/logs?engine=fde 응답이 비어 있습니다.</p>
            ) : logs.map((entry, index) => (
              <div key={`${entry.timestamp}-${index}`} className="rounded border border-slate-800 bg-[#0B1121] p-2">
                <div className="mb-1 flex items-center justify-between gap-3">
                  <span className="font-mono text-slate-500">{formatDateTime(entry.timestamp)}</span>
                  <span className={entry.level === "error" ? "text-red-400" : entry.level === "warn" ? "text-amber-400" : "text-emerald-400"}>
                    {entry.level}
                  </span>
                </div>
                <p className="text-slate-300">{entry.message}</p>
              </div>
            ))}
          </div>
        )}

        {activePanel === "export" && (
          <ApiJsonBlock
            empty={!selectedName}
            emptyText="프로토타입을 선택하면 /api/fde/prototypes/{name}/export 응답을 표시합니다."
            data={exportData}
          />
        )}

        {activePanel === "tokens" && (
          <ApiJsonBlock
            empty={!selectedName}
            emptyText="프로토타입을 선택하면 /api/fde/prototypes/{name}/tokens 응답을 표시합니다."
            data={tokensData}
          />
        )}

        {activePanel === "share" && (
          <div className="space-y-3">
            <ApiJsonBlock
              empty={!selectedName}
              emptyText="프로토타입을 선택하면 /api/fde/prototypes/{name}/share 응답을 표시합니다."
              data={shareData}
            />
            {shareData?.url && (
              <a
                href={shareData.url}
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center gap-2 rounded border border-blue-500/40 bg-blue-900/20 px-3 py-2 text-blue-300"
              >
                <ExternalLink className="h-3.5 w-3.5" />
                프리뷰 링크 열기
              </a>
            )}
          </div>
        )}
      </div>
    </div>
  );
}

function ApiJsonBlock({ empty, emptyText, data }: { empty: boolean; emptyText: string; data: unknown }) {
  if (empty) return <p className="text-slate-500">{emptyText}</p>;
  if (!data) return <p className="text-slate-500">API 응답을 불러오는 중입니다.</p>;

  return (
    <pre className="max-h-72 overflow-auto rounded-lg border border-slate-800 bg-[#0B1121] p-3 font-mono text-[11px] leading-relaxed text-slate-300">
      {JSON.stringify(data, null, 2)}
    </pre>
  );
}

function actionPanelTitle(panel: Exclude<ActionPanel, null>): string {
  return ({
    settings: "FDE 설정 API",
    logs: "FDE 엔진 로그 API",
    export: "코드 내보내기 API",
    tokens: "디자인 토큰 API",
    share: "공유 링크 API",
  })[panel];
}

function BrainstormGatePanel() {
  return (
    <div className="rounded-xl border border-slate-800 bg-[#111827]">
      <div className="flex items-center gap-2 border-b border-slate-800/80 bg-[#161f33]/30 p-4">
        <span className="font-mono text-sm text-slate-500">02.</span>
        <h3 className="font-medium text-slate-200">Brainstorm Gate</h3>
      </div>
      <div className="space-y-2 p-4">
        {GATE_ROWS.map(([step, name, title, detail]) => (
          <div key={step} className="flex gap-3 rounded-md border border-slate-800 bg-[#0B1121] p-3">
            <CheckCircle2 className="mt-0.5 h-4 w-4 flex-shrink-0 text-emerald-400" />
            <div>
              <div className="text-xs font-semibold text-slate-200">
                {step}. {name} · {title}
              </div>
              <div className="text-xs text-slate-500">{detail}</div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

function readyVariantCount(proto: FdePrototype): number {
  return proto.variants.filter((variant) => variant.has_index).length;
}

function metricNumber(dashboard: EngineDashboardResponse, label: string): number {
  const metric = dashboard.headline_metrics.find((item) => item.label === label);
  if (!metric) return 0;
  const numeric = metric.value.replace(/[^\d.-]/g, "");
  return numeric ? Number(numeric) : 0;
}

function stageProgress(dashboard: EngineDashboardResponse, name: string, fallback: number): number {
  return dashboard.stages.find((stage) => stage.name === name)?.progress ?? fallback;
}

function clampPercent(value: number): number {
  return Math.max(0, Math.min(100, Math.round(value)));
}

function formatCount(value: number): string {
  return Math.max(0, Math.round(value)).toLocaleString("ko-KR");
}

function formatDateTime(value: string | null): string {
  if (!value) return "--";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleString("ko-KR", {
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}

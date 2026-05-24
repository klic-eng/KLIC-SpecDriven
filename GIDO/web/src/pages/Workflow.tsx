import { useParams, useSearchParams } from "react-router-dom";
import { WorkflowStrip } from "@/components/workflow/WorkflowStrip";
import { getActiveStage } from "@/hooks/useWorkflow";
import { ICON_MAP } from "@/lib/icon-registry";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { LineChart } from "@/components/charts/LineChart";
import { BarChart } from "@/components/charts/BarChart";
import { DonutChart } from "@/components/charts/DonutChart";
import { DataTable } from "@/components/data-table/DataTable";
import { RightSidebar } from "@/components/layout/RightSidebar";
import { useWorkflowMetrics } from "@/hooks/useWorkflowMetrics";
import { useWorkflowPipeline } from "@/hooks/useWorkflowPipeline";
import { useWorkflowItems } from "@/hooks/useWorkflowItems";
import { useWorkflowTasks } from "@/hooks/useWorkflowTasks";
import { useQualityTrends } from "@/api/quality";
import type { Column } from "@/components/data-table/DataTable";

// Fallback performance data when trends API is unavailable
const PERFORMANCE_DATA_FALLBACK = [
  { week: "W1", specs: 12, tests: 85, quality: 82 },
  { week: "W2", specs: 18, tests: 102, quality: 85 },
  { week: "W3", specs: 22, tests: 130, quality: 88 },
  { week: "W4", specs: 25, tests: 145, quality: 90 },
  { week: "W5", specs: 28, tests: 160, quality: 92 },
  { week: "W6", specs: 35, tests: 185, quality: 94 },
];

interface WorkflowRow extends Record<string, unknown> {
  id: string;
  name: string;
  stage: string;
  status: string;
  progress: number;
  assignee: string;
}

interface StageTaskRow extends Record<string, unknown> {
  id: string;
  name: string;
  spec: string;
  assignee: string;
  priority: string;
  deadline: string;
  status: string;
}

const WORKFLOW_COLUMNS: Column<WorkflowRow>[] = [
  { key: "id", label: "ID", sortable: true },
  { key: "name", label: "이름", sortable: true },
  { key: "stage", label: "단계", sortable: true },
  { key: "status", label: "상태" },
  { key: "assignee", label: "담당자" },
];

const STAGE_TASK_COLUMNS: Column<StageTaskRow>[] = [
  { key: "name", label: "작업", sortable: true },
  { key: "spec", label: "스펙", sortable: true },
  { key: "assignee", label: "담당", sortable: true },
  { key: "priority", label: "우선순위", sortable: true },
  { key: "deadline", label: "기한" },
  {
    key: "status",
    label: "상태",
    render: (value) => <StatusPill status={String(value)} />,
  },
];

export default function Workflow() {
  const { stage } = useParams<{ stage?: string }>();
  const [searchParams] = useSearchParams();
  const { data: metrics } = useWorkflowMetrics();
  const { data: pipeline } = useWorkflowPipeline();
  const { data: tasksData } = useWorkflowTasks();
  const { data: itemsData } = useWorkflowItems();
  const activeStage = normalizeStageId(stage ?? searchParams.get("stage"));

  const stageDistribution = [
    { name: "완료", value: pipeline.stages.filter((s) => s.id === "code-ship").reduce((a, s) => a + s.spec_count, 0), color: "var(--status-success)" },
    { name: "진행 중", value: pipeline.stages.filter((s) => ["spec-new", "validate", "code-create", "analyze-gap", "code-review", "quality-check", "gate-check"].includes(s.id)).reduce((a, s) => a + s.spec_count, 0), color: "var(--brand-primary)" },
    { name: "차단", value: 0, color: "var(--status-danger)" },
    { name: "대기", value: pipeline.stages.filter((s) => s.id === "brainstorm").reduce((a, s) => a + s.spec_count, 0), color: "var(--status-warning)" },
  ];

  const recentActivity = itemsData.items.slice(0, 6).map((item) => ({
    stage: item.stage,
    name: item.name,
    label: `${item.stage} — ${item.name} — ${item.duration_hours}h`,
  }));

  const sidebarSections = [
    {
      title: "최근 활동",
      content: (
        <ul className="space-y-2 text-xs">
          {recentActivity.length > 0 ? (
            recentActivity.map((activity) => (
              <li key={`${activity.stage}-${activity.name}`}>{activity.label}</li>
            ))
          ) : (
            <li>활동 내역 없음</li>
          )}
        </ul>
      ),
    },
    {
      title: "빠른 통계",
      content: (
        <dl className="space-y-1 text-xs">
          <div className="flex justify-between"><dt>활성</dt><dd>{metrics.active_tasks}</dd></div>
          <div className="flex justify-between"><dt>전체</dt><dd>{metrics.total_workflows}</dd></div>
          <div className="flex justify-between"><dt>완료율</dt><dd>{metrics.completion_rate}%</dd></div>
          <div className="flex justify-between"><dt>태스크</dt><dd>{tasksData.tasks.length}건</dd></div>
        </dl>
      ),
    },
    {
      title: "작업",
      content: (
        <div className="space-y-2">
          <button
            className="w-full text-xs px-3 py-1.5 rounded border"
            style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
          >
            새 스펙
          </button>
          <button
            className="w-full text-xs px-3 py-1.5 rounded border"
            style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
          >
            파이프라인 실행
          </button>
        </div>
      ),
    },
  ];

  return (
    <div data-testid="view-root" data-view="workflow" className="flex h-full">
      <main className="flex-1 p-6 space-y-6 overflow-y-auto">
        <h1
          className="text-2xl font-semibold"
          style={{ color: "var(--text-primary)" }}
        >
          워크플로우
        </h1>

        <WorkflowStrip activeStageId={activeStage} />

        {activeStage ? (
          <StagePanel stageId={activeStage} />
        ) : (
          <WorkflowDashboard stageDistribution={stageDistribution} />
        )}
      </main>

      <RightSidebar sections={sidebarSections} />
    </div>
  );
}

function normalizeStageId(stageId?: string | null): string | undefined {
  if (!stageId) return undefined;
  return ({
    spec: "spec-new",
    "spec-validate": "validate",
    "check-quality": "quality-check",
    "quality-gate": "gate-check",
    "security-audit": "quality-check",
  } as Record<string, string>)[stageId] ?? stageId;
}

function StagePanel({ stageId }: { stageId: string }) {
  const stageDef = getActiveStage(stageId);
  const Icon = stageDef ? ICON_MAP[stageDef.icon] : undefined;
  const { data: metrics } = useWorkflowMetrics();
  const { data: pipeline } = useWorkflowPipeline();
  const { data: itemsData } = useWorkflowItems();
  const { data: tasksData } = useWorkflowTasks();
  const stageItems = itemsData.items.filter((item) => item.stage === stageId);
  const stageTasks = tasksData.tasks.filter((task) => (task.stage ?? stageId) === stageId);
  const stageMeta = pipeline.stages.find((stage) => stage.id === stageId);
  const taskRows: StageTaskRow[] = stageTasks.map((task) => ({
    id: task.id,
    name: task.name,
    spec: task.spec_id ?? task.id,
    assignee: task.assignee || "-",
    priority: task.priority,
    deadline: task.deadline,
    status: task.done ? "완료" : "열림",
  }));
  const itemRows: WorkflowRow[] = stageItems.map((item) => ({
    id: item.id,
    name: item.name,
    stage: item.stage,
    status: item.status,
    progress: item.status === "implemented" ? 100 : item.status === "approved" ? 75 : item.status === "review" ? 50 : 25,
    assignee: item.assignee || "System",
  }));
  const openTasks = stageTasks.filter((task) => !task.done).length;
  const completedTasks = stageTasks.length - openTasks;
  const stageFocus = stageGuidance(stageId);

  return (
    <section
      data-testid="stage-content-panel"
      data-stage={stageId}
      className="rounded-lg border p-6 space-y-4"
      style={{
        backgroundColor: "var(--bg-surface)",
        borderColor: "var(--border-default)",
      }}
    >
      <div className="flex items-center gap-3">
        {Icon && (
          <span style={{ color: "var(--brand-primary)" }}>
            <Icon className="w-6 h-6" />
          </span>
        )}
        <h2 className="text-xl font-semibold" style={{ color: "var(--text-primary)" }}>
          {stageDef?.label ?? stageId}
        </h2>
      </div>
      <p className="text-sm" style={{ color: "var(--text-muted)" }}>
        {stageFocus.summary}
      </p>
      <div className="grid grid-cols-2 xl:grid-cols-4 gap-3">
        <KpiCard label="단계 스펙" value={String(stageMeta?.spec_count ?? stageItems.length)} delta="" icon="FileText" />
        <KpiCard label="열린 작업" value={String(openTasks)} delta={completedTasks ? `${completedTasks} 완료` : ""} icon="ListChecks" />
        <KpiCard label="평균 소요" value={`${stageMeta?.avg_duration_hours ?? 0}h`} delta="" icon="Clock" />
        <KpiCard label="전체 성공률" value={`${metrics.completion_rate}%`} delta="" icon="ShieldCheck" />
      </div>

      <StagePlaybook stageId={stageId} guidance={stageFocus} tasks={stageTasks} items={stageItems} />

      <div className="grid gap-4 xl:grid-cols-2">
        <section className="rounded-lg border p-4 space-y-3" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)" }}>
          <div>
            <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>단계 작업 큐</h3>
            <p className="text-xs mt-1" style={{ color: "var(--text-muted)" }}>백엔드에서 산출한 스펙별 다음 액션입니다.</p>
          </div>
          <DataTable columns={STAGE_TASK_COLUMNS} data={taskRows} pageSize={5} emptyMessage="이 단계에 열린 작업이 없습니다" />
        </section>

        <section className="rounded-lg border p-4 space-y-3" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)" }}>
          <div>
            <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>연계 스펙</h3>
            <p className="text-xs mt-1" style={{ color: "var(--text-muted)" }}>현재 단계와 연결된 워크플로우 항목입니다.</p>
          </div>
          <DataTable columns={WORKFLOW_COLUMNS} data={itemRows} pageSize={5} emptyMessage="연계된 스펙이 없습니다" />
        </section>
      </div>
    </section>
  );
}

function StagePlaybook({
  stageId,
  guidance,
  tasks,
  items,
}: {
  stageId: string;
  guidance: ReturnType<typeof stageGuidance>;
  tasks: { id: string; name: string; description?: string; done: boolean; priority: string }[];
  items: { id: string; name: string; status: string; duration_hours: number }[];
}) {
  const openCount = tasks.filter((task) => !task.done).length;
  const issueCount = items.filter((item) => ["draft", "review", "blocked"].includes(item.status)).length;
  const cards = [
    { title: guidance.primaryTitle, body: guidance.primaryBody, metric: `${openCount} 열림` },
    { title: "연계 문제 분석", body: guidance.linkageBody, metric: `${issueCount} 위험` },
    { title: "체크/완료 기준", body: guidance.doneBody, metric: guidance.gateLabel },
  ];

  return (
    <div className="grid gap-3 md:grid-cols-3" data-testid={`workflow-${stageId}-playbook`}>
      {cards.map((card) => (
        <article key={card.title} className="rounded-lg border p-4" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-inset)" }}>
          <div className="flex items-center justify-between gap-3">
            <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>{card.title}</h3>
            <span className="rounded px-2 py-0.5 text-[11px] font-mono" style={{ backgroundColor: "var(--bg-elevated)", color: "var(--text-muted)" }}>{card.metric}</span>
          </div>
          <p className="mt-2 text-xs leading-5" style={{ color: "var(--text-muted)" }}>{card.body}</p>
        </article>
      ))}
    </div>
  );
}

function StatusPill({ status }: { status: string }) {
  const tone = status === "완료" ? "var(--status-success)" : status === "차단" ? "var(--status-danger)" : "var(--brand-primary)";
  return (
    <span className="rounded px-2 py-0.5 text-[11px] font-semibold" style={{ color: tone, backgroundColor: "var(--bg-inset)" }}>
      {status}
    </span>
  );
}

function stageGuidance(stageId: string) {
  const defaults = {
    summary: "스펙, 구현, 검증 산출물을 한 단계씩 전진시키는 작업 공간입니다.",
    primaryTitle: "다음 작업",
    primaryBody: "단계 큐의 열린 작업을 처리하고 산출물을 업데이트합니다.",
    linkageBody: "스펙-코드-테스트 연결 상태와 누락 산출물을 확인합니다.",
    doneBody: "작업 증거와 검증 명령을 남긴 뒤 다음 단계로 넘깁니다.",
    gateLabel: "ready",
  };
  return ({
    "spec-new": {
      summary: "스펙 초안을 요구사항 중심으로 보강하고 검증 가능한 형태로 정리합니다.",
      primaryTitle: "스펙 작성",
      primaryBody: "요구사항 ID, 티어, 우선순위, 수용 기준을 requirements.md에 명확히 작성합니다.",
      linkageBody: "상위 도메인, 관련 화면, 기존 구현 후보와 연결되지 않은 항목을 찾습니다.",
      doneBody: "EARS/RFC2119 문장과 최소 1개 수용 기준이 준비되면 검증 단계로 넘깁니다.",
      gateLabel: "spec",
    },
    validate: {
      summary: "스펙의 모호성, 표준 위반, 구현 가능성을 점검합니다.",
      primaryTitle: "검증 작성",
      primaryBody: "K-LAW, 템플릿, 요구사항 문법, 누락 섹션을 확인하고 변경 요청을 정리합니다.",
      linkageBody: "검증 실패가 코드 생성과 테스트 작성에 미치는 영향을 표시합니다.",
      doneBody: "차단 이슈가 제거되고 구현 후보가 명확하면 코드 생성 단계로 이동합니다.",
      gateLabel: "valid",
    },
    "code-create": {
      summary: "승인된 스펙을 백엔드/프론트 코드와 테스트로 구체화합니다.",
      primaryTitle: "백엔드/프론트 작성",
      primaryBody: "API 계약, UI 상태, 테스트 경계를 함께 작성하고 스펙 ID를 변경 근거로 남깁니다.",
      linkageBody: "요구사항-코드-테스트 매핑 누락과 영향 파일을 확인합니다.",
      doneBody: "빌드와 핵심 테스트가 통과하고 변경 파일 목록이 준비되면 검토 단계로 넘깁니다.",
      gateLabel: "build",
    },
    "analyze-gap": {
      summary: "스펙과 구현 사이의 누락, 과잉 구현, 추적성 단절을 분석합니다.",
      primaryTitle: "갭 분석",
      primaryBody: "미구현 요구사항, 테스트 없는 코드, orphan 변경을 찾아 작업 큐로 변환합니다.",
      linkageBody: "스펙-코드-테스트 링크가 없는 항목을 우선순위별로 정렬합니다.",
      doneBody: "갭이 작업 큐에 배정되고 차단 사유가 명확하면 다음 단계로 넘깁니다.",
      gateLabel: "mapped",
    },
    "code-review": {
      summary: "변경 코드의 회귀 위험, 설계 일관성, 테스트 증거를 검토합니다.",
      primaryTitle: "코드 검토",
      primaryBody: "리뷰 대상 파일, 위험도, 누락 테스트, API 계약 변경을 확인합니다.",
      linkageBody: "리뷰 지적이 스펙 변경인지 코드 수정인지 분류해 재작업 루프를 줄입니다.",
      doneBody: "치명/상위 이슈가 없고 검증 로그가 남으면 품질 검사 단계로 넘깁니다.",
      gateLabel: "review",
    },
    "quality-check": {
      summary: "TRUST, 테스트, 보안, 컴플라이언스 기준을 자동/수동으로 확인합니다.",
      primaryTitle: "품질 체크",
      primaryBody: "테스트, lint, 빌드, 스펙 품질 점수, 보안 경고를 한 번에 점검합니다.",
      linkageBody: "품질 실패가 요구사항 누락인지 구현 결함인지 역추적합니다.",
      doneBody: "필수 게이트가 모두 통과하면 게이트 확인 단계로 넘깁니다.",
      gateLabel: "green",
    },
    "gate-check": {
      summary: "릴리즈 전 최종 승인 조건과 산출물을 확인합니다.",
      primaryTitle: "게이트 확인",
      primaryBody: "승인자, 테스트 증거, 변경 로그, 롤백 조건을 확인합니다.",
      linkageBody: "미승인 변경이나 추적성 없는 코드가 섞였는지 확인합니다.",
      doneBody: "승인 조건이 충족되면 출하 단계로 넘깁니다.",
      gateLabel: "go",
    },
    "code-ship": {
      summary: "검증된 변경을 배포 가능한 산출물로 묶습니다.",
      primaryTitle: "출하 준비",
      primaryBody: "릴리즈 노트, 산출물, 검증 증거, 후속 작업을 정리합니다.",
      linkageBody: "배포 후 추적할 지표와 되돌릴 조건을 스펙에 연결합니다.",
      doneBody: "릴리즈 기록이 남고 후속 모니터링 항목이 등록되면 완료입니다.",
      gateLabel: "ship",
    },
  } as Record<string, typeof defaults>)[stageId] ?? defaults;
}

function WorkflowDashboard({ stageDistribution }: { stageDistribution: { name: string; value: number; color: string }[] }) {
  const { data: metrics } = useWorkflowMetrics();
  const { data: pipeline } = useWorkflowPipeline();
  const { data: itemsData } = useWorkflowItems();
  const { data: trendsData } = useQualityTrends();
  const blocked = itemsData.items.filter((item) => item.status === "blocked").length;
  const waiting = pipeline.stages
    .filter((stage) => stage.spec_count === 0)
    .length;
  const reworkRate = Math.max(0, Math.round(100 - metrics.completion_rate));

  const kpis = [
    { label: "전체 진행 중", value: String(metrics.active_tasks), delta: `+${metrics.active_tasks}`, icon: "FileText" },
    { label: "전체 완료", value: String(Math.max(metrics.total_workflows - metrics.active_tasks, 0)), delta: "", icon: "CheckCircle" },
    { label: "평균 리드타임", value: `${metrics.avg_duration_hours}h`, delta: "", icon: "Clock" },
    { label: "성공률", value: `${metrics.completion_rate}%`, delta: "", icon: "ShieldCheck" },
    { label: "차단된 항목", value: String(blocked), delta: blocked > 0 ? `-${blocked}` : "0", icon: "AlertTriangle" },
    { label: "대기 중", value: String(waiting), delta: "", icon: "Timer" },
    { label: "재작업 비율", value: `${reworkRate}%`, delta: "", icon: "RefreshCw" },
  ];

  const categoryData = pipeline.stages.map((s) => ({
    stage: s.name,
    count: s.spec_count,
  }));

  const tableRows: WorkflowRow[] = itemsData.items.map((item) => ({
    id: item.id,
    name: item.name,
    stage: item.stage,
    status: item.status,
    progress: item.status === "implemented" ? 100 : item.status === "approved" ? 75 : 40,
    assignee: item.assignee || "—",
  }));

  // Build line chart data from trends API snapshots
  const performanceData = (() => {
    if (!trendsData || trendsData.length === 0) return PERFORMANCE_DATA_FALLBACK;
    const allSnapshots = trendsData
      .flatMap((t) => t.snapshots)
      .sort((a, b) => a.timestamp - b.timestamp);
    if (allSnapshots.length === 0) return PERFORMANCE_DATA_FALLBACK;
    return allSnapshots.map((snap, i) => ({
      week: snap.date.slice(5) || `W${i + 1}`,
      specs: Math.round(snap.t_map * 10),
      tests: Math.round(snap.t_cov * 10),
      quality: Math.round(snap.trust_score),
    }));
  })();

  return (
    <div className="space-y-6">
      {/* KPI 7종 */}
      <section aria-label="Workflow Metrics">
        <div className="grid grid-cols-2 md:grid-cols-4 xl:grid-cols-7 gap-4">
          {kpis.map((kpi) => (
            <KpiCard
              key={kpi.label}
              label={kpi.label}
              value={kpi.value}
              delta={kpi.delta}
              icon={kpi.icon}
            />
          ))}
        </div>
      </section>

      {/* Charts row: Line + Bar + Donut */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div className="md:col-span-2 space-y-4">
          <LineChart
            data={performanceData}
            xAxisKey="week"
            lines={[
              { dataKey: "specs", color: "var(--brand-primary)", name: "스펙" },
              { dataKey: "tests", color: "var(--status-success)", name: "테스트" },
              { dataKey: "quality", color: "var(--brand-accent)", name: "품질" },
            ]}
            height={250}
            title="성능 추이"
          />
          <BarChart
            data={categoryData}
            xAxisKey="stage"
            bars={[
              { dataKey: "count", color: "var(--brand-primary)", name: "항목" },
            ]}
            height={200}
            title="카테고리 비교"
          />
        </div>
        <DonutChart
          data={stageDistribution}
          title="단계 분포"
          height={300}
        />
      </div>

      {/* Data table */}
      <section aria-label="Workflow Items">
        <DataTable
          columns={WORKFLOW_COLUMNS}
          data={tableRows}
          searchable
          pageSize={5}
        />
      </section>
    </div>
  );
}

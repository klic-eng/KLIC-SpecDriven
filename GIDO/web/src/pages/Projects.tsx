import { useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { fetchApi } from "@/api/client";
import { useParams, useSearchParams } from "react-router-dom";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { CircularProgress } from "@/components/charts/CircularProgress";
import { BarChart } from "@/components/charts/BarChart";
import { LineChart } from "@/components/charts/LineChart";
import { DataTable } from "@/components/data-table/DataTable";
import { WorkflowStrip } from "@/components/workflow/WorkflowStrip";
import { WORKFLOW_STAGES } from "@/hooks/useWorkflow";
import { Plus } from "lucide-react";
import {
  Dialog,
  DialogTrigger,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogDescription,
  DialogFooter,
} from "@/components/ui/dialog";
import type { Column } from "@/components/data-table/DataTable";
import { useProjects } from "@/hooks/useProjects";
import { useProjectMetrics } from "@/hooks/useProjectMetrics";
import { useProjectTimeline } from "@/hooks/useProjectTimeline";
import { formatPercent } from "@/lib/number-format";

// Fallback weekly data — replaced by timeline-derived data in ProjectsDashboard when API is available
const FALLBACK_WEEKLY_DATA = [
  { day: "Mon", completed: 3, created: 5 },
  { day: "Tue", completed: 5, created: 2 },
  { day: "Wed", completed: 2, created: 4 },
  { day: "Thu", completed: 7, created: 3 },
  { day: "Fri", completed: 4, created: 6 },
];

interface ProjectRow extends Record<string, unknown> {
  id: string;
  name: string;
  domain: string;
  progress: number;
  team: string;
  status: string;
}

const PROJECT_COLUMNS: Column<ProjectRow>[] = [
  { key: "id", label: "ID", sortable: true },
  { key: "name", label: "이름", sortable: true },
  { key: "domain", label: "도메인", sortable: true },
  {
    key: "progress",
    label: "진행률",
    sortable: true,
    render: (val: unknown) => {
      const pct = Number(val);
      return (
        <div className="flex items-center gap-2">
          <div
            className="h-1.5 flex-1 rounded-full"
            style={{ backgroundColor: "var(--bg-inset)" }}
          >
            <div
              className="h-full rounded-full"
              style={{
                width: `${pct}%`,
                backgroundColor: pct >= 80 ? "var(--status-success)" : pct >= 50 ? "var(--status-warning)" : "var(--brand-primary)",
              }}
            />
          </div>
          <span className="text-xs" style={{ color: "var(--text-muted)" }}>{formatPercent(pct)}</span>
        </div>
      );
    },
  },
  { key: "team", label: "팀" },
  { key: "status", label: "상태" },
];

// TODO: connect to team member API when available
const TEAM_MEMBERS = [
  { id: 1, name: "Alice", role: "리드", status: "active", tasks: 5 },
  { id: 2, name: "Bob", role: "개발", status: "active", tasks: 3 },
  { id: 3, name: "Carol", role: "QA", status: "away", tasks: 7 },
  { id: 4, name: "Dave", role: "개발", status: "active", tasks: 4 },
  { id: 5, name: "Eve", role: "디자인", status: "active", tasks: 2 },
];

const STATUS_COLORS: Record<string, string> = {
  active: "var(--status-success)",
  away: "var(--status-warning)",
  offline: "var(--text-muted)",
};

export default function Projects() {
  const { id } = useParams<{ id?: string }>();
  const [searchParams] = useSearchParams();
  const activeTab = searchParams.get("tab");

  return (
    <div data-testid="view-root" data-view="projects" className="p-6 space-y-6">
      <h1 className="text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
        {activeTab === "guide" ? "문서" : "프로젝트"}
      </h1>

      {activeTab === "guide" ? <DocsPanel /> : id ? <ProjectDetail projectId={id} /> : <ProjectsDashboard />}
    </div>
  );
}

function DocsPanel() {
  const docs = [
    { title: "GIDO CLI Quick Start", path: "/docs/quickstart.md", description: "스펙 → 코드 → 검증 워크플로우 5분 가이드" },
    { title: "스펙 작성 가이드", path: "/docs/spec-authoring.md", description: "EARS + RFC 2119 표기법으로 요구사항 작성" },
    { title: "헌법 (Constitution)", path: "/docs/constitution.md", description: "K-TDD, K-SPEC, K-SEC, K-LAW 규칙 전체" },
    { title: "API 레퍼런스", path: "/api/docs", description: "REST API 엔드포인트 (자동 생성)" },
    { title: "플러그인 개발", path: "/docs/plugin-dev.md", description: "스킬/커맨드/에이전트 추가하기" },
  ];

  return (
    <section
      data-testid="docs-panel"
      className="space-y-4"
    >
      <p className="text-sm" style={{ color: "var(--text-muted)" }}>
        GIDO 사용에 필요한 문서와 참조 자료입니다.
      </p>
      <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
        {docs.map((doc) => (
          <a
            key={doc.title}
            href={doc.path}
            target="_blank"
            rel="noopener noreferrer"
            className="rounded-lg border p-4 transition-colors hover:border-current"
            style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
          >
            <h3 className="text-sm font-semibold">{doc.title}</h3>
            <p className="mt-1 text-xs" style={{ color: "var(--text-muted)" }}>{doc.description}</p>
            <code className="mt-2 inline-block text-[10px] font-mono" style={{ color: "var(--brand-primary)" }}>{doc.path}</code>
          </a>
        ))}
      </div>
    </section>
  );
}

function ProjectsDashboard() {
  const [searchParams, setSearchParams] = useSearchParams();
  const createRequested = searchParams.get("create") === "1";
  const [dialogOpen, setDialogOpen] = useState(false);
  const dialogIsOpen = dialogOpen || createRequested;
  const [newProjectName, setNewProjectName] = useState("");
  const [newProjectDomain, setNewProjectDomain] = useState("IT");
  const [creating, setCreating] = useState(false);
  const queryClient = useQueryClient();
  const { data: metrics } = useProjectMetrics();
  const { data: timeline } = useProjectTimeline();
  const { data: projects } = useProjects();

  const handleCreateProject = async () => {
    if (!newProjectName.trim()) {
      alert("프로젝트명을 입력하세요.");
      return;
    }
    setCreating(true);
    try {
      await fetchApi("/projects", {
        method: "POST",
        body: JSON.stringify({ name: newProjectName.trim(), domain: newProjectDomain }),
      });
      await queryClient.invalidateQueries({ queryKey: ["projects"] });
      setNewProjectName("");
      setNewProjectDomain("IT");
      handleDialogOpenChange(false);
    } catch (e) {
      alert(`프로젝트 생성 실패: ${e instanceof Error ? e.message : "알 수 없는 오류"}`);
    } finally {
      setCreating(false);
    }
  };
  const completed = projects.projects.filter((p) => p.progress === 100).length;
  const total = projects.projects.length;
  const active = projects.projects.filter((p) => p.status === "active" || p.status === "approved" || p.progress < 100).length;
  const onHold = projects.projects.filter((p) => p.status === "review" || p.status === "blocked").length;
  const totalRequirements = timeline.months.reduce((sum, month) => sum + month.task_count, 0);
  const avgProgress = total > 0
    ? projects.projects.reduce((sum, p) => sum + p.progress, 0) / total
    : 0;

  const handleDialogOpenChange = (open: boolean) => {
    setDialogOpen(open);
    if (!open && createRequested) {
      const next = new URLSearchParams(searchParams);
      next.delete("create");
      setSearchParams(next, { replace: true });
    }
  };

  const kpis = [
    { label: "현재 프로젝트", value: String(metrics.total_projects), delta: "", icon: "FolderKanban" },
    { label: "진행 중", value: String(active), delta: "", icon: "Activity" },
    { label: "완료됨", value: String(completed), delta: "", icon: "CheckCircle" },
    { label: "보류 중", value: String(onHold), delta: "", icon: "AlertTriangle" },
    { label: "총 요구사항", value: String(totalRequirements), delta: "", icon: "ListChecks" },
    { label: "구현 완료율", value: formatPercent(avgProgress), delta: "", icon: "ShieldCheck" },
    { label: "평균 리드타임", value: "18.4h", delta: "", icon: "Clock" },
    { label: "품질 게이트 통과율", value: "92.1%", delta: "", icon: "BadgeCheck" },
  ];

  const tableRows: ProjectRow[] = projects.projects.map((p) => ({
    id: p.id,
    name: p.name,
    domain: p.domain,
    progress: p.progress,
    team: p.team.join(", "),
    status: p.status,
  }));

  const timelineData = timeline.months.map((m) => ({
    month: m.month.length >= 7 ? m.month.substring(0, 7) : m.month,
    projects: m.project_count,
    tasks: m.task_count,
  }));

  const progressPct = total > 0 ? (completed / total) * 100 : 0;

  // Derive bar chart data from timeline when available, otherwise use fallback
  const weeklyData = timeline.months.length > 0
    ? timeline.months.slice(-5).map((m) => ({
        day: m.month.length >= 7 ? m.month.substring(5, 7) : m.month,
        completed: m.task_count,
        created: m.project_count,
      }))
    : FALLBACK_WEEKLY_DATA;

  return (
    <>
      <section aria-label="Project Stats">
        <div className="grid grid-cols-2 md:grid-cols-4 xl:grid-cols-8 gap-3">
          {kpis.map((kpi) => (
            <KpiCard key={kpi.label} label={kpi.label} value={kpi.value} delta={kpi.delta} icon={kpi.icon} />
          ))}
        </div>
      </section>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <section aria-label="Progress Gauges" className="flex flex-col items-center gap-4">
          <CircularProgress value={progressPct} label="진행률" subtitle={`${completed} / ${total} 완료`} />
          <CircularProgress value={avgProgress} label="팀 성과" subtitle={`${metrics.active_members} on track`} />
        </section>
        <BarChart
          data={weeklyData}
          xAxisKey="day"
          bars={[
            { dataKey: "completed", color: "var(--status-success)", name: "완료" },
            { dataKey: "created", color: "var(--brand-primary)", name: "생성" },
          ]}
          title="주간 진행"
        />
        <LineChart
          data={timelineData}
          xAxisKey="month"
          lines={[
            { dataKey: "projects", color: "var(--brand-primary)", name: "프로젝트" },
            { dataKey: "tasks", color: "var(--brand-accent)", name: "태스크" },
          ]}
          title="프로젝트 타임라인"
        />
      </div>

      <div className="flex items-center justify-between">
        <h2 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
          전체 프로젝트
        </h2>
        <Dialog open={dialogIsOpen} onOpenChange={handleDialogOpenChange}>
          <DialogTrigger asChild>
            <button
              data-testid="create-project-btn"
              className="flex items-center gap-1.5 text-xs font-medium px-3 py-1.5 rounded-md"
              style={{ backgroundColor: "var(--brand-primary)", color: "white" }}
            >
              <Plus className="w-3.5 h-3.5" />
              새 프로젝트
            </button>
          </DialogTrigger>
          <DialogContent data-testid="create-project-dialog">
            <DialogHeader>
              <DialogTitle>새 프로젝트 생성</DialogTitle>
              <DialogDescription>프로젝트 정보를 입력하세요.</DialogDescription>
            </DialogHeader>
            <div className="space-y-3">
              <label className="block text-xs" style={{ color: "var(--text-secondary)" }}>
                프로젝트명
                <input
                  type="text"
                  value={newProjectName}
                  onChange={(e) => setNewProjectName(e.target.value)}
                  className="block w-full mt-1 rounded border px-2 py-1.5 text-sm"
                  style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                  placeholder="my-project"
                />
              </label>
              <label className="block text-xs" style={{ color: "var(--text-secondary)" }}>
                Domain
                <select
                  value={newProjectDomain}
                  onChange={(e) => setNewProjectDomain(e.target.value)}
                  className="block w-full mt-1 rounded border px-2 py-1.5 text-sm"
                  style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                >
                  <option value="IT">IT</option>
                  <option value="공공">공공</option>
                  <option value="금융">금융</option>
                  <option value="유통">유통</option>
                </select>
              </label>
            </div>
            <DialogFooter>
              <button
                type="button"
                disabled={creating}
                className="text-xs font-medium px-4 py-1.5 rounded-md disabled:opacity-50"
                style={{ backgroundColor: "var(--brand-primary)", color: "white" }}
                onClick={handleCreateProject}
              >
                {creating ? "생성 중..." : "생성"}
              </button>
            </DialogFooter>
          </DialogContent>
        </Dialog>
      </div>

      <DataTable columns={PROJECT_COLUMNS} data={tableRows} searchable pageSize={5} />

      <section aria-label="Team Management">
        <div
          data-testid="team-management"
          className="rounded-lg border p-4 space-y-3"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
        >
          <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
            팀 멤버
          </h3>
          <div className="grid grid-cols-1 md:grid-cols-5 gap-3">
            {TEAM_MEMBERS.map((member) => (
              <div
                key={member.id}
                className="flex items-center gap-2 p-2 rounded"
                style={{ backgroundColor: "var(--bg-elevated)" }}
              >
                <div
                  className="w-8 h-8 rounded-full flex items-center justify-center text-xs font-bold"
                  style={{ backgroundColor: "var(--brand-primary)", color: "white" }}
                >
                  {member.name[0]}
                </div>
                <div className="flex-1 min-w-0">
                  <div className="text-xs font-medium truncate" style={{ color: "var(--text-primary)" }}>
                    {member.name}
                  </div>
                  <div className="flex items-center gap-1 text-xs" style={{ color: "var(--text-muted)" }}>
                    <span>{member.role}</span>
                    <span
                      className="w-1.5 h-1.5 rounded-full flex-shrink-0"
                      style={{ backgroundColor: STATUS_COLORS[member.status] ?? "var(--text-muted)" }}
                    />
                  </div>
                </div>
                <span className="text-xs font-mono" style={{ color: "var(--text-muted)" }}>
                  {member.tasks}t
                </span>
              </div>
            ))}
          </div>
        </div>
      </section>
    </>
  );
}

function ProjectDetail({ projectId }: { projectId: string }) {
  const { data: projects } = useProjects();
  const project = projects.projects.find((p) => p.id === projectId);
  const activeStage = project?.status ?? "brainstorm";

  return (
    <div className="space-y-6">
      <WorkflowStrip activeStageId={activeStage} />

      <div className="flex gap-1">
        {WORKFLOW_STAGES.map((s, i) => {
          const stageIdx = WORKFLOW_STAGES.findIndex((st) => st.id === activeStage);
          const isActive = s.id === activeStage;
          const isDone = i < stageIdx;
          return (
            <div
              key={s.id}
              data-testid={`project-stage-${s.id}`}
              className="h-1.5 flex-1 rounded-full"
              style={{
                backgroundColor: isActive
                  ? "var(--brand-primary)"
                  : isDone
                    ? "var(--status-success)"
                    : "var(--border-subtle)",
              }}
            />
          );
        })}
      </div>

      <section
        data-testid="project-workspace"
        className="rounded-lg border p-6"
        style={{
          backgroundColor: "var(--bg-surface)",
          borderColor: "var(--border-default)",
        }}
      >
        <h2
          className="text-lg font-semibold mb-2"
          style={{ color: "var(--text-primary)" }}
        >
          {project?.name ?? projectId} — {activeStage}
        </h2>
        <p className="text-sm" style={{ color: "var(--text-muted)" }}>
          <code className="font-mono">{activeStage}</code> 단계 전체 작업 공간.
        </p>
      </section>
    </div>
  );
}

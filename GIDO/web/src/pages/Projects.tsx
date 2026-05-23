import { useState } from "react";
import { useParams } from "react-router-dom";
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

const KPI_CARDS = [
  { label: "Total Projects", value: "12", delta: "+3", icon: "FolderKanban" },
  { label: "Active", value: "8", delta: "+2", icon: "Activity" },
  { label: "Completed", value: "4", delta: "+1", icon: "CheckCircle" },
  { label: "Team Members", value: "24", delta: "+5", icon: "Users" },
];

const WEEKLY_DATA = [
  { day: "Mon", completed: 3, created: 5 },
  { day: "Tue", completed: 5, created: 2 },
  { day: "Wed", completed: 2, created: 4 },
  { day: "Thu", completed: 7, created: 3 },
  { day: "Fri", completed: 4, created: 6 },
];

const TIMELINE_DATA = [
  { month: "Jan", projects: 3, tasks: 45 },
  { month: "Feb", projects: 5, tasks: 62 },
  { month: "Mar", projects: 4, tasks: 58 },
  { month: "Apr", projects: 7, tasks: 89 },
  { month: "May", projects: 6, tasks: 74 },
  { month: "Jun", projects: 8, tasks: 96 },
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
  { key: "name", label: "Name", sortable: true },
  { key: "domain", label: "Domain", sortable: true },
  {
    key: "progress",
    label: "Progress",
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
          <span className="text-xs" style={{ color: "var(--text-muted)" }}>{pct}%</span>
        </div>
      );
    },
  },
  { key: "team", label: "Team" },
  { key: "status", label: "Status" },
];

const PROJECT_DATA: ProjectRow[] = [
  { id: "PRJ-001", name: "GIDO UX Refactor", domain: "IT", progress: 72, team: "Alice, Bob", status: "active" },
  { id: "PRJ-002", name: "Auth Migration", domain: "공공", progress: 45, team: "Carol", status: "active" },
  { id: "PRJ-003", name: "API Gateway", domain: "금융", progress: 90, team: "Dave, Eve", status: "review" },
  { id: "PRJ-004", name: "Data Pipeline", domain: "IT", progress: 30, team: "Frank", status: "active" },
  { id: "PRJ-005", name: "Mobile App v2", domain: "유통", progress: 100, team: "Grace, Heidi", status: "completed" },
  { id: "PRJ-006", name: "CI/CD Overhaul", domain: "IT", progress: 60, team: "Ivan", status: "active" },
];

const TEAM_MEMBERS = [
  { id: 1, name: "Alice", role: "Lead", status: "active", tasks: 5 },
  { id: 2, name: "Bob", role: "Dev", status: "active", tasks: 3 },
  { id: 3, name: "Carol", role: "QA", status: "away", tasks: 7 },
  { id: 4, name: "Dave", role: "Dev", status: "active", tasks: 4 },
  { id: 5, name: "Eve", role: "Design", status: "active", tasks: 2 },
];

const STATUS_COLORS: Record<string, string> = {
  active: "var(--status-success)",
  away: "var(--status-warning)",
  offline: "var(--text-muted)",
};

const SAMPLE_PROJECTS = [
  { id: "gido-ux-refactor", name: "GIDO UX Refactor", stage: "code-create", domain: "IT" },
  { id: "auth-migration", name: "Auth Migration", stage: "validate", domain: "공공" },
  { id: "api-gateway", name: "API Gateway", stage: "quality-check", domain: "금융" },
];

export default function Projects() {
  const { id } = useParams<{ id?: string }>();

  return (
    <div data-testid="view-root" data-view="projects" className="p-6 space-y-6">
      <h1 className="text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
        Projects
      </h1>

      {id ? <ProjectDetail projectId={id} /> : <ProjectsDashboard />}
    </div>
  );
}

function ProjectsDashboard() {
  const [dialogOpen, setDialogOpen] = useState(false);

  return (
    <>
      {/* KPI Cards */}
      <section aria-label="Project Stats">
        <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
          {KPI_CARDS.map((kpi) => (
            <KpiCard key={kpi.label} label={kpi.label} value={kpi.value} delta={kpi.delta} icon={kpi.icon} />
          ))}
        </div>
      </section>

      {/* CircularProgress + Charts */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        <section aria-label="Progress Gauges" className="flex flex-col items-center gap-4">
          <CircularProgress value={67} label="Progress" subtitle="8 of 12 done" />
          <CircularProgress value={83} label="Team Performance" subtitle="20 / 24 on track" />
        </section>
        <BarChart
          data={WEEKLY_DATA}
          xAxisKey="day"
          bars={[
            { dataKey: "completed", color: "var(--status-success)", name: "Completed" },
            { dataKey: "created", color: "var(--brand-primary)", name: "Created" },
          ]}
          title="Weekly Progress"
        />
        <LineChart
          data={TIMELINE_DATA}
          xAxisKey="month"
          lines={[
            { dataKey: "projects", color: "var(--brand-primary)", name: "Projects" },
            { dataKey: "tasks", color: "var(--brand-accent)", name: "Tasks" },
          ]}
          title="Project Timeline"
        />
      </div>

      {/* Project DataTable + Create Button */}
      <div className="flex items-center justify-between">
        <h2 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
          All Projects
        </h2>
        <Dialog open={dialogOpen} onOpenChange={setDialogOpen}>
          <DialogTrigger asChild>
            <button
              data-testid="create-project-btn"
              className="flex items-center gap-1.5 text-xs font-medium px-3 py-1.5 rounded-md"
              style={{ backgroundColor: "var(--brand-primary)", color: "white" }}
            >
              <Plus className="w-3.5 h-3.5" />
              New Project
            </button>
          </DialogTrigger>
          <DialogContent data-testid="create-project-dialog">
            <DialogHeader>
              <DialogTitle>Create New Project</DialogTitle>
              <DialogDescription>Enter project details to get started.</DialogDescription>
            </DialogHeader>
            <div className="space-y-3">
              <label className="block text-xs" style={{ color: "var(--text-secondary)" }}>
                Project Name
                <input
                  type="text"
                  className="block w-full mt-1 rounded border px-2 py-1.5 text-sm"
                  style={{ backgroundColor: "var(--bg-elevated)", borderColor: "var(--border-default)", color: "var(--text-primary)" }}
                  placeholder="my-project"
                />
              </label>
              <label className="block text-xs" style={{ color: "var(--text-secondary)" }}>
                Domain
                <select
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
                className="text-xs font-medium px-4 py-1.5 rounded-md"
                style={{ backgroundColor: "var(--brand-primary)", color: "white" }}
                onClick={() => setDialogOpen(false)}
              >
                Create
              </button>
            </DialogFooter>
          </DialogContent>
        </Dialog>
      </div>

      <DataTable columns={PROJECT_COLUMNS} data={PROJECT_DATA} searchable pageSize={5} />

      {/* Team Management */}
      <section aria-label="Team Management">
        <div
          data-testid="team-management"
          className="rounded-lg border p-4 space-y-3"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
        >
          <h3 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
            Team Members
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
  const project = SAMPLE_PROJECTS.find((p) => p.id === projectId);
  const activeStage = project?.stage ?? "brainstorm";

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
          Full-width workspace for stage <code className="font-mono">{activeStage}</code>.
        </p>
      </section>
    </div>
  );
}

import { useParams } from "react-router-dom";
import { Card } from "@/components/ui/card";
import { WorkflowStrip } from "@/components/workflow/WorkflowStrip";
import { WORKFLOW_STAGES } from "@/hooks/useWorkflow";
import { FolderKanban } from "lucide-react";

/**
 * Projects — 목록 + 개별 프로젝트 9단계 진입
 *
 * fulfills: G-SFR-IA-002 (ProjectContext/Steering/Mapping/Search/Guide 흡수)
 *           G-UIR-PROJ-001 (진입 시 KPI 없이 타임라인 + 작업면만)
 *
 * /projects       → 프로젝트 목록
 * /projects/:id   → 해당 프로젝트 9단계 타임라인 + 현재 단계 작업면
 * /projects/:id/:tab → 작업면 탭 전환
 */

const SAMPLE_PROJECTS = [
  { id: "gido-ux-refactor", name: "GIDO UX Refactor", stage: "code-create", domain: "IT" },
  { id: "auth-migration", name: "Auth Migration", stage: "validate", domain: "공공" },
  { id: "api-gateway", name: "API Gateway", stage: "quality-check", domain: "금융" },
];

export default function Projects() {
  const { id } = useParams<{ id?: string }>();

  return (
    <div data-testid="view-root" data-view="projects" className="p-6 space-y-6">
      <h1
        className="text-2xl font-semibold"
        style={{ color: "var(--text-primary)" }}
      >
        Projects
      </h1>

      {id ? <ProjectDetail projectId={id} /> : <ProjectList />}
    </div>
  );
}

function ProjectList() {
  return (
    <div data-testid="projects-list" className="grid gap-3">
      {SAMPLE_PROJECTS.map((proj) => (
        <a
          key={proj.id}
          href={`/projects/${proj.id}`}
          className="no-underline"
        >
          <Card
            className="p-4 flex items-center justify-between hover:border-[var(--brand-primary)] transition-colors"
            style={{
              backgroundColor: "var(--card-bg)",
              borderColor: "var(--card-border)",
            }}
          >
            <div className="flex items-center gap-3">
              <FolderKanban
                className="w-5 h-5"
                style={{ color: "var(--brand-primary)" }}
              />
              <div>
                <span
                  className="text-sm font-semibold"
                  style={{ color: "var(--text-primary)" }}
                >
                  {proj.name}
                </span>
                <span
                  className="ml-2 text-xs"
                  style={{ color: "var(--text-muted)" }}
                >
                  {proj.domain}
                </span>
              </div>
            </div>
            <span
              className="text-xs font-medium px-2 py-0.5 rounded-full"
              style={{
                color: "var(--status-info)",
                backgroundColor: "var(--status-info-bg)",
              }}
            >
              {proj.stage}
            </span>
          </Card>
        </a>
      ))}
    </div>
  );
}

function ProjectDetail({ projectId }: { projectId: string }) {
  const project = SAMPLE_PROJECTS.find((p) => p.id === projectId);
  const activeStage = project?.stage ?? "brainstorm";

  return (
    <div className="space-y-6">
      {/* 9단계 타임라인 (브레드크럼 역할) */}
      <WorkflowStrip activeStageId={activeStage} />

      {/* 9단계 인디케이터 바 */}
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

      {/* 현재 단계 작업면 */}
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

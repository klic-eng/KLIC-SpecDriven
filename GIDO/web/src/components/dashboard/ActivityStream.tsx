/**
 * ActivityStream — Overview 활동 스트림 위젯
 *
 * fulfills: G-UIR-OV-005
 * spec validate, code commit, test passed, quality check 등 시간순.
 */

export interface ActivityEntry {
  id: string;
  action: string;
  target: string;
  ts: string;
}

interface ActivityStreamProps {
  activities: ActivityEntry[];
}

function actionIcon(action: string): string {
  if (action.includes("spec") || action.includes("validate")) return "spec";
  if (action.includes("test")) return "test";
  if (action.includes("quality") || action.includes("check")) return "quality";
  if (action.includes("commit") || action.includes("code")) return "code";
  return "default";
}

function actionColor(type: string): string {
  switch (type) {
    case "spec": return "var(--status-info)";
    case "test": return "var(--status-success)";
    case "quality": return "var(--status-warning)";
    case "code": return "var(--brand-primary)";
    default: return "var(--text-muted)";
  }
}

export function ActivityStream({ activities }: ActivityStreamProps) {
  return (
    <section
      aria-label="Activity Stream"
      data-testid="activity-stream"
      className="rounded-lg border p-4 space-y-3"
      style={{
        backgroundColor: "var(--bg-surface)",
        borderColor: "var(--border-default)",
      }}
    >
      <h3
        className="text-sm font-semibold"
        style={{ color: "var(--text-primary)" }}
      >
        Activity
      </h3>

      {activities.length === 0 ? (
        <p className="text-xs" style={{ color: "var(--text-muted)" }}>
          No recent activity.
        </p>
      ) : (
        <div className="space-y-2 max-h-48 overflow-y-auto">
          {activities.map((entry) => {
            const type = actionIcon(entry.action);
            const color = actionColor(type);
            return (
              <div
                key={entry.id}
                className="flex items-start gap-2 text-xs"
              >
                <span
                  className="w-1.5 h-1.5 rounded-full mt-1.5 flex-shrink-0"
                  style={{ backgroundColor: color }}
                />
                <div className="flex-1">
                  <span style={{ color: "var(--text-secondary)" }}>
                    {entry.action}
                  </span>
                  <span
                    className="ml-1 font-mono"
                    style={{ color: "var(--text-muted)" }}
                  >
                    {entry.target}
                  </span>
                </div>
                <span
                  className="flex-shrink-0"
                  style={{ color: "var(--text-muted)" }}
                >
                  {entry.ts}
                </span>
              </div>
            );
          })}
        </div>
      )}
    </section>
  );
}

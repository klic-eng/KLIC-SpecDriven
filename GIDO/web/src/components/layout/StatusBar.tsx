import { useSystemResources } from "@/hooks/useSystemResources";
import { useI18n } from "@/i18n/I18nProvider";

function formatUptime(seconds: number): string {
  if (seconds === 0) return "--";
  const days = Math.floor(seconds / 86400);
  const hours = Math.floor((seconds % 86400) / 3600);
  const mins = Math.floor((seconds % 3600) / 60);
  if (days > 0) return `${days}d ${hours}h`;
  if (hours > 0) return `${hours}h ${mins}m`;
  return `${mins}m`;
}

function getHealthStatus(cpu: number, memory: number) {
  if (cpu === 0 && memory === 0) return { label: "Checking", ok: false };
  if (cpu > 90 || memory > 90) return { label: "Danger", ok: false };
  if (cpu > 70 || memory > 70) return { label: "Warning", ok: false };
  return { label: "Normal", ok: true };
}

function StatusDot({ ok }: { ok: boolean }) {
  return (
    <span
      className="inline-block w-1.5 h-1.5 rounded-full"
      style={{
        backgroundColor: ok ? "var(--status-success)" : "var(--status-danger)",
      }}
    />
  );
}

export function StatusBar() {
  const { data, isError, isFallback } = useSystemResources();
  const { t } = useI18n();

  const env =
    import.meta.env.VITE_APP_ENV || import.meta.env.MODE || "development";
  const serverOk = !isError;
  const health = getHealthStatus(data.cpu_percent, data.memory_percent);

  return (
    <footer
      className="h-7 flex items-center px-4 text-xs border-t shrink-0"
      style={{
        backgroundColor: "var(--sidebar-bg)",
        color: "var(--sidebar-fg)",
        borderColor: "var(--border-default)",
      }}
    >
      <div className="flex items-center w-full">
        <span data-testid="statusbar-brand" style={{ color: "var(--text-muted)" }}>
          GIDO {import.meta.env.VITE_APP_VERSION || "dev"}
        </span>
        <div className="ml-auto flex items-center" data-testid="statusbar-system-items">
          <span className="flex items-center gap-1.5 px-3">
            <span style={{ color: "var(--text-muted)" }}>{t("Environment")}</span>
            <span>{env}</span>
          </span>

          <span style={{ color: "var(--border-default)" }}>│</span>

          <span className="flex items-center gap-1.5 px-3">
            <span style={{ color: "var(--text-muted)" }}>{t("Server")}</span>
            <StatusDot ok={serverOk} />
            <span
              style={{
                color: serverOk
                  ? "var(--status-success)"
                  : "var(--status-danger)",
              }}
            >
              {serverOk ? t("Connected") : t("Disconnected")}
            </span>
          </span>

          <span style={{ color: "var(--border-default)" }}>│</span>

          <span className="flex items-center gap-1.5 px-3">
            <span style={{ color: "var(--text-muted)" }}>{t("Backup")}</span>
            <StatusDot ok={true} />
            <span style={{ color: "var(--status-success)" }}>{t("Latest")}</span>
          </span>

          <span style={{ color: "var(--border-default)" }}>│</span>

          <span className="flex items-center gap-1.5 px-3">
            <span style={{ color: "var(--text-muted)" }}>{t("Uptime")}</span>
            <span>
              {isFallback ? "--" : formatUptime(data.uptime_seconds)}
            </span>
          </span>

          <span style={{ color: "var(--border-default)" }}>│</span>

          <span className="flex items-center gap-1.5 px-3">
            <span style={{ color: "var(--text-muted)" }}>{t("System")}</span>
            <StatusDot ok={health.ok} />
            <span
              style={{
                color: health.ok
                  ? "var(--status-success)"
                  : "var(--status-warning)",
              }}
            >
              {t(health.label)}
            </span>
          </span>
        </div>
      </div>
    </footer>
  );
}

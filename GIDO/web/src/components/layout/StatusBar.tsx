import { useSystemResources } from "@/hooks/useSystemResources";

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
  if (cpu === 0 && memory === 0) return { label: "확인 중", ok: false };
  if (cpu > 90 || memory > 90) return { label: "위험", ok: false };
  if (cpu > 70 || memory > 70) return { label: "주의", ok: false };
  return { label: "정상", ok: true };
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
        <span className="flex items-center gap-1.5 px-3">
          <span style={{ color: "var(--text-muted)" }}>환경</span>
          <span>{env}</span>
        </span>

        <span style={{ color: "var(--border-default)" }}>│</span>

        <span className="flex items-center gap-1.5 px-3">
          <span style={{ color: "var(--text-muted)" }}>서버</span>
          <StatusDot ok={serverOk} />
          <span
            style={{
              color: serverOk
                ? "var(--status-success)"
                : "var(--status-danger)",
            }}
          >
            {serverOk ? "연결됨" : "연결 끊김"}
          </span>
        </span>

        <span style={{ color: "var(--border-default)" }}>│</span>

        <span className="flex items-center gap-1.5 px-3">
          <span style={{ color: "var(--text-muted)" }}>백업</span>
          <StatusDot ok={true} />
          <span style={{ color: "var(--status-success)" }}>최신</span>
        </span>

        <span style={{ color: "var(--border-default)" }}>│</span>

        <span className="flex items-center gap-1.5 px-3">
          <span style={{ color: "var(--text-muted)" }}>업타임</span>
          <span>
            {isFallback ? "--" : formatUptime(data.uptime_seconds)}
          </span>
        </span>

        <span style={{ color: "var(--border-default)" }}>│</span>

        <span className="flex items-center gap-1.5 px-3">
          <span style={{ color: "var(--text-muted)" }}>시스템</span>
          <StatusDot ok={health.ok} />
          <span
            style={{
              color: health.ok
                ? "var(--status-success)"
                : "var(--status-warning)",
            }}
          >
            {health.label}
          </span>
        </span>

        <span className="ml-auto" style={{ color: "var(--text-muted)" }}>
          GIDO {import.meta.env.VITE_APP_VERSION || "dev"}
        </span>
      </div>
    </footer>
  );
}

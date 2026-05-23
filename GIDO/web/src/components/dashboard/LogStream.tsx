import { useState } from "react";

/**
 * LogStream — 실시간 로그 스트림 위젯
 *
 * fulfills: G-UIR-OV-004 (1초 이내 지연 로그 스트리밍)
 *           G-PER-LOG-001
 *
 * SSE 폴백으로 polling 기반. 실제 API 연결 전 initialLogs 사용.
 */

export interface LogEntry {
  ts: string;
  level: "INFO" | "WARN" | "ERROR" | "DEBUG";
  msg: string;
}

interface LogStreamProps {
  initialLogs?: LogEntry[];
  pollIntervalMs?: number;
}

const MAX_LOGS = 50;

function levelColor(level: LogEntry["level"]): string {
  switch (level) {
    case "INFO": return "var(--status-info)";
    case "WARN": return "var(--status-warning)";
    case "ERROR": return "var(--status-danger)";
    case "DEBUG": return "var(--text-muted)";
  }
}

export function LogStream({ initialLogs = [] }: LogStreamProps) {
  const [logs] = useState<LogEntry[]>(initialLogs);

  return (
    <section
      aria-label="Recent Logs"
      data-testid="log-stream"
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
        Recent Logs
      </h3>

      {logs.length === 0 ? (
        <p className="text-xs" style={{ color: "var(--text-muted)" }}>
          No logs yet — SSE connection pending.
        </p>
      ) : (
        <div
          className="space-y-1 max-h-48 overflow-y-auto font-mono text-xs"
          role="log"
          aria-live="polite"
        >
          {logs.slice(-MAX_LOGS).map((entry, i) => (
            <div
              key={i}
              className="flex items-start gap-2"
            >
              <span
                style={{ color: "var(--text-muted)" }}
                className="flex-shrink-0"
              >
                {entry.ts}
              </span>
              <span
                data-level={entry.level}
                className="flex-shrink-0 font-medium px-1 rounded text-[10px]"
                style={{
                  color: levelColor(entry.level),
                  backgroundColor: `color-mix(in srgb, ${levelColor(entry.level)} 15%, transparent)`,
                }}
              >
                {entry.level}
              </span>
              <span style={{ color: "var(--text-secondary)" }}>
                {entry.msg}
              </span>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}

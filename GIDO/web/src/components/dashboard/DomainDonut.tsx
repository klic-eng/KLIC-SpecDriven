/**
 * DomainDonut — 도메인별 프로젝트 분포 도넛 차트
 *
 * fulfills: G-UIR-OV-003 (IT/공공/금융/의료/제조/건설 도넛)
 * SVG conic-gradient 방식 (의존성 없음).
 */

interface DomainData {
  domain: string;
  count: number;
}

interface DomainDonutProps {
  data: DomainData[];
}

const DOMAIN_COLORS = [
  "var(--brand-primary)",
  "var(--brand-accent)",
  "var(--status-warning)",
  "var(--status-success)",
  "var(--status-info)",
  "var(--text-muted)",
];

export function DomainDonut({ data }: DomainDonutProps) {
  const total = data.reduce((sum, d) => sum + d.count, 0);
  const segments = buildSegments(data, total);

  return (
    <section
      aria-label="Domain Distribution"
      data-testid="domain-donut"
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
        Domain Distribution
      </h3>

      <div className="flex items-center gap-4">
        <svg
          viewBox="0 0 36 36"
          className="w-24 h-24 flex-shrink-0"
          role="img"
          aria-label={`Total ${total} projects across ${data.length} domains`}
        >
          {segments.map((seg, i) => (
            <circle
              key={seg.domain}
              cx="18"
              cy="18"
              r="15.915"
              fill="none"
              stroke={DOMAIN_COLORS[i % DOMAIN_COLORS.length]}
              strokeWidth="3.5"
              strokeDasharray={`${seg.percent} ${100 - seg.percent}`}
              strokeDashoffset={-seg.offset}
              className="transition-all duration-300"
            />
          ))}
          <text
            x="18"
            y="18"
            textAnchor="middle"
            dominantBaseline="central"
            className="text-[6px] font-bold"
            fill="var(--text-primary)"
          >
            {total}
          </text>
        </svg>

        <div className="flex flex-col gap-1.5 text-xs">
          {data.map((d, i) => (
            <div key={d.domain} className="flex items-center gap-2">
              <span
                className="w-2.5 h-2.5 rounded-sm flex-shrink-0"
                style={{ backgroundColor: DOMAIN_COLORS[i % DOMAIN_COLORS.length] }}
              />
              <span style={{ color: "var(--text-secondary)" }}>
                {d.domain} ({d.count})
              </span>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}

interface Segment {
  domain: string;
  percent: number;
  offset: number;
}

function buildSegments(data: DomainData[], total: number): Segment[] {
  let offset = 25; // start from top (CSS default is 3 o'clock, offset 25 = top)
  return data
    .filter((d) => d.count > 0)
    .map((d) => {
      const percent = total > 0 ? (d.count / total) * 100 : 0;
      const seg: Segment = { domain: d.domain, percent, offset };
      offset += percent;
      return seg;
    });
}

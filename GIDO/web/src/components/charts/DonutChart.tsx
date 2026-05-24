import {
  PieChart,
  Pie,
  Cell,
  Tooltip,
  ResponsiveContainer,
} from 'recharts';

interface DonutDataItem {
  name: string;
  value: number;
  color?: string;
}

interface DonutChartProps {
  data: DonutDataItem[];
  height?: number;
  title?: string;
  showLegend?: boolean;
  innerRadius?: number;
  outerRadius?: number;
}

const DEFAULT_COLORS = [
  'var(--brand-primary)',
  'var(--brand-accent)',
  'var(--status-success)',
  'var(--status-warning)',
  'var(--status-danger)',
  'var(--status-info)',
];

export function DonutChart({
  data,
  height = 200,
  title,
  showLegend = true,
  innerRadius = 60,
  outerRadius = 80,
}: DonutChartProps) {
  const total = data.reduce((sum, item) => sum + Number(item.value || 0), 0);
  const hasData = total > 0;
  const chartData = hasData
    ? data.filter((item) => Number(item.value || 0) > 0)
    : [{ name: '데이터 없음', value: 1, color: 'var(--bg-inset)' }];
  const clampedOuterRadius = Math.min(outerRadius, Math.max(46, Math.floor(height * 0.34)));
  const clampedInnerRadius = Math.min(innerRadius, Math.max(24, clampedOuterRadius - 20));

  return (
    <div
      data-testid="donut-chart-wrapper"
      className="rounded-lg border p-4"
      style={{
        backgroundColor: 'var(--bg-surface)',
        borderColor: 'var(--border-default)',
      }}
    >
      {title && (
        <h3
          className="text-sm font-semibold mb-3"
          style={{ color: 'var(--text-primary)' }}
        >
          {title}
        </h3>
      )}
      <div
        data-testid="donut-chart-area"
        className="relative"
        style={{ width: '100%', height: `${height}px` }}
      >
        <ResponsiveContainer width="100%" height="100%">
          <PieChart>
            <Pie
              data={chartData}
              cx="50%"
              cy="50%"
              innerRadius={clampedInnerRadius}
              outerRadius={clampedOuterRadius}
              dataKey="value"
              nameKey="name"
              paddingAngle={2}
              isAnimationActive={false}
            >
              {chartData.map((entry, index) => (
                <Cell
                  key={entry.name}
                  fill={entry.color ?? DEFAULT_COLORS[index % DEFAULT_COLORS.length]}
                  stroke="var(--bg-surface)"
                />
              ))}
            </Pie>
            <Tooltip
              contentStyle={{
                backgroundColor: 'var(--bg-elevated)',
                border: '1px solid var(--border-default)',
                color: 'var(--text-primary)',
              }}
            />
          </PieChart>
        </ResponsiveContainer>
        <div
          className="pointer-events-none absolute inset-0 flex flex-col items-center justify-center text-center"
          aria-hidden="true"
        >
          <span className="text-lg font-semibold tabular-nums" style={{ color: 'var(--text-primary)' }}>
            {total}
          </span>
          <span className="text-[11px]" style={{ color: 'var(--text-muted)' }}>
            total
          </span>
        </div>
      </div>
      {showLegend && (
        <div
          data-testid="donut-legend"
          className="mt-3 flex flex-wrap items-center justify-center gap-x-3 gap-y-1 text-xs"
          style={{ color: 'var(--text-secondary)' }}
        >
          {data.map((entry, index) => (
            <span key={entry.name} className="inline-flex items-center gap-1.5">
              <span
                className="h-2.5 w-2.5 rounded-sm"
                style={{ backgroundColor: entry.color ?? DEFAULT_COLORS[index % DEFAULT_COLORS.length] }}
              />
              <span>{entry.name}</span>
            </span>
          ))}
        </div>
      )}
    </div>
  );
}

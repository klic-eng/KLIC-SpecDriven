import {
  BarChart as RechartsBarChart,
  Bar,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
} from 'recharts';

interface BarConfig {
  dataKey: string;
  color: string;
  name?: string;
}

interface BarChartProps {
  data: Record<string, string | number>[];
  xAxisKey: string;
  bars: BarConfig[];
  height?: number;
  title?: string;
  layout?: 'horizontal' | 'vertical';
}

export function BarChart({
  data,
  xAxisKey,
  bars,
  height = 300,
  title,
  layout = 'horizontal',
}: BarChartProps) {
  const isVertical = layout === 'vertical';

  return (
    <div
      data-testid="bar-chart-wrapper"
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
      <div style={{ width: '100%', height: `${height}px` }}>
        <ResponsiveContainer width="100%" height="100%">
          <RechartsBarChart data={data} layout={isVertical ? 'vertical' : 'horizontal'}>
            {isVertical ? (
              <>
                <XAxis type="number" tick={{ fill: 'var(--text-secondary)', fontSize: 12 }} />
                <YAxis dataKey={xAxisKey} type="category" tick={{ fill: 'var(--text-secondary)', fontSize: 12 }} />
              </>
            ) : (
              <>
                <XAxis dataKey={xAxisKey} tick={{ fill: 'var(--text-secondary)', fontSize: 12 }} />
                <YAxis tick={{ fill: 'var(--text-secondary)', fontSize: 12 }} />
              </>
            )}
            <CartesianGrid strokeDasharray="3 3" stroke="var(--border-subtle)" />
            <Tooltip
              contentStyle={{
                backgroundColor: 'var(--bg-elevated)',
                border: '1px solid var(--border-default)',
                color: 'var(--text-primary)',
              }}
            />
            <Legend />
            {bars.map((bar) => (
              <Bar
                key={bar.dataKey}
                dataKey={bar.dataKey}
                fill={bar.color}
                name={bar.name ?? bar.dataKey}
                radius={[4, 4, 0, 0]}
                isAnimationActive={false}
              />
            ))}
          </RechartsBarChart>
        </ResponsiveContainer>
      </div>
    </div>
  );
}

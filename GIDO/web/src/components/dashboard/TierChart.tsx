import { PieChart, Pie, Cell, ResponsiveContainer, Legend, Tooltip } from 'recharts';
import type { TierDistribution } from '../../types/dashboard';
import { useTheme } from '../../hooks/useTheme';

interface TierChartProps {
  data: TierDistribution;
}

const COLORS = {
  mvp: '#525252',     // green
  core: '#525252',    // blue
  product: '#525252', // yellow
  rfp: '#525252',     // red
};

const LABELS = {
  mvp: 'MVP',
  core: 'Core',
  product: 'Product',
  rfp: 'RFP',
};

export function TierChart({ data }: TierChartProps) {
  const { theme } = useTheme();

  const chartData = Object.entries(data).map(([key, value]) => ({
    name: LABELS[key as keyof typeof LABELS],
    value,
    color: COLORS[key as keyof typeof COLORS],
  }));

  const tooltipStyle = {
    backgroundColor: theme === 'dark' ? '#000000' : '#ffffff',
    border: theme === 'dark' ? 'none' : '1px solid #e5e5e5',
    borderRadius: '8px',
    color: theme === 'dark' ? '#ffffff' : '#000000',
  };

  return (
    <div className="p-6 bg-white dark:bg-gray-800  border border-gray-200 dark:border-gray-700">
      <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
        티어별 분포
      </h3>

      <ResponsiveContainer width="100%" height={250}>
        <PieChart>
          <Pie
            data={chartData}
            cx="50%"
            cy="50%"
            innerRadius={60}
            outerRadius={90}
            paddingAngle={2}
            dataKey="value"
          >
            {chartData.map((entry, index) => (
              <Cell key={`cell-${index}`} fill={entry.color} />
            ))}
          </Pie>
          <Tooltip
            contentStyle={tooltipStyle}
          />
          <Legend />
        </PieChart>
      </ResponsiveContainer>
    </div>
  );
}

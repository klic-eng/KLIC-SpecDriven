import { BarChart, Bar, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, Cell } from 'recharts';
import type { CategoryDistribution } from '../../types/dashboard';
import { useTheme } from '../../hooks/useTheme';

interface CategoryChartProps {
  data: CategoryDistribution;
}

const CATEGORY_COLORS: Record<string, string> = {
  'G-SFR': '#22c55e', // 기능
  'G-DAR': '#a855f7', // 데이터
  'G-COR': '#ef4444', // 제약
  'G-PER': '#f97316', // 성능
  'G-INR': '#3b82f6', // 인터페이스
  'G-OPR': '#06b6d4', // 운영
  'G-USR': '#ec4899', // 사용자경험
  'G-TER': '#84cc16', // 테스트
};

export function CategoryChart({ data }: CategoryChartProps) {
  const { theme } = useTheme();

  const chartData = Object.entries(data)
    .map(([key, value]) => ({
      name: key,
      value,
      color: CATEGORY_COLORS[key] || '#6b7280',
    }))
    .sort((a, b) => b.value - a.value);

  const tooltipStyle = {
    backgroundColor: theme === 'dark' ? '#1f2937' : '#ffffff',
    border: theme === 'dark' ? 'none' : '1px solid #e5e7eb',
    borderRadius: '8px',
    color: theme === 'dark' ? '#ffffff' : '#111827',
  };

  return (
    <div className="p-6 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
      <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
        카테고리별 분포
      </h3>

      <ResponsiveContainer width="100%" height={250}>
        <BarChart data={chartData} layout="vertical">
          <CartesianGrid strokeDasharray="3 3" stroke={theme === 'dark' ? '#374151' : '#e5e7eb'} />
          <XAxis type="number" stroke={theme === 'dark' ? '#9ca3af' : '#6b7280'} />
          <YAxis
            type="category"
            dataKey="name"
            stroke={theme === 'dark' ? '#9ca3af' : '#6b7280'}
            width={60}
            tick={{ fontSize: 12, fill: theme === 'dark' ? '#d1d5db' : '#374151' }}
          />
          <Tooltip
            contentStyle={tooltipStyle}
          />
          <Bar dataKey="value" radius={[0, 4, 4, 0]}>
            {chartData.map((entry, index) => (
              <Cell key={`cell-${index}`} fill={entry.color} />
            ))}
          </Bar>
        </BarChart>
      </ResponsiveContainer>
    </div>
  );
}

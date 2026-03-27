import { BarChart, Bar, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, Cell } from 'recharts';
import type { CategoryDistribution } from '../../types/dashboard';
import { useTheme } from '../../hooks/useTheme';

interface CategoryChartProps {
  data: CategoryDistribution;
}

const CATEGORY_COLORS: Record<string, string> = {
  'G-SFR': '#525252', // 기능
  'G-DAR': '#525252', // 데이터
  'G-COR': '#525252', // 제약
  'G-PER': '#525252', // 성능
  'G-INR': '#525252', // 인터페이스
  'G-OPR': '#525252', // 운영
  'G-USR': '#525252', // 사용자경험
  'G-TER': '#525252', // 테스트
};

export function CategoryChart({ data }: CategoryChartProps) {
  const { theme } = useTheme();

  const chartData = Object.entries(data)
    .map(([key, value]) => ({
      name: key,
      value,
      color: CATEGORY_COLORS[key] || '#525252',
    }))
    .sort((a, b) => b.value - a.value);

  const tooltipStyle = {
    backgroundColor: theme === 'dark' ? '#000000' : '#ffffff',
    border: theme === 'dark' ? 'none' : '1px solid #e5e5e5',
    borderRadius: '8px',
    color: theme === 'dark' ? '#ffffff' : '#000000',
  };

  return (
    <div className="p-6 bg-white dark:bg-gray-800  border border-gray-200 dark:border-gray-700">
      <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
        카테고리별 분포
      </h3>

      <ResponsiveContainer width="100%" height={250}>
        <BarChart data={chartData} layout="vertical">
          <CartesianGrid strokeDasharray="3 3" stroke={theme === 'dark' ? '#525252' : '#e5e5e5'} />
          <XAxis type="number" stroke={theme === 'dark' ? '#525252' : '#525252'} />
          <YAxis
            type="category"
            dataKey="name"
            stroke={theme === 'dark' ? '#525252' : '#525252'}
            width={60}
            tick={{ fontSize: 12, fill: theme === 'dark' ? '#e5e5e5' : '#525252' }}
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

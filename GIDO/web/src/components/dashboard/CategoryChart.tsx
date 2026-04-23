import { BarChart, Bar, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, Cell } from 'recharts';
import type { CategoryDistribution } from '../../types/dashboard';
import { useTheme } from '../../hooks/useTheme';

interface CategoryChartProps {
  data: CategoryDistribution;
}

const CATEGORY_COLORS: Record<string, string> = {
  'G-SFR': '#22c55e',
  'G-DAR': '#a855f7',
  'G-COR': '#ef4444',
  'G-PER': '#f97316',
  'G-INR': '#3b82f6',
  'G-OPR': '#06b6d4',
  'G-USR': '#ec4899',
  'G-TER': '#84cc16',
};

const CATEGORY_LABELS: Record<string, string> = {
  'G-SFR': '기능 요구사항',
  'G-ECR': '시스템/배포',
  'G-DAR': '데이터 요구사항',
  'G-SIR': '인터페이스',
  'G-PER': '성능',
  'G-SER': '보안',
  'G-QUR': '품질',
  'G-STR': '표준',
  'G-COR': '제약조건',
  'G-TER': '테스트',
  'G-PMR': '관리',
  'G-PSR': '지원',
  'G-UIR': 'UI 요구사항',
  'G-BIR': 'API 요구사항',
  'G-SNR': '비기능 요구사항',
  'G-INR': '인터페이스',
  'G-OPR': '운영',
  'G-USR': '사용자경험',
};

export function CategoryChart({ data }: CategoryChartProps) {
  const { theme } = useTheme();

  const chartData = Object.entries(data)
    .map(([key, value]) => ({
      name: key,
      label: CATEGORY_LABELS[key] || key,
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

  const barHeight = 28;
  const chartHeight = Math.max(200, chartData.length * barHeight + 40);

  return (
    <div className="p-6 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-xl">
      <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
        카테고리별 분포
      </h3>

      <ResponsiveContainer width="100%" height={chartHeight}>
        <BarChart data={chartData} layout="vertical" margin={{ left: 0, right: 20 }}>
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
            formatter={(value: number, _name: string, props: { payload: { label: string } }) => [
              `${value}개`,
              props.payload.label,
            ]}
            labelFormatter={() => ''}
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

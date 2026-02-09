import { PieChart, Pie, Cell, ResponsiveContainer, Legend, Tooltip } from 'recharts';

interface AcceptanceRateChartProps {
  acceptanceRate: number;
  totalSuggestions: number;
}

const COLORS = {
  accepted: '#10b981',
  rejected: '#ef4444',
  pending: '#f59e0b',
};

export function AcceptanceRateChart({ acceptanceRate, totalSuggestions }: AcceptanceRateChartProps) {
  const accepted = Math.round(totalSuggestions * (acceptanceRate / 100));
  const rejected = Math.round(totalSuggestions * ((100 - acceptanceRate) / 100 * 0.5));
  const pending = totalSuggestions - accepted - rejected;

  const data = [
    { name: '수락', value: Math.max(accepted, 0), color: COLORS.accepted },
    { name: '거절', value: Math.max(rejected, 0), color: COLORS.rejected },
    { name: '대기 중', value: Math.max(pending, 0), color: COLORS.pending },
  ].filter(d => d.value > 0);

  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
      <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
        제안 수락률
      </h3>
      <ResponsiveContainer width="100%" height={200}>
        <PieChart>
          <Pie
            data={data}
            cx="50%"
            cy="50%"
            innerRadius={40}
            outerRadius={70}
            paddingAngle={5}
            dataKey="value"
          >
            {data.map((entry, index) => (
              <Cell key={`cell-${index}`} fill={entry.color} />
            ))}
          </Pie>
          <Tooltip />
          <Legend />
        </PieChart>
      </ResponsiveContainer>
      <div className="mt-4 text-center">
        <p className="text-3xl font-bold text-green-600 dark:text-green-400">{acceptanceRate.toFixed(1)}%</p>
        <p className="text-sm text-gray-500 dark:text-gray-400">수락률</p>
      </div>
    </div>
  );
}

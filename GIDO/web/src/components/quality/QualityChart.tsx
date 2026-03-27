// web/src/components/quality/QualityChart.tsx
import type { MetricScores } from '../../api/quality';

interface QualityChartProps {
  metrics: MetricScores;
}

export function QualityChart({ metrics }: QualityChartProps) {
  const metricData = [
    { name: 'Test', value: metrics.test, color: '', weight: 25 },
    { name: 'Refactor', value: metrics.refactor, color: '', weight: 20 },
    { name: 'Usability', value: metrics.usability, color: '', weight: 20 },
    { name: 'Security', value: metrics.security, color: '', weight: 25 },
    { name: 'Time', value: metrics.time, color: '', weight: 10 },
  ];

  const overall = metricData.reduce((sum, m) => sum + (m.value * m.weight / 100), 0);

  return (
    <div className="space-y-4">
      {/* Overall Score */}
      <div className="bg-white dark:bg-gray-800  p-6 shadow">
        <div className="flex justify-between items-center mb-4">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-white">
            Overall TRUST Score
          </h3>
          <span className="text-3xl font-bold  dark:">
            {overall.toFixed(1)}%
          </span>
        </div>

        {/* Overall Progress Bar */}
        <div className="w-full bg-gray-200 dark:bg-gray-700  h-4">
          <div
            className="bg-gradient-to-r from-blue-500 to-purple-500 h-4  transition-all"
            style={{ width: `${overall}%` }}
          />
        </div>
      </div>

      {/* Individual Metrics */}
      <div className="bg-white dark:bg-gray-800  p-6 shadow">
        <h3 className="text-lg font-semibold text-gray-900 dark:text-white mb-4">
          TRUST Metrics
        </h3>

        <div className="space-y-4">
          {metricData.map((metric) => (
            <div key={metric.name}>
              <div className="flex justify-between mb-1">
                <span className="text-sm font-medium text-gray-700 dark:text-gray-300">
                  {metric.name}
                  <span className="text-gray-500 ml-2">({metric.weight}%)</span>
                </span>
                <span className="text-sm font-bold text-gray-900 dark:text-white">
                  {metric.value.toFixed(1)}%
                </span>
              </div>

              <div className="w-full bg-gray-200 dark:bg-gray-700  h-2">
                <div
                  className={`${metric.color} h-2  transition-all`}
                  style={{ width: `${metric.value}%` }}
                />
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

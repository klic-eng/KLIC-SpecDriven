//! Metric Scores Card Component
//!
//! TRUST 5가지 메트릭을 표시하는 카드 컴포넌트

import { useQualityAnalysis } from '../../api/quality';
import { CheckCircle, AlertTriangle, XCircle } from 'lucide-react';
import clsx from 'clsx';

interface MetricScoresCardProps {
  className?: string;
}

export function MetricScoresCard({ className }: MetricScoresCardProps) {
  const { data: qualityData, isLoading, error } = useQualityAnalysis();

  if (isLoading) {
    return (
      <div className={clsx('bg-white rounded-lg shadow p-6', className)}>
        <div className="animate-pulse">
          <div className="h-6 bg-gray-200 rounded w-1/3 mb-4"></div>
          <div className="grid grid-cols-5 gap-2">
            {[1, 2, 3, 4, 5].map((i) => (
              <div key={i} className="h-20 bg-gray-200 rounded"></div>
            ))}
          </div>
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className={clsx('bg-red-50 border border-red-200 rounded-lg shadow p-6', className)}>
        <h3 className="text-lg font-semibold text-red-800 mb-2">품질 메트릭 오류</h3>
        <p className="text-red-600 text-sm">데이터를 가져올 수 없습니다</p>
      </div>
    );
  }

  if (!qualityData) {
    return null;
  }

  const metrics: Array<{
    key: keyof typeof qualityData.metrics;
    label: string;
    color: string;
  }> = [
    { key: 'test', label: 'Test', color: 'blue' },
    { key: 'refactor', label: 'Refactor', color: 'purple' },
    { key: 'usability', label: 'Usability', color: 'green' },
    { key: 'security', label: 'Security', color: 'red' },
    { key: 'time', label: 'Time', color: 'yellow' },
  ];

  return (
    <div className={clsx('bg-white rounded-lg shadow p-6', className)}>
      <div className="flex items-center justify-between mb-4">
        <h3 className="text-lg font-semibold text-gray-900">TRUST 메트릭</h3>
        <div className={clsx(
          'px-3 py-1 rounded-full text-sm font-medium',
          qualityData.trust_score >= 80 && 'bg-green-100 text-green-700',
          qualityData.trust_score >= 60 && qualityData.trust_score < 80 && 'bg-yellow-100 text-yellow-700',
          qualityData.trust_score < 60 && 'bg-red-100 text-red-700'
        )}>
          {qualityData.grade} • {qualityData.trust_score.toFixed(0)}점
        </div>
      </div>

      <div className="grid grid-cols-5 gap-3">
        {metrics.map((metric) => {
          const score = qualityData.metrics[metric.key];
          const status = score >= 80 ? 'good' : score >= 60 ? 'warning' : 'critical';

          return (
            <MetricBar
              key={metric.key}
              label={metric.label}
              score={score}
              color={metric.color}
              status={status}
            />
          );
        })}
      </div>

      <div className="mt-4 pt-4 border-t border-gray-200 flex items-center justify-between text-sm text-gray-600">
        <span>{qualityData.file_count}파일 분석</span>
        <span>{qualityData.violation_count}건 위반</span>
      </div>
    </div>
  );
}

interface MetricBarProps {
  label: string;
  score: number;
  color: string;
  status: 'good' | 'warning' | 'critical';
}

function MetricBar({ label, score, color, status }: MetricBarProps) {
  const colorClasses = {
    blue: {
      bg: 'bg-blue-500',
      light: 'bg-blue-100',
      text: 'text-blue-700',
    },
    purple: {
      bg: 'bg-purple-500',
      light: 'bg-purple-100',
      text: 'text-purple-700',
    },
    green: {
      bg: 'bg-green-500',
      light: 'bg-green-100',
      text: 'text-green-700',
    },
    red: {
      bg: 'bg-red-500',
      light: 'bg-red-100',
      text: 'text-red-700',
    },
    yellow: {
      bg: 'bg-yellow-500',
      light: 'bg-yellow-100',
      text: 'text-yellow-700',
    },
  };

  const colors = colorClasses[color as keyof typeof colorClasses];

  return (
    <div className="flex flex-col items-center p-3 bg-gray-50 rounded-lg">
      <div className="text-xs font-medium text-gray-600 mb-2">{label}</div>

      {/* Circular progress indicator */}
      <div className="relative w-12 h-12 mb-2">
        <svg className="w-12 h-12 transform -rotate-90">
          <circle
            cx="24"
            cy="24"
            r="20"
            stroke="currentColor"
            strokeWidth="4"
            fill="none"
            className={colors.light}
          />
          <circle
            cx="24"
            cy="24"
            r="20"
            stroke="currentColor"
            strokeWidth="4"
            fill="none"
            strokeDasharray={`${score * 1.256} 125.6`}
            className={colors.bg}
          />
        </svg>
        <div className="absolute inset-0 flex items-center justify-center">
          <span className={clsx('text-xs font-bold', colors.text)}>
            {score.toFixed(0)}
          </span>
        </div>
      </div>

      {/* Status icon */}
      <div className="mt-1">
        {status === 'good' && <CheckCircle className="w-4 h-4 text-green-500" />}
        {status === 'warning' && <AlertTriangle className="w-4 h-4 text-yellow-500" />}
        {status === 'critical' && <XCircle className="w-4 h-4 text-red-500" />}
      </div>
    </div>
  );
}

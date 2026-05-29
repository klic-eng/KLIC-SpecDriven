//! Metric Scores Card Component
//!
//! TRUST 5가지 메트릭을 표시하는 카드 컴포넌트

import { useQualityAnalysis } from '../../api/quality';
import { CheckCircle, AlertTriangle, XCircle } from 'lucide-react';
import clsx from 'clsx';
import { formatDecimal, formatScore } from '../../lib/number-format';

interface MetricScoresCardProps {
  className?: string;
}

export function MetricScoresCard({ className }: MetricScoresCardProps) {
  const { data: qualityData, isLoading, error } = useQualityAnalysis();

  if (isLoading) {
    return (
      <div className={clsx('bg-white  shadow p-6', className)}>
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
      <div className={clsx(' border   shadow p-6', className)}>
        <h3 className="text-lg font-semibold  mb-2">품질 메트릭 오류</h3>
        <p className=" text-sm">데이터를 가져올 수 없습니다</p>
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
    <div className={clsx('bg-white  shadow p-6', className)}>
      <div className="flex items-center justify-between mb-4">
        <h3 className="text-lg font-semibold text-gray-900">TRUST 메트릭</h3>
        <div className={clsx(
          'px-3 py-1  text-sm font-medium',
          qualityData.trust_score >= 80 && ' ',
          qualityData.trust_score >= 60 && qualityData.trust_score < 80 && ' ',
          qualityData.trust_score < 60 && ' '
        )}>
          {qualityData.grade} • {formatScore(qualityData.trust_score)}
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
      bg: '',
      light: '',
      text: '',
    },
    purple: {
      bg: '',
      light: '',
      text: '',
    },
    green: {
      bg: '',
      light: '',
      text: '',
    },
    red: {
      bg: '',
      light: '',
      text: '',
    },
    yellow: {
      bg: '',
      light: '',
      text: '',
    },
  };

  const colors = colorClasses[color as keyof typeof colorClasses];

  return (
    <div className="flex flex-col items-center p-3 bg-gray-50 ">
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
            {formatDecimal(score)}
          </span>
        </div>
      </div>

      {/* Status icon */}
      <div className="mt-1">
        {status === 'good' && <CheckCircle className="w-4 h-4 " />}
        {status === 'warning' && <AlertTriangle className="w-4 h-4 " />}
        {status === 'critical' && <XCircle className="w-4 h-4 " />}
      </div>
    </div>
  );
}

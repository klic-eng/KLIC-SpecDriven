//! Quality Trends Chart Component
//!
//! 품질 트렌드를 시각화하는 라인 차트 컴포넌트

import { useQualityTrends } from '../../api/quality';
import { TrendingUp, TrendingDown, Minus } from 'lucide-react';
import clsx from 'clsx';

interface QualityTrendsChartProps {
  spec?: string;
  days?: number;
}

export function QualityTrendsChart({ spec, days = 30 }: QualityTrendsChartProps) {
  const { data: trends, isLoading, error } = useQualityTrends(spec, days);

  if (isLoading) {
    return (
      <div className="bg-white rounded-lg shadow p-6 animate-pulse">
        <div className="h-6 bg-gray-200 rounded w-1/3 mb-4"></div>
        <div className="h-48 bg-gray-200 rounded"></div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="bg-red-50 border border-red-200 rounded-lg shadow p-6">
        <h3 className="text-lg font-semibold text-red-800 mb-2">품질 트렌드 오류</h3>
        <p className="text-red-600 text-sm">데이터를 가져올 수 없습니다</p>
      </div>
    );
  }

  if (!trends || trends.length === 0) {
    return (
      <div className="bg-gray-50 border border-gray-200 rounded-lg shadow p-6">
        <h3 className="text-lg font-semibold text-gray-800 mb-2">품질 트렌드</h3>
        <p className="text-gray-600 text-sm">데이터가 없습니다</p>
      </div>
    );
  }

  // Calculate overall trend
  const overallChange = trends.reduce((sum, t) => sum + t.change_percent, 0) / trends.length;
  const trendType = overallChange > 5 ? 'improving' : overallChange < -5 ? 'declining' : 'stable';

  return (
    <div className="bg-white rounded-lg shadow p-6">
      <div className="flex items-center justify-between mb-4">
        <h3 className="text-lg font-semibold text-gray-900">품질 트렌드</h3>
        <div className={clsx(
          'flex items-center gap-1 px-3 py-1 rounded-full text-sm font-medium',
          trendType === 'improving' && 'bg-green-100 text-green-700',
          trendType === 'declining' && 'bg-red-100 text-red-700',
          trendType === 'stable' && 'bg-gray-100 text-gray-700'
        )}>
          {trendType === 'improving' && <TrendingUp className="w-4 h-4" />}
          {trendType === 'declining' && <TrendingDown className="w-4 h-4" />}
          {trendType === 'stable' && <Minus className="w-4 h-4" />}
          {overallChange >= 0 ? '+' : ''}{overallChange.toFixed(1)}%
        </div>
      </div>

      <div className="space-y-4">
        {trends.map((trend) => (
          <TrendItem key={trend.spec_id} trend={trend} />
        ))}
      </div>

      <div className="mt-4 pt-4 border-t border-gray-200 text-xs text-gray-500">
        {days}일간 데이터 • {trends.length}개 스펙
      </div>
    </div>
  );
}

interface TrendItemProps {
  trend: {
    spec_id: string;
    latest_score: number;
    earliest_score: number;
    change_percent: number;
    snapshots: Array<{ trust_score: number; date: string }>;
    trend: 'improving' | 'declining' | 'stable';
  };
}

function TrendItem({ trend }: TrendItemProps) {
  const maxScore = 100;
  const minScore = Math.min(...trend.snapshots.map(s => s.trust_score), 50);
  const range = maxScore - minScore;

  // Generate simple SVG chart
  const points = trend.snapshots.map((s, i) => {
    const x = (i / (trend.snapshots.length - 1)) * 100;
    const y = 100 - ((s.trust_score - minScore) / range) * 100;
    return `${x},${y}`;
  }).join(' ');

  return (
    <div className="p-4 bg-gray-50 rounded-lg">
      <div className="flex items-center justify-between mb-2">
        <div>
          <span className="font-medium text-gray-900">{trend.spec_id}</span>
          <div className="flex items-center gap-2 mt-1">
            <span className="text-sm text-gray-600">
              {trend.earliest_score.toFixed(1)} → {trend.latest_score.toFixed(1)}
            </span>
            <span className={clsx(
              'text-xs font-medium',
              trend.trend === 'improving' && 'text-green-600',
              trend.trend === 'declining' && 'text-red-600',
              trend.trend === 'stable' && 'text-gray-600'
            )}>
              {trend.change_percent >= 0 ? '+' : ''}{trend.change_percent.toFixed(1)}%
            </span>
          </div>
        </div>
        {trend.trend === 'improving' && <TrendingUp className="w-5 h-5 text-green-500" />}
        {trend.trend === 'declining' && <TrendingDown className="w-5 h-5 text-red-500" />}
        {trend.trend === 'stable' && <Minus className="w-5 h-5 text-gray-500" />}
      </div>

      {/* Mini Sparkline Chart */}
      <div className="h-16 relative">
        <svg
          viewBox="0 0 100 100"
          preserveAspectRatio="none"
          className="w-full h-full"
        >
          <polyline
            points={points}
            fill="none"
            stroke={trend.trend === 'improving' ? '#22c55e' : trend.trend === 'declining' ? '#ef4444' : '#6b7280'}
            strokeWidth="2"
          />
        </svg>
      </div>
    </div>
  );
}

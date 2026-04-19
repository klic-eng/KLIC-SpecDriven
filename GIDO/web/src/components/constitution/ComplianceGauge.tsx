import clsx from 'clsx';

interface ComplianceGaugeProps {
  rate: number;
  size?: 'sm' | 'md' | 'lg';
}

export function ComplianceGauge({ rate, size = 'md' }: ComplianceGaugeProps) {
  const radius = size === 'sm' ? 40 : size === 'md' ? 60 : 80;
  const strokeWidth = size === 'sm' ? 6 : size === 'md' ? 8 : 10;
  const circumference = 2 * Math.PI * radius;
  const offset = circumference - (rate / 100) * circumference;

  const getColor = () => {
    if (rate === 100) return 'text-green-500 dark:text-green-400';
    if (rate >= 80) return 'text-blue-500 dark:text-blue-400';
    if (rate >= 60) return 'text-yellow-500 dark:text-yellow-400';
    return 'text-red-500 dark:text-red-400';
  };

  const sizeClasses = {
    sm: 'w-24 h-24',
    md: 'w-36 h-36',
    lg: 'w-48 h-48',
  };

  const textSizes = {
    sm: 'text-xl',
    md: 'text-3xl',
    lg: 'text-4xl',
  };

  return (
    <div className={clsx('relative', sizeClasses[size])}>
      <svg className="w-full h-full transform -rotate-90">
        {/* 배경 원 */}
        <circle
          cx="50%"
          cy="50%"
          r={radius}
          fill="none"
          stroke="currentColor"
          strokeWidth={strokeWidth}
          className="text-gray-200 dark:text-gray-700"
        />
        {/* 진행 원 */}
        <circle
          cx="50%"
          cy="50%"
          r={radius}
          fill="none"
          stroke="currentColor"
          strokeWidth={strokeWidth}
          strokeDasharray={circumference}
          strokeDashoffset={offset}
          strokeLinecap="round"
          className={clsx('transition-all duration-75', getColor())}
        />
      </svg>

      {/* 중앙 텍스트 */}
      <div className="absolute inset-0 flex items-center justify-center">
        <span className={clsx('font-bold text-gray-900 dark:text-gray-100', textSizes[size])}>
          {rate.toFixed(0)}%
        </span>
      </div>
    </div>
  );
}

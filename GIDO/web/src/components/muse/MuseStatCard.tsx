import type { LucideIcon } from 'lucide-react';

interface MuseStatCardProps {
  icon: LucideIcon;
  label: string;
  value: number | string;
  change?: number;
  color: 'blue' | 'green' | 'purple' | 'orange' | 'red';
}

const bgColorClasses = {
  blue: ' dark:',
  green: ' dark:',
  purple: ' dark:',
  orange: ' dark:',
  red: ' dark:',
};

export function MuseStatCard({ icon: Icon, label, value, change, color }: MuseStatCardProps) {
  const bgColors = bgColorClasses[color];

  return (
    <div className="bg-white dark:bg-gray-800  p-4  border border-gray-200 dark:border-gray-700">
      <div className="flex items-start justify-between">
        <div className="flex-1">
          <p className="text-sm text-gray-500 dark:text-gray-400">{label}</p>
          <p className="text-2xl font-bold text-gray-900 dark:text-gray-100 mt-1">
            {typeof value === 'number' ? value.toLocaleString() : value}
          </p>
          {change !== undefined && (
            <p className={`text-sm mt-1 ${change >= 0 ? ' dark:' : ' dark:'}`}>
              {change >= 0 ? '+' : ''}{change}%
            </p>
          )}
        </div>
        <div className={`p-2  ${bgColors} bg-opacity-10`}>
          <Icon className="w-5 h-5" />
        </div>
      </div>
    </div>
  );
}

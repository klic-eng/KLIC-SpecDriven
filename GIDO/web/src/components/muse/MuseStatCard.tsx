import type { LucideIcon } from 'lucide-react';

interface MuseStatCardProps {
  icon: LucideIcon;
  label: string;
  value: number | string;
  change?: number;
  color: 'blue' | 'green' | 'purple' | 'orange' | 'red';
}

const bgColorClasses = {
  blue: 'bg-blue-500 dark:bg-blue-600',
  green: 'bg-green-500 dark:bg-green-600',
  purple: 'bg-purple-500 dark:bg-purple-600',
  orange: 'bg-orange-500 dark:bg-orange-600',
  red: 'bg-red-500 dark:bg-red-600',
};

export function MuseStatCard({ icon: Icon, label, value, change, color }: MuseStatCardProps) {
  const bgColors = bgColorClasses[color];

  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
      <div className="flex items-start justify-between">
        <div className="flex-1">
          <p className="text-sm text-gray-500 dark:text-gray-400">{label}</p>
          <p className="text-2xl font-bold text-gray-900 dark:text-gray-100 mt-1">
            {typeof value === 'number' ? value.toLocaleString() : value}
          </p>
          {change !== undefined && (
            <p className={`text-sm mt-1 ${change >= 0 ? 'text-green-600 dark:text-green-400' : 'text-red-600 dark:text-red-400'}`}>
              {change >= 0 ? '+' : ''}{change}%
            </p>
          )}
        </div>
        <div className={`p-2 rounded-lg ${bgColors} bg-opacity-10`}>
          <Icon className="w-5 h-5" />
        </div>
      </div>
    </div>
  );
}

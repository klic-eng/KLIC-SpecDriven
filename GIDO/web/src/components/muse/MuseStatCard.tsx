import type { LucideIcon } from 'lucide-react';

interface MuseStatCardProps {
  icon: LucideIcon;
  label: string;
  value: number | string;
  change?: number;
  color: 'blue' | 'green' | 'purple' | 'orange' | 'red';
}

const bgColorClasses = {
  blue: 'bg-blue-100 dark:bg-blue-900/30 text-blue-600 dark:text-blue-400',
  green: 'bg-green-100 dark:bg-green-900/30 text-green-600 dark:text-green-400',
  purple: 'bg-purple-100 dark:bg-purple-900/30 text-purple-600 dark:text-purple-400',
  orange: 'bg-orange-100 dark:bg-orange-900/30 text-orange-600 dark:text-orange-400',
  red: 'bg-red-100 dark:bg-red-900/30 text-red-600 dark:text-red-400',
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
            <p className={`text-sm mt-1 ${change >= 0 ? 'text-green-600 dark:text-green-400' : 'text-red-600 dark:text-red-400'}`}>
              {change >= 0 ? '+' : ''}{change}%
            </p>
          )}
        </div>
        <div className={`p-2 rounded-lg ${bgColors}`}>
          <Icon className="w-5 h-5" />
        </div>
      </div>
    </div>
  );
}

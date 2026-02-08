import { useQuery } from '@tanstack/react-query';
import { getMuseStatus, museKeys } from '../api/muse';
import { MuseStatCard } from '../components/muse/MuseStatCard';
import { AcceptanceRateChart } from '../components/muse/AcceptanceRateChart';
import {
  Database,
  Lightbulb,
  Brain,
  Bell,
  TrendingUp,
  Activity
} from 'lucide-react';

export function MuseDashboard() {
  const { data: status, isLoading, error } = useQuery({
    queryKey: museKeys.status,
    queryFn: getMuseStatus,
    refetchInterval: 30000, // 30초마다 갱신
  });

  if (isLoading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg p-4">
        <p className="text-red-600 dark:text-red-400">Failed to load MUSE status</p>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      {/* Header */}
      <div>
        <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
          MUSE Dashboard
        </h1>
        <p className="text-gray-600 dark:text-gray-400 mt-1">
          Memory-Understanding-Skill-Evolution System
        </p>
      </div>

      {/* Stats Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <MuseStatCard
          icon={Database}
          label="Total Observations"
          value={status?.total_observations || 0}
          color="blue"
        />
        <MuseStatCard
          icon={Lightbulb}
          label="Detected Patterns"
          value={status?.total_patterns || 0}
          color="green"
        />
        <MuseStatCard
          icon={Brain}
          label="Learned Instincts"
          value={status?.total_instincts || 0}
          color="purple"
        />
        <MuseStatCard
          icon={Bell}
          label="Pending Suggestions"
          value={status?.total_suggestions || 0}
          color="orange"
        />
      </div>

      {/* Charts Row */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <AcceptanceRateChart
          acceptanceRate={status?.acceptance_rate || 0}
          totalSuggestions={status?.total_suggestions || 0}
        />

        {/* Active Domains */}
        <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
            Active Domains
          </h3>
          <div className="space-y-2">
            {(status?.active_domains || []).map((domain) => (
              <div
                key={domain}
                className="flex items-center gap-2 px-3 py-2 bg-gray-50 dark:bg-gray-700 rounded-lg"
              >
                <Activity className="w-4 h-4 text-green-500" />
                <span className="text-gray-900 dark:text-gray-100">{domain}</span>
              </div>
            ))}
            {(status?.active_domains.length === 0) && (
              <p className="text-sm text-gray-500 dark:text-gray-400 text-center py-4">
                No active domains yet
              </p>
            )}
          </div>
        </div>
      </div>

      {/* Quick Actions */}
      <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
        <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
          Quick Actions
        </h3>
        <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
          <a
            href="/muse/patterns"
            className="flex flex-col items-center gap-2 p-3 bg-blue-50 dark:bg-blue-900/20 rounded-lg hover:bg-blue-100 dark:hover:bg-blue-900/30 transition-colors"
          >
            <Lightbulb className="w-5 h-5 text-blue-600 dark:text-blue-400" />
            <span className="text-sm text-gray-900 dark:text-gray-100">Patterns</span>
          </a>
          <a
            href="/muse/instincts"
            className="flex flex-col items-center gap-2 p-3 bg-purple-50 dark:bg-purple-900/20 rounded-lg hover:bg-purple-100 dark:hover:bg-purple-900/30 transition-colors"
          >
            <Brain className="w-5 h-5 text-purple-600 dark:text-purple-400" />
            <span className="text-sm text-gray-900 dark:text-gray-100">Instincts</span>
          </a>
          <a
            href="/muse/search"
            className="flex flex-col items-center gap-2 p-3 bg-green-50 dark:bg-green-900/20 rounded-lg hover:bg-green-100 dark:hover:bg-green-900/30 transition-colors"
          >
            <TrendingUp className="w-5 h-5 text-green-600 dark:text-green-400" />
            <span className="text-sm text-gray-900 dark:text-gray-100">Search</span>
          </a>
          <a
            href="/muse/memory"
            className="flex flex-col items-center gap-2 p-3 bg-orange-50 dark:bg-orange-900/20 rounded-lg hover:bg-orange-100 dark:hover:bg-orange-900/30 transition-colors"
          >
            <Database className="w-5 h-5 text-orange-600 dark:text-orange-400" />
            <span className="text-sm text-gray-900 dark:text-gray-100">Memory</span>
          </a>
        </div>
      </div>
    </div>
  );
}

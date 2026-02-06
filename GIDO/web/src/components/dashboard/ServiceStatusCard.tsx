import { useState, useEffect } from 'react';
import { Shield, Activity, Clock, CheckCircle, AlertCircle, XCircle } from 'lucide-react';
import clsx from 'clsx';

type ServiceStatus = 'healthy' | 'degraded' | 'down';

interface ServiceInfo {
  status: ServiceStatus;
  operations: string[];
  latency_ms: number;
}

interface ServiceStatusResponse {
  services: Record<string, ServiceInfo>;
  total_operations: number;
  healthy_services: number;
  average_latency_ms: number;
  version: string;
}

interface ServiceStatusCardProps {
  className?: string;
}

export function ServiceStatusCard({ className }: ServiceStatusCardProps) {
  const [data, setData] = useState<ServiceStatusResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const fetchStatus = async () => {
      try {
        setLoading(true);
        const response = await fetch('/api/service-status');
        if (!response.ok) throw new Error('Failed to fetch service status');
        const result = await response.json();
        setData(result);
        setError(null);
      } catch (err) {
        setError(err instanceof Error ? err.message : 'Unknown error');
      } finally {
        setLoading(false);
      }
    };

    fetchStatus();
    // Refresh every 30 seconds
    const interval = setInterval(fetchStatus, 30000);
    return () => clearInterval(interval);
  }, []);

  if (loading) {
    return (
      <div className={clsx('p-6 rounded-xl bg-white dark:bg-gray-800', className)}>
        <div className="flex items-center gap-3 mb-4">
          <Activity className="w-5 h-5 text-gray-400 animate-pulse" />
          <h3 className="text-lg font-semibold">Service Layer</h3>
        </div>
        <div className="space-y-3">
          {[1, 2, 3, 4].map((i) => (
            <div key={i} className="h-12 bg-gray-100 dark:bg-gray-700 rounded-lg animate-pulse" />
          ))}
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className={clsx('p-6 rounded-xl bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800', className)}>
        <div className="flex items-center gap-3 mb-2">
          <XCircle className="w-5 h-5 text-red-500" />
          <h3 className="text-lg font-semibold text-red-700 dark:text-red-400">Service Layer Unavailable</h3>
        </div>
        <p className="text-sm text-red-600 dark:text-red-400">{error || 'Failed to load service status'}</p>
      </div>
    );
  }

  const allHealthy = data.healthy_services === 4;
  const healthStatus = allHealthy ? 'healthy' : data.healthy_services >= 2 ? 'degraded' : 'down';

  return (
    <div className={clsx(
      'p-6 rounded-xl bg-white dark:bg-gray-800 border-2 transition-colors',
      healthStatus === 'healthy' && 'border-green-500',
      healthStatus === 'degraded' && 'border-yellow-500',
      healthStatus === 'down' && 'border-red-500',
      className
    )}>
      {/* Header */}
      <div className="flex items-center justify-between mb-4">
        <div className="flex items-center gap-3">
          <Shield className={clsx(
            'w-5 h-5',
            healthStatus === 'healthy' && 'text-green-500',
            healthStatus === 'degraded' && 'text-yellow-500',
            healthStatus === 'down' && 'text-red-500'
          )} />
          <h3 className="text-lg font-semibold">Service Layer</h3>
        </div>
        <div className={clsx(
          'flex items-center gap-1.5 px-3 py-1 rounded-full text-sm font-medium',
          healthStatus === 'healthy' && 'bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400',
          healthStatus === 'degraded' && 'bg-yellow-100 text-yellow-700 dark:bg-yellow-900/30 dark:text-yellow-400',
          healthStatus === 'down' && 'bg-red-100 text-red-700 dark:bg-red-900/30 dark:text-red-400'
        )}>
          {healthStatus === 'healthy' && <CheckCircle className="w-4 h-4" />}
          {healthStatus === 'degraded' && <AlertCircle className="w-4 h-4" />}
          {healthStatus === 'down' && <XCircle className="w-4 h-4" />}
          {data.healthy_services}/4 Services
        </div>
      </div>

      {/* Services List */}
      <div className="space-y-3">
        {Object.entries(data.services).map(([name, info]) => (
          <ServiceItem key={name} name={name} info={info} />
        ))}
      </div>

      {/* Footer */}
      <div className="mt-4 pt-4 border-t border-gray-200 dark:border-gray-700">
        <div className="flex items-center justify-between text-sm">
          <span className="text-gray-500 dark:text-gray-400">
            {data.total_operations} operations
          </span>
          <div className="flex items-center gap-1.5 text-gray-500 dark:text-gray-400">
            <Clock className="w-4 h-4" />
            <span>{data.average_latency_ms.toFixed(0)}ms avg</span>
          </div>
          <span className="text-gray-400 dark:text-gray-500 text-xs">
            v{data.version}
          </span>
        </div>
      </div>
    </div>
  );
}

interface ServiceItemProps {
  name: string;
  info: ServiceInfo;
}

function ServiceItem({ name, info }: ServiceItemProps) {
  return (
    <div className="flex items-center justify-between p-3 rounded-lg bg-gray-50 dark:bg-gray-900/50">
      <div className="flex items-center gap-3">
        <StatusDot status={info.status} />
        <div>
          <div className="font-medium text-sm">{name}</div>
          <div className="text-xs text-gray-500 dark:text-gray-400">
            {info.operations.length} operations
          </div>
        </div>
      </div>
      <div className="flex items-center gap-2">
        <div className={clsx(
          'text-xs font-medium',
          info.latency_ms < 30 && 'text-green-600 dark:text-green-400',
          info.latency_ms < 50 && 'text-yellow-600 dark:text-yellow-400',
          info.latency_ms >= 50 && 'text-red-600 dark:text-red-400'
        )}>
          {info.latency_ms}ms
        </div>
      </div>
    </div>
  );
}

interface StatusDotProps {
  status: ServiceStatus;
}

function StatusDot({ status }: StatusDotProps) {
  return (
    <div className={clsx(
      'w-2.5 h-2.5 rounded-full',
      status === 'healthy' && 'bg-green-500 shadow-lg shadow-green-500/50',
      status === 'degraded' && 'bg-yellow-500 shadow-lg shadow-yellow-500/50',
      status === 'down' && 'bg-red-500 shadow-lg shadow-red-500/50'
    )} />
  );
}

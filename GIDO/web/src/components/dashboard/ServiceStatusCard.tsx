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
      <div className={clsx('p-6  bg-white dark:bg-gray-800', className)}>
        <div className="flex items-center gap-3 mb-4">
          <Activity className="w-5 h-5 text-gray-400 animate-pulse" />
          <h3 className="text-lg font-semibold">Service Layer</h3>
        </div>
        <div className="space-y-3">
          {[1, 2, 3, 4].map((i) => (
            <div key={i} className="h-12 bg-gray-100 dark:bg-gray-700  animate-pulse" />
          ))}
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className={clsx('p-6   dark:/20 border  dark:', className)}>
        <div className="flex items-center gap-3 mb-2">
          <XCircle className="w-5 h-5 " />
          <h3 className="text-lg font-semibold  dark:">Service Layer Unavailable</h3>
        </div>
        <p className="text-sm  dark:">{error || 'Failed to load service status'}</p>
      </div>
    );
  }

  const allHealthy = data.healthy_services === 4;
  const healthStatus = allHealthy ? 'healthy' : data.healthy_services >= 2 ? 'degraded' : 'down';

  return (
    <div className={clsx(
      'p-6  bg-white dark:bg-gray-800 border-2 transition-colors',
      healthStatus === 'healthy' && '',
      healthStatus === 'degraded' && '',
      healthStatus === 'down' && '',
      className
    )}>
      {/* Header */}
      <div className="flex items-center justify-between mb-4">
        <div className="flex items-center gap-3">
          <Shield className={clsx(
            'w-5 h-5',
            healthStatus === 'healthy' && '',
            healthStatus === 'degraded' && '',
            healthStatus === 'down' && ''
          )} />
          <h3 className="text-lg font-semibold">Service Layer</h3>
        </div>
        <div className={clsx(
          'flex items-center gap-1.5 px-3 py-1  text-sm font-medium',
          healthStatus === 'healthy' && '  dark:/30 dark:',
          healthStatus === 'degraded' && '  dark:/30 dark:',
          healthStatus === 'down' && '  dark:/30 dark:'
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
    <div className="flex items-center justify-between p-3  bg-gray-50 dark:bg-gray-900/50">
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
          info.latency_ms < 30 && ' dark:',
          info.latency_ms < 50 && ' dark:',
          info.latency_ms >= 50 && ' dark:'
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
      'w-2.5 h-2.5 ',
      status === 'healthy' && '  /50',
      status === 'degraded' && '  /50',
      status === 'down' && '  /50'
    )} />
  );
}

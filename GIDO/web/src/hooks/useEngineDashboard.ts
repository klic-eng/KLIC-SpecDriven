import { useQuery } from "@tanstack/react-query";
import { fetchEngineDashboard, type EngineDashboardResponse } from "@/api/engines";

function fallbackDashboard(engineId: string): EngineDashboardResponse {
  return {
    id: engineId,
    name: engineId.toUpperCase(),
    description: "엔진 대시보드 데이터를 불러오는 중입니다.",
    status: "offline",
    uptime_seconds: 0,
    last_activity: null,
    headline_metrics: [],
    stages: [],
    assets: [],
    activity: [],
    recommendations: [],
  };
}

export function useEngineDashboard(engineId: string) {
  const query = useQuery({
    queryKey: ["engine-dashboard", engineId],
    queryFn: () => fetchEngineDashboard(engineId),
    refetchInterval: 60_000,
  });

  return {
    ...query,
    data: query.data ?? fallbackDashboard(engineId),
    isFallback: !query.data,
  };
}

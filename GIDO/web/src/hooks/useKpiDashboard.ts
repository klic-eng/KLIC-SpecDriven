import { useQuery } from '@tanstack/react-query';
import { fetchKpi, type KpiResponse } from '../api/kpi';

const FALLBACK: KpiResponse = {
  kpis: [
    { id: 'coverage', label: '스펙 커버리지', value: 0, unit: '%', delta: 0, trend: 'flat' },
    { id: 'tdd_rate', label: 'TDD 테스트율', value: 0, unit: '%', delta: 0, trend: 'flat' },
    { id: 'compliance_score', label: '컴플라이언스 점수', value: 0, unit: '%', delta: 0, trend: 'flat' },
    { id: 'quality_gate', label: '품질 게이트', value: 0, unit: '%', delta: 0, trend: 'flat' },
    { id: 'active_runs', label: '진행 중인 실행', value: 0, unit: '', delta: 0, trend: 'flat' },
    { id: 'security_issues', label: '보안 이슈', value: 0, unit: '', delta: 0, trend: 'flat' },
    { id: 'build_stability', label: '빌드 안정성', value: 0, unit: '%', delta: 0, trend: 'flat' },
    { id: 'requirements_drift', label: '요구사항 드리프트', value: 0, unit: '%', delta: 0, trend: 'flat' },
  ],
};

export function useKpiDashboard() {
  const query = useQuery({
    queryKey: ['kpi'],
    queryFn: fetchKpi,
    refetchInterval: 60_000,
  });

  return {
    ...query,
    data: query.data ?? FALLBACK,
    isFallback: !query.data,
  };
}

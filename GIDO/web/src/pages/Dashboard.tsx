import { useDashboard } from '../hooks/useDashboard';
import { StatCard } from '../components/dashboard/StatCard';
import { QualityGateWidget } from '../components/dashboard/QualityGateWidget';
import { RecentSpecs } from '../components/dashboard/RecentSpecs';
import { TierChart } from '../components/dashboard/TierChart';
import { CategoryChart } from '../components/dashboard/CategoryChart';
import { ServiceStatusCard } from '../components/dashboard/ServiceStatusCard';
import { ThemeToggle } from '../components/common/ThemeToggle';
import { FileText, CheckCircle, AlertTriangle, Activity, Database, Target, Shield, Sparkles } from 'lucide-react';
import clsx from 'clsx';

export function Dashboard() {
  const { data, isLoading, error } = useDashboard();

  if (isLoading) {
    return (
      <div className="flex items-center justify-center h-full">
        <div className="flex items-center gap-3">
          <div className="w-8 h-8 border-4 border-teal-500 border-t-transparent rounded-full animate-spin" />
          <span className="text-gray-500 dark:text-gray-400">로딩 중...</span>
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className="flex items-center justify-center h-full">
        <div className="text-center">
          <AlertTriangle className="w-12 h-12 text-red-500 mx-auto mb-4" />
          <p className="text-gray-600 dark:text-gray-400">데이터를 불러오지 못했습니다</p>
        </div>
      </div>
    );
  }

  const { project, compliance, sync, tiers, categories, recent_specs } = data;

  // 준수율에 따른 상태 결정
  const getComplianceStatus = () => {
    if (compliance.rate >= 80) return 'success';
    if (compliance.rate >= 50) return 'warning';
    return 'error';
  };

  // 동기화율에 따른 상태 결정
  const getSyncStatus = () => {
    if (sync.rate >= 80) return 'success';
    if (sync.rate >= 50) return 'warning';
    return 'error';
  };

  return (
    <div className="p-6 lg:p-8 space-y-6">
      {/* 프로젝트 헤더 */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl lg:text-3xl font-bold text-gray-900 dark:text-white flex items-center gap-3">
            <div className="w-10 h-10 rounded-lg bg-gradient-to-br from-teal-500 to-blue-600 flex items-center justify-center">
              <Database className="w-6 h-6 text-white" />
            </div>
            {project.name}
          </h1>
          <p className="text-gray-500 dark:text-gray-400 mt-1">Spec-Driven Development Dashboard</p>
        </div>
        <div className="flex items-center gap-2">
          <span className="text-sm text-gray-500 dark:text-gray-400">v0.1.0</span>
          <span className="px-2 py-1 bg-teal-500/10 text-teal-600 dark:text-teal-400 text-xs font-medium rounded">
            GIDO
          </span>
          <ThemeToggle />
        </div>
      </div>

      {/* 주요 지표 카드 + 품질 게이트 */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        {/* 스펙 수 */}
        <StatCard
          title="스펙"
          value={project.specs_count}
          icon={<FileText className="w-5 h-5" />}
          subtitle="개 스펙"
        />

        {/* 요구사항 수 */}
        <StatCard
          title="요구사항"
          value={project.requirements_count}
          icon={<Target className="w-5 h-5" />}
          subtitle="개 요구사항"
        />

        {/* 준수율 */}
        <StatCard
          title="스펙 준수율"
          value={`${compliance.rate.toFixed(2)}%`}
          icon={<Shield className="w-5 h-5" />}
          status={getComplianceStatus()}
          subtitle={`위반 ${compliance.violations}건, 경고 ${compliance.warnings}건`}
        />

        {/* 품질 게이트 위젯 */}
        <QualityGateWidget />
      </div>

      {/* 동기화율 카드 (전체 폭) */}
      <StatCard
        title="구현 동기화율"
        value={`${sync.rate.toFixed(2)}%`}
        icon={<Activity className="w-5 h-5" />}
        status={getSyncStatus()}
        subtitle={`${sync.implemented}/${sync.implemented + sync.missing} 구현`}
      />

      {/* 차트 영역 */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        {/* 티어별 분포 */}
        <TierChart data={tiers} />

        {/* 카테고리별 분포 */}
        <CategoryChart data={categories} />
      </div>

      {/* Service Layer 상태 */}
      <ServiceStatusCard />

      {/* 최근 스펙 */}
      <RecentSpecs specs={recent_specs} />

      {/* AI 준법성 배너 */}
      <div className="relative overflow-hidden rounded-xl bg-gradient-to-r from-blue-600 to-teal-600 p-6 text-white">
        <div className="absolute top-0 right-0 w-64 h-64 bg-white/10 rounded-full -translate-y-1/2 translate-x-1/2" />
        <div className="absolute bottom-0 left-0 w-32 h-32 bg-white/10 rounded-full translate-y-1/2 -translate-x-1/2" />
        <div className="relative">
          <div className="flex items-start gap-4">
            <div className="p-3 bg-white/20 rounded-lg">
              <Sparkles className="w-6 h-6" />
            </div>
            <div className="flex-1">
              <h3 className="text-lg font-bold mb-1">한국 AI 기본법 준수</h3>
              <p className="text-white/90 text-sm">
                GIDO는 2026년 1월 22일 시행되는 한국 AI 기본법 준수 검사 도구를 내장하고 있습니다.
                딥페이크 위험 평가, 개인정보 필터링, 편향성 분석을 지원합니다.
              </p>
            </div>
          </div>
        </div>
      </div>

      {/* GIDO 특징 카드 그리드 */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        {[
          {
            title: 'EARS + RFC 2119',
            description: '명확한 요구사항 정의',
            icon: <CheckCircle className="w-5 h-5" />,
          },
          {
            title: 'TDD 워크플로우',
            description: '테스트 주도 개발 지원',
            icon: <Shield className="w-5 h-5" />,
          },
        ].map((feature) => (
          <div
            key={feature.title}
            className="p-5 rounded-xl border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 hover:border-teal-500 dark:hover:border-teal-500 transition-colors group"
          >
            <div className="flex items-center gap-3 mb-2">
              <div className={clsx(
                "p-2 rounded-lg transition-colors",
                "bg-teal-500/10 text-teal-600 dark:text-teal-400"
              )}>
                {feature.icon}
              </div>
              <h4 className="font-semibold text-gray-900 dark:text-white">
                {feature.title}
              </h4>
            </div>
            <p className="text-sm text-gray-500 dark:text-gray-400">
              {feature.description}
            </p>
          </div>
        ))}
      </div>
    </div>
  );
}

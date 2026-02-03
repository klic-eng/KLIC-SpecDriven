import { CheckCircle, Clock, Circle } from 'lucide-react';
import { Header } from '../components/layout/Header';
import { usePhases } from '../hooks/usePhases';
import clsx from 'clsx';

export function Phases() {
  const { data, isLoading, error } = usePhases();

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="개발 Phase" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className="h-full">
        <Header title="개발 Phase" />
        <div className="flex items-center justify-center h-96 text-red-500">
          Phase 정보를 불러올 수 없습니다
        </div>
      </div>
    );
  }

  const getStatusIcon = (status: string) => {
    switch (status) {
      case 'completed':
        return <CheckCircle className="w-6 h-6 text-green-500" />;
      case 'in_progress':
        return <Clock className="w-6 h-6 text-blue-500" />;
      default:
        return <Circle className="w-6 h-6 text-gray-400" />;
    }
  };

  const getStatusColor = (status: string) => {
    switch (status) {
      case 'completed':
        return 'border-green-500 bg-green-50 dark:bg-green-900/20';
      case 'in_progress':
        return 'border-blue-500 bg-blue-50 dark:bg-blue-900/20';
      default:
        return 'border-gray-300 dark:border-gray-600 bg-gray-50 dark:bg-gray-800';
    }
  };

  const completedPhases = data.phases.filter(p => p.status === 'completed').length;
  const overallProgress = (completedPhases / data.phases.length) * 100;

  return (
    <div className="h-full">
      <Header title="개발 Phase" />

      <div className="p-6 space-y-6">
        {/* 전체 진행률 */}
        <div className="p-6 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
          <div className="flex items-center justify-between mb-4">
            <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100">
              전체 진행률
            </h3>
            <span className="text-2xl font-bold text-blue-600 dark:text-blue-400">
              {overallProgress.toFixed(0)}%
            </span>
          </div>
          <div className="h-4 bg-gray-200 dark:bg-gray-700 rounded-full overflow-hidden">
            <div
              className="h-full bg-gradient-to-r from-blue-500 to-green-500 rounded-full transition-all"
              style={{ width: `${overallProgress}%` }}
            />
          </div>
          <div className="mt-2 flex justify-between text-sm text-gray-500 dark:text-gray-400">
            <span>{data.phases.length > 0 ? `${data.phases[data.current_phase - 1]?.name_ko || '스펙'} 진행 중` : '진행 중인 스펙 없음'}</span>
            <span>{completedPhases} / {data.phases.length} 스펙 완료</span>
          </div>
        </div>

        {/* 스펙별 진행상황 */}
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-6">
            스펙별 진행상황 ({data.phases.length}개 스펙)
          </h3>

          <div className="space-y-4">
            {data.phases.map((phase, index) => (
              <div key={phase.number} className="flex items-start gap-4">
                {/* 타임라인 연결선 */}
                <div className="flex flex-col items-center">
                  <div className={clsx(
                    'w-10 h-10 rounded-full flex items-center justify-center border-2',
                    getStatusColor(phase.status)
                  )}>
                    {getStatusIcon(phase.status)}
                  </div>
                  {index < data.phases.length - 1 && (
                    <div className={clsx(
                      'w-0.5 h-16 -mt-1',
                      phase.status === 'completed' ? 'bg-green-500' : 'bg-gray-300 dark:bg-gray-600'
                    )} />
                  )}
                </div>

                {/* Phase 내용 */}
                <div className={clsx(
                  'flex-1 p-4 rounded-lg border-2 -mt-1',
                  getStatusColor(phase.status)
                )}>
                  <div className="flex items-center justify-between mb-2">
                    <div>
                      <span className="text-sm text-gray-500 dark:text-gray-400">
                        #{phase.number}
                      </span>
                      <h4 className="font-semibold text-gray-900 dark:text-gray-100">
                        {phase.name_ko}
                      </h4>
                      <p className="text-sm text-gray-500 dark:text-gray-400 font-mono">
                        {phase.name}
                      </p>
                    </div>
                    <div className="text-right">
                      <span className={clsx(
                        'text-2xl font-bold',
                        phase.status === 'completed' ? 'text-green-600 dark:text-green-400' :
                        phase.status === 'in_progress' ? 'text-blue-600 dark:text-blue-400' :
                        'text-gray-400'
                      )}>
                        {phase.progress.toFixed(0)}%
                      </span>
                    </div>
                  </div>

                  {/* 프로그레스 바 */}
                  <div className="h-2 bg-gray-200 dark:bg-gray-600 rounded-full overflow-hidden mb-2">
                    <div
                      className={clsx(
                        'h-full rounded-full transition-all',
                        phase.status === 'completed' ? 'bg-green-500' :
                        phase.status === 'in_progress' ? 'bg-blue-500' :
                        'bg-gray-400'
                      )}
                      style={{ width: `${phase.progress}%` }}
                    />
                  </div>

                  <p className="text-sm text-gray-500 dark:text-gray-400">
                    {phase.tasks_completed} / {phase.tasks_total} 작업 완료
                  </p>
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}

import { Shield, CheckCircle, AlertTriangle, XCircle, FileWarning, Eye } from 'lucide-react';
import clsx from 'clsx';
import { Header } from '../components/layout/Header';
import { useCompliance } from '../hooks/useCompliance';
import type { ComplianceCheck, PiiFinding } from '../types/compliance';

function StatusIcon({ status }: { status: ComplianceCheck['status'] }) {
  switch (status) {
    case 'pass':
      return <CheckCircle className="w-5 h-5 " />;
    case 'warning':
      return <AlertTriangle className="w-5 h-5 " />;
    case 'fail':
      return <XCircle className="w-5 h-5 " />;
  }
}

function SeverityBadge({ severity }: { severity: PiiFinding['severity'] }) {
  return (
    <span className={clsx(
      'text-xs px-2 py-1 ',
      severity === 'high' && '  dark:/30 dark:',
      severity === 'medium' && '  dark:/30 dark:',
      severity === 'low' && '  dark:/30 dark:'
    )}>
      {severity === 'high' && '높음'}
      {severity === 'medium' && '중간'}
      {severity === 'low' && '낮음'}
    </span>
  );
}

export function Compliance() {
  const { data: compliance, isLoading, error } = useCompliance();

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="AI 준법성" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin  h-12 w-12 border-t-2 border-b-2 " />
        </div>
      </div>
    );
  }

  if (error || !compliance) {
    return (
      <div className="h-full">
        <Header title="AI 준법성" />
        <div className="flex items-center justify-center h-96 ">
          데이터를 불러올 수 없습니다
        </div>
      </div>
    );
  }

  const passCount = compliance.checks.filter(c => c.status === 'pass').length;
  const warningCount = compliance.checks.filter(c => c.status === 'warning').length;
  const failCount = compliance.checks.filter(c => c.status === 'fail').length;

  return (
    <div className="h-full">
      <Header title="AI 준법성" />

      <div className="p-6 space-y-6">
        {/* 전체 점수 */}
        <div className="bg-white dark:bg-gray-800  border border-gray-200 dark:border-gray-700 p-6">
          <div className="flex items-center justify-between">
            <div>
              <h2 className="text-lg font-semibold text-gray-900 dark:text-gray-100 flex items-center gap-2">
                <Shield className="w-5 h-5 " />
                AI 기본법 준수 현황
              </h2>
              <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">
                EU AI Act 및 국내 AI 기본법 기준
              </p>
            </div>
            <div className="text-right">
              <p className={clsx(
                'text-4xl font-bold',
                compliance.overall_score >= 80 ? '' :
                compliance.overall_score >= 60 ? '' :
                ''
              )}>
                {compliance.overall_score.toFixed(0)}%
              </p>
              <p className="text-sm text-gray-500 dark:text-gray-400">준수율</p>
            </div>
          </div>

          {/* 프로그레스 바 */}
          <div className="mt-4 h-3 bg-gray-200 dark:bg-gray-700  overflow-hidden">
            <div
              className={clsx(
                'h-full  transition-all',
                compliance.overall_score >= 80 ? '' :
                compliance.overall_score >= 60 ? '' :
                ''
              )}
              style={{ width: `${compliance.overall_score}%` }}
            />
          </div>
        </div>

        {/* 요약 카드 */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          <div className=" dark:/20  border  dark: p-4">
            <div className="flex items-center gap-2">
              <CheckCircle className="w-5 h-5 " />
              <span className="text-sm  dark:">통과</span>
            </div>
            <p className="text-2xl font-bold  dark: mt-2">
              {passCount}
            </p>
          </div>
          <div className=" dark:/20  border  dark: p-4">
            <div className="flex items-center gap-2">
              <AlertTriangle className="w-5 h-5 " />
              <span className="text-sm  dark:">경고</span>
            </div>
            <p className="text-2xl font-bold  dark: mt-2">
              {warningCount}
            </p>
          </div>
          <div className=" dark:/20  border  dark: p-4">
            <div className="flex items-center gap-2">
              <XCircle className="w-5 h-5 " />
              <span className="text-sm  dark:">실패</span>
            </div>
            <p className="text-2xl font-bold  dark: mt-2">
              {failCount}
            </p>
          </div>
        </div>

        {/* 체크리스트 */}
        <div className="bg-white dark:bg-gray-800  border border-gray-200 dark:border-gray-700 p-6">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
            준수 체크리스트
          </h3>
          <div className="space-y-3">
            {compliance.checks.map((check) => (
              <div
                key={check.id}
                className={clsx(
                  'flex items-start gap-3 p-4 ',
                  check.status === 'pass' && ' dark:/10',
                  check.status === 'warning' && ' dark:/10',
                  check.status === 'fail' && ' dark:/10'
                )}
              >
                <StatusIcon status={check.status} />
                <div className="flex-1">
                  <div className="flex items-center gap-2">
                    <span className="text-xs font-mono text-gray-500 dark:text-gray-400">
                      {check.id}
                    </span>
                    <span className="font-medium text-gray-900 dark:text-gray-100">
                      {check.name}
                    </span>
                  </div>
                  <p className="text-sm text-gray-600 dark:text-gray-400 mt-1">
                    {check.description}
                  </p>
                </div>
              </div>
            ))}
          </div>
        </div>

        {/* PII 발견 목록 */}
        {compliance.pii_findings.length > 0 && (
          <div className="bg-white dark:bg-gray-800  border border-gray-200 dark:border-gray-700 p-6">
            <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4 flex items-center gap-2">
              <FileWarning className="w-5 h-5 " />
              PII 발견 목록
            </h3>
            <div className="overflow-x-auto">
              <table className="w-full text-sm">
                <thead>
                  <tr className="border-b border-gray-200 dark:border-gray-700">
                    <th className="text-left py-3 px-4 text-gray-600 dark:text-gray-400 font-medium">파일</th>
                    <th className="text-left py-3 px-4 text-gray-600 dark:text-gray-400 font-medium">라인</th>
                    <th className="text-left py-3 px-4 text-gray-600 dark:text-gray-400 font-medium">유형</th>
                    <th className="text-left py-3 px-4 text-gray-600 dark:text-gray-400 font-medium">심각도</th>
                  </tr>
                </thead>
                <tbody>
                  {compliance.pii_findings.map((finding, index) => (
                    <tr key={index} className="border-b border-gray-100 dark:border-gray-700/50">
                      <td className="py-3 px-4 font-mono text-gray-700 dark:text-gray-300">
                        {finding.file}
                      </td>
                      <td className="py-3 px-4 text-gray-700 dark:text-gray-300">
                        {finding.line}
                      </td>
                      <td className="py-3 px-4 text-gray-700 dark:text-gray-300">
                        {finding.type}
                      </td>
                      <td className="py-3 px-4">
                        <SeverityBadge severity={finding.severity} />
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        )}

        {/* 딥페이크 위험도 */}
        <div className="bg-white dark:bg-gray-800  border border-gray-200 dark:border-gray-700 p-6">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4 flex items-center gap-2">
            <Eye className="w-5 h-5 " />
            딥페이크 위험도
          </h3>
          <div className="flex items-center gap-4 mb-4">
            <div className={clsx(
              'text-2xl font-bold px-4 py-2 ',
              compliance.deepfake_risk.level === 'low' && '  dark:/30 dark:',
              compliance.deepfake_risk.level === 'medium' && '  dark:/30 dark:',
              compliance.deepfake_risk.level === 'high' && '  dark:/30 dark:'
            )}>
              {compliance.deepfake_risk.level === 'low' && '낮음'}
              {compliance.deepfake_risk.level === 'medium' && '중간'}
              {compliance.deepfake_risk.level === 'high' && '높음'}
            </div>
            <div className="flex-1">
              <div className="h-2 bg-gray-200 dark:bg-gray-700  overflow-hidden">
                <div
                  className={clsx(
                    'h-full ',
                    compliance.deepfake_risk.level === 'low' && '',
                    compliance.deepfake_risk.level === 'medium' && '',
                    compliance.deepfake_risk.level === 'high' && ''
                  )}
                  style={{ width: `${compliance.deepfake_risk.score}%` }}
                />
              </div>
              <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">
                위험 점수: {compliance.deepfake_risk.score.toFixed(0)}%
              </p>
            </div>
          </div>
          <div className="space-y-2">
            <p className="text-sm font-medium text-gray-700 dark:text-gray-300">판단 근거:</p>
            <ul className="list-disc list-inside text-sm text-gray-600 dark:text-gray-400 space-y-1">
              {compliance.deepfake_risk.factors.map((factor, index) => (
                <li key={index}>{factor}</li>
              ))}
            </ul>
          </div>
        </div>
      </div>
    </div>
  );
}

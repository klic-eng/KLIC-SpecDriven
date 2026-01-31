import { useState } from 'react';
import { X, Sparkles, AlertCircle, Check, TestTube, Code, Layers, Shield, ShieldAlert, ShieldCheck } from 'lucide-react';
import clsx from 'clsx';
import { useExecuteAmen } from '../../hooks/useAmenMutation';
import type { SpecSummary } from '../../types/spec';
import type { AmenGeneration, ComplianceResult } from '../../types/amen';

interface Props {
  isOpen: boolean;
  onClose: () => void;
  specs: SpecSummary[];
  onSuccess?: (result: AmenGeneration) => void;
}

type AmenMode = 'full' | 'tests_only' | 'impl_only';

const MODES: { value: AmenMode; label: string; icon: React.ComponentType<{ className?: string }>; description: string }[] = [
  { value: 'full', label: 'TDD 전체', icon: Layers, description: '테스트 → 구현 → 리팩토링' },
  { value: 'tests_only', label: '테스트만', icon: TestTube, description: '테스트 코드만 생성' },
  { value: 'impl_only', label: '구현만', icon: Code, description: '구현 코드만 생성' },
];

export function AmenExecuteModal({ isOpen, onClose, specs, onSuccess }: Props) {
  const [selectedSpec, setSelectedSpec] = useState<string>('');
  const [mode, setMode] = useState<AmenMode>('full');
  const [dryRun, setDryRun] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [result, setResult] = useState<AmenGeneration | null>(null);
  const [compliance, setCompliance] = useState<ComplianceResult | null>(null);

  const executeMutation = useExecuteAmen();

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setResult(null);
    setCompliance(null);

    if (!selectedSpec) {
      setError('스펙을 선택하세요');
      return;
    }

    try {
      const response = await executeMutation.mutateAsync({
        spec_id: selectedSpec,
        mode,
        dry_run: dryRun,
      });

      // compliance 결과 저장
      if (response.compliance) {
        setCompliance(response.compliance);
      }

      if (response.success && response.result) {
        setResult(response.result);
        onSuccess?.(response.result);
      } else {
        setError(response.message);
      }
    } catch {
      setError('코드 생성에 실패했습니다');
    }
  };

  const handleClose = () => {
    setSelectedSpec('');
    setMode('full');
    setDryRun(false);
    setError(null);
    setResult(null);
    setCompliance(null);
    onClose();
  };

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center">
      {/* Backdrop */}
      <div
        className="absolute inset-0 bg-black/50"
        onClick={handleClose}
      />

      {/* Modal */}
      <div className="relative bg-white dark:bg-gray-800 rounded-xl shadow-xl w-full max-w-lg overflow-hidden">
        {/* Header */}
        <div className="flex items-center justify-between p-4 border-b border-gray-200 dark:border-gray-700">
          <h2 className="text-lg font-semibold text-gray-900 dark:text-gray-100 flex items-center gap-2">
            <Sparkles className="w-5 h-5 text-yellow-500" />
            코드 생성 (Amen)
          </h2>
          <button
            onClick={handleClose}
            className="p-1 hover:bg-gray-100 dark:hover:bg-gray-700 rounded"
          >
            <X className="w-5 h-5 text-gray-500" />
          </button>
        </div>

        {/* Result View */}
        {result ? (
          <div className="p-4 space-y-4">
            <div className="p-4 bg-green-50 dark:bg-green-900/20 border border-green-200 dark:border-green-800 rounded-lg">
              <div className="flex items-center gap-2 text-green-700 dark:text-green-400 mb-2">
                <Check className="w-5 h-5" />
                <span className="font-medium">코드 생성 완료!</span>
              </div>
              <p className="text-sm text-green-600 dark:text-green-300">
                {result.files_generated.length}개 파일이 생성되었습니다.
              </p>
            </div>

            {/* 헌법 준수 결과 */}
            {compliance && (
              <div className={clsx(
                'p-4 rounded-lg border',
                compliance.passed
                  ? 'bg-emerald-50 dark:bg-emerald-900/20 border-emerald-200 dark:border-emerald-800'
                  : 'bg-red-50 dark:bg-red-900/20 border-red-200 dark:border-red-800'
              )}>
                <div className="flex items-center justify-between mb-3">
                  <div className="flex items-center gap-2">
                    {compliance.passed ? (
                      <ShieldCheck className="w-5 h-5 text-emerald-600 dark:text-emerald-400" />
                    ) : (
                      <ShieldAlert className="w-5 h-5 text-red-600 dark:text-red-400" />
                    )}
                    <span className={clsx(
                      'font-medium',
                      compliance.passed
                        ? 'text-emerald-700 dark:text-emerald-400'
                        : 'text-red-700 dark:text-red-400'
                    )}>
                      헌법 준수 검증
                    </span>
                  </div>
                  <span className={clsx(
                    'text-sm font-medium',
                    compliance.passed
                      ? 'text-emerald-600 dark:text-emerald-400'
                      : 'text-red-600 dark:text-red-400'
                  )}>
                    {compliance.passed_rules}/{compliance.total_rules} 통과
                  </span>
                </div>
                <div className="space-y-1.5">
                  {compliance.checks.map((check) => (
                    <div
                      key={check.rule_id}
                      className={clsx(
                        'flex items-center justify-between p-2 rounded text-xs',
                        check.compliant
                          ? 'bg-white/50 dark:bg-gray-800/30'
                          : 'bg-red-100 dark:bg-red-900/30'
                      )}
                    >
                      <div className="flex items-center gap-2">
                        {check.compliant ? (
                          <Check className="w-3.5 h-3.5 text-emerald-500" />
                        ) : (
                          <AlertCircle className="w-3.5 h-3.5 text-red-500" />
                        )}
                        <span className={clsx(
                          'font-mono',
                          check.severity === 'critical' ? 'text-red-700 dark:text-red-400' :
                          check.severity === 'high' ? 'text-orange-700 dark:text-orange-400' :
                          'text-gray-700 dark:text-gray-300'
                        )}>
                          {check.rule_id}
                        </span>
                      </div>
                      <span className="text-gray-500 dark:text-gray-400 truncate max-w-[200px]">
                        {check.message || (check.compliant ? '준수' : '위반')}
                      </span>
                    </div>
                  ))}
                </div>
              </div>
            )}

            <div className="space-y-2">
              <h4 className="font-medium text-gray-900 dark:text-gray-100">생성된 파일</h4>
              {result.files_generated.map((file, index) => (
                <div
                  key={index}
                  className="flex items-center justify-between p-2 bg-gray-50 dark:bg-gray-700/50 rounded"
                >
                  <span className="text-sm font-mono text-gray-700 dark:text-gray-300">
                    {file.path}
                  </span>
                  <span className="text-xs text-gray-500 dark:text-gray-400">
                    {file.lines} 줄
                  </span>
                </div>
              ))}
            </div>

            <div className="flex items-center justify-between p-3 bg-blue-50 dark:bg-blue-900/20 rounded-lg">
              <span className="text-sm text-blue-700 dark:text-blue-400">테스트 결과</span>
              <span className="font-medium text-blue-700 dark:text-blue-400">
                {result.tests_passed}/{result.tests_generated} 통과
              </span>
            </div>

            <button
              onClick={handleClose}
              className="w-full py-2 bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-600 transition-colors"
            >
              닫기
            </button>
          </div>
        ) : (
          <>
            {/* Form */}
            <form onSubmit={handleSubmit} className="p-4 space-y-4">
              {error && (
                <div className="space-y-3">
                  <div className="p-3 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg flex items-center gap-2 text-red-700 dark:text-red-400">
                    <AlertCircle className="w-5 h-5 flex-shrink-0" />
                    <span className="text-sm">{error}</span>
                  </div>
                  {/* 헌법 위반 시 상세 표시 */}
                  {compliance && !compliance.passed && (
                    <div className="p-3 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg">
                      <div className="flex items-center gap-2 mb-2">
                        <Shield className="w-4 h-4 text-red-600" />
                        <span className="text-sm font-medium text-red-700 dark:text-red-400">
                          헌법 위반 항목
                        </span>
                      </div>
                      <div className="space-y-1">
                        {compliance.checks.filter(c => !c.compliant).map((check) => (
                          <div key={check.rule_id} className="text-xs text-red-600 dark:text-red-400 flex items-start gap-1">
                            <span className="font-mono font-medium">{check.rule_id}:</span>
                            <span>{check.message || check.rule}</span>
                          </div>
                        ))}
                      </div>
                    </div>
                  )}
                </div>
              )}

              {/* Spec Selection */}
              <div>
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                  스펙 선택 *
                </label>
                <select
                  value={selectedSpec}
                  onChange={(e) => setSelectedSpec(e.target.value)}
                  className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                >
                  <option value="">스펙을 선택하세요</option>
                  {specs.map((spec) => (
                    <option key={spec.id} value={spec.id}>
                      {spec.title} ({spec.id})
                    </option>
                  ))}
                </select>
              </div>

              {/* Mode Selection */}
              <div>
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                  생성 모드
                </label>
                <div className="grid grid-cols-3 gap-2">
                  {MODES.map(({ value, label, icon: Icon }) => (
                    <button
                      key={value}
                      type="button"
                      onClick={() => setMode(value)}
                      className={clsx(
                        'p-3 rounded-lg border-2 transition-all text-center',
                        mode === value
                          ? 'border-blue-500 bg-blue-50 dark:bg-blue-900/20'
                          : 'border-gray-200 dark:border-gray-700 hover:border-gray-300 dark:hover:border-gray-600'
                      )}
                    >
                      <Icon className={clsx(
                        'w-5 h-5 mx-auto mb-1',
                        mode === value ? 'text-blue-500' : 'text-gray-400'
                      )} />
                      <span className={clsx(
                        'text-xs font-medium block',
                        mode === value ? 'text-blue-700 dark:text-blue-400' : 'text-gray-600 dark:text-gray-400'
                      )}>
                        {label}
                      </span>
                    </button>
                  ))}
                </div>
                <p className="mt-2 text-xs text-gray-500 dark:text-gray-400">
                  {MODES.find(m => m.value === mode)?.description}
                </p>
              </div>

              {/* Dry Run */}
              <div className="flex items-center gap-2">
                <input
                  type="checkbox"
                  id="dry-run"
                  checked={dryRun}
                  onChange={(e) => setDryRun(e.target.checked)}
                  className="w-4 h-4 text-blue-500 border-gray-300 rounded focus:ring-blue-500"
                />
                <label htmlFor="dry-run" className="text-sm text-gray-700 dark:text-gray-300">
                  Dry Run (파일 생성하지 않고 미리보기만)
                </label>
              </div>
            </form>

            {/* Footer */}
            <div className="flex items-center justify-end gap-3 p-4 border-t border-gray-200 dark:border-gray-700">
              <button
                type="button"
                onClick={handleClose}
                className="px-4 py-2 text-sm font-medium text-gray-700 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors"
              >
                취소
              </button>
              <button
                onClick={handleSubmit}
                disabled={executeMutation.isPending || !selectedSpec}
                className="px-4 py-2 text-sm font-medium text-white bg-yellow-500 hover:bg-yellow-600 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-2"
              >
                {executeMutation.isPending ? (
                  <>
                    <div className="w-4 h-4 border-2 border-white/30 border-t-white rounded-full animate-spin" />
                    생성 중...
                  </>
                ) : (
                  <>
                    <Sparkles className="w-4 h-4" />
                    코드 생성
                  </>
                )}
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  );
}

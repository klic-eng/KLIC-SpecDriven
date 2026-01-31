import { useState } from 'react';
import { CheckCircle2, Filter, Wand2, Play, RefreshCw } from 'lucide-react';
import { Header } from '../components/layout/Header';
import { FixCard } from '../components/autofix/FixCard';
import { FixPreview } from '../components/autofix/FixPreview';
import { useIssues, useGenerateFixes, useApplyFixes } from '../hooks/useAutofix';
import type { FixIssue, FixSeverity } from '../types/autofix';
import { FixIssueType as FixIssueTypeValues } from '../types/autofix';
import clsx from 'clsx';

export function AutoFix() {
  const [filterSeverity, setFilterSeverity] = useState<FixSeverity | ''>('');
  const [filterType, setFilterType] = useState<string>('');
  const [autoFixableOnly, setAutoFixableOnly] = useState(false);
  const [selectedIssues, setSelectedIssues] = useState<Set<string>>(new Set());
  const [previewIssue, setPreviewIssue] = useState<FixIssue | null>(null);

  const { data: issues = [], isLoading, refetch } = useIssues({
    severity: filterSeverity || undefined,
    auto_fixable_only: autoFixableOnly,
  });

  const generateMutation = useGenerateFixes();
  const applyMutation = useApplyFixes();

  // 필터링된 이슈
  const filteredIssues = issues.filter((issue) => {
    if (filterType && issue.issue_type !== filterType) return false;
    return true;
  });

  // 전체 선택
  const allSelected =
    filteredIssues.length > 0 &&
    filteredIssues.every((issue) => selectedIssues.has(issue.id));

  const autoFixableSelected = Array.from(selectedIssues).filter((id) =>
    filteredIssues.find((issue) => issue.id === id)?.auto_fixable
  );

  // 수정 제안 생성
  const handleGenerate = async () => {
    if (selectedIssues.size === 0) return;

    try {
      const result = await generateMutation.mutateAsync({
        spec_id: 'all', // 전체 스펙 대상
        issue_ids: Array.from(selectedIssues),
        use_llm: true,
        style: 'template_compliant',
      });

      // 생성된 세션으로 이동
      console.log('Session created:', result.session_id);
    } catch (error) {
      console.error('Generation failed:', error);
    }
  };

  // 일괄 적용
  const handleApply = async () => {
    if (selectedIssues.size === 0) return;

    try {
      await applyMutation.mutateAsync({
        session_id: 'current', // 실제로는 세션 ID 필요
        issue_ids: Array.from(selectedIssues),
        backup: true,
      });

      setSelectedIssues(new Set());
      refetch();
    } catch (error) {
      console.error('Apply failed:', error);
    }
  };

  // 통계
  const stats = {
    total: issues.length,
    error: issues.filter((i) => i.severity === 'error').length,
    warning: issues.filter((i) => i.severity === 'warning').length,
    autoFixable: issues.filter((i) => i.auto_fixable).length,
  };

  return (
    <div className="h-full">
      <Header title="Auto-Fix" />

      <div className="p-6 space-y-6">
        {/* 통계 카드 */}
        <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
          <div className="p-4 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-500 dark:text-gray-400">전체 이슈</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {stats.total}
            </p>
          </div>
          <div className="p-4 bg-red-50 dark:bg-red-900/20 rounded-xl border border-red-200 dark:border-red-800">
            <p className="text-sm text-red-600 dark:text-red-400">오류</p>
            <p className="text-2xl font-bold text-red-700 dark:text-red-300">
              {stats.error}
            </p>
          </div>
          <div className="p-4 bg-yellow-50 dark:bg-yellow-900/20 rounded-xl border border-yellow-200 dark:border-yellow-800">
            <p className="text-sm text-yellow-600 dark:text-yellow-400">경고</p>
            <p className="text-2xl font-bold text-yellow-700 dark:text-yellow-300">
              {stats.warning}
            </p>
          </div>
          <div className="p-4 bg-green-50 dark:bg-green-900/20 rounded-xl border border-green-200 dark:border-green-800">
            <p className="text-sm text-green-600 dark:text-green-400">자동 수정 가능</p>
            <p className="text-2xl font-bold text-green-700 dark:text-green-300">
              {stats.autoFixable}
            </p>
          </div>
        </div>

        {/* 필터 & 액션 */}
        <div className="flex flex-wrap items-center gap-4 p-4 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
          <div className="flex items-center gap-2">
            <Filter className="w-4 h-4 text-gray-500" />
            <select
              value={filterSeverity}
              onChange={(e) => setFilterSeverity(e.target.value as FixSeverity | '')}
              className="px-3 py-2 text-sm border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100"
            >
              <option value="">전체 심각도</option>
              <option value="error">오류</option>
              <option value="warning">경고</option>
              <option value="suggestion">제안</option>
              <option value="info">정보</option>
            </select>

            <select
              value={filterType}
              onChange={(e) => setFilterType(e.target.value)}
              className="px-3 py-2 text-sm border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100"
            >
              <option value="">전체 유형</option>
              <option value={FixIssueTypeValues.EarsViolation}>EARS 형식</option>
              <option value={FixIssueTypeValues.RfcKeywordError}>RFC 2119</option>
              <option value={FixIssueTypeValues.AmbiguousTerm}>모호한 표현</option>
              <option value={FixIssueTypeValues.MissingSection}>누락된 섹션</option>
            </select>

            <label className="flex items-center gap-2 text-sm text-gray-700 dark:text-gray-300">
              <input
                type="checkbox"
                checked={autoFixableOnly}
                onChange={(e) => setAutoFixableOnly(e.target.checked)}
                className="w-4 h-4 text-blue-600 rounded"
              />
              자동 수정 가능만
            </label>
          </div>

          <div className="flex-1" />

          <button
            onClick={() => refetch()}
            className="p-2 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors"
            title="새로고침"
          >
            <RefreshCw className={clsx(
              'w-4 h-4 text-gray-500',
              isLoading && 'animate-spin'
            )} />
          </button>

          {selectedIssues.size > 0 && (
            <>
              <button
                onClick={handleGenerate}
                className="flex items-center gap-2 px-4 py-2 bg-purple-600 hover:bg-purple-700 text-white rounded-lg transition-colors"
              >
                <Wand2 className="w-4 h-4" />
                LLM 생성 ({selectedIssues.size})
              </button>

              <button
                onClick={handleApply}
                disabled={applyMutation.isPending}
                className="flex items-center gap-2 px-4 py-2 bg-green-600 hover:bg-green-700 disabled:bg-gray-400 text-white rounded-lg transition-colors"
              >
                <Play className="w-4 h-4" />
                적용 ({autoFixableSelected.length}/{selectedIssues.size})
              </button>
            </>
          )}
        </div>

        {/* 전체 선택 */}
        {filteredIssues.length > 0 && (
          <label className="flex items-center gap-2 text-sm text-gray-700 dark:text-gray-300">
            <input
              type="checkbox"
              checked={allSelected}
              onChange={(e) => {
                if (e.target.checked) {
                  setSelectedIssues(new Set(filteredIssues.map((i) => i.id)));
                } else {
                  setSelectedIssues(new Set());
                }
              }}
              className="w-4 h-4 text-blue-600 rounded"
            />
            전체 선택 ({selectedIssues.size}/{filteredIssues.length})
          </label>
        )}

        {/* 이슈 목록 */}
        {isLoading ? (
          <div className="flex items-center justify-center h-64">
            <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
          </div>
        ) : filteredIssues.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-64 text-gray-500">
            <CheckCircle2 className="w-16 h-16 mb-4 text-green-500" />
            <p className="text-lg">발견된 이슈가 없습니다</p>
          </div>
        ) : (
          <div className="space-y-3">
            {filteredIssues.map((issue) => (
              <FixCard
                key={issue.id}
                issue={issue}
                selected={selectedIssues.has(issue.id)}
                onSelectChange={(selected) => {
                  const newSelected = new Set(selectedIssues);
                  if (selected) {
                    newSelected.add(issue.id);
                  } else {
                    newSelected.delete(issue.id);
                  }
                  setSelectedIssues(newSelected);
                }}
                onPreview={() => setPreviewIssue(issue)}
              />
            ))}
          </div>
        )}
      </div>

      {/* 미리보기 모달 */}
      {previewIssue && (
        <FixPreview
          issue={previewIssue}
          onClose={() => setPreviewIssue(null)}
          onApply={() => {
            setSelectedIssues(new Set([previewIssue.id]));
            setPreviewIssue(null);
          }}
        />
      )}
    </div>
  );
}

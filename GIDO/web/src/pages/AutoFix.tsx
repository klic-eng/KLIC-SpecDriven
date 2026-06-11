import { useState } from 'react';
import { CheckCircle2, Filter, Wand2, Play, RefreshCw } from 'lucide-react';
import { Header } from '../components/layout/Header';
import { FixCard } from '../components/autofix/FixCard';
import { FixPreview } from '../components/autofix/FixPreview';
import { useIssues, useGenerateFixes, useApplyFixes } from '../hooks/useAutofix';
import type { FixIssue, FixSeverity } from '../types/autofix';
import { FixIssueType as FixIssueTypeValues } from '../types/autofix';
import { countGroupedIssues, groupSelectedIssuesBySpec } from '../lib/autofix-selection';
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

  const selectedGroups = groupSelectedIssuesBySpec(filteredIssues, selectedIssues);
  const autoFixableGroups = groupSelectedIssuesBySpec(
    filteredIssues,
    selectedIssues,
    { autoFixableOnly: true },
  );
  const autoFixableSelected = countGroupedIssues(autoFixableGroups);

  // 수정 제안 생성
  const handleGenerate = async () => {
    if (selectedGroups.length === 0) return;

    try {
      for (const group of selectedGroups) {
        const result = await generateMutation.mutateAsync({
          spec_id: group.specId,
          issue_ids: group.issueIds,
          use_llm: true,
          style: 'template_compliant',
        });

        console.log('Auto-Fix session created:', result.session_id);
      }
    } catch (error) {
      console.error('Generation failed:', error);
    }
  };

  // 일괄 적용
  const handleApply = async () => {
    if (autoFixableGroups.length === 0) return;

    try {
      for (const group of autoFixableGroups) {
        const session = await generateMutation.mutateAsync({
          spec_id: group.specId,
          issue_ids: group.issueIds,
          use_llm: false,
        });

        await applyMutation.mutateAsync({
          session_id: session.session_id,
          issue_ids: group.issueIds,
          backup: true,
        });
      }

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
          <div className="h-full">
            <p className="text-sm text-gray-500 dark:text-gray-400">전체 이슈</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {stats.total}
            </p>
          </div>
          <div className="h-full">
            <p className="text-sm text-red-600 dark:text-red-400">오류</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {stats.error}
            </p>
          </div>
          <div className="h-full">
            <p className="text-sm text-yellow-600 dark:text-yellow-400">경고</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {stats.warning}
            </p>
          </div>
          <div className="h-full">
            <p className="text-sm text-green-600 dark:text-green-400">자동 수정 가능</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {stats.autoFixable}
            </p>
          </div>
        </div>

        {/* 필터 & 액션 */}
        <div className="h-full">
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
                className="px-3 py-2 text-sm border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100"
              />
              자동 수정 가능만
            </label>
          </div>

          <div className="flex-1" />

          <button aria-label="새로고침"
            onClick={() => refetch()}
            className="px-3 py-2 text-sm border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100"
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
                className="px-3 py-2 text-sm border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100"
               aria-label="button">
                <Wand2 className="w-4 h-4" />
                LLM 생성 ({selectedIssues.size})
              </button>

              <button
                onClick={handleApply}
                disabled={applyMutation.isPending || generateMutation.isPending || autoFixableSelected === 0}
                className="px-3 py-2 text-sm border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100"
               aria-label="button">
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
              className="px-3 py-2 text-sm border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100"
            />
            전체 선택 ({selectedIssues.size}/{filteredIssues.length})
          </label>
        )}

        {/* 이슈 목록 */}
        {isLoading ? (
          <div className="flex items-center justify-center h-64">
            <div className="flex-1" />
          </div>
        ) : filteredIssues.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-64 text-gray-500">
            <CheckCircle2 className="w-16 h-16 mb-4" />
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

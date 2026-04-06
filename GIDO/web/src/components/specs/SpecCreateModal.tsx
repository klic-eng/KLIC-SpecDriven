import { useState } from 'react';
import { X, Plus, AlertCircle, Check } from 'lucide-react';
import clsx from 'clsx';
import { useCreateSpec } from '../../hooks/useSpecMutation';
import type { Tier, Priority } from '../../types/spec';

interface Props {
  isOpen: boolean;
  onClose: () => void;
}

const TIERS: { value: Tier; label: string; color: string }[] = [
  { value: 'mvp', label: 'MVP', color: 'bg-green-100 dark:bg-green-900/30 text-green-800 dark:text-green-300' },
  { value: 'core', label: 'Core', color: 'bg-blue-100 dark:bg-blue-900/30 text-blue-800 dark:text-blue-300' },
  { value: 'product', label: 'Product', color: 'bg-yellow-100 dark:bg-yellow-900/30 text-yellow-800 dark:text-yellow-300' },
  { value: 'rfp', label: 'RFP', color: 'bg-red-100 dark:bg-red-900/30 text-red-800 dark:text-red-300' },
];

const PRIORITIES: { value: Priority; label: string }[] = [
  { value: 'critical', label: 'Critical' },
  { value: 'high', label: 'High' },
  { value: 'medium', label: 'Medium' },
  { value: 'low', label: 'Low' },
];

export function SpecCreateModal({ isOpen, onClose }: Props) {
  const [id, setId] = useState('');
  const [title, setTitle] = useState('');
  const [tier, setTier] = useState<Tier>('core');
  const [priority, setPriority] = useState<Priority>('medium');
  const [tags, setTags] = useState('');
  const [requirements, setRequirements] = useState('');
  const [error, setError] = useState<string | null>(null);

  const createMutation = useCreateSpec();

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    if (!id.trim()) {
      setError('스펙 ID를 입력하세요');
      return;
    }

    if (!/^[a-z0-9-]+$/.test(id)) {
      setError('ID는 영소문자, 숫자, 하이픈만 사용할 수 있습니다');
      return;
    }

    if (!title.trim()) {
      setError('제목을 입력하세요');
      return;
    }

    try {
      const result = await createMutation.mutateAsync({
        id: id.trim(),
        title: title.trim(),
        tier,
        priority,
        tags: tags.split(',').map(t => t.trim()).filter(Boolean),
        requirements_content: requirements,
      });

      if (result.success) {
        handleClose();
      } else {
        setError(result.message);
      }
    } catch {
      setError('스펙 생성에 실패했습니다');
    }
  };

  const handleClose = () => {
    setId('');
    setTitle('');
    setTier('core');
    setPriority('medium');
    setTags('');
    setRequirements('');
    setError(null);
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
      <div className="relative bg-white dark:bg-gray-800 rounded-xl shadow-xl w-full max-w-2xl max-h-[90vh] overflow-hidden">
        {/* Header */}
        <div className="flex items-center justify-between p-4 border-b border-gray-200 dark:border-gray-700">
          <h2 className="text-lg font-semibold text-gray-900 dark:text-gray-100 flex items-center gap-2">
            <Plus className="w-5 h-5" />
            새 스펙 생성
          </h2>
          <button
            onClick={handleClose}
            className="p-3 hover:bg-gray-100 dark:hover:bg-gray-700 rounded focus-visible:ring-2 focus-visible:ring-offset-1"
           aria-label="button">
            <X className="w-5 h-5 text-gray-500" />
          </button>
        </div>

        {/* Form */}
        <form onSubmit={handleSubmit} className="p-4 space-y-4 overflow-y-auto max-h-[calc(90vh-8rem)]">
          {error && (
            <div className="p-3 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-lg flex items-center gap-2 text-red-700 dark:text-red-400">
              <AlertCircle className="w-5 h-5 flex-shrink-0" />
              <span className="text-sm">{error}</span>
            </div>
          )}

          <div className="grid grid-cols-2 gap-4">
            {/* ID */}
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                스펙 ID *
              </label>
              <input
                type="text"
                value={id}
                onChange={(e) => setId(e.target.value.toLowerCase())}
                placeholder="my-feature"
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
              <p className="mt-1 text-xs text-gray-500 dark:text-gray-400">
                영소문자, 숫자, 하이픈만 사용
              </p>
            </div>

            {/* Title */}
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                제목 *
              </label>
              <input
                type="text"
                value={title}
                onChange={(e) => setTitle(e.target.value)}
                placeholder="새로운 기능"
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              />
            </div>
          </div>

          {/* Tier */}
          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
              티어
            </label>
            <div className="flex gap-2">
              {TIERS.map(({ value, label, color }) => (
                <button
                  key={value}
                  type="button"
                  onClick={() => setTier(value)}
                  className={clsx(
                    'px-4 py-2 rounded-lg text-sm font-medium transition-all',
                    tier === value
                      ? `${color} ring-2 ring-offset-2 dark:ring-offset-gray-800`
                      : 'bg-gray-100 dark:bg-gray-700 text-gray-600 dark:text-gray-400 hover:bg-gray-200 dark:hover:bg-gray-600'
                  )}
                >
                  {label}
                </button>
              ))}
            </div>
          </div>

          {/* Priority */}
          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
              우선순위
            </label>
            <select
              value={priority}
              onChange={(e) => setPriority(e.target.value as Priority)}
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
            >
              {PRIORITIES.map(({ value, label }) => (
                <option key={value} value={value}>{label}</option>
              ))}
            </select>
          </div>

          {/* Tags */}
          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
              태그
            </label>
            <input
              type="text"
              value={tags}
              onChange={(e) => setTags(e.target.value)}
              placeholder="frontend, api, auth (쉼표로 구분)"
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
            />
          </div>

          {/* Requirements */}
          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
              초기 요구사항 (선택)
            </label>
            <textarea
              value={requirements}
              onChange={(e) => setRequirements(e.target.value)}
              placeholder="## 기능 요구사항&#10;&#10;1. 사용자가 로그인할 수 있어야 한다 (MUST)&#10;2. 비밀번호 찾기 기능을 제공해야 한다 (SHOULD)"
              rows={6}
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 focus:ring-2 focus:ring-blue-500 focus:border-transparent font-mono text-sm"
            />
          </div>
        </form>

        {/* Footer */}
        <div className="flex items-center justify-end gap-3 p-4 border-t border-gray-200 dark:border-gray-700">
          <button
            type="button"
            onClick={handleClose}
            className="px-4 py-2 text-sm font-medium text-gray-700 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-lg transition-colors"
           aria-label="button">
            취소
          </button>
          <button
            onClick={handleSubmit}
            disabled={createMutation.isPending}
            className="px-4 py-2 text-sm font-medium text-white bg-blue-500 hover:bg-blue-600 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-2"
           aria-label="button">
            {createMutation.isPending ? (
              <>
                <div className="w-4 h-4 border-2 border-white/30 border-t-white rounded-full animate-spin" />
                생성 중...
              </>
            ) : (
              <>
                <Check className="w-4 h-4" />
                생성
              </>
            )}
          </button>
        </div>
      </div>
    </div>
  );
}

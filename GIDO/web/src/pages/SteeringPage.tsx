import { useState, useCallback } from 'react';
import { useParams, Link } from 'react-router-dom';
import {
  ArrowLeft, Save, FileDown, CheckCircle, AlertCircle,
  Package, Cpu, FolderOpen, ChevronDown, ChevronRight,
  Loader2, RefreshCw,
} from 'lucide-react';
import clsx from 'clsx';
import { Header } from '../components/layout/Header';
import { MarkdownRenderer } from '../components/common/MarkdownRenderer';
import { useSteering, useUpdateSteering, useGeneratePreSteering } from '../hooks/useSteering';

// ─── 3축 섹션 정의 ────────────────────────────────────────────────────────

type Axis = 'product' | 'tech' | 'structure';

const AXES: { key: Axis; label: string; icon: typeof Package; color: string; sections: string[] }[] = [
  {
    key: 'product',
    label: 'A. Product 축',
    icon: Package,
    color: 'blue',
    sections: [
      'A-1. 제품 목적 (Problem → Outcome)',
      'A-2. 타깃 사용자 / 이해관계자',
      'A-3. 핵심 사용자 여정 (User Journey)',
      'A-4. 범위 정의 (In / Out-of-Scope)',
      'A-5. 성공 지표 (KPI)',
      'A-6. 비즈니스 규칙 초안',
      'A-7. 리스크 / 가정 / 의존성',
    ],
  },
  {
    key: 'tech',
    label: 'B. Tech 축',
    icon: Cpu,
    color: 'purple',
    sections: [
      'B-1. 표준 기술 스택',
      'B-2. 금지 / 제한 사항',
      'B-3. 품질 기준',
      'B-4. 정적 분석 / 포맷터 / 린터 / 타입체크',
      'B-5. 보안 기본 원칙',
      'B-6. 배포 원칙 (CI/CD)',
      'B-7. 관측성 표준 (Observability)',
      'B-8. 성능 / 가용성 SLO',
    ],
  },
  {
    key: 'structure',
    label: 'C. Structure 축',
    icon: FolderOpen,
    color: 'green',
    sections: [
      'C-1. 레포 폴더 구조',
      'C-2. 모듈 경계 / 의존 방향 규칙',
      'C-3. 네이밍 규칙',
      'C-4. 코드 오너십 규칙',
      'C-5. 문서 배치 규칙',
      'C-6. 변경 정책',
    ],
  },
];

// ─── 완료율 계산 ──────────────────────────────────────────────────────────

function calcCompletion(content: string) {
  const total = (content.match(/- \[[ xX]\]/g) || []).length;
  const done = (content.match(/- \[[xX]\]/g) || []).length;
  return { done, total, rate: total > 0 ? Math.round((done / total) * 100) : 0 };
}

// ─── 축별 존재 여부 감지 ─────────────────────────────────────────────────

function detectAxisProgress(content: string) {
  const hasPlaceholder = (section: string) => {
    const idx = content.indexOf(`### ${section}`) !== -1
      ? content.indexOf(`### ${section}`)
      : content.indexOf(`## ${section}`);
    if (idx === -1) return false;
    const snippet = content.slice(idx, idx + 500);
    // 플레이스홀더([...]) 없이 실제 내용이 있으면 진행됨
    return !snippet.includes('[해결하려는') && !snippet.includes('[이름]') && snippet.length > 50;
  };

  return AXES.map(axis => ({
    ...axis,
    progress: axis.sections.filter(s => hasPlaceholder(s)).length,
  }));
}

// ─── 메인 컴포넌트 ────────────────────────────────────────────────────────

export function SteeringPage() {
  const { id } = useParams<{ id: string }>();
  const specId = id || '';

  const { data: steering, isLoading, error } = useSteering(specId);
  const updateMutation = useUpdateSteering(specId);
  const generateMutation = useGeneratePreSteering(specId);

  const [mode, setMode] = useState<'view' | 'edit'>('view');
  const [editContent, setEditContent] = useState('');
  const [openAxes, setOpenAxes] = useState<Axis[]>(['product', 'tech', 'structure']);
  const [saveStatus, setSaveStatus] = useState<'idle' | 'saving' | 'saved' | 'error'>('idle');
  const [generateStatus, setGenerateStatus] = useState<string | null>(null);

  const content = steering?.content || '';
  const completion = calcCompletion(content);
  const axisProgress = detectAxisProgress(content);

  const toggleAxis = (axis: Axis) => {
    setOpenAxes(prev =>
      prev.includes(axis) ? prev.filter(a => a !== axis) : [...prev, axis]
    );
  };

  const handleEdit = () => {
    setEditContent(content);
    setMode('edit');
  };

  const handleSave = useCallback(async () => {
    setSaveStatus('saving');
    try {
      await updateMutation.mutateAsync(editContent);
      setSaveStatus('saved');
      setMode('view');
      setTimeout(() => setSaveStatus('idle'), 2000);
    } catch {
      setSaveStatus('error');
      setTimeout(() => setSaveStatus('idle'), 3000);
    }
  }, [editContent, updateMutation]);

  const handleGenerate = useCallback(async () => {
    setGenerateStatus(null);
    try {
      const result = await generateMutation.mutateAsync();
      setGenerateStatus(result.message);
    } catch {
      setGenerateStatus('pre-steering.md 생성 실패');
    }
  }, [generateMutation]);

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="Steering 문서" />
        <div className="flex items-center justify-center h-96">
          <Loader2 className="w-8 h-8 animate-spin text-blue-500" />
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="h-full">
        <Header title="Steering 문서" />
        <div className="flex items-center justify-center h-96 text-red-500">
          Steering 문서를 불러올 수 없습니다
        </div>
      </div>
    );
  }

  return (
    <div className="h-full overflow-auto">
      <Header title={`${specId} — Steering`} />

      <div className="p-6 space-y-6 max-w-5xl mx-auto">
        {/* 상단 네비게이션 */}
        <div className="flex items-center justify-between">
          <Link
            to={`/specs/${id}`}
            className="inline-flex items-center gap-2 text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-100"
          >
            <ArrowLeft className="w-4 h-4" />
            스펙으로 돌아가기
          </Link>

          <div className="flex items-center gap-2">
            {mode === 'view' ? (
              <button
                onClick={handleEdit}
                className="inline-flex items-center gap-2 px-4 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600 transition-colors text-sm font-medium"
              >
                편집
              </button>
            ) : (
              <>
                <button
                  onClick={() => setMode('view')}
                  className="px-4 py-2 text-gray-600 dark:text-gray-400 border border-gray-300 dark:border-gray-600 rounded-lg hover:bg-gray-50 dark:hover:bg-gray-700 transition-colors text-sm"
                >
                  취소
                </button>
                <button
                  onClick={handleSave}
                  disabled={saveStatus === 'saving'}
                  className="inline-flex items-center gap-2 px-4 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600 disabled:opacity-50 transition-colors text-sm font-medium"
                >
                  {saveStatus === 'saving' ? (
                    <Loader2 className="w-4 h-4 animate-spin" />
                  ) : (
                    <Save className="w-4 h-4" />
                  )}
                  저장
                </button>
              </>
            )}

            <button
              onClick={handleGenerate}
              disabled={generateMutation.isPending || !steering?.exists}
              className="inline-flex items-center gap-2 px-4 py-2 bg-green-500 text-white rounded-lg hover:bg-green-600 disabled:opacity-50 transition-colors text-sm font-medium"
              title={!steering?.exists ? 'steering.md가 없습니다' : 'pre-steering.md 생성'}
            >
              {generateMutation.isPending ? (
                <Loader2 className="w-4 h-4 animate-spin" />
              ) : (
                <FileDown className="w-4 h-4" />
              )}
              pre-steering 생성
            </button>
          </div>
        </div>

        {/* 저장/생성 상태 알림 */}
        {saveStatus === 'saved' && (
          <div className="flex items-center gap-2 p-3 bg-green-50 dark:bg-green-900/20 text-green-700 dark:text-green-400 rounded-lg text-sm">
            <CheckCircle className="w-4 h-4" />
            steering.md 저장 완료
          </div>
        )}
        {saveStatus === 'error' && (
          <div className="flex items-center gap-2 p-3 bg-red-50 dark:bg-red-900/20 text-red-700 dark:text-red-400 rounded-lg text-sm">
            <AlertCircle className="w-4 h-4" />
            저장 실패. 다시 시도해주세요.
          </div>
        )}
        {generateStatus && (
          <div className={clsx(
            'flex items-center gap-2 p-3 rounded-lg text-sm',
            generateStatus.includes('실패')
              ? 'bg-red-50 dark:bg-red-900/20 text-red-700 dark:text-red-400'
              : 'bg-green-50 dark:bg-green-900/20 text-green-700 dark:text-green-400'
          )}>
            {generateStatus.includes('실패')
              ? <AlertCircle className="w-4 h-4" />
              : <CheckCircle className="w-4 h-4" />
            }
            {generateStatus}
          </div>
        )}

        {/* 완성도 개요 */}
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-5">
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-base font-semibold text-gray-900 dark:text-gray-100">
              🧭 Steering 완성도
            </h2>
            <span className={clsx(
              'text-2xl font-bold',
              completion.rate >= 80 ? 'text-green-600 dark:text-green-400' :
              completion.rate >= 50 ? 'text-yellow-600 dark:text-yellow-400' :
              'text-red-600 dark:text-red-400'
            )}>
              {completion.rate}%
            </span>
          </div>

          <div className="h-2 bg-gray-200 dark:bg-gray-600 rounded-full overflow-hidden mb-3">
            <div
              className={clsx(
                'h-full rounded-full transition-all',
                completion.rate >= 80 ? 'bg-green-500' :
                completion.rate >= 50 ? 'bg-yellow-500' : 'bg-red-500'
              )}
              style={{ width: `${completion.rate}%` }}
            />
          </div>

          <p className="text-sm text-gray-500 dark:text-gray-400 mb-4">
            {completion.done} / {completion.total} 항목 확인 완료
          </p>

          {/* 3축 진행 카드 */}
          <div className="grid grid-cols-3 gap-3">
            {axisProgress.map(axis => {
              const Icon = axis.icon;
              const pct = axis.sections.length > 0
                ? Math.round((axis.progress / axis.sections.length) * 100)
                : 0;
              return (
                <div
                  key={axis.key}
                  className={clsx(
                    'p-3 rounded-lg border',
                    axis.color === 'blue' && 'bg-blue-50 dark:bg-blue-900/20 border-blue-200 dark:border-blue-800',
                    axis.color === 'purple' && 'bg-purple-50 dark:bg-purple-900/20 border-purple-200 dark:border-purple-800',
                    axis.color === 'green' && 'bg-green-50 dark:bg-green-900/20 border-green-200 dark:border-green-800',
                  )}
                >
                  <div className="flex items-center gap-2 mb-2">
                    <Icon className={clsx(
                      'w-4 h-4',
                      axis.color === 'blue' && 'text-blue-600 dark:text-blue-400',
                      axis.color === 'purple' && 'text-purple-600 dark:text-purple-400',
                      axis.color === 'green' && 'text-green-600 dark:text-green-400',
                    )} />
                    <span className="text-xs font-semibold text-gray-700 dark:text-gray-300 truncate">
                      {axis.label}
                    </span>
                  </div>
                  <div className="text-lg font-bold text-gray-800 dark:text-gray-200">
                    {pct}%
                  </div>
                  <div className="text-xs text-gray-500 dark:text-gray-400">
                    {axis.progress}/{axis.sections.length} 섹션
                  </div>
                </div>
              );
            })}
          </div>
        </div>

        {/* 편집 모드 */}
        {mode === 'edit' && (
          <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
            <div className="flex items-center justify-between px-4 py-3 border-b border-gray-200 dark:border-gray-700">
              <span className="text-sm font-medium text-gray-700 dark:text-gray-300">
                Markdown 편집
              </span>
              <span className="text-xs text-gray-500 dark:text-gray-400">
                {editContent.length} chars
              </span>
            </div>
            <textarea
              value={editContent}
              onChange={e => setEditContent(e.target.value)}
              className="w-full h-[600px] p-4 font-mono text-sm bg-transparent text-gray-900 dark:text-gray-100 resize-none focus:outline-none"
              spellCheck={false}
            />
          </div>
        )}

        {/* 보기 모드 - 3축 아코디언 */}
        {mode === 'view' && (
          <>
            {!steering?.exists ? (
              <div className="bg-yellow-50 dark:bg-yellow-900/20 border border-yellow-200 dark:border-yellow-800 rounded-xl p-6 text-center">
                <AlertCircle className="w-8 h-8 text-yellow-500 mx-auto mb-3" />
                <p className="text-yellow-700 dark:text-yellow-400 font-medium mb-2">
                  steering.md 파일이 없습니다
                </p>
                <p className="text-sm text-yellow-600 dark:text-yellow-500 mb-4">
                  `gido spec new` 명령으로 생성하거나 편집 버튼을 눌러 직접 작성하세요.
                </p>
                <button
                  onClick={handleEdit}
                  className="px-4 py-2 bg-yellow-500 text-white rounded-lg hover:bg-yellow-600 transition-colors text-sm font-medium"
                >
                  새 Steering 문서 작성
                </button>
              </div>
            ) : (
              AXES.map(axis => {
                const Icon = axis.icon;
                const isOpen = openAxes.includes(axis.key);
                // 현재 축에 해당하는 섹션 내용만 추출
                const axisPrefix = axis.key === 'product' ? '## A.' : axis.key === 'tech' ? '## B.' : '## C.';
                const nextPrefix = axis.key === 'product' ? '## B.' : axis.key === 'tech' ? '## C.' : null;

                let axisContent = '';
                const startIdx = content.indexOf(axisPrefix);
                if (startIdx !== -1) {
                  const endIdx = nextPrefix ? content.indexOf(nextPrefix, startIdx) : content.indexOf('## Steering 승인');
                  axisContent = endIdx !== -1
                    ? content.slice(startIdx, endIdx).trim()
                    : content.slice(startIdx).trim();
                }

                return (
                  <div
                    key={axis.key}
                    className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 overflow-hidden"
                  >
                    <button
                      onClick={() => toggleAxis(axis.key)}
                      className={clsx(
                        'w-full flex items-center justify-between px-5 py-4 transition-colors',
                        isOpen
                          ? axis.color === 'blue' ? 'bg-blue-50 dark:bg-blue-900/20' :
                            axis.color === 'purple' ? 'bg-purple-50 dark:bg-purple-900/20' :
                            'bg-green-50 dark:bg-green-900/20'
                          : 'hover:bg-gray-50 dark:hover:bg-gray-700'
                      )}
                    >
                      <div className="flex items-center gap-3">
                        <Icon className={clsx(
                          'w-5 h-5',
                          axis.color === 'blue' && 'text-blue-600 dark:text-blue-400',
                          axis.color === 'purple' && 'text-purple-600 dark:text-purple-400',
                          axis.color === 'green' && 'text-green-600 dark:text-green-400',
                        )} />
                        <span className="font-semibold text-gray-900 dark:text-gray-100">
                          {axis.label}
                        </span>
                        <span className="text-xs text-gray-500 dark:text-gray-400">
                          {axis.sections.length}개 섹션
                        </span>
                      </div>
                      {isOpen
                        ? <ChevronDown className="w-4 h-4 text-gray-400" />
                        : <ChevronRight className="w-4 h-4 text-gray-400" />
                      }
                    </button>

                    {isOpen && (
                      <div className="p-5 border-t border-gray-200 dark:border-gray-700">
                        {axisContent ? (
                          <MarkdownRenderer
                            content={axisContent}
                            highlightRequirements={false}
                            collapsibleSections={true}
                            defaultCollapsed={false}
                          />
                        ) : (
                          <p className="text-sm text-gray-400 dark:text-gray-500 text-center py-4">
                            내용이 없습니다. 편집 버튼을 눌러 작성하세요.
                          </p>
                        )}
                      </div>
                    )}
                  </div>
                );
              })
            )}

            {/* Steering 승인 섹션 */}
            {steering?.exists && content.includes('## Steering 승인') && (
              <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 overflow-hidden">
                <button
                  onClick={() => toggleAxis('product')}
                  className="w-full flex items-center justify-between px-5 py-4 hover:bg-gray-50 dark:hover:bg-gray-700 transition-colors"
                >
                  <div className="flex items-center gap-3">
                    <CheckCircle className="w-5 h-5 text-gray-500" />
                    <span className="font-semibold text-gray-900 dark:text-gray-100">
                      Steering 승인 체크리스트
                    </span>
                  </div>
                  <RefreshCw className="w-4 h-4 text-gray-400" />
                </button>
                <div className="p-5 border-t border-gray-200 dark:border-gray-700">
                  {(() => {
                    const approvalIdx = content.indexOf('## Steering 승인');
                    const approvalContent = approvalIdx !== -1 ? content.slice(approvalIdx) : '';
                    return (
                      <MarkdownRenderer
                        content={approvalContent}
                        highlightRequirements={false}
                        collapsibleSections={false}
                        defaultCollapsed={false}
                      />
                    );
                  })()}
                </div>
              </div>
            )}
          </>
        )}
      </div>
    </div>
  );
}

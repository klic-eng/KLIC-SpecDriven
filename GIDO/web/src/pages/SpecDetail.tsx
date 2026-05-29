import { useState, useEffect, useRef } from 'react';
import { useParams, Link, useLocation } from 'react-router-dom';
import { ArrowLeft, GitCommit, FoldVertical, UnfoldVertical, Shield, TestTube, BookOpen, Layers, Lock, Compass } from 'lucide-react';
import clsx from 'clsx';
import { Header } from '../components/layout/Header';
import { TierBadge } from '../components/specs/TierBadge';
import { StatusBadge } from '../components/specs/StatusBadge';
import { MarkdownRenderer } from '../components/common/MarkdownRenderer';
import { ExportButton } from '../components/common/ExportButton';
import { useSpec } from '../hooks/useSpecs';
import { formatDecimal, formatPercent, formatScore } from '../lib/number-format';

type Tab = 'requirements' | 'design' | 'tasks' | 'acceptance';

export function SpecDetail() {
  const { id, phase } = useParams<{ id: string; phase?: string }>();
  const specId = phase ? `${id}/${phase}` : id || '';
  const { data: spec, isLoading, error } = useSpec(specId);
  const [activeTab, setActiveTab] = useState<Tab>('requirements');
  const [collapsible, setCollapsible] = useState(true);      // 접기 모드
  const [allCollapsed, setAllCollapsed] = useState(false);   // 모두 접기
  const location = useLocation();
  const hasScrolledRef = useRef(false);

  // Scroll to search result target after spec loads
  useEffect(() => {
    if (!spec || hasScrolledRef.current) return;
    const hash = location.hash.replace('#', '');
    if (!hash) return;

    // Small delay to let markdown render
    const timer = setTimeout(() => {
      hasScrolledRef.current = true;
      // Try requirement ID first, then line anchor
      const el = document.querySelector(`[data-req-id="${hash}"]`) ||
                 document.getElementById(hash) ||
                 document.querySelector(`[data-line="${hash.replace('L', '')}"]`);
      if (el) {
        el.scrollIntoView({ behavior: 'smooth', block: 'center' });
        el.classList.add('search-highlight-flash');
        setTimeout(() => el.classList.remove('search-highlight-flash'), 3000);
      }
    }, 300);
    return () => clearTimeout(timer);
  }, [spec, location.hash]);

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="스펙 상세" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
        </div>
      </div>
    );
  }

  if (error || !spec) {
    return (
      <div className="h-full">
        <Header title="스펙 상세" />
        <div className="flex items-center justify-center h-96">
          스펙을 불러올 수 없습니다
        </div>
      </div>
    );
  }

  const tabs: { key: Tab; label: string; content: string | null }[] = [
    { key: 'requirements', label: '요구사항', content: spec.content.requirements },
    { key: 'design', label: '설계', content: spec.content.design },
    { key: 'tasks', label: '작업 목록', content: spec.content.tasks },
    { key: 'acceptance', label: '인수 조건', content: spec.content.acceptance },
  ];

  const currentContent = tabs.find(t => t.key === activeTab)?.content;

  return (
    <div className="h-full">
      <Header title={spec.title} />

      <div className="p-6 space-y-6">
        {/* 상단 네비게이션 */}
        <div className="flex items-center justify-between">
          <Link
            to="/specs"
            className="inline-flex items-center gap-2 text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-100"
          >
            <ArrowLeft className="w-4 h-4" />
            목록으로
          </Link>
          <div className="flex items-center gap-2">
            <Link
              to={`/specs/${id}/steering`}
              className="inline-flex items-center gap-2 text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-100"
            >
              <Compass className="w-4 h-4" />
              Steering
            </Link>
            <Link
              to={`/diff/${id}`}
              className="inline-flex items-center gap-2 text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-100"
            >
              <GitCommit className="w-4 h-4" />
              변경 이력
            </Link>
            <ExportButton specId={specId} />
          </div>
        </div>

        {/* 헤더 */}
        <div className="h-full">
          <div className="flex items-start justify-between mb-4">
            <div>
              <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100 mb-2">
                {spec.title}
              </h1>
              {spec.title_en && (
                <p className="text-gray-500 dark:text-gray-400">
                  {spec.title_en}
                </p>
              )}
            </div>
            <div className="flex items-center gap-3">
              <TierBadge tier={spec.metadata.tier} />
              <StatusBadge status={spec.metadata.status} />
            </div>
          </div>

          {/* 메타데이터 */}
          <div className="flex flex-wrap gap-4 text-sm text-gray-600 dark:text-gray-400">
            <span>
              <strong>ID:</strong> {spec.id}
            </span>
            <span>
              <strong>버전:</strong> {spec.metadata.version}
            </span>
            <span>
              <strong>우선순위:</strong> {spec.metadata.priority}
            </span>
            <span>
              <strong>수정일:</strong> {spec.metadata.updated_at}
            </span>
          </div>

          {/* 동기화 상태 */}
          <div className="h-full">
            <div className="flex items-center justify-between">
              <span className="text-sm text-gray-600 dark:text-gray-400">
                동기화 상태
              </span>
              <span className={clsx(
                'font-semibold',
                spec.sync_status.rate >= 80 ? ' dark:' :
                spec.sync_status.rate >= 50 ? ' dark:' :
                ' dark:'
              )}>
                {formatPercent(spec.sync_status.rate)}
              </span>
            </div>
            <div className="h-full">
              <div
                className={clsx(
                  'h-full  transition-all',
                  spec.sync_status.rate >= 80 ? '' :
                  spec.sync_status.rate >= 50 ? '' :
                  ''
                )}
                style={{ width: `${spec.sync_status.rate}%` }}
              />
            </div>
            <div className="mt-1 text-xs text-gray-500 dark:text-gray-400">
              {spec.sync_status.implemented} 구현됨 / {spec.sync_status.missing} 미구현
            </div>
          </div>

          {/* TRUST 5 품질 분석 */}
          {spec.quality && (
            <div className="h-full">
              <div className="flex items-center justify-between mb-4">
                <div className="flex items-center gap-2">
                  <Shield className="w-6 h-6" />
                  <span className="text-base font-semibold text-gray-800 dark:text-gray-200">
                    TRUST 5 스펙 품질
                  </span>
                </div>
                <span className={clsx(
                  'text-2xl font-bold',
                  spec.quality.overall_score >= 85 ? ' dark:' :
                  spec.quality.overall_score >= 70 ? ' dark:' :
                  spec.quality.overall_score >= 50 ? ' dark:' :
                  ' dark:'
                )}>
                  {formatScore(spec.quality.overall_score)}
                </span>
              </div>
              <div className="grid grid-cols-5 gap-3">
                {[
                  { key: 'tested', label: 'T', name: '테스트', desc: '인수 조건', icon: TestTube, score: spec.quality.trust10.tested, color: 'blue' },
                  { key: 'readable', label: 'R', name: '가독성', desc: 'EARS 형식', icon: BookOpen, score: spec.quality.trust10.readable, color: 'green' },
                  { key: 'unified', label: 'U', name: '통일성', desc: '템플릿 준수', icon: Layers, score: spec.quality.trust10.unified, color: 'purple' },
                  { key: 'secured', label: 'S', name: '보안', desc: 'G-SER-*', icon: Lock, score: spec.quality.trust10.secured, color: 'red' },
                  { key: 'trackable', label: 'T', name: '추적성', desc: '요구사항 ID', icon: GitCommit, score: spec.quality.trust10.trackable, color: 'orange' },
                ].map(({ key, label, name, desc, icon: Icon, score, color }) => (
                  <div key={key} className="text-center p-2 bg-white/50 dark:bg-gray-800/50">
                    <div className={clsx(
                      'w-10 h-10 mx-auto mb-2  flex items-center justify-center',
                      color === 'blue' && ' dark:/50',
                      color === 'green' && ' dark:/50',
                      color === 'purple' && ' dark:/50',
                      color === 'red' && ' dark:/50',
                      color === 'orange' && ' dark:/50',
                    )}>
                      <Icon className={clsx(
                        'w-5 h-5',
                        color === 'blue' && ' dark:',
                        color === 'green' && ' dark:',
                        color === 'purple' && ' dark:',
                        color === 'red' && ' dark:',
                        color === 'orange' && ' dark:',
                      )} />
                    </div>
                    <div className={clsx(
                      'text-lg font-bold mb-0.5',
                      score >= 85 ? ' dark:' :
                      score >= 70 ? ' dark:' :
                      score >= 50 ? ' dark:' :
                      ' dark:'
                    )}>
                      {formatDecimal(score)}
                    </div>
                    <div className="text-xs font-semibold text-gray-700 dark:text-gray-300">
                      {label} - {name}
                    </div>
                    <div className="text-xs text-gray-500 dark:text-gray-400 mt-0.5">
                      {desc}
                    </div>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>

        {/* 탭 */}
        <div className="h-full">
          <div className="border-b border-gray-200 dark:border-gray-700">
            <div className="flex items-center justify-between">
              <div className="flex">
                {tabs.map(tab => (
                  <button key={tab.key} aria-label={tab.label}
                    onClick={() => setActiveTab(tab.key)}
                    disabled={!tab.content}
                    className={clsx(
                      'px-6 py-3 font-medium transition-colors border-b-2 -mb-px',
                      activeTab === tab.key
                        ? '  dark:'
                        : tab.content
                          ? 'border-transparent text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-100'
                          : 'border-transparent text-gray-400 dark:text-gray-600 cursor-not-allowed'
                    )}
                  >
                    {tab.label}
                  </button>
                ))}
              </div>

              {/* 접기 컨트롤 */}
              <div className="flex items-center gap-2 pr-4">
                <button aria-label={collapsible ? '접기 모드 끄기' : '접기 모드 켜기'}
                  onClick={() => setCollapsible(!collapsible)}
                  className={clsx(
                    'p-2  transition-colors',
                    collapsible
                      ? '  dark:/30 dark:'
                      : 'bg-gray-100 text-gray-600 dark:bg-gray-700 dark:text-gray-400'
                  )}
                  title={collapsible ? '접기 모드 끄기' : '접기 모드 켜기'}
                >
                  <FoldVertical className="w-4 h-4" />
                </button>
                {collapsible && (
                  <button aria-label={allCollapsed ? '모두 펼치기' : '모두 접기'}
                    onClick={() => setAllCollapsed(!allCollapsed)}
                    className="inline-flex items-center gap-2 text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-100"
                    title={allCollapsed ? '모두 펼치기' : '모두 접기'}
                  >
                    {allCollapsed ? (
                      <UnfoldVertical className="w-4 h-4" />
                    ) : (
                      <FoldVertical className="w-4 h-4" />
                    )}
                  </button>
                )}
              </div>
            </div>
          </div>

          {/* 콘텐츠 */}
          <div className="p-6">
            {currentContent ? (
              <MarkdownRenderer
                content={currentContent}
                highlightRequirements
                collapsibleSections={collapsible}
                defaultCollapsed={allCollapsed}
              />
            ) : (
              <p className="text-gray-500 dark:text-gray-400 text-center py-8">
                내용이 없습니다
              </p>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}

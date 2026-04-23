import { useState, useMemo, useEffect } from 'react';
import { Shield, TestTube, BookOpen, Layers, Lock, GitCommit, RefreshCw, FolderOpen, ClipboardList, Code2, AlertTriangle, ChevronDown, ChevronRight } from 'lucide-react';
import { Header } from '../components/layout/Header';
import { useSpecs } from '../hooks/useSpecs';
import { useQualityAnalysis, useCodeQuality, startScan, useScanStatus } from '../api/quality';
import clsx from 'clsx';
import type { SpecSummary } from '../types/spec';
import { type QualityData, FileViolationRow } from '../components/quality/QualityComponents';
import { useQuery } from '@tanstack/react-query';

type TabType = 'spec' | 'code';

// Static color maps — Tailwind JIT requires complete class names
const COLOR_MAP: Record<string, { text: string; textMuted: string; bg: string; border: string; ring: string }> = {
  blue: {
    text: 'text-blue-700 dark:text-blue-300',
    textMuted: 'text-blue-500 dark:text-blue-400',
    bg: 'bg-blue-50 dark:bg-blue-900/20',
    border: 'border-blue-200 dark:border-blue-800',
    ring: 'ring-blue-500',
  },
  green: {
    text: 'text-emerald-700 dark:text-emerald-300',
    textMuted: 'text-emerald-500 dark:text-emerald-400',
    bg: 'bg-emerald-50 dark:bg-emerald-900/20',
    border: 'border-emerald-200 dark:border-emerald-800',
    ring: 'ring-emerald-500',
  },
  purple: {
    text: 'text-violet-700 dark:text-violet-300',
    textMuted: 'text-violet-500 dark:text-violet-400',
    bg: 'bg-violet-50 dark:bg-violet-900/20',
    border: 'border-violet-200 dark:border-violet-800',
    ring: 'ring-violet-500',
  },
  red: {
    text: 'text-rose-700 dark:text-rose-300',
    textMuted: 'text-rose-500 dark:text-rose-400',
    bg: 'bg-rose-50 dark:bg-rose-900/20',
    border: 'border-rose-200 dark:border-rose-800',
    ring: 'ring-rose-500',
  },
  orange: {
    text: 'text-amber-700 dark:text-amber-300',
    textMuted: 'text-amber-500 dark:text-amber-400',
    bg: 'bg-amber-50 dark:bg-amber-900/20',
    border: 'border-amber-200 dark:border-amber-800',
    ring: 'ring-amber-500',
  },
};

const SCORE_BAR: Record<string, string> = {
  green: 'bg-green-500',
  yellow: 'bg-yellow-500',
  orange: 'bg-orange-500',
  red: 'bg-red-500',
};

function scoreBarColor(s: number) {
  if (s >= 85) return SCORE_BAR.green;
  if (s >= 70) return SCORE_BAR.yellow;
  if (s >= 50) return SCORE_BAR.orange;
  return SCORE_BAR.red;
}

export function Quality() {
  const [activeTab, setActiveTab] = useState<TabType>('spec');
  const { data: specsData, isLoading, error } = useSpecs();
  const [selectedSpec, setSelectedSpec] = useState<string | null>(null);
  const [qualityData, setQualityData] = useState<QualityData | null>(null);
  const [qualityLoading, setQualityLoading] = useState(true);
  const { data: analysisData, isLoading: analysisLoading } = useQualityAnalysis();
  const [scanPath, setScanPath] = useState<string>('');
  const { data: codeData, isLoading: codeLoading, refetch: refetchCodeQuality } = useCodeQuality(scanPath || undefined);

  const [isScanning, setIsScanning] = useState(false);
  const { data: scanStatus } = useScanStatus(isScanning);
  const specs: SpecSummary[] = specsData?.specs || [];

  useEffect(() => {
    const fetchQuality = async () => {
      setQualityLoading(true);
      try {
        const params = selectedSpec ? `?specs=${selectedSpec}` : '';
        const response = await fetch(`/api/quality${params}`);
        if (!response.ok) throw new Error(`Failed to fetch quality data: ${response.status}`);
        const data = await response.json();
        setQualityData(data);
      } catch {
        // keep previous data
      } finally {
        setQualityLoading(false);
      }
    };
    fetchQuality();
  }, [selectedSpec]);

  const overallScore = qualityData?.overall_score ?? 0;

  const handleStartScan = async () => {
    try {
      setIsScanning(true);
      await startScan();
    } catch (err) {
      console.error('Failed to start scan:', err);
      setIsScanning(false);
    }
  };

  useEffect(() => {
    if (scanStatus?.status === 'completed' || scanStatus?.status === 'failed') {
      setIsScanning(false);
      refetchCodeQuality();
    }
  }, [scanStatus?.status, refetchCodeQuality]);

  if (isLoading || qualityLoading) {
    return (
      <div className="h-full">
        <Header title="품질 도구" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="h-full">
        <Header title="품질 도구" />
        <div className="flex items-center justify-center h-96">품질 분석 결과를 불러올 수 없습니다</div>
      </div>
    );
  }

  const getScoreColor = (score: number) => {
    if (score >= 85) return 'text-green-600 dark:text-green-400';
    if (score >= 70) return 'text-yellow-600 dark:text-yellow-400';
    if (score >= 50) return 'text-orange-600 dark:text-orange-400';
    return 'text-red-600 dark:text-red-400';
  };

  const getScoreBg = (score: number) => {
    if (score >= 85) return 'bg-green-100 dark:bg-green-900/30';
    if (score >= 70) return 'bg-yellow-100 dark:bg-yellow-900/30';
    if (score >= 50) return 'bg-orange-100 dark:bg-orange-900/30';
    return 'bg-red-100 dark:bg-red-900/30';
  };

  const getScoreLabel = (score: number) => {
    if (score >= 85) return '우수';
    if (score >= 70) return '양호';
    if (score >= 50) return '개선 필요';
    return '미흡';
  };

  const getScoreGradeColor = (score: number) => {
    if (score >= 85) return 'text-green-700 dark:text-green-300 bg-green-100 dark:bg-green-900/30';
    if (score >= 70) return 'text-yellow-700 dark:text-yellow-300 bg-yellow-100 dark:bg-yellow-900/30';
    if (score >= 50) return 'text-orange-700 dark:text-orange-300 bg-orange-100 dark:bg-orange-900/30';
    return 'text-red-700 dark:text-red-300 bg-red-100 dark:bg-red-900/30';
  };

  return (
    <div className="h-full overflow-y-auto">
      <Header title="품질 도구" />

      {/* Tab Bar */}
      <div className="border-b border-gray-200 dark:border-gray-700 px-6">
        <nav className="flex gap-6" aria-label="Tabs">
          <button
            onClick={() => setActiveTab('spec')}
            className={clsx(
              'flex items-center gap-2 py-3 px-1 border-b-2 text-sm font-medium transition-colors',
              activeTab === 'spec'
                ? 'border-blue-500 text-blue-600 dark:text-blue-400'
                : 'border-transparent text-gray-500 hover:text-gray-700 dark:text-gray-400'
            )}
          >
            <ClipboardList className="w-4 h-4" />
            스펙 품질
          </button>
          <button
            onClick={() => setActiveTab('code')}
            className={clsx(
              'flex items-center gap-2 py-3 px-1 border-b-2 text-sm font-medium transition-colors',
              activeTab === 'code'
                ? 'border-blue-500 text-blue-600 dark:text-blue-400'
                : 'border-transparent text-gray-500 hover:text-gray-700 dark:text-gray-400'
            )}
          >
            <Code2 className="w-4 h-4" />
            코드 품질
          </button>
        </nav>
      </div>

      {/* ──────────── 스펙 품질 탭 ──────────── */}
      {activeTab === 'spec' && (
        <div className="p-6 space-y-6">

          {/* Row 1: Spec selector — full width horizontal pills */}
          <div>
            <h3 className="text-sm font-medium text-gray-500 dark:text-gray-400 mb-3 uppercase tracking-wide">스펙 선택</h3>
            <div className="flex flex-wrap gap-2">
              {specs.map(spec => {
                const score = spec.quality_score ?? 0;
                const active = selectedSpec === spec.id;
                return (
                  <button
                    key={spec.id}
                    onClick={() => setSelectedSpec(active ? null : spec.id)}
                    className={clsx(
                      'flex items-center gap-2 px-4 py-2 rounded-lg border text-sm font-medium transition-all',
                      active
                        ? 'bg-blue-600 text-white border-blue-600 shadow-sm'
                        : 'bg-white dark:bg-gray-800 border-gray-200 dark:border-gray-700 text-gray-700 dark:text-gray-300 hover:border-gray-400 dark:hover:border-gray-500'
                    )}
                  >
                    <span className="truncate max-w-[160px]">{spec.title}</span>
                    <span className={clsx(
                      'text-xs font-bold px-1.5 py-0.5 rounded',
                      active
                        ? 'bg-white/20 text-white'
                        : getScoreGradeColor(score)
                    )}>
                      {score.toFixed(0)}
                    </span>
                  </button>
                );
              })}
            </div>
          </div>

          {/* Row 2: Selected spec header + overall score */}
          {selectedSpec && qualityData && (
            <div className="flex items-center gap-4 px-1">
              <h2 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
                {specs.find(s => s.id === selectedSpec)?.title ?? selectedSpec}
              </h2>
              <div className={clsx('px-3 py-1 rounded-full text-sm font-bold', getScoreGradeColor(overallScore))}>
                {overallScore.toFixed(0)}점 · {getScoreLabel(overallScore)}
              </div>
            </div>
          )}

          {!selectedSpec && (
            <div className="flex items-center justify-center py-12 text-gray-400 dark:text-gray-500">
              위에서 스펙을 선택하면 TRUST+ 10 품질 상세 점수가 표시됩니다
            </div>
          )}

          {/* Row 3: TRUST+ 10 cards — 5 per row */}
          {qualityData && selectedSpec && (
            <div>
              <h3 className="text-sm font-medium text-gray-500 dark:text-gray-400 mb-3 uppercase tracking-wide">
                TRUST+ 10 품질 항목
              </h3>
              <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-5 gap-3">
                {([
                  { icon: <GitCommit className="w-4 h-4" />, name: 'Traceability', ko: '추적성', score: qualityData.trust10.traceability, desc: '요구사항-설계-코드 연결', color: 'blue', detail: qualityData.trust10.details.has_rtm ? `RTM ${qualityData.trust10.details.rtm_entries}개` : null },
                  { icon: <TestTube className="w-4 h-4" />, name: 'Tested', ko: '테스트', score: qualityData.trust10.tested, desc: '인수 조건, 테스트 체크리스트', color: 'blue', detail: qualityData.trust10.details.has_acceptance ? `인수 ${qualityData.trust10.details.acceptance_criteria_count}개` : null },
                  { icon: <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 10V3L4 14h7v7l9-11h-7z" /></svg>, name: 'Rapid', ko: '신속성', score: qualityData.trust10.rapid, desc: '반복 개발 (Sprint/Phase)', color: 'green', detail: qualityData.trust10.details.has_sprint_plan ? `Sprint ${qualityData.trust10.details.sprint_count}개` : null },
                  { icon: <BookOpen className="w-4 h-4" />, name: 'Readable', ko: '가독성', score: qualityData.trust10.readable, desc: 'EARS 형식 준수', color: 'green', detail: `EARS ${qualityData.trust10.details.ears_compliance_rate.toFixed(0)}%` },
                  { icon: <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z" /></svg>, name: 'User-centric', ko: '사용자 중심', score: qualityData.trust10.user_centric, desc: '사용자 관점 요구사항', color: 'purple', detail: null },
                  { icon: <Layers className="w-4 h-4" />, name: 'Unified', ko: '통일성', score: qualityData.trust10.unified, desc: '템플릿 준수', color: 'purple', detail: `준수율 ${qualityData.trust10.details.template_compliance_rate.toFixed(0)}%` },
                  { icon: <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" /></svg>, name: 'Standard', ko: '표준 준수', score: qualityData.trust10.standard, desc: '기술 스택, 코딩 규칙', color: 'red', detail: qualityData.trust10.details.has_compliance_checklist ? '컴플라이언스 O' : null },
                  { icon: <Lock className="w-4 h-4" />, name: 'Secured', ko: '보안', score: qualityData.trust10.secured, desc: '보안 요구사항', color: 'red', detail: `보안 ${qualityData.trust10.details.security_requirements_count}개` },
                  { icon: <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 7h12m0 0l-4-4m4 4l-4 4m0 6H4m0 0l4 4m-4-4l4-4" /></svg>, name: 'Test-driven', ko: 'TDD', score: qualityData.trust10.test_driven, desc: '테스트 주도 개발', color: 'orange', detail: `TDD ${qualityData.trust10.details.tdd_mention_count}회` },
                  { icon: <GitCommit className="w-4 h-4" />, name: 'Trackable', ko: '추적 가능', score: qualityData.trust10.trackable, desc: 'ID, 상태 추적', color: 'orange', detail: `${qualityData.trust10.details.tasks_with_status}/${qualityData.trust10.details.total_tasks}` },
                ] as const).map((item) => {
                  const c = COLOR_MAP[item.color];
                  return (
                    <div key={item.name} className={clsx(
                      'relative rounded-xl border p-3 transition-all hover:shadow-md',
                      c.bg, c.border
                    )}>
                      {/* Score badge — top right */}
                      <div className="flex items-center justify-between mb-2">
                        <span className={clsx('flex items-center gap-1', c.textMuted)}>
                          {item.icon}
                        </span>
                        <span className={clsx('text-xl font-black tabular-nums', getScoreColor(item.score))}>
                          {item.score.toFixed(0)}
                        </span>
                      </div>
                      {/* Name */}
                      <div className={clsx('text-sm font-bold leading-tight', c.text)}>{item.ko}</div>
                      <div className="text-[11px] text-gray-500 dark:text-gray-400 mt-0.5">{item.name}</div>
                      {/* Progress bar */}
                      <div className="mt-2 h-1 rounded-full bg-gray-200 dark:bg-gray-700 overflow-hidden">
                        <div className={clsx('h-full rounded-full transition-all', scoreBarColor(item.score))} style={{ width: `${item.score}%` }} />
                      </div>
                      {/* Detail */}
                      {item.detail && (
                        <div className="mt-1.5 text-[11px] text-gray-500 dark:text-gray-400 truncate">{item.detail}</div>
                      )}
                    </div>
                  );
                })}
              </div>
            </div>
          )}

          {/* Row 4: Two columns — Ranking + Violations */}
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
            {/* Spec ranking */}
            <div className="rounded-xl border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 overflow-hidden">
              <div className="px-4 py-3 border-b border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-800/50">
                <h3 className="text-sm font-semibold text-gray-900 dark:text-gray-100">스펙별 품질 순위</h3>
              </div>
              <div className="divide-y divide-gray-100 dark:divide-gray-700/50">
                {[...specs]
                  .sort((a, b) => (b.quality_score ?? 0) - (a.quality_score ?? 0))
                  .slice(0, 5)
                  .map((spec, index) => {
                    const score = spec.quality_score ?? 0;
                    return (
                      <div key={spec.id} className="flex items-center gap-3 px-4 py-2.5">
                        <span className={clsx(
                          'w-6 h-6 rounded-full flex items-center justify-center text-xs font-bold flex-shrink-0',
                          index === 0 ? 'bg-yellow-400 text-yellow-900' :
                          index === 1 ? 'bg-gray-300 text-gray-700' :
                          index === 2 ? 'bg-orange-300 text-orange-900' :
                          'bg-gray-100 dark:bg-gray-700 text-gray-500 dark:text-gray-400'
                        )}>
                          {index + 1}
                        </span>
                        <div className="flex-1 min-w-0">
                          <div className="text-sm font-medium text-gray-900 dark:text-gray-100 truncate">{spec.title}</div>
                        </div>
                        <div className="w-24 h-1.5 bg-gray-200 dark:bg-gray-700 rounded-full overflow-hidden flex-shrink-0">
                          <div className={clsx('h-full rounded-full', scoreBarColor(score))} style={{ width: `${score}%` }} />
                        </div>
                        <span className={clsx('text-sm font-bold tabular-nums w-10 text-right flex-shrink-0', getScoreColor(score))}>
                          {score.toFixed(0)}
                        </span>
                      </div>
                    );
                  })}
              </div>
            </div>

            {/* Constitution violations */}
            <ConstitutionViolations />
          </div>
        </div>
      )}

      {/* ──────────── 코드 품질 탭 ──────────── */}
      {activeTab === 'code' && (
        <div className="p-6 space-y-6">
          {/* 헤더: 폴더 선택 + 새로고침 */}
          <div className="flex items-center justify-between">
            <div>
              <h2 className="text-xl font-semibold text-gray-900 dark:text-gray-100">코드 품질 분석</h2>
              <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">폴더를 선택하여 해당 경로의 코드 품질 위반 사항을 분석합니다</p>
            </div>
            <div className="flex items-center gap-3">
              <div className="flex items-center gap-2">
                <FolderOpen className="w-4 h-4 text-gray-500" />
                <input
                  type="text"
                  value={scanPath}
                  onChange={(e) => setScanPath(e.target.value)}
                  placeholder="스캔할 폴더 경로 (예: GIDO/src)"
                  className="px-3 py-1.5 text-sm border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 w-64 focus:outline-none focus:ring-2 focus:ring-blue-500"
                />
              </div>
              <button
                onClick={handleStartScan}
                disabled={isScanning}
                className={clsx(
                  'flex items-center gap-2 px-4 py-2 rounded-lg text-sm font-medium transition-colors',
                  isScanning
                    ? 'bg-gray-100 dark:bg-gray-700 text-gray-400 cursor-not-allowed'
                    : 'bg-blue-600 text-white hover:bg-blue-700'
                )}
              >
                <RefreshCw className={clsx('w-4 h-4', isScanning && 'animate-spin')} />
                {isScanning ? <span>스캔 중... {scanStatus ? `${Math.round(scanStatus.progress * 100)}%` : ''}</span> : <span>새로고침</span>}
              </button>
            </div>
          </div>

          {/* TRUST Score 요약 카드 */}
          {analysisLoading ? (
            <div className="flex items-center justify-center h-32">
              <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
            </div>
          ) : analysisData ? (
            <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
              <div className={clsx(
                'p-5 rounded-xl border',
                analysisData.trust_score >= 85 ? 'bg-green-50 dark:bg-green-900/20 border-green-200 dark:border-green-800' :
                analysisData.trust_score >= 70 ? 'bg-yellow-50 dark:bg-yellow-900/20 border-yellow-200 dark:border-yellow-800' :
                analysisData.trust_score >= 50 ? 'bg-orange-50 dark:bg-orange-900/20 border-orange-200 dark:border-orange-800' :
                'bg-red-50 dark:bg-red-900/20 border-red-200 dark:border-red-800'
              )}>
                <div className="text-sm text-gray-500 dark:text-gray-400 mb-1">TRUST Score</div>
                <div className={clsx('text-3xl font-bold', getScoreColor(analysisData.trust_score))}>{analysisData.trust_score.toFixed(1)}</div>
                <div className={clsx(
                  'mt-1 text-sm font-medium',
                  analysisData.grade === 'A' ? 'text-green-600 dark:text-green-400' :
                  analysisData.grade === 'B' ? 'text-yellow-600 dark:text-yellow-400' :
                  analysisData.grade === 'C' ? 'text-orange-600 dark:text-orange-400' : 'text-red-600 dark:text-red-400'
                )}>Grade {analysisData.grade}</div>
              </div>
              <div className="p-5 rounded-xl border border-gray-200 dark:border-gray-700">
                <div className="text-sm text-gray-500 dark:text-gray-400 mb-1">분석 파일</div>
                <div className="text-3xl font-bold text-gray-900 dark:text-gray-100">{analysisData.file_count}</div>
                <div className="mt-1 text-sm text-gray-500 dark:text-gray-400">개 파일</div>
              </div>
              <div className="p-5 rounded-xl border border-gray-200 dark:border-gray-700">
                <div className="text-sm text-gray-500 dark:text-gray-400 mb-1">총 위반 사항</div>
                <div className={clsx(
                  'text-3xl font-bold',
                  analysisData.violation_count === 0 ? 'text-green-600 dark:text-green-400' :
                  analysisData.violation_count <= 5 ? 'text-yellow-600 dark:text-yellow-400' : 'text-red-600 dark:text-red-400'
                )}>{analysisData.violation_count}</div>
                <div className="mt-1 text-sm text-gray-500 dark:text-gray-400">건</div>
              </div>
              <div className="p-5 rounded-xl border border-gray-200 dark:border-gray-700">
                <div className="text-sm text-gray-500 dark:text-gray-400 mb-1">메트릭 요약</div>
                <div className="space-y-1 mt-2">
                  {Object.entries(analysisData.metrics).map(([key, value]) => (
                    <div key={key} className="flex items-center justify-between text-sm">
                      <span className="text-gray-600 dark:text-gray-400 capitalize">{key}</span>
                      <span className={clsx('font-medium', getScoreColor(value))}>{value.toFixed(0)}</span>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          ) : (
            <div className="text-center text-gray-500 dark:text-gray-400 py-8">코드 품질 분석 데이터를 불러올 수 없습니다.</div>
          )}

          {/* 위반 파일 목록 */}
          <div>
            <div className="px-6 py-4 border-b border-gray-200 dark:border-gray-700">
              <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100">파일별 위반 목록</h3>
            </div>
            {codeLoading ? (
              <div className="flex items-center justify-center h-32">
                <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
              </div>
            ) : codeData && codeData.files.length > 0 ? (
              <div className="divide-y divide-gray-200 dark:divide-gray-700">
                {codeData.files.map((file) => (
                  <FileViolationRow key={file.path} file={file} />
                ))}
              </div>
            ) : (
              <div className="p-8 text-center text-gray-500 dark:text-gray-400">
                {codeData ? '위반 사항이 없습니다. 코드 품질이 우수합니다!' : '코드 품질 데이터를 불러올 수 없습니다.'}
              </div>
            )}
            {codeData && codeData.total_violations > 0 && (
              <div className="px-6 py-3 text-sm text-gray-500 dark:text-gray-400 border-t border-gray-200 dark:border-gray-700">
                총 {codeData.total_files}개 파일에서 {codeData.total_violations}건의 위반 발견
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}

function ConstitutionViolations() {
  const { data, isLoading } = useQuery({
    queryKey: ['constitution-violations'],
    queryFn: async () => {
      const res = await fetch('/api/constitution');
      if (!res.ok) throw new Error('Failed');
      return res.json();
    },
    staleTime: 60_000,
  });

  if (isLoading) return null;

  const violations = data?.violations ?? [];
  const rate = data?.status?.rate ?? 100;

  return (
    <div className="rounded-xl border border-gray-200 dark:border-gray-700 bg-white dark:bg-gray-800 overflow-hidden">
      <div className="px-4 py-3 border-b border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-800/50 flex items-center justify-between">
        <div className="flex items-center gap-2">
          {violations.length > 0 ? (
            <AlertTriangle className="w-4 h-4 text-orange-500" />
          ) : (
            <Shield className="w-4 h-4 text-green-500" />
          )}
          <h3 className="text-sm font-semibold text-gray-900 dark:text-gray-100">
            헌법 준수 {violations.length > 0 ? `위반 (${violations.length}건)` : '현황'}
          </h3>
        </div>
        <span className={clsx(
          'text-xs font-bold px-2 py-0.5 rounded',
          rate >= 85 ? 'text-green-700 dark:text-green-300 bg-green-100 dark:bg-green-900/30' :
          rate >= 70 ? 'text-yellow-700 dark:text-yellow-300 bg-yellow-100 dark:bg-yellow-900/30' :
          rate >= 50 ? 'text-orange-700 dark:text-orange-300 bg-orange-100 dark:bg-orange-900/30' :
          'text-red-700 dark:text-red-300 bg-red-100 dark:bg-red-900/30'
        )}>
          {rate.toFixed(0)}%
        </span>
      </div>

      {violations.length === 0 ? (
        <div className="px-4 py-6 text-center text-sm text-green-600 dark:text-green-400">
          모든 스펙이 헌법 규칙을 준수하고 있습니다.
        </div>
      ) : (
        <div className="divide-y divide-gray-100 dark:divide-gray-700/50">
          {Object.entries(
            (violations as Array<{ spec_id: string; rule_id: string; message: string }>)
              .reduce((acc: Record<string, Array<{ rule_id: string; message: string }>>, v) => {
                (acc[v.spec_id] ??= []).push({ rule_id: v.rule_id, message: v.message });
                return acc;
              }, {})
          ).map(([specId, viols]) => (
            <div key={specId} className="px-4 py-2.5">
              <div className="flex items-center gap-2 mb-1.5">
                <ChevronRight className="w-3.5 h-3.5 text-orange-500 flex-shrink-0" />
                <span className="text-sm font-semibold text-gray-900 dark:text-gray-100">{specId}</span>
                <span className="text-[11px] text-orange-600 dark:text-orange-400 bg-orange-100 dark:bg-orange-900/30 px-1.5 py-0.5 rounded font-medium">
                  {viols.length}건
                </span>
              </div>
              <div className="ml-5.5 space-y-1">
                {viols.map((v, i) => (
                  <div key={i} className="flex items-start gap-2 text-xs">
                    <span className="shrink-0 mt-0.5 px-1.5 py-0.5 rounded font-mono font-semibold bg-gray-100 dark:bg-gray-700 text-gray-600 dark:text-gray-400">
                      {v.rule_id}
                    </span>
                    <span className="text-gray-600 dark:text-gray-400 leading-relaxed">{v.message}</span>
                  </div>
                ))}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

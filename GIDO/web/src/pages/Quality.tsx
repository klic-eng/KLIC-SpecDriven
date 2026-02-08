import { useState, useMemo, useEffect } from 'react';
import { Shield, TestTube, BookOpen, Layers, Lock, GitCommit, Info, CheckSquare, Square, ClipboardList, Code2, AlertCircle, AlertTriangle, ChevronDown, ChevronRight, RefreshCw } from 'lucide-react';
import { Header } from '../components/layout/Header';
import { useSpecs } from '../hooks/useSpecs';
import { useQualityAnalysis, useCodeQuality, startScan, useScanStatus } from '../api/quality';
import type { CodeFileViolation } from '../api/quality';
import clsx from 'clsx';
import type { SpecSummary } from '../types/spec';

// TRUST+ 5개 카테고리 (가중치 0.2)
const TRUST5_CATEGORIES = [
  {
    key: 't_map',
    letter: 'T',
    name: '추적 매핑',
    nameEn: 'T_map',
    icon: GitCommit,
    description: '요구사항 추적 매핑률 (RTM, Traceability + Trackable) / 2',
    formula: '(traceability + trackable) / 2',
    weight: 0.2,
    color: 'blue',
    bgColor: 'bg-blue-500',
  },
  {
    key: 'r_syntax',
    letter: 'R',
    name: 'EARS 문법',
    nameEn: 'R_syntax',
    icon: BookOpen,
    description: 'EARS 문법 적용 명세화율 (EARS 준수율, 가독성)',
    formula: 'readable (EARS compliance)',
    weight: 0.2,
    color: 'green',
    bgColor: 'bg-green-500',
  },
  {
    key: 'u_std',
    letter: 'U',
    name: '표준 템플릿',
    nameEn: 'U_std',
    icon: Layers,
    description: '표준 템플릿 준수 항목 (Unified, 3개 파일 구조)',
    formula: 'unified (template compliance)',
    weight: 0.2,
    color: 'purple',
    bgColor: 'bg-purple-500',
  },
  {
    key: 's_sec',
    letter: 'S',
    name: '보안 요구사항',
    nameEn: 'S_sec',
    icon: Lock,
    description: '보안 요구사항 충족 개수 (G-SER-*, Secured)',
    formula: 'secured (security requirements)',
    weight: 0.2,
    color: 'red',
    bgColor: 'bg-red-500',
  },
  {
    key: 't_cov',
    letter: 'T',
    name: '테스트 커버리지',
    nameEn: 'T_cov',
    icon: TestTube,
    description: '자동화 테스트 커버리지 (Tested + Test-driven) / 2',
    formula: '(tested + test_driven) / 2',
    weight: 0.2,
    color: 'orange',
    bgColor: 'bg-orange-500',
  },
];

type QualityData = {
  overall_score: number;
  trust5: {
    traceability: number;
    tested: number;
    rapid: number;
    readable: number;
    user_centric: number;
    unified: number;
    standard: number;
    secured: number;
    test_driven: number;
    trackable: number;
    details: {
      // Traceability - 추적성 (RTM)
      has_rtm: boolean;
      rtm_entries: number;
      // Tested - 인수 조건
      has_acceptance: boolean;
      acceptance_criteria_count: number;
      has_test_checklist: boolean;
      test_checklist_count: number;
      // Rapid - 반복 개발
      has_sprint_plan: boolean;
      sprint_count: number;
      // Readable - 가독성
      ears_format_count: number;
      total_requirements: number;
      ears_compliance_rate: number;
      has_proper_sections: boolean;
      has_glossary: boolean;
      user_story_count: number;
      // User Centric - 사용자 중심
      // (추가 예정)
      // Unified - 통일성
      has_frontmatter: boolean;
      has_requirements_md: boolean;
      has_design_md: boolean;
      has_tasks_md: boolean;
      template_compliance_rate: number;
      // Standard - 표준 준수
      has_egovframe: boolean;
      // Secured - 보안
      security_requirements_count: number;
      has_security_section: boolean;
      // Test Driven - TDD
      tdd_mention_count: number;
      // Trackable - 추적성
      requirement_ids_count: number;
      has_status_tracking: boolean;
      tasks_with_status: number;
      total_tasks: number;
    };
  };
};

type TabType = 'spec' | 'code';

export function Quality() {
  const [activeTab, setActiveTab] = useState<TabType>('spec');
  const { data: specsData, isLoading, error } = useSpecs();
  const [selectedSpecs, setSelectedSpecs] = useState<Set<string>>(new Set());
  const [qualityData, setQualityData] = useState<QualityData | null>(null);
  const [qualityLoading, setQualityLoading] = useState(true);
  const { data: analysisData, isLoading: analysisLoading } = useQualityAnalysis();
  const { data: codeData, isLoading: codeLoading, refetch: refetchCodeQuality } = useCodeQuality();

  // 수동 스캔 상태
  const [isScanning, setIsScanning] = useState(false);
  const { data: scanStatus } = useScanStatus(isScanning);

  // 스펙 목록
  const specs: SpecSummary[] = specsData?.specs || [];

  // 품질 데이터 가져오기 (스펙 선택 시 필터링된 데이터 재요청)
  useEffect(() => {
    const fetchQuality = async () => {
      setQualityLoading(true);
      try {
        const params = selectedSpecs.size > 0
          ? `?specs=${Array.from(selectedSpecs).join(',')}`
          : '';
        const response = await fetch(`/api/quality${params}`);
        if (!response.ok) {
          throw new Error(`Failed to fetch quality data: ${response.status}`);
        }
        const data = await response.json();
        setQualityData(data);
      } catch {
        // fetch error - keep previous data
      } finally {
        setQualityLoading(false);
      }
    };
    fetchQuality();
  }, [selectedSpecs]);

  // TRUST+ 5개 카테고리 점수 계산
  const categoryScores = useMemo(() => {
    if (!qualityData) return null;

    const { trust5 } = qualityData;
    const t_map = (trust5.traceability + trust5.trackable) / 2;
    const r_syntax = trust5.readable;
    const u_std = trust5.unified;
    const s_sec = trust5.secured;
    const t_cov = (trust5.tested + trust5.test_driven) / 2;

    return { t_map, r_syntax, u_std, s_sec, t_cov };
  }, [qualityData]);

  // 종합 점수 (API에서 반환, 선택된 스펙 기준으로 이미 필터됨)
  const overallScore = qualityData?.overall_score ?? 0;

  // 스펙 선택 토글
  const toggleSpec = (id: string) => {
    setSelectedSpecs(prev => {
      const next = new Set(prev);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  };

  // 전체 선택/해제
  const toggleAll = () => {
    if (selectedSpecs.size === specs.length) {
      setSelectedSpecs(new Set());
    } else {
      setSelectedSpecs(new Set(specs.map(s => s.id)));
    }
  };

  // 수동 스캔 시작
  const handleStartScan = async () => {
    try {
      setIsScanning(true);
      await startScan();
    } catch (err) {
      console.error('Failed to start scan:', err);
      setIsScanning(false);
    }
  };

  // 스캔 완료 시 처리
  useEffect(() => {
    if (scanStatus?.status === 'completed' || scanStatus?.status === 'failed') {
      setIsScanning(false);
      // 데이터 갱신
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
        <div className="flex items-center justify-center h-96 text-red-500">
          품질 분석 결과를 불러올 수 없습니다
        </div>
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

  const getScoreStatus = (score: number) => {
    if (score >= 85) return { label: '우수', icon: '✅', color: 'green' };
    if (score >= 70) return { label: '양호', icon: '🟡', color: 'yellow' };
    if (score >= 50) return { label: '개선 필요', icon: '🟠', color: 'orange' };
    return { label: '미흡', icon: '❌', color: 'red' };
  };

  return (
    <div className="h-full">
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
                : 'border-transparent text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-300'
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
                : 'border-transparent text-gray-500 hover:text-gray-700 dark:text-gray-400 dark:hover:text-gray-300'
            )}
          >
            <Code2 className="w-4 h-4" />
            코드 품질
          </button>
        </nav>
      </div>

      {/* Tab Content: 스펙 품질 */}
      {activeTab === 'spec' && (
      <div className="p-6 space-y-6">
        {/* TRUST+ 설명 배너 */}
        <div className="p-4 bg-blue-50 dark:bg-blue-900/20 rounded-xl border border-blue-200 dark:border-blue-800">
          <div className="flex items-start gap-3">
            <Info className="w-6 h-6 text-blue-500 mt-0.5 flex-shrink-0" />
            <div className="flex-1">
              <h3 className="font-semibold text-blue-900 dark:text-blue-100 mb-2">
                🎯 품질 점수 이해하기
              </h3>
              <p className="text-sm text-blue-700 dark:text-blue-300">
                <strong>Total Score = (T_map × 0.2) + (R_syntax × 0.2) + (U_std × 0.2) + (S_sec × 0.2) + (T_cov × 0.2)</strong><br/>
                T_map: 추적 매핀, R_syntax: EARS 문법, U_std: 표준 템플릿, S_sec: 보안 요구사항, T_cov: 테스트 커버리지
              </p>
            </div>
          </div>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
          {/* 왼쪽: 스펙 선택 목록 */}
          <div className="lg:col-span-1 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-4">
            <div className="flex items-center justify-between mb-4">
              <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100">
                스펙 선택
              </h3>
              <button
                onClick={toggleAll}
                className="text-sm text-blue-600 dark:text-blue-400 hover:underline"
              >
                {selectedSpecs.size === specs.length ? '전체 해제' : '전체 선택'}
              </button>
            </div>

            <div className="space-y-2 max-h-[500px] overflow-y-auto">
              {specs.map(spec => (
                <button
                  key={spec.id}
                  onClick={() => toggleSpec(spec.id)}
                  className={clsx(
                    'w-full flex items-center gap-3 p-3 rounded-lg transition-colors text-left',
                    selectedSpecs.has(spec.id)
                      ? 'bg-blue-50 dark:bg-blue-900/30 border-2 border-blue-500'
                      : 'bg-gray-50 dark:bg-gray-700/50 border-2 border-transparent hover:border-gray-300 dark:hover:border-gray-600'
                  )}
                >
                  {selectedSpecs.has(spec.id) ? (
                    <CheckSquare className="w-5 h-5 text-blue-500 flex-shrink-0" />
                  ) : (
                    <Square className="w-5 h-5 text-gray-400 flex-shrink-0" />
                  )}
                  <div className="flex-1 min-w-0">
                    <div className="font-medium text-gray-900 dark:text-gray-100 truncate">
                      {spec.title}
                    </div>
                    <div className="text-xs text-gray-500 dark:text-gray-400">
                      {spec.id}
                    </div>
                  </div>
                  <span className={clsx(
                    'text-sm font-bold px-2 py-1 rounded',
                    getScoreBg(spec.quality_score ?? 0),
                    getScoreColor(spec.quality_score ?? 0)
                  )}>
                    {(spec.quality_score ?? 0).toFixed(0)}점
                  </span>
                </button>
              ))}
            </div>

            {selectedSpecs.size > 0 && (
              <div className="mt-4 pt-4 border-t border-gray-200 dark:border-gray-700">
                <div className="text-sm text-blue-600 dark:text-blue-400 font-medium">
                  {selectedSpecs.size}개 스펙 선택됨
                </div>
              </div>
            )}
          </div>

          {/* 오른쪽: 품질 분석 결과 */}
          <div className="lg:col-span-2 space-y-6">
            {/* 종합 점수 */}
            <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6">
              <div className="flex items-center gap-6">
                <div className={clsx(
                  'w-28 h-28 rounded-full flex items-center justify-center text-4xl font-bold flex-shrink-0',
                  getScoreBg(overallScore),
                  getScoreColor(overallScore)
                )}>
                  {overallScore.toFixed(0)}
                </div>
                <div>
                  <h3 className="text-xl font-semibold text-gray-900 dark:text-gray-100 mb-2">
                    TRUST 5 종합 점수
                  </h3>
                  <span className={clsx(
                    'inline-flex items-center gap-2 px-4 py-2 rounded-full text-sm font-medium',
                    getScoreBg(overallScore),
                    getScoreColor(overallScore)
                  )}>
                    {getScoreStatus(overallScore).icon}
                    {getScoreStatus(overallScore).label}
                  </span>
                  <p className="mt-2 text-sm text-gray-500 dark:text-gray-400">
                    {selectedSpecs.size > 0 ? `${selectedSpecs.size}개 스펙` : `전체 ${specs.length}개 스펙`} 기준 · 목표: 85점 이상
                  </p>
                </div>
              </div>
            </div>

            {/* TRUST+ 상세 - 5개 카테고리 */}
            <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6">
              <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
                TRUST+ 5개 카테고리 (가중치 0.2)
              </h3>
              <div className="space-y-4">
                {categoryScores ? (
                  TRUST5_CATEGORIES.map((category) => {
                    const Icon = category.icon;
                    const score = categoryScores[category.key as keyof typeof categoryScores] ?? 0;
                    const weightedScore = score * category.weight;
                    return (
                      <div key={category.key} className="flex items-start gap-4 p-4 rounded-lg bg-gray-50 dark:bg-gray-700/50">
                        <div className={clsx(
                          'w-12 h-12 rounded-xl flex items-center justify-center flex-shrink-0',
                          category.bgColor
                        )}>
                          <Icon className="w-6 h-6 text-white" />
                        </div>
                        <div className="flex-1">
                          <div className="flex items-center gap-2 mb-1">
                            <span className="text-2xl font-bold text-gray-900 dark:text-gray-100">
                              {category.letter}
                            </span>
                            <span className="font-semibold text-gray-900 dark:text-gray-100">
                              {category.name}
                            </span>
                            <span className="text-sm text-gray-500 dark:text-gray-400">
                              ({category.nameEn})
                            </span>
                            <span className={clsx(
                              'ml-auto text-lg font-bold',
                              getScoreColor(score)
                            )}>
                              {score.toFixed(1)}점
                            </span>
                          </div>
                          <p className="text-sm text-gray-600 dark:text-gray-400 mb-1">
                            {category.description}
                          </p>
                          <div className="text-xs text-gray-500 dark:text-gray-500">
                            <span className="font-mono">{category.formula}</span>
                            <span className="mx-2">→</span>
                            <span className="font-semibold">가중치 점수: {weightedScore.toFixed(2)}</span>
                          </div>
                        </div>
                      </div>
                    );
                  })
                ) : (
                  <div className="text-center text-gray-500 dark:text-gray-400 py-8">
                    품질 데이터를 불러오는 중...
                  </div>
                )}
              </div>
            </div>

            {/* TRUST+ 10개 항목 상세 */}
            {qualityData && (
              <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6">
                <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
                  TRUST+ 10개 항목 상세 점수
                </h3>
                <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                  {/* Traceability 관련 */}
                  <div className="p-4 rounded-lg bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800">
                    <div className="flex items-center justify-between mb-2">
                      <div className="flex items-center gap-2">
                        <GitCommit className="w-5 h-5 text-blue-500" />
                        <span className="font-semibold text-blue-900 dark:text-blue-100">Traceability</span>
                      </div>
                      <span className={clsx('text-lg font-bold', getScoreColor(qualityData.trust5.traceability))}>
                        {qualityData.trust5.traceability.toFixed(1)}
                      </span>
                    </div>
                    <p className="text-xs text-blue-700 dark:text-blue-300">요구사항-설계-코드 연결 (RTM)</p>
                    {qualityData.trust5.details.has_rtm && (
                      <div className="mt-2 text-xs text-blue-600 dark:text-blue-400">
                        ✓ RTM 엔트리: {qualityData.trust5.details.rtm_entries}개
                      </div>
                    )}
                  </div>

                  <div className="p-4 rounded-lg bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800">
                    <div className="flex items-center justify-between mb-2">
                      <div className="flex items-center gap-2">
                        <TestTube className="w-5 h-5 text-blue-500" />
                        <span className="font-semibold text-blue-900 dark:text-blue-100">Tested</span>
                      </div>
                      <span className={clsx('text-lg font-bold', getScoreColor(qualityData.trust5.tested))}>
                        {qualityData.trust5.tested.toFixed(1)}
                      </span>
                    </div>
                    <p className="text-xs text-blue-700 dark:text-blue-300">인수 조건, 테스트 체크리스트</p>
                    {qualityData.trust5.details.has_acceptance && (
                      <div className="mt-2 text-xs text-blue-600 dark:text-blue-400">
                        ✓ 인수 조건: {qualityData.trust5.details.acceptance_criteria_count}개
                      </div>
                    )}
                  </div>

                  {/* Rapid 관련 */}
                  <div className="p-4 rounded-lg bg-green-50 dark:bg-green-900/20 border border-green-200 dark:border-green-800">
                    <div className="flex items-center justify-between mb-2">
                      <div className="flex items-center gap-2">
                        <svg className="w-5 h-5 text-green-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 10V3L4 14h7v7l9-11h-7z" />
                        </svg>
                        <span className="font-semibold text-green-900 dark:text-green-100">Rapid</span>
                      </div>
                      <span className={clsx('text-lg font-bold', getScoreColor(qualityData.trust5.rapid))}>
                        {qualityData.trust5.rapid.toFixed(1)}
                      </span>
                    </div>
                    <p className="text-xs text-green-700 dark:text-green-300">반복 개발 (Sprint/Phase)</p>
                    {qualityData.trust5.details.has_sprint_plan && (
                      <div className="mt-2 text-xs text-green-600 dark:text-green-400">
                        ✓ Sprint: {qualityData.trust5.details.sprint_count}개
                      </div>
                    )}
                  </div>

                  {/* Readable 관련 */}
                  <div className="p-4 rounded-lg bg-green-50 dark:bg-green-900/20 border border-green-200 dark:border-green-800">
                    <div className="flex items-center justify-between mb-2">
                      <div className="flex items-center gap-2">
                        <BookOpen className="w-5 h-5 text-green-500" />
                        <span className="font-semibold text-green-900 dark:text-green-100">Readable</span>
                      </div>
                      <span className={clsx('text-lg font-bold', getScoreColor(qualityData.trust5.readable))}>
                        {qualityData.trust5.readable.toFixed(1)}
                      </span>
                    </div>
                    <p className="text-xs text-green-700 dark:text-green-300">EARS 형식, 가독성</p>
                    <div className="mt-2 text-xs text-green-600 dark:text-green-400">
                      EARS 준수율: {qualityData.trust5.details.ears_compliance_rate.toFixed(1)}%
                    </div>
                  </div>

                  {/* User-centric 관련 */}
                  <div className="p-4 rounded-lg bg-purple-50 dark:bg-purple-900/20 border border-purple-200 dark:border-purple-800">
                    <div className="flex items-center justify-between mb-2">
                      <div className="flex items-center gap-2">
                        <svg className="w-5 h-5 text-purple-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z" />
                        </svg>
                        <span className="font-semibold text-purple-900 dark:text-purple-100">User-centric</span>
                      </div>
                      <span className={clsx('text-lg font-bold', getScoreColor(qualityData.trust5.user_centric))}>
                        {qualityData.trust5.user_centric.toFixed(1)}
                      </span>
                    </div>
                    <p className="text-xs text-purple-700 dark:text-purple-300">User Story, 피드백</p>
                    {qualityData.trust5.details.user_story_count > 0 && (
                      <div className="mt-2 text-xs text-purple-600 dark:text-purple-400">
                        User Story: {qualityData.trust5.details.user_story_count}개
                      </div>
                    )}
                  </div>

                  {/* Unified 관련 */}
                  <div className="p-4 rounded-lg bg-purple-50 dark:bg-purple-900/20 border border-purple-200 dark:border-purple-800">
                    <div className="flex items-center justify-between mb-2">
                      <div className="flex items-center gap-2">
                        <Layers className="w-5 h-5 text-purple-500" />
                        <span className="font-semibold text-purple-900 dark:text-purple-100">Unified</span>
                      </div>
                      <span className={clsx('text-lg font-bold', getScoreColor(qualityData.trust5.unified))}>
                        {qualityData.trust5.unified.toFixed(1)}
                      </span>
                    </div>
                    <p className="text-xs text-purple-700 dark:text-purple-300">템플릿 준수, 통일성</p>
                    <div className="mt-2 text-xs text-purple-600 dark:text-purple-400">
                      템플릿 준수율: {qualityData.trust5.details.template_compliance_rate.toFixed(0)}%
                    </div>
                  </div>

                  {/* Standard 관련 */}
                  <div className="p-4 rounded-lg bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800">
                    <div className="flex items-center justify-between mb-2">
                      <div className="flex items-center gap-2">
                        <svg className="w-5 h-5 text-red-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" />
                        </svg>
                        <span className="font-semibold text-red-900 dark:text-red-100">Standard</span>
                      </div>
                      <span className={clsx('text-lg font-bold', getScoreColor(qualityData.trust5.standard))}>
                        {qualityData.trust5.standard.toFixed(1)}
                      </span>
                    </div>
                    <p className="text-xs text-red-700 dark:text-red-300">전자정부 프레임워크, NIA 표준</p>
                    {qualityData.trust5.details.has_egovframe && (
                      <div className="mt-2 text-xs text-red-600 dark:text-red-400">
                        ✓ eGovFrame, NIA 준수
                      </div>
                    )}
                  </div>

                  {/* Secured 관련 */}
                  <div className="p-4 rounded-lg bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800">
                    <div className="flex items-center justify-between mb-2">
                      <div className="flex items-center gap-2">
                        <Lock className="w-5 h-5 text-red-500" />
                        <span className="font-semibold text-red-900 dark:text-red-100">Secured</span>
                      </div>
                      <span className={clsx('text-lg font-bold', getScoreColor(qualityData.trust5.secured))}>
                        {qualityData.trust5.secured.toFixed(1)}
                      </span>
                    </div>
                    <p className="text-xs text-red-700 dark:text-red-300">G-SER-* 보안 요구사항</p>
                    <div className="mt-2 text-xs text-red-600 dark:text-red-400">
                      보안 요구사항: {qualityData.trust5.details.security_requirements_count}개
                    </div>
                  </div>

                  {/* Test-driven 관련 */}
                  <div className="p-4 rounded-lg bg-orange-50 dark:bg-orange-900/20 border border-orange-200 dark:border-orange-800">
                    <div className="flex items-center justify-between mb-2">
                      <div className="flex items-center gap-2">
                        <svg className="w-5 h-5 text-orange-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 7h12m0 0l-4-4m4 4l-4 4m0 6H4m0 0l4 4m-4-4l4-4" />
                        </svg>
                        <span className="font-semibold text-orange-900 dark:text-orange-100">Test-driven</span>
                      </div>
                      <span className={clsx('text-lg font-bold', getScoreColor(qualityData.trust5.test_driven))}>
                        {qualityData.trust5.test_driven.toFixed(1)}
                      </span>
                    </div>
                    <p className="text-xs text-orange-700 dark:text-orange-300">TDD, 테스트 주도 개발</p>
                    <div className="mt-2 text-xs text-orange-600 dark:text-orange-400">
                      TDD 언급: {qualityData.trust5.details.tdd_mention_count}회
                    </div>
                  </div>

                  {/* Trackable 관련 */}
                  <div className="p-4 rounded-lg bg-orange-50 dark:bg-orange-900/20 border border-orange-200 dark:border-orange-800">
                    <div className="flex items-center justify-between mb-2">
                      <div className="flex items-center gap-2">
                        <GitCommit className="w-5 h-5 text-orange-500" />
                        <span className="font-semibold text-orange-900 dark:text-orange-100">Trackable</span>
                      </div>
                      <span className={clsx('text-lg font-bold', getScoreColor(qualityData.trust5.trackable))}>
                        {qualityData.trust5.trackable.toFixed(1)}
                      </span>
                    </div>
                    <p className="text-xs text-orange-700 dark:text-orange-300">요구사항 ID, 상태 추적</p>
                    <div className="mt-2 text-xs text-orange-600 dark:text-orange-400">
                      진행률: {qualityData.trust5.details.tasks_with_status}/{qualityData.trust5.details.total_tasks} 태스크
                    </div>
                  </div>
                </div>
              </div>
            )}

            {/* 스펙별 품질 순위 */}
            <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6">
              <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
                스펙별 품질 순위
              </h3>
              <div className="space-y-3">
                {[...specs]
                  .sort((a, b) => (b.quality_score ?? 0) - (a.quality_score ?? 0))
                  .slice(0, 5)
                  .map((spec, index) => (
                    <div key={spec.id} className="flex items-center gap-3">
                      <span className={clsx(
                        'w-8 h-8 rounded-full flex items-center justify-center text-sm font-bold',
                        index === 0 ? 'bg-yellow-100 text-yellow-700' :
                        index === 1 ? 'bg-gray-200 text-gray-700' :
                        index === 2 ? 'bg-orange-100 text-orange-700' :
                        'bg-gray-100 text-gray-500'
                      )}>
                        {index + 1}
                      </span>
                      <div className="flex-1">
                        <div className="font-medium text-gray-900 dark:text-gray-100">
                          {spec.title}
                        </div>
                      </div>
                      <div className="w-32 h-2 bg-gray-200 dark:bg-gray-600 rounded-full overflow-hidden">
                        <div
                          className={clsx(
                            'h-full rounded-full transition-all',
                            (spec.quality_score ?? 0) >= 85 ? 'bg-green-500' :
                            (spec.quality_score ?? 0) >= 70 ? 'bg-yellow-500' :
                            (spec.quality_score ?? 0) >= 50 ? 'bg-orange-500' :
                            'bg-red-500'
                          )}
                          style={{ width: `${spec.quality_score ?? 0}%` }}
                        />
                      </div>
                      <span className={clsx(
                        'text-sm font-bold w-12 text-right',
                        getScoreColor(spec.quality_score ?? 0)
                      )}>
                        {(spec.quality_score ?? 0).toFixed(0)}점
                      </span>
                    </div>
                  ))}
              </div>
            </div>
          </div>
        </div>

        {/* 권장 검증 명령어 */}
        <div className="p-6 bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
          <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
            💡 TRUST+ 품질 향상 가이드
          </h3>
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            <div className="p-4 bg-blue-50 dark:bg-blue-900/20 rounded-lg">
              <div className="flex items-center gap-2 mb-2">
                <GitCommit className="w-5 h-5 text-blue-500" />
                <h4 className="font-medium text-blue-900 dark:text-blue-100">T_map - 추적 매핑</h4>
              </div>
              <p className="text-sm text-blue-700 dark:text-blue-300">
                RTM(추적표) 작성, 요구사항-태스크 연결 명시
              </p>
            </div>
            <div className="p-4 bg-green-50 dark:bg-green-900/20 rounded-lg">
              <div className="flex items-center gap-2 mb-2">
                <BookOpen className="w-5 h-5 text-green-500" />
                <h4 className="font-medium text-green-900 dark:text-green-100">R_syntax - EARS 문법</h4>
              </div>
              <p className="text-sm text-green-700 dark:text-green-300">
                WHEN...THE SYSTEM SHALL... 형식 엄격 준수
              </p>
            </div>
            <div className="p-4 bg-purple-50 dark:bg-purple-900/20 rounded-lg">
              <div className="flex items-center gap-2 mb-2">
                <Layers className="w-5 h-5 text-purple-500" />
                <h4 className="font-medium text-purple-900 dark:text-purple-100">U_std - 표준 템플릿</h4>
              </div>
              <p className="text-sm text-purple-700 dark:text-purple-300">
                3개 필수 파일 (requirements/design/tasks.md)
              </p>
            </div>
            <div className="p-4 bg-red-50 dark:bg-red-900/20 rounded-lg">
              <div className="flex items-center gap-2 mb-2">
                <Lock className="w-5 h-5 text-red-500" />
                <h4 className="font-medium text-red-900 dark:text-red-100">S_sec - 보안 요구사항</h4>
              </div>
              <p className="text-sm text-red-700 dark:text-red-300">
                G-SER-* 보안 요구사항 3개 이상 정의
              </p>
            </div>
            <div className="p-4 bg-orange-50 dark:bg-orange-900/20 rounded-lg">
              <div className="flex items-center gap-2 mb-2">
                <TestTube className="w-5 h-5 text-orange-500" />
                <h4 className="font-medium text-orange-900 dark:text-orange-100">T_cov - 테스트 커버리지</h4>
              </div>
              <p className="text-sm text-orange-700 dark:text-orange-300">
                acceptance.md + 테스트 체크리스트 작성
              </p>
            </div>
            <div className="p-4 bg-gray-50 dark:bg-gray-700/50 rounded-lg">
              <div className="flex items-center gap-2 mb-2">
                <Shield className="w-5 h-5 text-gray-500" />
                <h4 className="font-medium text-gray-900 dark:text-gray-100">CLI 명령어</h4>
              </div>
              <div className="font-mono text-xs text-gray-600 dark:text-gray-400 space-y-1">
                <div>gido spec validate {'{id}'}</div>
                <div>gido quality trust</div>
              </div>
            </div>
          </div>
        </div>
      </div>
      )}

      {/* Tab Content: 코드 품질 */}
      {activeTab === 'code' && (
      <div className="p-6 space-y-6">
        {/* 헤더: 새로고침 버튼 */}
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-xl font-semibold text-gray-900 dark:text-gray-100">코드 품질 분석</h2>
            <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">
              프로젝트 전체의 코드 품질 위반 사항을 분석합니다
            </p>
          </div>
          <button
            onClick={handleStartScan}
            disabled={isScanning}
            className={clsx(
              'flex items-center gap-2 px-4 py-2 rounded-lg text-sm font-medium transition-colors',
              isScanning
                ? 'bg-gray-100 dark:bg-gray-700 text-gray-400 cursor-not-allowed'
                : 'bg-blue-600 dark:bg-blue-500 text-white hover:bg-blue-700 dark:hover:bg-blue-600'
            )}
          >
            <RefreshCw className={clsx('w-4 h-4', isScanning && 'animate-spin')} />
            {isScanning ? (
              <span>
                스캔 중... {scanStatus ? `${Math.round(scanStatus.progress * 100)}%` : ''}
              </span>
            ) : (
              <span>새로고침</span>
            )}
          </button>
        </div>

        {/* TRUST Score 요약 카드 */}
        {analysisLoading ? (
          <div className="flex items-center justify-center h-32">
            <div className="animate-spin rounded-full h-8 w-8 border-t-2 border-b-2 border-blue-500" />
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
              <div className={clsx('text-3xl font-bold', getScoreColor(analysisData.trust_score))}>
                {analysisData.trust_score.toFixed(1)}
              </div>
              <div className={clsx(
                'mt-1 text-sm font-medium',
                analysisData.grade === 'A' ? 'text-green-600 dark:text-green-400' :
                analysisData.grade === 'B' ? 'text-yellow-600 dark:text-yellow-400' :
                analysisData.grade === 'C' ? 'text-orange-600 dark:text-orange-400' :
                'text-red-600 dark:text-red-400'
              )}>
                Grade {analysisData.grade}
              </div>
            </div>

            <div className="p-5 rounded-xl bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700">
              <div className="text-sm text-gray-500 dark:text-gray-400 mb-1">분석 파일</div>
              <div className="text-3xl font-bold text-gray-900 dark:text-gray-100">
                {analysisData.file_count}
              </div>
              <div className="mt-1 text-sm text-gray-500 dark:text-gray-400">개 파일</div>
            </div>

            <div className="p-5 rounded-xl bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700">
              <div className="text-sm text-gray-500 dark:text-gray-400 mb-1">총 위반 사항</div>
              <div className={clsx(
                'text-3xl font-bold',
                analysisData.violation_count === 0 ? 'text-green-600 dark:text-green-400' :
                analysisData.violation_count <= 5 ? 'text-yellow-600 dark:text-yellow-400' :
                'text-red-600 dark:text-red-400'
              )}>
                {analysisData.violation_count}
              </div>
              <div className="mt-1 text-sm text-gray-500 dark:text-gray-400">건</div>
            </div>

            <div className="p-5 rounded-xl bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700">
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
          <div className="p-4 bg-yellow-50 dark:bg-yellow-900/20 rounded-xl border border-yellow-200 dark:border-yellow-800 text-yellow-700 dark:text-yellow-300 text-sm">
            코드 품질 분석 데이터를 불러올 수 없습니다.
          </div>
        )}

        {/* 위반 파일 목록 */}
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700">
          <div className="px-6 py-4 border-b border-gray-200 dark:border-gray-700">
            <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100">
              파일별 위반 목록
            </h3>
          </div>

          {codeLoading ? (
            <div className="flex items-center justify-center h-32">
              <div className="animate-spin rounded-full h-8 w-8 border-t-2 border-b-2 border-blue-500" />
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
            <div className="px-6 py-3 bg-gray-50 dark:bg-gray-800/50 border-t border-gray-200 dark:border-gray-700 text-sm text-gray-500 dark:text-gray-400">
              총 {codeData.total_files}개 파일에서 {codeData.total_violations}건의 위반 발견
            </div>
          )}
        </div>
      </div>
      )}
    </div>
  );
}

// Severity icon helper
function SeverityIcon({ severity }: { severity: string }) {
  switch (severity.toLowerCase()) {
    case 'critical':
      return <span className="inline-flex items-center gap-1 text-red-600 dark:text-red-400"><AlertCircle className="w-4 h-4" /> Critical</span>;
    case 'high':
      return <span className="inline-flex items-center gap-1 text-orange-600 dark:text-orange-400"><AlertTriangle className="w-4 h-4" /> High</span>;
    case 'medium':
      return <span className="inline-flex items-center gap-1 text-yellow-600 dark:text-yellow-400"><AlertTriangle className="w-4 h-4" /> Medium</span>;
    case 'low':
      return <span className="inline-flex items-center gap-1 text-green-600 dark:text-green-400"><Info className="w-4 h-4" /> Low</span>;
    default:
      return <span className="text-gray-500">{severity}</span>;
  }
}

// Expandable file violation row
function FileViolationRow({ file }: { file: CodeFileViolation }) {
  const [expanded, setExpanded] = useState(false);

  return (
    <div>
      <button
        onClick={() => setExpanded(!expanded)}
        className="w-full flex items-center gap-4 px-6 py-3 hover:bg-gray-50 dark:hover:bg-gray-700/50 transition-colors text-left"
      >
        {expanded ? (
          <ChevronDown className="w-4 h-4 text-gray-400 flex-shrink-0" />
        ) : (
          <ChevronRight className="w-4 h-4 text-gray-400 flex-shrink-0" />
        )}
        <div className="flex-1 min-w-0">
          <span className="font-mono text-sm text-gray-900 dark:text-gray-100 truncate block">
            {file.path}
          </span>
        </div>
        <div className="flex items-center gap-3 flex-shrink-0">
          {file.critical_count > 0 && (
            <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-medium bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-300">
              {file.critical_count} critical
            </span>
          )}
          <span className={clsx(
            'inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-medium',
            file.violation_count === 0 ? 'bg-green-100 dark:bg-green-900/30 text-green-700 dark:text-green-300' :
            file.violation_count <= 3 ? 'bg-yellow-100 dark:bg-yellow-900/30 text-yellow-700 dark:text-yellow-300' :
            'bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-300'
          )}>
            {file.violation_count}건
          </span>
        </div>
      </button>

      {expanded && file.violations.length > 0 && (
        <div className="px-6 pb-3 ml-8">
          <table className="w-full text-sm">
            <thead>
              <tr className="text-left text-gray-500 dark:text-gray-400">
                <th className="pb-2 pr-3 font-medium">라인</th>
                <th className="pb-2 pr-3 font-medium">규칙</th>
                <th className="pb-2 pr-3 font-medium">심각도</th>
                <th className="pb-2 font-medium">메시지</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-gray-100 dark:divide-gray-700/50">
              {file.violations.map((v, i) => (
                <tr key={i}>
                  <td className="py-2 pr-3 font-mono text-gray-600 dark:text-gray-400">{v.line}</td>
                  <td className="py-2 pr-3 font-mono text-xs text-gray-500 dark:text-gray-400">{v.rule_id}</td>
                  <td className="py-2 pr-3"><SeverityIcon severity={v.severity} /></td>
                  <td className="py-2 text-gray-700 dark:text-gray-300">{v.message}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}

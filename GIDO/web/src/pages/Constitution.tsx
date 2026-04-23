import { useState, useMemo } from 'react';
import { Header } from '../components/layout/Header';
import { useConstitution } from '../hooks/useConstitution';
import {
  CheckCircle, XCircle, AlertTriangle, Shield, Scale,
  ChevronDown, ChevronRight, Search, Filter,
  Gavel, Eye, Heart, Settings, Users, Zap, Brain,
  Lock, Code2, Lightbulb, GitBranch, PenTool, ShieldCheck, ListChecks, Minimize2, FileText
} from 'lucide-react';
import clsx from 'clsx';
import type { ConstitutionRule } from '../types/constitution';

// 카테고리 아이콘 매핑
const categoryIcons: Record<string, React.ElementType> = {
  'Principal': Users,
  'Hard Constraints': Gavel,
  'Honesty': Eye,
  'Harm Avoidance': Shield,
  'Corrigibility': Settings,
  'Cognitive Autonomy': Brain,
  'GIDO Development': Zap,
  'Helpfulness': Heart,
  'Multi-Agent': Users,
  'Korean AI Law': Scale,
  // GIDO Development 서브카테고리
  'TDD (테스트 우선)': CheckCircle,
  '스펙 준수': FileText,
  '보안': Lock,
  '코드 품질': Code2,
  '사고 언어': Brain,
  '실행 원칙': Lightbulb,
  '변경 관리': GitBranch,
  '협업': Users,
  '스킬 강제': Zap,
  '설계 우선': PenTool,
  '검증': ShieldCheck,
  '체계적 접근': ListChecks,
  '단순화': Minimize2,
  '증거 우선': Eye,
};

// 카테고리 설명
const categoryDescriptions: Record<string, string> = {
  'Principal': '위임자 위계 구조',
  'Hard Constraints': '절대 금지선',
  'Honesty': '정직 원칙',
  'Harm Avoidance': '해악 회피',
  'Corrigibility': '교정 가능성',
  'Cognitive Autonomy': '인식 자율성',
  'GIDO Development': '개발 원칙',
  'Helpfulness': '도움됨 원칙',
  'Multi-Agent': '다중 에이전트 협업',
  'Korean AI Law': '한국 AI 기본법 (2026)',
  // GIDO Development 서브카테고리
  'TDD (테스트 우선)': '테스트 주도 개발',
  '스펙 준수': '스펙 기반 개발',
  '보안': '보안 규칙',
  '코드 품질': '코드 품질 기준',
  '사고 언어': 'AI 사고 언어',
  '실행 원칙': 'Karpathy 실행 원칙',
  '변경 관리': '변경 범위 관리',
  '협업': '다중 에이전트 협업',
  '스킬 강제': '스킬 호출 규칙',
  '설계 우선': '설계 우선 원칙',
  '검증': '완료 전 검증',
  '체계적 접근': '체계적 프로세스',
  '단순화': '단순함 우선',
  '증거 우선': '증거 기반 판단',
};

// 카테고리 순서
const categoryOrder = [
  'Principal',
  'Hard Constraints',
  'Honesty',
  'Harm Avoidance',
  'Corrigibility',
  'Cognitive Autonomy',
  'GIDO Development',
  'Helpfulness',
  'Multi-Agent',
];

// GIDO Development 서브카테고리 (ID prefix → 라벨)
const gidoDevSubcategoryMap: Record<string, string> = {
  'K-TDD': 'TDD (테스트 우선)',
  'K-SPEC': '스펙 준수',
  'K-SEC': '보안',
  'K-QUAL': '코드 품질',
  'K-THINK': '사고 언어',
  'K-KAR': '실행 원칙',
  'K-CHANGE': '변경 관리',
  'K-COLLAB': '협업',
  'K-SKILL': '스킬 강제',
  'K-DESIGN': '설계 우선',
  'K-VERIFY': '검증',
  'K-SYS': '체계적 접근',
  'K-SIMPLE': '단순화',
  'K-EVID': '증거 우선',
};

const gidoDevSubcategoryOrder = [
  'K-TDD', 'K-SPEC', 'K-SEC', 'K-QUAL', 'K-THINK',
  'K-KAR', 'K-CHANGE', 'K-COLLAB', 'K-SKILL', 'K-DESIGN',
  'K-VERIFY', 'K-SYS', 'K-SIMPLE', 'K-EVID',
];

function getGidoDevPrefix(id: string): string | null {
  const match = id.match(/^(K-[A-Z]+)/);
  return match ? match[1] : null;
}

interface CategoryAccordionProps {
  category: string;
  rules: ConstitutionRule[];
  isOpen: boolean;
  onToggle: () => void;
}

function CategoryAccordion({ category, rules, isOpen, onToggle }: CategoryAccordionProps) {
  const Icon = categoryIcons[category] || Shield;
  const description = categoryDescriptions[category] || category;
  const compliantCount = rules.filter(r => r.compliant).length;
  const criticalCount = rules.filter(r => r.severity === 'critical' || r.severity === 'absolute').length;

  return (
    <div className="overflow-hidden rounded-xl border border-gray-200 bg-white shadow-sm dark:border-gray-700 dark:bg-gray-800">
      <button
        aria-label="섹션 펼치기/접기"
        onClick={onToggle}
        className={clsx(
          'w-full px-5 py-4 text-left transition-colors',
          'hover:bg-gray-50 dark:hover:bg-gray-700/40',
          isOpen && 'bg-gray-50 dark:bg-gray-700/20'
        )}
      >
        <div className="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
          <div className="flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-blue-100 text-blue-600 dark:bg-blue-900/30 dark:text-blue-400">
              <Icon className="w-5 h-5" />
            </div>
            <div>
              <h3 className="font-semibold text-gray-900 dark:text-gray-100">
                {category}
              </h3>
              <p className="text-sm text-gray-500 dark:text-gray-400">
                {description}
              </p>
            </div>
          </div>

          <div className="flex items-center justify-between gap-3 lg:justify-end">
            <div className="flex flex-wrap items-center gap-2 text-sm">
              <span className="rounded-full bg-gray-100 px-2.5 py-1 text-gray-600 dark:bg-gray-700 dark:text-gray-300">
                {rules.length}개
              </span>
              {criticalCount > 0 && (
                <span className="rounded-full bg-gray-100 px-2.5 py-1 text-gray-600 dark:bg-gray-700 dark:text-gray-300">
                  critical {criticalCount}
                </span>
              )}
            </div>
            {isOpen ? (
              <ChevronDown className="w-5 h-5 text-gray-400" />
            ) : (
              <ChevronRight className="w-5 h-5 text-gray-400" />
            )}
          </div>
        </div>
      </button>

      {isOpen && (
        <div className="border-t border-gray-200 bg-white dark:border-gray-700 dark:bg-gray-800">
          {rules.map((rule, index) => (
            <div
              key={rule.id}
              className={clsx(
                'flex items-start gap-3 px-5 py-4 text-sm transition-colors',
                index !== 0 && 'border-t border-gray-100 dark:border-gray-700/70',
                'hover:bg-gray-50 dark:hover:bg-gray-700/10'
              )}
            >
              <div className="mt-1 h-5 w-5 shrink-0 flex items-center justify-center">
                <div className={clsx(
                  'w-2 h-2 rounded-full',
                  (rule.severity === 'critical' || rule.severity === 'absolute') ? 'bg-red-400' :
                  rule.severity === 'high' ? 'bg-orange-400' :
                  rule.severity === 'medium' ? 'bg-yellow-400' : 'bg-gray-400'
                )} />
              </div>
              <div className="min-w-0 flex-1">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="font-mono font-medium text-gray-900 dark:text-gray-100">
                    {rule.id}
                  </span>
                  <span className={clsx(
                    'rounded px-1.5 py-0.5 text-xs',
                    (rule.severity === 'critical' || rule.severity === 'absolute') && 'bg-red-100 text-red-700 dark:bg-red-900/50 dark:text-red-400',
                    rule.severity === 'high' && 'bg-orange-100 text-orange-700 dark:bg-orange-900/50 dark:text-orange-400',
                    rule.severity === 'medium' && 'bg-yellow-100 text-yellow-700 dark:bg-yellow-900/50 dark:text-yellow-400',
                    rule.severity === 'low' && 'bg-gray-100 text-gray-700 dark:bg-gray-700/50 dark:text-gray-300'
                  )}>
                    {rule.severity}
                  </span>
                </div>
                <p className="mt-1 leading-relaxed text-gray-600 dark:text-gray-400">
                  {rule.description}
                </p>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

export function Constitution() {
  const { data, isLoading, error } = useConstitution();
  const [activeTab, setActiveTab] = useState<'gido' | 'ailaw'>('gido');
  const [openCategories, setOpenCategories] = useState<Set<string>>(new Set(['GIDO Development']));
  const [searchQuery, setSearchQuery] = useState('');
  const [severityFilter, setSeverityFilter] = useState<string>('all');

  // 규칙을 GIDO 헌법과 AI 기본법으로 분리
  const gidoRules = useMemo(() => {
    if (!data?.rules) return [];
    return data.rules.filter(r => r.category !== 'Korean AI Law');
  }, [data]);

  const aiLawRules = useMemo(() => {
    if (!data?.rules) return [];
    return data.rules.filter(r => r.category === 'Korean AI Law');
  }, [data]);

  // 카테고리별 그룹화
  const groupedGidoRules = useMemo(() => {
    const groups: Record<string, ConstitutionRule[]> = {};

    let filtered = gidoRules;

    // 검색 필터
    if (searchQuery) {
      const query = searchQuery.toLowerCase();
      filtered = filtered.filter(r =>
        r.id.toLowerCase().includes(query) ||
        r.description.toLowerCase().includes(query)
      );
    }

    // 심각도 필터
    if (severityFilter !== 'all') {
      filtered = filtered.filter(r => r.severity === severityFilter);
    }

    for (const rule of filtered) {
      if (!groups[rule.category]) {
        groups[rule.category] = [];
      }
      groups[rule.category].push(rule);
    }

    return groups;
  }, [gidoRules, searchQuery, severityFilter]);

  // AI 기본법 서브카테고리
  const aiLawSubcategories = useMemo(() => {
    let filtered = aiLawRules;

    if (searchQuery) {
      const query = searchQuery.toLowerCase();
      filtered = filtered.filter(r =>
        r.id.toLowerCase().includes(query) ||
        r.description.toLowerCase().includes(query)
      );
    }

    if (severityFilter !== 'all') {
      filtered = filtered.filter(r => r.severity === severityFilter);
    }

    // ID prefix로 서브카테고리 분류
    const groups: Record<string, ConstitutionRule[]> = {
      '고영향 AI 관리': [],
      '투명성 확보': [],
      '신뢰성 강화': [],
      '인간 중심 윤리': [],
      '딥페이크/합성': [],
      '개인정보 보호': [],
      '실무자 가이드': [],
      '크리에이터 가이드': [],
    };

    for (const rule of filtered) {
      const id = rule.id;
      if (id.includes('K-LAW_001') || id.includes('K-LAW_002') || id.includes('K-LAW_003')) {
        groups['고영향 AI 관리'].push(rule);
      } else if (id.includes('K-LAW_004') || id.includes('K-LAW_005') || id.includes('K-LAW_006')) {
        groups['투명성 확보'].push(rule);
      } else if (id.includes('K-LAW_007') || id.includes('K-LAW_008') || id.includes('K-LAW_009')) {
        groups['신뢰성 강화'].push(rule);
      } else if (id >= 'K-LAW_010' && id <= 'K-LAW_019') {
        groups['인간 중심 윤리'].push(rule);
      } else if (id >= 'K-LAW_020' && id <= 'K-LAW_023') {
        groups['딥페이크/합성'].push(rule);
      } else if (id >= 'K-LAW_024' && id <= 'K-LAW_030') {
        groups['개인정보 보호'].push(rule);
      } else if (id >= 'K-LAW_031' && id <= 'K-LAW_035') {
        groups['실무자 가이드'].push(rule);
      } else if (id >= 'K-LAW_036') {
        groups['크리에이터 가이드'].push(rule);
      }
    }

    return Object.entries(groups).filter(([, rules]) => rules.length > 0);
  }, [aiLawRules, searchQuery, severityFilter]);

  const toggleCategory = (category: string) => {
    setOpenCategories(prev => {
      const next = new Set(prev);
      if (next.has(category)) {
        next.delete(category);
      } else {
        next.add(category);
      }
      return next;
    });
  };

  const expandAll = () => {
    if (activeTab === 'gido') {
      const keys = new Set<string>();
      for (const category of categoryOrder) {
        if (category === 'GIDO Development') {
          for (const prefix of gidoDevSubcategoryOrder) {
            keys.add(prefix);
          }
        } else {
          const rules = groupedGidoRules[category];
          if (rules && rules.length > 0) {
            keys.add(category);
          }
        }
      }
      setOpenCategories(keys);
    } else {
      setOpenCategories(new Set(aiLawSubcategories.map(([cat]) => cat)));
    }
  };

  const collapseAll = () => {
    setOpenCategories(new Set());
  };

  if (isLoading) {
    return (
      <div className="h-full">
        <Header title="헌법 준수" />
        <div className="flex items-center justify-center h-96">
          <div className="animate-spin rounded-full h-12 w-12 border-t-2 border-b-2 border-blue-500" />
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className="h-full">
        <Header title="헌법 준수" />
        <div className="flex items-center justify-center h-96">
          헌법 상태를 불러올 수 없습니다
        </div>
      </div>
    );
  }

  const currentRules = activeTab === 'gido' ? gidoRules : aiLawRules;
  const currentCompliant = currentRules.filter(r => r.compliant).length;

  return (
    <div className="h-full flex flex-col">
      <Header title="헌법 준수" />

      <div className="flex-1 overflow-hidden flex flex-col">
        {/* 상단 요약 - 고정 */}
        <div className="shrink-0 p-6 pb-0">
          <div className="rounded-xl border border-gray-200 bg-white p-6 shadow-sm dark:border-gray-700 dark:bg-gray-800">
            <div className="flex-1 grid grid-cols-2 lg:grid-cols-3 gap-4">
                <div className="rounded-xl border border-gray-200 bg-gray-50 p-4 dark:border-gray-700 dark:bg-gray-900/40">
                  <p className="text-sm text-gray-500 dark:text-gray-400">총 규칙</p>
                  <p className="mt-2 text-2xl font-bold text-gray-900 dark:text-gray-100">
                    {data.status.total_rules}
                  </p>
                </div>
                <div className="rounded-xl border border-blue-200 bg-blue-50 p-4 dark:border-blue-900/50 dark:bg-blue-950/30">
                  <p className="text-sm text-blue-600 dark:text-blue-400">GIDO 헌법</p>
                  <p className="mt-2 text-2xl font-bold text-gray-900 dark:text-gray-100">
                    {gidoRules.length}
                  </p>
                </div>
                <div className="rounded-xl border border-purple-200 bg-purple-50 p-4 dark:border-purple-900/50 dark:bg-purple-950/30">
                  <p className="text-sm text-purple-600 dark:text-purple-400">AI 기본법</p>
                  <p className="mt-2 text-2xl font-bold text-gray-900 dark:text-gray-100">
                    {aiLawRules.length}
                  </p>
                </div>
              </div>
          </div>
        </div>

        {/* 탭 & 필터 - 고정 */}
        <div className="shrink-0 px-6 pt-4">
          <div className="rounded-xl border border-gray-200 bg-white p-4 shadow-sm dark:border-gray-700 dark:bg-gray-800">
            <div className="mb-4 flex flex-col gap-4 lg:flex-row lg:items-center">
              <div className="inline-flex w-full flex-wrap items-center gap-2 rounded-xl bg-gray-100 p-1 dark:bg-gray-900 lg:w-auto">
                <button aria-label="GIDO 규칙 탭"
                  onClick={() => setActiveTab('gido')}
                  className={clsx(
                    'flex items-center gap-2 rounded-lg px-4 py-2 text-sm font-medium transition-colors',
                    activeTab === 'gido'
                      ? 'bg-white text-gray-900 shadow-sm dark:bg-gray-700 dark:text-gray-100'
                      : 'text-gray-600 hover:text-gray-900 dark:text-gray-400 dark:hover:text-gray-200'
                  )}
                >
                  <Shield className="w-4 h-4" />
                  GIDO 헌법
                  <span className="rounded-full bg-gray-200 px-2 py-0.5 text-xs text-gray-700 dark:bg-gray-600 dark:text-gray-200">
                    {gidoRules.length}
                  </span>
                </button>
                <button aria-label="AI 기본법 탭"
                  onClick={() => setActiveTab('ailaw')}
                  className={clsx(
                    'flex items-center gap-2 rounded-lg px-4 py-2 text-sm font-medium transition-colors',
                    activeTab === 'ailaw'
                      ? 'bg-white text-gray-900 shadow-sm dark:bg-gray-700 dark:text-gray-100'
                      : 'text-gray-600 hover:text-gray-900 dark:text-gray-400 dark:hover:text-gray-200'
                  )}
                >
                  <Scale className="w-4 h-4" />
                  한국 AI 기본법
                  <span className="rounded-full bg-gray-200 px-2 py-0.5 text-xs text-gray-700 dark:bg-gray-600 dark:text-gray-200">
                    {aiLawRules.length}
                  </span>
                </button>
              </div>

              <div className="flex-1" />

              <div className="flex items-center gap-2">
                <button
                  onClick={expandAll}
                  className="rounded-lg px-3 py-1.5 text-sm text-gray-600 transition-colors hover:bg-gray-100 hover:text-gray-900 dark:text-gray-400 dark:hover:bg-gray-700 dark:hover:text-gray-200 focus-visible:ring-2 focus-visible:ring-offset-1"
                  aria-label="button">
                  모두 펼치기
                </button>
                <button
                  onClick={collapseAll}
                  className="rounded-lg px-3 py-1.5 text-sm text-gray-600 transition-colors hover:bg-gray-100 hover:text-gray-900 dark:text-gray-400 dark:hover:bg-gray-700 dark:hover:text-gray-200 focus-visible:ring-2 focus-visible:ring-offset-1"
                  aria-label="button">
                  모두 접기
                </button>
              </div>
            </div>

            <div className="flex flex-col gap-4 lg:flex-row lg:items-center">
              <div className="relative flex-1 max-w-md">
                <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-gray-400" />
                <input
                  type="text"
                  placeholder="규칙 검색..."
                  value={searchQuery}
                  onChange={(e) => setSearchQuery(e.target.value)}
                  className="w-full rounded-lg border border-gray-200 bg-white py-2 pl-10 pr-3 text-sm text-gray-900 outline-none transition focus:border-blue-400 dark:border-gray-700 dark:bg-gray-900 dark:text-gray-100"
                />
              </div>
              <div className="flex items-center gap-2">
                <Filter className="w-4 h-4 text-gray-400" />
                <select
                  value={severityFilter}
                  onChange={(e) => setSeverityFilter(e.target.value)}
                  className="rounded-lg border border-gray-200 bg-white px-3 py-2 text-sm text-gray-900 outline-none transition focus:border-blue-400 dark:border-gray-700 dark:bg-gray-900 dark:text-gray-100"
                >
                  <option value="all">모든 심각도</option>
                  <option value="absolute">Absolute</option>
                  <option value="critical">Critical</option>
                  <option value="high">High</option>
                  <option value="medium">Medium</option>
                  <option value="low">Low</option>
                </select>
              </div>
              <div className="text-sm text-gray-500 dark:text-gray-400">
                {currentRules.length}개 규칙
              </div>
            </div>
          </div>
        </div>

        {/* 규칙 목록 - 스크롤 영역 */}
        <div className="flex-1 overflow-y-auto p-6 pt-4">
          <div className="space-y-3">
            {activeTab === 'gido' ? (
              // GIDO 헌법 — 카테고리별 + GIDO Development 서브카테고리 분류
              categoryOrder.flatMap((category) => {
                const rules = groupedGidoRules[category];
                if (!rules || rules.length === 0) return [];

                // GIDO Development → ID prefix 기반 서브카테고리 분류
                if (category === 'GIDO Development') {
                  const prefixGroups: Record<string, ConstitutionRule[]> = {};
                  const unmatched: ConstitutionRule[] = [];

                  for (const rule of rules) {
                    const prefix = getGidoDevPrefix(rule.id);
                    if (prefix && gidoDevSubcategoryMap[prefix]) {
                      if (!prefixGroups[prefix]) prefixGroups[prefix] = [];
                      prefixGroups[prefix].push(rule);
                    } else {
                      unmatched.push(rule);
                    }
                  }

                  const elements = gidoDevSubcategoryOrder
                    .filter(prefix => prefixGroups[prefix])
                    .map(prefix => (
                      <CategoryAccordion
                        key={prefix}
                        category={gidoDevSubcategoryMap[prefix]}
                        rules={prefixGroups[prefix]}
                        isOpen={openCategories.has(prefix)}
                        onToggle={() => toggleCategory(prefix)}
                      />
                    ));

                  if (unmatched.length > 0) {
                    elements.push(
                      <CategoryAccordion
                        key="gido-dev-other"
                        category="GIDO Development"
                        rules={unmatched}
                        isOpen={openCategories.has('gido-dev-other')}
                        onToggle={() => toggleCategory('gido-dev-other')}
                      />
                    );
                  }

                  return elements;
                }

                return [
                  <CategoryAccordion
                    key={category}
                    category={category}
                    rules={rules}
                    isOpen={openCategories.has(category)}
                    onToggle={() => toggleCategory(category)}
                  />
                ];
              })
            ) : (
              // AI 기본법 서브카테고리
              aiLawSubcategories.map(([subcategory, rules]) => (
                <CategoryAccordion
                  key={subcategory}
                  category={subcategory}
                  rules={rules}
                  isOpen={openCategories.has(subcategory)}
                  onToggle={() => toggleCategory(subcategory)}
                />
              ))
            )}

            {/* 결과 없음 */}
            {((activeTab === 'gido' && Object.keys(groupedGidoRules).length === 0) ||
              (activeTab === 'ailaw' && aiLawSubcategories.length === 0)) && (
              <div className="text-center py-12 text-gray-500 dark:text-gray-400">
                <AlertTriangle className="w-12 h-12 mx-auto mb-3 opacity-50" />
                <p>검색 결과가 없습니다</p>
              </div>
            )}
          </div>
        </div>

      </div>
    </div>
  );
}

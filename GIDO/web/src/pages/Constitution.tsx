import { useState, useMemo } from 'react';
import { Header } from '../components/layout/Header';
import { ComplianceGauge } from '../components/constitution/ComplianceGauge';
import { ViolationList } from '../components/constitution/ViolationList';
import { useConstitution } from '../hooks/useConstitution';
import {
  CheckCircle, XCircle, AlertTriangle, Shield, Scale,
  ChevronDown, ChevronRight, Search, Filter,
  Gavel, Eye, Heart, Settings, Users, Zap, Brain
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
    <div className="border border-gray-200 dark:border-gray-700 rounded-lg overflow-hidden">
      {/* 헤더 */}
      <button
        onClick={onToggle}
        className={clsx(
          'w-full flex items-center justify-between p-4 text-left transition-colors',
          'hover:bg-gray-50 dark:hover:bg-gray-700/50',
          isOpen && 'bg-gray-50 dark:bg-gray-700/30'
        )}
      >
        <div className="flex items-center gap-3">
          <div className={clsx(
            'w-10 h-10 rounded-lg flex items-center justify-center',
            compliantCount === rules.length
              ? 'bg-green-100 dark:bg-green-900/30 text-green-600 dark:text-green-400'
              : 'bg-amber-100 dark:bg-amber-900/30 text-amber-600 dark:text-amber-400'
          )}>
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
        <div className="flex items-center gap-4">
          <div className="flex items-center gap-2 text-sm">
            <span className="px-2 py-1 rounded-full bg-gray-100 dark:bg-gray-700 text-gray-600 dark:text-gray-300">
              {rules.length}개
            </span>
            {criticalCount > 0 && (
              <span className="px-2 py-1 rounded-full bg-red-100 dark:bg-red-900/30 text-red-600 dark:text-red-400">
                critical {criticalCount}
              </span>
            )}
            <span className={clsx(
              'px-2 py-1 rounded-full',
              compliantCount === rules.length
                ? 'bg-green-100 dark:bg-green-900/30 text-green-600 dark:text-green-400'
                : 'bg-amber-100 dark:bg-amber-900/30 text-amber-600 dark:text-amber-400'
            )}>
              {compliantCount}/{rules.length} 준수
            </span>
          </div>
          {isOpen ? (
            <ChevronDown className="w-5 h-5 text-gray-400" />
          ) : (
            <ChevronRight className="w-5 h-5 text-gray-400" />
          )}
        </div>
      </button>

      {/* 규칙 목록 */}
      {isOpen && (
        <div className="border-t border-gray-200 dark:border-gray-700 divide-y divide-gray-100 dark:divide-gray-700/50">
          {rules.map((rule) => (
            <div
              key={rule.id}
              className={clsx(
                'flex items-start gap-3 p-4 text-sm',
                'hover:bg-gray-50/50 dark:hover:bg-gray-700/20 transition-colors'
              )}
            >
              {rule.compliant ? (
                <CheckCircle className="w-5 h-5 text-green-500 shrink-0 mt-0.5" />
              ) : (
                <XCircle className="w-5 h-5 text-red-500 shrink-0 mt-0.5" />
              )}
              <div className="flex-1 min-w-0">
                <div className="flex items-center gap-2 flex-wrap">
                  <span className="font-mono font-medium text-gray-900 dark:text-gray-100">
                    {rule.id}
                  </span>
                  <span className={clsx(
                    'text-xs px-1.5 py-0.5 rounded',
                    (rule.severity === 'critical' || rule.severity === 'absolute') && 'bg-red-100 text-red-700 dark:bg-red-900/50 dark:text-red-300',
                    rule.severity === 'high' && 'bg-orange-100 text-orange-700 dark:bg-orange-900/50 dark:text-orange-300',
                    rule.severity === 'medium' && 'bg-yellow-100 text-yellow-700 dark:bg-yellow-900/50 dark:text-yellow-300',
                    rule.severity === 'low' && 'bg-blue-100 text-blue-700 dark:bg-blue-900/50 dark:text-blue-300'
                  )}>
                    {rule.severity}
                  </span>
                </div>
                <p className="text-gray-600 dark:text-gray-400 mt-1 leading-relaxed">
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
  const { gidoRules, aiLawRules } = useMemo(() => {
    if (!data?.rules) return { gidoRules: [], aiLawRules: [] };

    const gido = data.rules.filter(r => r.category !== 'Korean AI Law');
    const aiLaw = data.rules.filter(r => r.category === 'Korean AI Law');

    return { gidoRules: gido, aiLawRules: aiLaw };
  }, [data?.rules]);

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
      setOpenCategories(new Set(Object.keys(groupedGidoRules)));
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
        <div className="flex items-center justify-center h-96 text-red-500">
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
          <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6">
            <div className="flex flex-col lg:flex-row items-center gap-6">
              <ComplianceGauge rate={data.status.rate} size="lg" />
              <div className="flex-1 grid grid-cols-2 lg:grid-cols-4 gap-4">
                <div className="p-4 bg-gray-50 dark:bg-gray-700/50 rounded-lg text-center">
                  <p className="text-sm text-gray-500 dark:text-gray-400">총 규칙</p>
                  <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
                    {data.status.total_rules}
                  </p>
                </div>
                <div className="p-4 bg-green-50 dark:bg-green-900/20 rounded-lg text-center">
                  <p className="text-sm text-green-600 dark:text-green-400">준수</p>
                  <p className="text-2xl font-bold text-green-700 dark:text-green-300">
                    {data.status.compliant_rules}
                  </p>
                </div>
                <div className="p-4 bg-blue-50 dark:bg-blue-900/20 rounded-lg text-center">
                  <p className="text-sm text-blue-600 dark:text-blue-400">GIDO 헌법</p>
                  <p className="text-2xl font-bold text-blue-700 dark:text-blue-300">
                    {gidoRules.length}
                  </p>
                </div>
                <div className="p-4 bg-purple-50 dark:bg-purple-900/20 rounded-lg text-center">
                  <p className="text-sm text-purple-600 dark:text-purple-400">AI 기본법</p>
                  <p className="text-2xl font-bold text-purple-700 dark:text-purple-300">
                    {aiLawRules.length}
                  </p>
                </div>
              </div>
            </div>
          </div>
        </div>

        {/* 탭 & 필터 - 고정 */}
        <div className="shrink-0 px-6 pt-4">
          <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-4">
            {/* 탭 */}
            <div className="flex items-center gap-4 mb-4">
              <div className="flex bg-gray-100 dark:bg-gray-700 rounded-lg p-1">
                <button
                  onClick={() => setActiveTab('gido')}
                  className={clsx(
                    'flex items-center gap-2 px-4 py-2 rounded-md text-sm font-medium transition-colors',
                    activeTab === 'gido'
                      ? 'bg-white dark:bg-gray-600 text-gray-900 dark:text-gray-100 shadow-sm'
                      : 'text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-200'
                  )}
                >
                  <Shield className="w-4 h-4" />
                  GIDO 헌법
                  <span className="ml-1 px-1.5 py-0.5 text-xs rounded bg-blue-100 dark:bg-blue-900/50 text-blue-700 dark:text-blue-300">
                    {gidoRules.length}
                  </span>
                </button>
                <button
                  onClick={() => setActiveTab('ailaw')}
                  className={clsx(
                    'flex items-center gap-2 px-4 py-2 rounded-md text-sm font-medium transition-colors',
                    activeTab === 'ailaw'
                      ? 'bg-white dark:bg-gray-600 text-gray-900 dark:text-gray-100 shadow-sm'
                      : 'text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-200'
                  )}
                >
                  <Scale className="w-4 h-4" />
                  한국 AI 기본법
                  <span className="ml-1 px-1.5 py-0.5 text-xs rounded bg-purple-100 dark:bg-purple-900/50 text-purple-700 dark:text-purple-300">
                    {aiLawRules.length}
                  </span>
                </button>
              </div>

              <div className="flex-1" />

              {/* 펼침/접기 버튼 */}
              <div className="flex items-center gap-2">
                <button
                  onClick={expandAll}
                  className="px-3 py-1.5 text-sm text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-200 hover:bg-gray-100 dark:hover:bg-gray-700 rounded transition-colors"
                >
                  모두 펼치기
                </button>
                <button
                  onClick={collapseAll}
                  className="px-3 py-1.5 text-sm text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-200 hover:bg-gray-100 dark:hover:bg-gray-700 rounded transition-colors"
                >
                  모두 접기
                </button>
              </div>
            </div>

            {/* 필터 */}
            <div className="flex items-center gap-4">
              <div className="relative flex-1 max-w-md">
                <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-gray-400" />
                <input
                  type="text"
                  placeholder="규칙 검색..."
                  value={searchQuery}
                  onChange={(e) => setSearchQuery(e.target.value)}
                  className="w-full pl-10 pr-4 py-2 text-sm border border-gray-200 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-blue-500"
                />
              </div>
              <div className="flex items-center gap-2">
                <Filter className="w-4 h-4 text-gray-400" />
                <select
                  value={severityFilter}
                  onChange={(e) => setSeverityFilter(e.target.value)}
                  className="px-3 py-2 text-sm border border-gray-200 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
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
                {currentCompliant}/{currentRules.length} 준수
              </div>
            </div>
          </div>
        </div>

        {/* 규칙 목록 - 스크롤 영역 */}
        <div className="flex-1 overflow-y-auto p-6 pt-4">
          <div className="space-y-3">
            {activeTab === 'gido' ? (
              // GIDO 헌법 카테고리
              categoryOrder.map((category) => {
                const rules = groupedGidoRules[category];
                if (!rules || rules.length === 0) return null;

                return (
                  <CategoryAccordion
                    key={category}
                    category={category}
                    rules={rules}
                    isOpen={openCategories.has(category)}
                    onToggle={() => toggleCategory(category)}
                  />
                );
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

        {/* 위반 목록 */}
        {data.violations && data.violations.length > 0 && (
          <div className="shrink-0 px-6 pb-6">
            <div className="bg-red-50 dark:bg-red-900/20 rounded-xl border border-red-200 dark:border-red-800 p-6">
              <h2 className="text-xl font-semibold text-red-700 dark:text-red-300 mb-4 flex items-center gap-2">
                <XCircle className="w-5 h-5" />
                위반 목록
              </h2>
              <ViolationList violations={data.violations} />
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

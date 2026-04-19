import { useState } from 'react';
import { AlertCircle, AlertTriangle, Info, ChevronDown, ChevronRight, TestTube, BookOpen, Layers, Lock, GitCommit } from 'lucide-react';
import clsx from 'clsx';
import type { CodeFileViolation } from '../../api/quality';

// TRUST+ 5개 카테고리 (가중치 0.2)
// eslint-disable-next-line react-refresh/only-export-components
export const TRUST10_CATEGORIES = [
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
    bgColor: '',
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
    bgColor: '',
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
    bgColor: '',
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
    bgColor: '',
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
    bgColor: '',
  },
];


export type QualityData = {
  overall_score: number;
  trust10: {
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

export function SeverityIcon({ severity }: { severity: string }) {
  switch (severity.toLowerCase()) {
    case 'critical':
      return <span className="inline-flex items-center gap-1 text-red-700 dark:text-red-400"><AlertCircle className="w-4 h-4" /> Critical</span>;
    case 'high':
      return <span className="inline-flex items-center gap-1 text-orange-700 dark:text-orange-400"><AlertTriangle className="w-4 h-4" /> High</span>;
    case 'medium':
      return <span className="inline-flex items-center gap-1 text-yellow-700 dark:text-yellow-400"><AlertTriangle className="w-4 h-4" /> Medium</span>;
    case 'low':
      return <span className="inline-flex items-center gap-1 text-blue-700 dark:text-blue-400"><Info className="w-4 h-4" /> Low</span>;
    default:
      return <span className="text-gray-500">{severity}</span>;
  }
}

export function FileViolationRow({ file }: { file: CodeFileViolation }) {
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
            <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-medium bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-400">
              {file.critical_count} critical
            </span>
          )}
          <span className={clsx(
            'inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-medium',
            file.violation_count === 0 ? 'bg-green-100 dark:bg-green-900/30 text-green-700 dark:text-green-400' :
            file.violation_count <= 3 ? 'bg-yellow-100 dark:bg-yellow-900/30 text-yellow-700 dark:text-yellow-400' :
            'bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-400'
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

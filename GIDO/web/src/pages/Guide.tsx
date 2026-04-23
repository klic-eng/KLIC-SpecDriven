import { useState } from 'react';
import { Header } from '../components/layout/Header';
import clsx from 'clsx';
import {
  Rocket, FileText, Terminal, Tag, Layers, Shield, Brain,
  Share2, FlaskConical, Scale, ChevronDown, ChevronRight,
  CheckCircle, XCircle, AlertTriangle, Zap, Users,
  Gavel, Lock, GitBranch,
  Boxes, Puzzle, GitCompare
} from 'lucide-react';

// ─── 탭 정의 ────────────────────────────────────────────
const tabs = [
  { id: 'start', label: '시작하기', icon: Rocket },
  { id: 'spec', label: '스펙 작성법', icon: FileText },
  { id: 'cli', label: 'CLI 명령어', icon: Terminal },
  { id: 'ids', label: '요구사항 ID', icon: Tag },
  { id: 'tiers', label: '티어 시스템', icon: Layers },
  { id: 'trust', label: 'TRUST+ 품질', icon: Shield },
  { id: 'skills', label: '스킬', icon: Puzzle },
  { id: 'harness', label: 'Harness', icon: GitBranch },
  { id: 'fde', label: 'FDE', icon: Boxes },
  { id: 'muse', label: 'MUSE', icon: Brain },
  { id: 'copula', label: 'Copula', icon: Share2 },
  { id: 'sponte', label: 'Sponte', icon: FlaskConical },
  { id: 'constitution', label: '헌법 준수', icon: Gavel },
  { id: 'ailaw', label: 'AI 기본법', icon: Scale },
  { id: 'compare', label: '비교 분석', icon: GitCompare },
] as const;

type TabId = typeof tabs[number]['id'];

// ─── 유틸 ───────────────────────────────────────────────
function CodeBlock({ children, lang = '' }: { children: string; lang?: string }) {
  return (
    <pre className="rounded-lg bg-gray-900 dark:bg-gray-950 p-4 overflow-x-auto text-sm leading-relaxed">
      <code className="text-gray-100">
        {lang && <span className="text-gray-500 select-none mr-3">{lang}</span>}
        {children}
      </code>
    </pre>
  );
}

function Section({ title, icon: Icon, children }: { title: string; icon: React.ElementType; children: React.ReactNode }) {
  return (
    <section className="mb-10">
      <h3 className="flex items-center gap-2 text-lg font-semibold text-gray-900 dark:text-gray-100 mb-4">
        <Icon className="w-5 h-5 text-blue-500" />
        {title}
      </h3>
      {children}
    </section>
  );
}

function Accordion({ title, children }: { title: string; children: React.ReactNode }) {
  const [open, setOpen] = useState(false);
  return (
    <div className="rounded-xl border border-gray-200 dark:border-gray-700 overflow-hidden mb-3">
      <button
        onClick={() => setOpen(!open)}
        className={clsx(
          'w-full px-5 py-4 text-left flex items-center justify-between transition-colors',
          'hover:bg-gray-50 dark:hover:bg-gray-700/40',
          open && 'bg-gray-50 dark:bg-gray-700/20'
        )}
      >
        <span className="font-medium text-gray-900 dark:text-gray-100 text-sm">{title}</span>
        {open ? <ChevronDown className="w-4 h-4 text-gray-400" /> : <ChevronRight className="w-4 h-4 text-gray-400" />}
      </button>
      {open && <div className="border-t border-gray-200 dark:border-gray-700 px-5 py-4 text-sm text-gray-600 dark:text-gray-400 leading-relaxed">{children}</div>}
    </div>
  );
}

function Badge({ text, color }: { text: string; color: string }) {
  const colors: Record<string, string> = {
    green: 'bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400',
    blue: 'bg-blue-100 text-blue-700 dark:bg-blue-900/30 dark:text-blue-400',
    yellow: 'bg-yellow-100 text-yellow-700 dark:bg-yellow-900/30 dark:text-yellow-400',
    red: 'bg-red-100 text-red-700 dark:bg-red-900/30 dark:text-red-400',
    purple: 'bg-purple-100 text-purple-700 dark:bg-purple-900/30 dark:text-purple-400',
    gray: 'bg-gray-100 text-gray-700 dark:bg-gray-700 dark:text-gray-300',
  };
  return <span className={clsx('rounded-full px-2 py-0.5 text-xs font-medium', colors[color] || colors.gray)}>{text}</span>;
}

function RuleRow({ id, desc, severity }: { id: string; desc: string; severity: string }) {
  const sevColors: Record<string, string> = {
    CRITICAL: 'red', ABSOLUTE: 'red', HIGH: 'yellow', MEDIUM: 'blue', LOW: 'gray',
  };
  return (
    <div className="flex items-start gap-3 py-2 border-b border-gray-100 dark:border-gray-700/50 last:border-0">
      <code className="shrink-0 text-xs font-mono text-gray-700 dark:text-gray-300 bg-gray-100 dark:bg-gray-800 px-1.5 py-0.5 rounded min-w-[100px]">{id}</code>
      <span className="flex-1 text-sm text-gray-600 dark:text-gray-400">{desc}</span>
      <Badge text={severity} color={sevColors[severity] || 'gray'} />
    </div>
  );
}

// ─── 탭별 콘텐츠 ─────────────────────────────────────────

function StartTab() {
  return (
    <div>
      <Section title="GIDO란?" icon={Rocket}>
        <p className="text-gray-600 dark:text-gray-400 mb-4">
          <strong>GIDO (Get It Done with Order)</strong>는 스펙 주도 개발(Spec-Driven Development)을 지원하는 Rust 기반 CLI 도구입니다.
          EARS (Easy Approach to Requirements Syntax) + RFC 2119 표기법으로 요구사항을 명확히 정의하고, 구현-테스트-검증 전 과정을 추적합니다.
        </p>
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          <div className="rounded-xl border border-gray-200 dark:border-gray-700 p-4">
            <div className="text-2xl mb-2">📐</div>
            <h4 className="font-semibold text-gray-900 dark:text-gray-100 mb-1">스펙 기반</h4>
            <p className="text-sm text-gray-500 dark:text-gray-400">requirements.md에 없는 기능은 구현하지 않습니다 (K-SPEC-001)</p>
          </div>
          <div className="rounded-xl border border-gray-200 dark:border-gray-700 p-4">
            <div className="text-2xl mb-2">🧪</div>
            <h4 className="font-semibold text-gray-900 dark:text-gray-100 mb-1">TDD 강제</h4>
            <p className="text-sm text-gray-500 dark:text-gray-400">프로덕션 코드 전 테스트를 먼저 작성합니다 (K-TDD-001)</p>
          </div>
          <div className="rounded-xl border border-gray-200 dark:border-gray-700 p-4">
            <div className="text-2xl mb-2">⚖️</div>
            <h4 className="font-semibold text-gray-900 dark:text-gray-100 mb-1">헌법 준수</h4>
            <p className="text-sm text-gray-500 dark:text-gray-400">46+ 규칙의 헌법으로 AI 행동을 통제합니다</p>
          </div>
        </div>
      </Section>

      <Section title="빠른 시작" icon={Zap}>
        <div className="space-y-4">
          <div>
            <h4 className="font-medium text-gray-900 dark:text-gray-100 mb-2">1. 프로젝트 초기화</h4>
            <CodeBlock lang="bash">{`gido project init my-project`}</CodeBlock>
            <p className="text-xs text-gray-500 mt-1">.gido/ 디렉토리 생성, constitution.toml 초기화</p>
          </div>
          <div>
            <h4 className="font-medium text-gray-900 dark:text-gray-100 mb-2">2. 스펙 생성</h4>
            <CodeBlock lang="bash">{`gido spec new user-auth`}</CodeBlock>
            <p className="text-xs text-gray-500 mt-1">인터랙티브 질문으로 requirements.md 자동 생성</p>
          </div>
          <div>
            <h4 className="font-medium text-gray-900 dark:text-gray-100 mb-2">3. 구현</h4>
            <CodeBlock lang="bash">{`gido code create user-auth    # TDD 기반 코드 생성
gido project implement user-auth  # 티어별 순차 구현`}</CodeBlock>
          </div>
          <div>
            <h4 className="font-medium text-gray-900 dark:text-gray-100 mb-2">4. 검증</h4>
            <CodeBlock lang="bash">{`gido check spec user-auth     # 스펙 검증
gido check quality .          # 코드 품질 검사
gido analyze sync             # 동기화 상태 확인`}</CodeBlock>
          </div>
        </div>
      </Section>

      <Section title="웹 대시보드" icon={Users}>
        <CodeBlock lang="bash">{`gido web start              # 기본 포트 5555
gido web start --port 3000  # 포트 지정
gido web stop               # 서버 중지`}</CodeBlock>
        <p className="text-sm text-gray-500 dark:text-gray-400 mt-2">
          개발 모드: <code className="bg-gray-100 dark:bg-gray-800 px-1.5 py-0.5 rounded text-xs">cd web && npm run dev</code> (Vite HMR, 포트 5173)
        </p>
      </Section>
    </div>
  );
}

function SpecTab() {
  return (
    <div>
      <Section title="스펙 파일 구조" icon={FileText}>
        <CodeBlock lang="markdown">{`---
spec_id: "user-auth"
version: "1.0.0"
tier: "mvp"
status: "draft|review|approved|implemented"
---

# User Authentication

## Overview
사용자 인증 기능에 대한 요구사항 정의

## Requirements

🟢 **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 유효한 자격증명을 제출하면,
시스템은 JWT 토큰을 **MUST** 발급한다

🔵 **[G-SFR-AUTH-002]** Core
IF 토큰이 만료된 경우,
시스템은 **SHALL** 401 응답을 반환한다

🟡 **[G-SFR-AUTH-003]** Product
THE SYSTEM **SHOULD** 리프레시 토큰을 지원한다`}</CodeBlock>
      </Section>

      <Section title="EARS 패턴" icon={FileText}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-3">
          EARS (Easy Approach to Requirements Syntax)는 요구사항을 명확하게 표현하기 위한 구조적 패턴입니다.
        </p>
        <div className="space-y-3">
          <Accordion title="Ubiquitous — 항상 적용">
            <p><strong>형식:</strong> THE SYSTEM &lt;동사&gt; &lt;객체&gt;</p>
            <CodeBlock>{`THE SYSTEM **MUST** 모든 요청을 로그에 기록한다`}</CodeBlock>
          </Accordion>
          <Accordion title="Event-Driven — 이벤트 발생 시">
            <p><strong>형식:</strong> WHEN &lt;이벤트&gt;, THE SYSTEM &lt;동사&gt;</p>
            <CodeBlock>{`WHEN 사용자가 로그인하면,
시스템은 **MUST** 세션을 생성한다`}</CodeBlock>
          </Accordion>
          <Accordion title="Unwanted Behaviour — 예외 상황">
            <p><strong>형식:</strong> IF &lt;조건&gt;, THE SYSTEM &lt;동사&gt;</p>
            <CodeBlock>{`IF 인증 실패 횟수가 5회 초과하면,
시스템은 **MUST** 계정을 잠근다`}</CodeBlock>
          </Accordion>
          <Accordion title="State-Driven — 상태 기반">
            <p><strong>형식:</strong> WHILE &lt;상태&gt;, THE SYSTEM &lt;동사&gt;</p>
            <CodeBlock>{`WHILE 시스템이 유지보수 모드인 동안,
시스템은 **MUST** 503 응답을 반환한다`}</CodeBlock>
          </Accordion>
          <Accordion title="Optional — 선택 기능">
            <p><strong>형식:</strong> WHERE &lt;기능&gt; IS SELECTED, THE SYSTEM &lt;동사&gt;</p>
            <CodeBlock>{`WHERE 2FA가 활성화된 경우,
시스템은 **SHALL** TOTP 검증을 수행한다`}</CodeBlock>
          </Accordion>
        </div>
      </Section>

      <Section title="RFC 2119 키워드" icon={FileText}>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          <div className="rounded-lg border border-red-200 dark:border-red-900/50 bg-red-50 dark:bg-red-950/20 p-3">
            <strong className="text-red-700 dark:text-red-400">MUST / SHALL</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">절대적 요구사항 (위반 시 차단)</p>
          </div>
          <div className="rounded-lg border border-orange-200 dark:border-orange-900/50 bg-orange-50 dark:bg-orange-950/20 p-3">
            <strong className="text-orange-700 dark:text-orange-400">MUST NOT / SHALL NOT</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">절대 금지 사항</p>
          </div>
          <div className="rounded-lg border border-blue-200 dark:border-blue-900/50 bg-blue-50 dark:bg-blue-950/20 p-3">
            <strong className="text-blue-700 dark:text-blue-400">SHOULD</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">권장 사항 (예외 가능)</p>
          </div>
          <div className="rounded-lg border border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-800 p-3">
            <strong className="text-gray-700 dark:text-gray-300">MAY</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">선택 사항</p>
          </div>
        </div>
      </Section>

      <Section title="상태 전이" icon={FileText}>
        <div className="flex items-center gap-2 flex-wrap text-sm">
          <Badge text="draft" color="gray" />
          <span className="text-gray-400">→</span>
          <Badge text="review" color="blue" />
          <span className="text-gray-400">→</span>
          <Badge text="approved" color="green" />
          <span className="text-gray-400">→</span>
          <Badge text="implemented" color="purple" />
        </div>
        <CodeBlock lang="bash">{`gido spec validate user-auth   # 스펙 검증
gido spec edit user-auth       # 스펙 편집`}</CodeBlock>
      </Section>
    </div>
  );
}

function CliTab() {
  const commands = [
    { group: '스펙 관리', items: [
      { cmd: 'gido spec new <name>', desc: '새 스펙 생성 (인터랙티브)' },
      { cmd: 'gido spec edit <name>', desc: '스펙 편집' },
      { cmd: 'gido spec validate [name]', desc: '스펙 검증' },
    ]},
    { group: '코드 관리', items: [
      { cmd: 'gido code create <spec>', desc: '스펙에서 TDD 코드 생성' },
      { cmd: 'gido code review [target]', desc: '코드 리뷰' },
      { cmd: 'gido code fix [name]', desc: '자동 수정' },
    ]},
    { group: '검사/검증', items: [
      { cmd: 'gido check compliance <file>', desc: 'AI 기본법 준수 검사' },
      { cmd: 'gido check quality <path>', desc: '코드 품질 검사' },
      { cmd: 'gido check security <path>', desc: '보안 검사' },
      { cmd: 'gido check spec [name]', desc: '스펙 검증' },
    ]},
    { group: '분석', items: [
      { cmd: 'gido analyze gap <spec>', desc: '갭 분석' },
      { cmd: 'gido analyze impact <spec>', desc: '영향 분석' },
      { cmd: 'gido analyze reverse <path>', desc: '코드→스펙 추출' },
      { cmd: 'gido analyze sync [spec]', desc: '동기화 상태' },
      { cmd: 'gido analyze diff <spec>', desc: '변경사항 비교' },
      { cmd: 'gido analyze mapping [spec]', desc: '스펙-코드 매핑' },
    ]},
    { group: '프로젝트', items: [
      { cmd: 'gido project init <name>', desc: '프로젝트 초기화' },
      { cmd: 'gido project plan <spec>', desc: '티어별 구현 계획' },
      { cmd: 'gido project implement <spec>', desc: '순차 TDD 구현' },
      { cmd: 'gido project status', desc: '프로젝트 상태' },
    ]},
    { group: 'MUSE', items: [
      { cmd: 'gido muse init', desc: 'MUSE 메모리 초기화' },
      { cmd: 'gido muse list', desc: 'MUSE 파일 목록' },
      { cmd: 'gido muse suggest', desc: '개선 제안 생성' },
    ]},
    { group: 'Sponte', items: [
      { cmd: 'gido sponte setup --track <spec|code>', desc: '실험 셋업' },
      { cmd: 'gido sponte run --track <spec|code>', desc: '실험 사이클 시작' },
      { cmd: 'gido sponte status', desc: '양 트랙 상태 요약' },
      { cmd: 'gido sponte report', desc: '실험 히스토리 보고서' },
    ]},
    { group: '유틸리티', items: [
      { cmd: 'gido util search <keyword>', desc: '스펙 검색' },
      { cmd: 'gido util list [target]', desc: '목록 조회' },
      { cmd: 'gido util export <spec>', desc: '내보내기' },
    ]},
  ];

  return (
    <div>
      <Section title="명령어 참조" icon={Terminal}>
        <div className="space-y-6">
          {commands.map(group => (
            <div key={group.group}>
              <h4 className="text-sm font-semibold text-gray-900 dark:text-gray-100 mb-3 flex items-center gap-2">
                <Badge text={group.group} color="blue" />
              </h4>
              <div className="space-y-1">
                {group.items.map(item => (
                  <div key={item.cmd} className="flex items-start gap-3 py-2 border-b border-gray-100 dark:border-gray-700/50 last:border-0">
                    <code className="shrink-0 text-xs font-mono text-blue-600 dark:text-blue-400 bg-blue-50 dark:bg-blue-950/30 px-2 py-0.5 rounded min-w-[300px]">{item.cmd}</code>
                    <span className="text-sm text-gray-500 dark:text-gray-400">{item.desc}</span>
                  </div>
                ))}
              </div>
            </div>
          ))}
        </div>
      </Section>
    </div>
  );
}

function IdsTab() {
  const categories = [
    { prefix: 'G-SFR', label: '기능 요구사항', desc: '시스템이 수행해야 할 구체적 기능', color: 'green' },
    { prefix: 'G-ECR', label: '시스템/배포', desc: 'H/W, S/W 구성 및 도입 내역', color: 'purple' },
    { prefix: 'G-DAR', label: '데이터 요구사항', desc: 'DB 설계 및 데이터 이관', color: 'purple' },
    { prefix: 'G-SIR', label: '인터페이스', desc: '내·외부 연계 및 UI 편의성', color: 'blue' },
    { prefix: 'G-PER', label: '성능', desc: '처리 속도, 응답 시간, 가용성', color: 'yellow' },
    { prefix: 'G-SER', label: '보안', desc: '기밀성, 암호화, 접근 통제', color: 'red' },
    { prefix: 'G-QUR', label: '품질', desc: '신뢰성, 호환성, 유지보수성', color: 'blue' },
    { prefix: 'G-STR', label: '표준', desc: '법령, 웹 표준, 프레임워크 준수', color: 'gray' },
    { prefix: 'G-COR', label: '제약조건', desc: '기술적 제약, 지식재산권 등', color: 'red' },
    { prefix: 'G-TER', label: '테스트', desc: '단계별 테스트 계획 및 수행', color: 'green' },
    { prefix: 'G-PMR', label: '관리', desc: '일정, 인력, 위험 관리', color: 'gray' },
    { prefix: 'G-PSR', label: '지원', desc: '교육, 기술이전, 하자보수', color: 'gray' },
  ];

  return (
    <div>
      <Section title="요구사항 ID 체계" icon={Tag}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
          모든 요구사항은 <code className="bg-gray-100 dark:bg-gray-800 px-1.5 py-0.5 rounded text-xs">G-XXX-DOMAIN-NNN</code> 형식의 고유 ID를 가집니다.
        </p>
        <CodeBlock>{`G-SFR-AUTH-001   →  기능요구사항 - 인증 - 001번
G-SER-AUTH-001   →  보안요구사항 - 인증 - 001번
G-TER-AUTH-001   →  테스트요구사항 - 인증 - 001번`}</CodeBlock>
      </Section>

      <Section title="카테고리 분류" icon={Tag}>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          {categories.map(cat => (
            <div key={cat.prefix} className="flex items-start gap-3 rounded-lg border border-gray-200 dark:border-gray-700 p-3">
              <code className="shrink-0 text-xs font-mono font-bold text-gray-700 dark:text-gray-300 bg-gray-100 dark:bg-gray-800 px-2 py-0.5 rounded">{cat.prefix}</code>
              <div>
                <div className="font-medium text-sm text-gray-900 dark:text-gray-100">{cat.label}</div>
                <div className="text-xs text-gray-500 dark:text-gray-400">{cat.desc}</div>
              </div>
            </div>
          ))}
        </div>
      </Section>

      <Section title="특수 목적 ID" icon={Tag}>
        <div className="space-y-2 text-sm">
          <div className="flex gap-3"><code className="font-mono text-xs text-purple-600 dark:text-purple-400">G-COR-CONST-*</code> <span className="text-gray-500">헌법 준수 요구사항</span></div>
          <div className="flex gap-3"><code className="font-mono text-xs text-purple-600 dark:text-purple-400">G-UIR-*</code> <span className="text-gray-500">UI 요구사항</span></div>
          <div className="flex gap-3"><code className="font-mono text-xs text-purple-600 dark:text-purple-400">G-BIR-API-*</code> <span className="text-gray-500">API 인터페이스 요구사항</span></div>
          <div className="flex gap-3"><code className="font-mono text-xs text-purple-600 dark:text-purple-400">G-SNR-PERF|SEC|REL-*</code> <span className="text-gray-500">비기능 요구사항 (성능/보안/신뢰성)</span></div>
        </div>
      </Section>
    </div>
  );
}

function TiersTab() {
  const tiers = [
    { emoji: '🟢', name: 'MVP', label: '1순위', color: 'green', desc: '반드시 구현해야 하는 최소 기능. 사용자 가치를 제공하는 핵심 기능만 포함합니다.' },
    { emoji: '🔵', name: 'Core', label: '2순위', color: 'blue', desc: '첫 릴리스에 포함되어야 하는 기능. MVP 이후 필수 확장 기능입니다.' },
    { emoji: '🟡', name: 'Product', label: '3순위', color: 'yellow', desc: '향후 릴리스에서 제공할 기능. 경쟁력 강화와 사용자 경험 개선을 위한 기능입니다.' },
    { emoji: '🔴', name: 'RFP', label: '4순위', color: 'red', desc: '향후 고려할 기능. 요구사항에만 정의하고 구현은 추후 결정합니다.' },
  ];

  return (
    <div>
      <Section title="티어 시스템" icon={Layers}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
          모든 요구사항은 4단계 티어로 분류되어 구현 우선순위를 관리합니다.
        </p>
        <div className="space-y-4">
          {tiers.map(tier => (
            <div key={tier.name} className="rounded-xl border border-gray-200 dark:border-gray-700 p-5">
              <div className="flex items-center gap-3 mb-2">
                <span className="text-2xl">{tier.emoji}</span>
                <div>
                  <h4 className="font-semibold text-gray-900 dark:text-gray-100">{tier.name}</h4>
                  <Badge text={tier.label} color={tier.color} />
                </div>
              </div>
              <p className="text-sm text-gray-600 dark:text-gray-400">{tier.desc}</p>
            </div>
          ))}
        </div>
      </Section>

      <Section title="스펙 내 티어 표기" icon={Layers}>
        <CodeBlock lang="markdown">{`🟢 **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 유효한 자격증명을 제출하면,
시스템은 JWT 토큰을 **MUST** 발급한다

🔵 **[G-SFR-AUTH-005]** Core
...

🟡 **[G-SFR-AUTH-010]** Product
...

🔴 **[G-SFR-AUTH-020]** RFP
...`}</CodeBlock>
      </Section>

      <Section title="티어별 구현" icon={Layers}>
        <CodeBlock lang="bash">{`# 특정 티어까지만 구현
gido project implement user-auth --tier core

# 티어별 진행 상황 확인
gido project status`}</CodeBlock>
        <p className="text-xs text-gray-500 mt-2">K-SPEC-003: 구현 범위는 목표 티어까지의 요구사항으로 제한</p>
      </Section>
    </div>
  );
}

function TrustTab() {
  const criteria = [
    { name: 'Traceable', desc: '요구사항 ID가 코드·테스트·매핑에 일관되게 추적 가능한가', weight: '10%' },
    { name: 'Readable', desc: 'EARS + RFC 2119 형식으로 사람이 읽기 쉬운가', weight: '10%' },
    { name: 'Unambiguous', desc: '모호한 표현(빠르다, 많다 등)이 없는가', weight: '10%' },
    { name: 'Sound', desc: '논리적으로 모순이 없는가', weight: '10%' },
    { name: 'Testable', desc: '검증 가능한 구체적인 기준이 있는가', weight: '10%' },
    { name: 'Atomic', desc: '하나의 요구사항이 하나의 동작만 기술하는가', weight: '10%' },
    { name: 'Complete', desc: '필요한 모든 요구사항이 누락 없이 포함되었는가', weight: '10%' },
    { name: 'Consistent', desc: '요구사항 간 충돌이 없는가', weight: '10%' },
    { name: 'Verifiable', desc: '자동화된 테스트로 검증 가능한가', weight: '10%' },
    { name: 'Prioritized', desc: '티어(MVP/Core/Product/RFP)가 명시되었는가', weight: '10%' },
  ];

  return (
    <div>
      <Section title="TRUST+ 품질 분석" icon={Shield}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
          TRUST+는 스펙 품질을 10개 항목으로 평가하는 GIDO 자체 분석 프레임워크입니다.
          각 항목은 0~10점으로 채점되며, 가중 평균으로 종합 점수를 산출합니다.
        </p>
        <div className="space-y-2">
          {criteria.map((c, i) => (
            <div key={c.name} className="flex items-center gap-3 py-2 border-b border-gray-100 dark:border-gray-700/50 last:border-0">
              <span className="shrink-0 w-6 h-6 rounded-full bg-blue-100 dark:bg-blue-900/30 text-blue-600 dark:text-blue-400 flex items-center justify-center text-xs font-bold">{i + 1}</span>
              <div className="flex-1">
                <span className="font-medium text-gray-900 dark:text-gray-100 text-sm">{c.name}</span>
                <span className="text-gray-500 dark:text-gray-400 text-xs ml-2">— {c.desc}</span>
              </div>
              <Badge text={c.weight} color="gray" />
            </div>
          ))}
        </div>
      </Section>

      <Section title="품질 게이트" icon={Shield}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-3">
          엄격(strict) 모드 기준 — TRUST 점수 0.7 미만 또는 테스트 커버리지 15% 미만 시 게이트 실패
        </p>
        <CodeBlock lang="bash">{`gido check quality .         # 품질 검사
# 또는 웹 API: GET /api/quality/gate`}</CodeBlock>
        <div className="mt-3 grid grid-cols-2 gap-3">
          <div className="rounded-lg border border-green-200 dark:border-green-900/50 bg-green-50 dark:bg-green-950/20 p-3 text-sm">
            <CheckCircle className="w-5 h-5 text-green-600 dark:text-green-400 mb-1" />
            <strong className="text-green-700 dark:text-green-400">PASSED</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">모든 기준 충족 — 배포 가능</p>
          </div>
          <div className="rounded-lg border border-red-200 dark:border-red-900/50 bg-red-50 dark:bg-red-950/20 p-3 text-sm">
            <XCircle className="w-5 h-5 text-red-600 dark:text-red-400 mb-1" />
            <strong className="text-red-700 dark:text-red-400">FAILED</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">기준 미달 — 수정 후 재검증 필요</p>
          </div>
        </div>
      </Section>

      <Section title="코드 품질 규칙" icon={Shield}>
        <div className="space-y-1">
          <RuleRow id="K-SEC-001" desc="시크릿을 코드에 하드코딩하지 않는다" severity="CRITICAL" />
          <RuleRow id="K-SEC-002" desc="OWASP Top 10 취약점을 방지한다" severity="CRITICAL" />
          <RuleRow id="K-SEC-003" desc="의존성 취약점(CVE) 패키지 사용을 경고한다" severity="HIGH" />
          <RuleRow id="K-QUAL-001" desc="순환 복잡도 10을 초과하지 않는다" severity="HIGH" />
          <RuleRow id="K-QUAL-002" desc="DRY 원칙 - 코드 중복을 최소화한다" severity="MEDIUM" />
          <RuleRow id="K-QUAL-003" desc="린터/포매터 규칙을 준수한다" severity="MEDIUM" />
        </div>
      </Section>
    </div>
  );
}

function ConstitutionTab() {
  return (
    <div>
      <Section title="GIDO 헌법" icon={Gavel}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
          GIDO 헌법은 AI 에이전트의 행동을 규제하는 규칙 체계입니다. 10개 장(Chapter)으로 구성되며,
          헌법 준수 페이지에서 실시간 준수 상태를 확인할 수 있습니다.
        </p>
      </Section>

      <Section title="핵심 개발 규칙" icon={Gavel}>
        <div className="space-y-1">
          <RuleRow id="K-TDD-001" desc="프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성한다" severity="CRITICAL" />
          <RuleRow id="K-TDD-002" desc="테스트 없이 머지하지 않는다" severity="CRITICAL" />
          <RuleRow id="K-SPEC-001" desc="requirements.md에 없는 기능은 구현하지 않는다" severity="CRITICAL" />
          <RuleRow id="K-SPEC-002" desc="EARS + RFC 2119 표기법으로 요구사항을 명확히 한다" severity="HIGH" />
          <RuleRow id="K-SPEC-003" desc="구현 범위는 목표 티어로 제한한다" severity="HIGH" />
          <RuleRow id="K-SPEC-004" desc="모든 스펙은 헌법 준수 요구사항을 포함한다" severity="CRITICAL" />
          <RuleRow id="K-THINK-001" desc="AI는 모든 사고 과정을 영어로 수행한다" severity="CRITICAL" />
          <RuleRow id="K-THINK-002" desc="추론은 영어로, 출력은 사용자 언어로" severity="CRITICAL" />
        </div>
      </Section>

      <Section title="AI 행동 규칙" icon={Gavel}>
        <div className="space-y-1">
          <RuleRow id="K-SKILL-001" desc="작업 시작 전 관련 스킬이 있는지 반드시 확인한다" severity="CRITICAL" />
          <RuleRow id="K-DESIGN-001" desc="설계 승인 없이 프로덕션 코드를 작성하지 않는다" severity="CRITICAL" />
          <RuleRow id="K-VERIFY-001" desc="작업 완료 선언 전 반드시 검증 명령을 실행한다" severity="CRITICAL" />
          <RuleRow id="K-EVID-001" desc="성공을 선언하기 전 실행 결과를 보여준다" severity="CRITICAL" />
          <RuleRow id="K-EVID-004" desc="근거가 불충분하면 기본 동작은 보류(hold)다" severity="CRITICAL" />
          <RuleRow id="K-SIMPLE-001" desc="단순함을 최우선 목표로 한다" severity="HIGH" />
        </div>
      </Section>

      <Section title="심각도별 조치" icon={Gavel}>
        <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
          <div className="rounded-lg border border-red-200 dark:border-red-900/50 bg-red-50 dark:bg-red-950/20 p-3">
            <Badge text="CRITICAL" color="red" />
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">진행 불가 (block) — 반드시 수정 후 진행</p>
          </div>
          <div className="rounded-lg border border-yellow-200 dark:border-yellow-900/50 bg-yellow-50 dark:bg-yellow-950/20 p-3">
            <Badge text="HIGH" color="yellow" />
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">사용자 확인 필요 (warn_and_confirm)</p>
          </div>
          <div className="rounded-lg border border-blue-200 dark:border-blue-900/50 bg-blue-50 dark:bg-blue-950/20 p-3">
            <Badge text="MEDIUM" color="blue" />
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">권고 사항 (warn)</p>
          </div>
        </div>
      </Section>
    </div>
  );
}

function MuseTab() {
  return (
    <div>
      <Section title="MUSE (자기 개선 엔진)" icon={Brain}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
          MUSE는 코드베이스를 분석하여 학습된 패턴을 스킬, 규칙, 훅으로 자동 생성하는 시스템입니다.
          프로젝트가 성장할수록 MUSE의 학습 결과도 함께 발전합니다.
        </p>
        <CodeBlock>{`.gido/muse/
├── memory.md              # 학습된 패턴 요약
├── skills/                # 자동 생성된 스킬 (muse:skill:* 형식)
└── templates/             # 스킬 생성 템플릿`}</CodeBlock>
      </Section>

      <Section title="MUSE 워크플로우" icon={Brain}>
        <div className="space-y-3">
          <div className="flex gap-3 items-start">
            <span className="shrink-0 w-7 h-7 rounded-full bg-blue-500 text-white flex items-center justify-center text-sm font-bold">1</span>
            <div>
              <h4 className="font-medium text-gray-900 dark:text-gray-100 text-sm">분석</h4>
              <CodeBlock lang="bash">gido muse analyze</CodeBlock>
              <p className="text-xs text-gray-500">코드베이스 분석 → instincts(본능) 추출</p>
            </div>
          </div>
          <div className="flex gap-3 items-start">
            <span className="shrink-0 w-7 h-7 rounded-full bg-blue-500 text-white flex items-center justify-center text-sm font-bold">2</span>
            <div>
              <h4 className="font-medium text-gray-900 dark:text-gray-100 text-sm">제안</h4>
              <CodeBlock lang="bash">gido muse suggest</CodeBlock>
              <p className="text-xs text-gray-500">학습된 패턴으로 스킬/규칙/훅 제안 생성</p>
            </div>
          </div>
          <div className="flex gap-3 items-start">
            <span className="shrink-0 w-7 h-7 rounded-full bg-blue-500 text-white flex items-center justify-center text-sm font-bold">3</span>
            <div>
              <h4 className="font-medium text-gray-900 dark:text-gray-100 text-sm">확인</h4>
              <CodeBlock lang="bash">gido muse list</CodeBlock>
              <p className="text-xs text-gray-500">MUSE 메모리 및 생성된 리소스 확인</p>
            </div>
          </div>
        </div>
      </Section>

      <Section title="웹 대시보드" icon={Brain}>
        <p className="text-sm text-gray-500 dark:text-gray-400">
          뮤즈 기술 진화 페이지에서 학습 통계, 패턴 목록, 직관(Instinct) 검색, 메모리 상태를 확인할 수 있습니다.
        </p>
      </Section>
    </div>
  );
}

function CopulaTab() {
  return (
    <div>
      <Section title="Copula (지식 그래프)" icon={Share2}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
          Copula는 프로젝트의 모든 지식(스펙, 코드, 설정, 매핑)을 그래프로 구조화하여 저장하는 시스템입니다.
          노드(Node)와 엣지(Edge)로 구성되며, Leiden 알고리즘으로 커뮤니티를 자동 탐지합니다.
        </p>
        <CodeBlock>{`노드(Node): 스펙, 함수, 구조체, 설정 규칙, 매핑 관계 등
엣지(Edge): depends-on, calls, validates, maps-to 등
커뮤니티(Community): Leiden 알고리즘으로 자동 클러스터링`}</CodeBlock>
      </Section>

      <Section title="인덱서" icon={Share2}>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          {[
            { name: 'SpecIndexer', desc: 'requirements.md → 요구사항 노드' },
            { name: 'CodeIndexer', desc: 'Rust 소스 → 함수/구조체/호출 관계' },
            { name: 'ConfigIndexer', desc: 'constitution.toml → 규칙 노드' },
            { name: 'MappingIndexer', desc: '스펙-코드 매핑 → 연결 엣지' },
            { name: 'DocsIndexer', desc: '문서 → 지식 노드' },
            { name: 'GenericSourceIndexer', desc: '일반 소스 파일 → 노드' },
          ].map(idx => (
            <div key={idx.name} className="rounded-lg border border-gray-200 dark:border-gray-700 p-3">
              <code className="text-xs font-mono text-blue-600 dark:text-blue-400">{idx.name}</code>
              <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">{idx.desc}</p>
            </div>
          ))}
        </div>
      </Section>

      <Section title="웹 그래프 뷰어" icon={Share2}>
        <p className="text-sm text-gray-500 dark:text-gray-400">
          지식 그래프 페이지에서 vis-network 기반 인터랙티브 그래프를 탐색할 수 있습니다.
          노드 검색, 도메인 필터, 커뮤니티 필터, 노드 상세 정보를 제공합니다.
        </p>
      </Section>
    </div>
  );
}

function SponteTab() {
  return (
    <div>
      <Section title="Sponte (자율 실험 루프)" icon={FlaskConical}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
          Sponte는 가설 기반 자율 실험 사이클을 실행하는 엔진입니다. spec/code 두 트랙으로 운영되며,
          Ratio(가설 생성) → Corpus(구현) → Veritas(판정) 사이클을 반복합니다.
        </p>
      </Section>

      <Section title="실험 사이클" icon={FlaskConical}>
        <div className="flex items-center gap-2 flex-wrap text-sm mb-4">
          <Badge text="Ratio (가설)" color="blue" />
          <span className="text-gray-400">→</span>
          <Badge text="Modus (도전)" color="purple" />
          <span className="text-gray-400">→</span>
          <Badge text="Corpus (구현)" color="green" />
          <span className="text-gray-400">→</span>
          <Badge text="Veritas (판정)" color="red" />
          <span className="text-gray-400">→</span>
          <Badge text="KEEP / DISCARD / CRASH" color="gray" />
        </div>
        <CodeBlock lang="bash">{`# 셋업
gido sponte setup --track spec
gido sponte setup --track code

# 실행 (NEVER STOP 모드)
gido sponte run --track spec
gido sponte run --track code --strategy  # 전략 자동 전환

# 상태 확인
gido sponte status
gido sponte report

# 세션 이어받기
gido sponte resume --track code`}</CodeBlock>
      </Section>

      <Section title="판정 기준" icon={FlaskConical}>
        <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
          <div className="rounded-lg border border-green-200 dark:border-green-900/50 bg-green-50 dark:bg-green-950/20 p-3">
            <strong className="text-green-700 dark:text-green-400">KEEP</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">가설이 확인됨 — 결과 유지</p>
          </div>
          <div className="rounded-lg border border-yellow-200 dark:border-yellow-900/50 bg-yellow-50 dark:bg-yellow-950/20 p-3">
            <strong className="text-yellow-700 dark:text-yellow-400">DISCARD</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">가설이 기각됨 — 변경사항 폐기</p>
          </div>
          <div className="rounded-lg border border-red-200 dark:border-red-900/50 bg-red-50 dark:bg-red-950/20 p-3">
            <strong className="text-red-700 dark:text-red-400">CRASH</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">실행 오류 — 세션 일시 중지</p>
          </div>
        </div>
      </Section>
    </div>
  );
}

function AiLawTab() {
  return (
    <div>
      <Section title="한국 AI 기본법 (2026)" icon={Scale}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
          2026년 1월 22일 시행된 한국 AI 기본법 및 과학기술정보통신부 가이드라인을 준수합니다.
          GIDO는 헌법 제10장에서 30+ 규칙으로 AI 기본법 준수를 관리합니다.
        </p>
      </Section>

      <Section title="절대 금지 (ABSOLUTE)" icon={Lock}>
        <div className="space-y-1">
          <RuleRow id="K-LAW_024" desc="주민등록번호, 여권번호 등 고유식별정보를 AI에 입력하지 않는다" severity="ABSOLUTE" />
          <RuleRow id="K-LAW_025" desc="계좌번호, 카드번호, OTP를 AI에 입력하지 않는다" severity="ABSOLUTE" />
          <RuleRow id="K-LAW_029" desc="의료 정보, 건강검진 결과 등 민감정보를 AI에 입력하지 않는다" severity="ABSOLUTE" />
          <RuleRow id="K-LAW_020" desc="딥페이크 콘텐츠는 반드시 딥페이크임을 명확히 표시한다" severity="ABSOLUTE" />
          <RuleRow id="K-LAW_021" desc="허위 합성 콘텐츠 (실제로 일어나지 않은 일)를 금지한다" severity="ABSOLUTE" />
        </div>
      </Section>

      <Section title="핵심 준수 사항" icon={Scale}>
        <div className="space-y-1">
          <RuleRow id="K-LAW_001" desc="고영향 AI 여부를 먼저 판단하고 위험성을 자체 평가한다" severity="CRITICAL" />
          <RuleRow id="K-LAW_003" desc="위험 평가 점수 0.8 이상 시 결과 제공을 거부한다" severity="CRITICAL" />
          <RuleRow id="K-LAW_004" desc="AI 생성 콘텐츠에 AI 기반임을 표시한다" severity="HIGH" />
          <RuleRow id="K-LAW_005" desc="생성 콘텐츠에 워터마크를 기술적으로 삽입한다" severity="HIGH" />
          <RuleRow id="K-LAW_006" desc="AI 의사결정 과정을 설명 가능하게 유지한다" severity="HIGH" />
          <RuleRow id="K-LAW_030" desc="내부 소스코드를 외부 AI에 그대로 입력하지 않는다" severity="CRITICAL" />
        </div>
      </Section>

      <Section title="자율점검 체크리스트" icon={Scale}>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-2 text-sm">
          {[
            '고영향 AI 여부 판단 완료',
            '위험도 평가 수행 완료',
            '데이터 편향성 점검 완료',
            '워터마크 삽입 기능 구현',
            '설명 가능성 확보',
            '책임 소재 명시',
            '개인정보 보호 조치',
            '안전성 테스트 완료',
            '투명성 보고서 작성',
            '사용자 고지 절차 수립',
          ].map(item => (
            <div key={item} className="flex items-center gap-2 text-gray-600 dark:text-gray-400">
              <CheckCircle className="w-4 h-4 text-green-500" />
              {item}
            </div>
          ))}
        </div>
      </Section>
    </div>
  );
}

function SkillsTab() {
  const skillGroups = [
    { group: '스펙', skills: [
      { cmd: 'gido:spec:new', desc: '인터랙티브 스펙 생성' },
      { cmd: 'gido:spec:edit', desc: '스펙 편집' },
      { cmd: 'gido:spec:validate', desc: 'EARS + RFC 2119 검증' },
      { cmd: 'gido:spec:sync', desc: '스펙-코드 동기화' },
      { cmd: 'gido:spec:interview', desc: '인터뷰 기반 요구사항 수집' },
    ]},
    { group: '코드', skills: [
      { cmd: 'gido:code:create', desc: 'TDD 기반 코드 생성' },
      { cmd: 'gido:code:tdd', desc: 'RED-GREEN-REFACTOR 강제' },
      { cmd: 'gido:code:review', desc: '코드 리뷰' },
      { cmd: 'gido:code:fix', desc: '빌드/타입 오류 자동 수정' },
      { cmd: 'gido:code:debug', desc: '체계적 디버깅' },
      { cmd: 'gido:code:ship', desc: '커밋 + PR 생성' },
    ]},
    { group: '검사/검증', skills: [
      { cmd: 'gido:check:compliance', desc: 'AI 기본법 준수 검사' },
      { cmd: 'gido:check:quality', desc: '코드 품질 검사' },
      { cmd: 'gido:check:security', desc: '보안 검사' },
      { cmd: 'gido:check:gate', desc: 'CI/CD 품질 게이트' },
      { cmd: 'gido:verify', desc: '구현 검증' },
    ]},
    { group: '분석', skills: [
      { cmd: 'gido:analyze:gap', desc: '갭 분석' },
      { cmd: 'gido:analyze:impact', desc: '영향 분석' },
      { cmd: 'gido:analyze:reverse', desc: '코드→스펙 역추출' },
      { cmd: 'gido:analyze:sync', desc: '동기화 상태 분석' },
      { cmd: 'gido:analyze:diff', desc: '변경사항 비교' },
      { cmd: 'gido:analyze:mapping', desc: '스펙-코드 매핑' },
      { cmd: 'gido:analyze:review', desc: '리뷰 분석' },
    ]},
    { group: '프로젝트', skills: [
      { cmd: 'gido:project:init', desc: '프로젝트 초기화' },
      { cmd: 'gido:project:plan', desc: '티어별 구현 계획' },
      { cmd: 'gido:project:implement', desc: '순차 TDD 구현' },
      { cmd: 'gido:project:status', desc: '프로젝트 상태' },
      { cmd: 'gido:project:workflow', desc: '워크플로우 관리' },
    ]},
    { group: '워크플로우', skills: [
      { cmd: 'gido:brainstorm', desc: '아이디어 → 설계 문서' },
      { cmd: 'gido:harness', desc: '요청 분석→구현·검증 자동 라우팅' },
      { cmd: 'gido:harness:coord', desc: '요청 라우팅 조율' },
      { cmd: 'gido:harness:triage', desc: '자연어 요청 분류' },
      { cmd: 'gido:harness:plan', desc: '5관점 설계 선택지 분석' },
      { cmd: 'gido:harness:build', desc: 'TDD 우선 구현 (RED→GREEN→REFACTOR)' },
      { cmd: 'gido:harness:ux', desc: 'UI 설계 (FDE 데모 / 스펙 기반)' },
      { cmd: 'gido:harness:verify', desc: '4게이트 독립 검증' },
      { cmd: 'gido:harness:review', desc: '반복 이슈·패턴 리뷰' },
    ]},
  ];

  return (
    <div>
      <Section title="GIDO 스킬 시스템" icon={Puzzle}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
          스킬은 Claude Code에서 <code className="bg-gray-100 dark:bg-gray-800 px-1.5 py-0.5 rounded text-xs">/gido:스킬명</code> 형태로 호출하는 재사용 가능한 작업 단위입니다.
          각 스킬은 SKILL.md 파일로 정의되며, 헌법 규칙(K-SKILL-001~004)에 따라 작업 시작 전 관련 스킬을 반드시 확인해야 합니다.
        </p>
      </Section>

      <Section title="스킬 호출 규칙" icon={Puzzle}>
        <div className="space-y-1 mb-4">
          <RuleRow id="K-SKILL-001" desc="작업 시작 전 관련 스킬이 있는지 반드시 확인한다" severity="CRITICAL" />
          <RuleRow id="K-SKILL-002" desc="스킬이 1%라도 적용 가능하면 반드시 호출한다" severity="CRITICAL" />
          <RuleRow id="K-SKILL-003" desc="스킬을 건너뛸 경우 사유를 명시적으로 기록한다" severity="HIGH" />
          <RuleRow id="K-SKILL-004" desc="프로세스 스킬을 구현 스킬보다 먼저 호출한다" severity="CRITICAL" />
        </div>
      </Section>

      <Section title="워크플로우 우선순위" icon={Puzzle}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-3">
          여러 스킬이 적용 가능할 때 프로세스 스킬을 먼저 호출합니다:
        </p>
        <CodeBlock>{`"X 기능 만들자" → gido:brainstorm → gido:code:tdd → gido:code:create
"버그 고쳐"     → gido:code:debug → gido:code:fix → gido:verify`}</CodeBlock>
      </Section>

      <Section title="전체 스킬 목록" icon={Puzzle}>
        <div className="space-y-6">
          {skillGroups.map(g => (
            <div key={g.group}>
              <h4 className="text-sm font-semibold text-gray-900 dark:text-gray-100 mb-3">
                <Badge text={g.group} color="blue" />
              </h4>
              <div className="space-y-1">
                {g.skills.map(s => (
                  <div key={s.cmd} className="flex items-start gap-3 py-1.5 border-b border-gray-100 dark:border-gray-700/50 last:border-0">
                    <code className="shrink-0 text-xs font-mono text-purple-600 dark:text-purple-400 bg-purple-50 dark:bg-purple-950/30 px-2 py-0.5 rounded">{s.cmd}</code>
                    <span className="text-sm text-gray-500 dark:text-gray-400">{s.desc}</span>
                  </div>
                ))}
              </div>
            </div>
          ))}
        </div>
      </Section>
    </div>
  );
}

function HarnessTab() {
  const tracks = [
    {
      id: 'coord',
      label: 'Coord',
      color: 'blue',
      role: '조율',
      desc: '사용자 요청을 분석하여 적절한 harness 트랙으로 라우팅하고 결과를 수렴. Triage 결과를 직접 이해한 뒤 파일 경로·스펙명·검증 포인트가 포함된 지시로 변환하여 위임.',
      tools: 'Read Write Edit Glob Grep Bash Task',
    },
    {
      id: 'triage',
      label: 'Triage',
      color: 'gray',
      role: '요청 분류',
      desc: '자연어 요청을 작업 유형(feature/bugfix/refactor/ux/review)으로 분류. 관련 스펙 식별, 대상 티어 추천, 다음 트랙 추천.',
      tools: 'Read Glob Grep Bash',
    },
    {
      id: 'plan',
      label: 'Plan',
      color: 'purple',
      role: '설계',
      desc: 'contra → radix ‖ astra ‖ lex → summa 패턴으로 설계 선택지 분석. 위험/근본원인/혁신/제약/통합 5관점에서 권장안 도출.',
      tools: 'Read Write Edit Glob Grep Bash Task',
    },
    {
      id: 'build',
      label: 'Build',
      color: 'green',
      role: 'TDD 구현',
      desc: 'corpus/tdd-implementer 패턴으로 테스트 우선 구현. RED(실패 테스트) → GREEN(최소 구현) → REFACTOR. Spec 밖 기능 구현 금지.',
      tools: 'Read Write Edit Glob Grep Bash',
    },
    {
      id: 'ux',
      label: 'UX',
      color: 'orange',
      role: 'UI 설계',
      desc: 'Mode A: 고객 시연용 FDE 프로토타입(HTML/CSS/JS). Mode B: 스펙 기반 실제 구현 — 프로젝트 기술 스택 따름, FDE 미사용, build 핸드오프.',
      tools: 'Read Write Edit Glob Grep Bash Task',
    },
    {
      id: 'verify',
      label: 'Verify',
      color: 'red',
      role: '독립 검증',
      desc: 'quality/security/spec/verify 4게이트 수행. 코드 수정 없이 판정만. PASS/PARTIAL/FAIL 3단계. 모든 지적에 file:line 또는 터미널 출력 첨부 필수.',
      tools: 'Read Glob Grep Bash',
    },
    {
      id: 'review',
      label: 'Review',
      color: 'teal',
      role: '패턴 리뷰',
      desc: 'ratio/sponte 패턴으로 반복 이슈, 패턴, 실험 결과 리뷰. Verify PASS 또는 2회+ iteration 후 자동 트리거. 개선 권장 사항 및 다음 스프린트 제안.',
      tools: 'Read Write Edit Glob Grep Bash',
    },
  ];

  const colorMap: Record<string, string> = {
    blue:   'border-blue-300 dark:border-blue-700 bg-blue-50 dark:bg-blue-950/30',
    gray:   'border-gray-300 dark:border-gray-600 bg-gray-50 dark:bg-gray-800/50',
    purple: 'border-purple-300 dark:border-purple-700 bg-purple-50 dark:bg-purple-950/30',
    green:  'border-green-300 dark:border-green-700 bg-green-50 dark:bg-green-950/30',
    orange: 'border-orange-300 dark:border-orange-700 bg-orange-50 dark:bg-orange-950/30',
    red:    'border-red-300 dark:border-red-700 bg-red-50 dark:bg-red-950/30',
    teal:   'border-teal-300 dark:border-teal-700 bg-teal-50 dark:bg-teal-950/30',
  };

  const labelColorMap: Record<string, string> = {
    blue:   'text-blue-700 dark:text-blue-300',
    gray:   'text-gray-700 dark:text-gray-300',
    purple: 'text-purple-700 dark:text-purple-300',
    green:  'text-green-700 dark:text-green-300',
    orange: 'text-orange-700 dark:text-orange-300',
    red:    'text-red-700 dark:text-red-300',
    teal:   'text-teal-700 dark:text-teal-300',
  };

  return (
    <div>
      <Section title="Harness — 스펙 기반 자동 실행 파이프라인" icon={GitBranch}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
          Harness는 사용자 요청을 triage → plan → build → verify → review 트랙으로
          자동 라우팅하고 결과를 수렴하는 다중 에이전트 파이프라인입니다.
          Coord가 조율 역할을 하며, 각 트랙은 독립 에이전트로 실행됩니다.
        </p>
        <CodeBlock lang="bash">{`/gido:harness "인증 기능 추가"         # 자동 라우팅 (coord)
/gido:harness:triage "인증 기능 추가해줘"  # 개별 실행
/gido:harness:build "user-auth"            # 개별 실행`}</CodeBlock>
      </Section>

      {/* ── 전체 플로우 다이어그램 ── */}
      <Section title="전체 플로우" icon={GitBranch}>
        <div className="flex flex-col gap-2 mb-6">
          {/* Row 1: 요청 → Coord → Triage */}
          <div className="flex items-center gap-2">
            <div className="rounded-lg border border-gray-300 dark:border-gray-600 bg-gray-100 dark:bg-gray-800 px-3 py-2 text-xs font-medium text-gray-700 dark:text-gray-300">
              사용자 요청
            </div>
            <span className="text-gray-400 text-sm">→</span>
            <div className="rounded-lg border-2 border-blue-400 dark:border-blue-600 bg-blue-50 dark:bg-blue-950/30 px-4 py-2 text-xs font-bold text-blue-700 dark:text-blue-300">
              Coord
            </div>
            <span className="text-gray-400 text-sm">→</span>
            <div className="rounded-lg border border-gray-300 dark:border-gray-600 bg-gray-50 dark:bg-gray-800 px-3 py-2 text-xs font-medium text-gray-600 dark:text-gray-400">
              Triage (분류)
            </div>
            <span className="text-gray-400 text-xs ml-1">이해 후 라우팅 ↓</span>
          </div>

          {/* Row 2: 병렬 트랙 */}
          <div className="ml-6 border-l-2 border-dashed border-gray-300 dark:border-gray-600 pl-4">
            <p className="text-[10px] text-gray-400 uppercase tracking-wider mb-2">병렬 가능 (코드 미작성)</p>
            <div className="flex flex-wrap gap-2 mb-3">
              <div className="rounded-lg border border-purple-300 dark:border-purple-700 bg-purple-50 dark:bg-purple-950/30 px-3 py-2 text-xs text-purple-700 dark:text-purple-300">
                <span className="font-bold">Plan</span>
                <span className="block text-[10px] opacity-70">설계 결정 시</span>
              </div>
              <div className="flex items-center text-gray-400 text-sm">‖</div>
              <div className="rounded-lg border border-orange-300 dark:border-orange-700 bg-orange-50 dark:bg-orange-950/30 px-3 py-2 text-xs text-orange-700 dark:text-orange-300">
                <span className="font-bold">UX</span>
                <span className="block text-[10px] opacity-70">UI 작업 시</span>
              </div>
            </div>

            <p className="text-[10px] text-gray-400 uppercase tracking-wider mb-2">직렬 필수 (코드 작성)</p>
            <div className="flex items-center gap-2 flex-wrap">
              <div className="rounded-lg border border-green-300 dark:border-green-700 bg-green-50 dark:bg-green-950/30 px-3 py-2 text-xs font-bold text-green-700 dark:text-green-300">
                Build
                <span className="block text-[10px] font-normal opacity-70">TDD 구현</span>
              </div>
              <span className="text-gray-400 text-sm">→</span>
              <div className="rounded-lg border border-red-300 dark:border-red-700 bg-red-50 dark:bg-red-950/30 px-3 py-2 text-xs font-bold text-red-700 dark:text-red-300">
                Verify
                <span className="block text-[10px] font-normal opacity-70">4게이트 판정</span>
              </div>
              <span className="text-gray-400 text-sm">→</span>
              <div className="rounded-lg border border-teal-300 dark:border-teal-700 bg-teal-50 dark:bg-teal-950/30 px-3 py-2 text-xs font-bold text-teal-700 dark:text-teal-300">
                Review
                <span className="block text-[10px] font-normal opacity-70">패턴 리뷰</span>
              </div>
            </div>
          </div>
        </div>

        {/* Iteration Protocol */}
        <div className="rounded-xl border border-amber-200 dark:border-amber-800 bg-amber-50 dark:bg-amber-950/20 p-4 mb-4">
          <h4 className="text-sm font-semibold text-amber-700 dark:text-amber-400 mb-3 flex items-center gap-2">
            <AlertTriangle className="w-4 h-4" />
            Iteration Protocol — Verify FAIL 시
          </h4>
          <div className="flex items-center gap-2 flex-wrap text-xs">
            <span className="rounded px-2 py-1 bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-400">FAIL</span>
            <span className="text-gray-400">→</span>
            <span className="rounded px-2 py-1 bg-green-100 dark:bg-green-900/30 text-green-700 dark:text-green-400">Build (retry 1)</span>
            <span className="text-gray-400">→</span>
            <span className="rounded px-2 py-1 bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-400">Verify</span>
            <span className="text-gray-400">→</span>
            <span className="rounded px-2 py-1 bg-green-100 dark:bg-green-900/30 text-green-700 dark:text-green-400">Build (retry 2)</span>
            <span className="text-gray-400">→</span>
            <span className="rounded px-2 py-1 bg-red-100 dark:bg-red-900/30 text-red-700 dark:text-red-400">Verify</span>
            <span className="text-gray-400">→</span>
            <span className="rounded px-2 py-1 bg-yellow-100 dark:bg-yellow-900/30 text-yellow-700 dark:text-yellow-400 font-bold">인간 에스컬레이션</span>
          </div>
          <p className="text-xs text-amber-600 dark:text-amber-500 mt-2">동일 Must-Fix가 3회 반복되면 즉시 에스컬레이션. 출력에 Iteration N/3 명시.</p>
        </div>

        {/* Routing Summary */}
        <div className="rounded-xl border border-gray-200 dark:border-gray-700 overflow-hidden">
          <table className="w-full text-xs">
            <thead className="bg-gray-50 dark:bg-gray-800">
              <tr>
                <th className="text-left px-3 py-2 font-semibold text-gray-700 dark:text-gray-300">요청 유형</th>
                <th className="text-left px-3 py-2 font-semibold text-gray-700 dark:text-gray-300">라우팅 경로</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-gray-100 dark:divide-gray-700/50">
              {[
                { type: '새 기능 구현', path: 'triage → plan → build → verify → review' },
                { type: '아키텍처 변경', path: 'triage → plan (필수) → build → verify' },
                { type: 'UI 구현 (스펙 기반)', path: 'triage → ux (Mode B) → build → verify' },
                { type: '고객 시연용 목업', path: 'triage → ux (Mode A: FDE) → (verify)' },
                { type: '버그 수정', path: 'triage → build → verify' },
                { type: '품질/보안 검증만', path: 'verify' },
                { type: '작업 리뷰', path: 'review' },
              ].map(row => (
                <tr key={row.type} className="hover:bg-gray-50 dark:hover:bg-gray-800/50">
                  <td className="px-3 py-2 font-medium text-gray-700 dark:text-gray-300 whitespace-nowrap">{row.type}</td>
                  <td className="px-3 py-2 text-gray-500 dark:text-gray-400 font-mono">{row.path}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Section>

      {/* ── 트랙별 상세 ── */}
      <Section title="트랙별 상세" icon={GitBranch}>
        <div className="space-y-3">
          {tracks.map(track => (
            <div key={track.id} className={clsx('rounded-xl border-2 p-4', colorMap[track.color])}>
              <div className="flex items-start justify-between gap-3 mb-2">
                <div className="flex items-center gap-2">
                  <code className={clsx('text-sm font-bold font-mono', labelColorMap[track.color])}>
                    gido:harness:{track.id}
                  </code>
                  <Badge text={track.role} color={track.color === 'orange' ? 'yellow' : track.color === 'teal' ? 'blue' : track.color} />
                </div>
              </div>
              <p className="text-xs text-gray-600 dark:text-gray-400 mb-2 leading-relaxed">{track.desc}</p>
              <div className="flex flex-wrap gap-1">
                {track.tools.split(' ').map(t => (
                  <code key={t} className="text-[10px] bg-white/60 dark:bg-black/20 border border-gray-200 dark:border-gray-600 rounded px-1.5 py-0.5 text-gray-500 dark:text-gray-400">{t}</code>
                ))}
              </div>
            </div>
          ))}
        </div>
      </Section>

      {/* ── Coord 핵심 원칙 ── */}
      <Section title="Coord 핵심 원칙" icon={GitBranch}>
        <div className="space-y-3">
          <div className="rounded-lg border border-blue-200 dark:border-blue-800 bg-blue-50 dark:bg-blue-950/20 p-4">
            <h4 className="text-sm font-semibold text-blue-700 dark:text-blue-400 mb-2">Synthesis Before Dispatch</h4>
            <p className="text-xs text-gray-600 dark:text-gray-400 mb-3">
              Triage 결과를 그대로 전달하지 않는다. Coord가 직접 읽고 이해한 뒤, 파일 경로·스펙명·검증 포인트가 포함된 지시로 변환한다.
            </p>
            <CodeBlock>{`❌ WRONG: "Triage says feature, so → build"
✅ RIGHT: "auth-spec.md L14-32의 JWT 발급 요구사항 구현.
          선행조건: user-auth.md 존재 확인.
          완료기준: cargo test auth 통과 + clippy 경고 0"`}</CodeBlock>
          </div>

          <div className="rounded-lg border border-gray-200 dark:border-gray-700 p-4">
            <h4 className="text-sm font-semibold text-gray-900 dark:text-gray-100 mb-2">병렬 디스패치 규칙</h4>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-3 text-xs">
              <div className="rounded-lg bg-green-50 dark:bg-green-950/20 border border-green-200 dark:border-green-900 p-3">
                <p className="font-semibold text-green-700 dark:text-green-400 mb-1">병렬 가능</p>
                <p className="text-gray-600 dark:text-gray-400">plan ‖ ux (둘 다 코드 미작성)</p>
                <p className="text-gray-600 dark:text-gray-400">verify ‖ review (둘 다 read-only)</p>
              </div>
              <div className="rounded-lg bg-red-50 dark:bg-red-950/20 border border-red-200 dark:border-red-900 p-3">
                <p className="font-semibold text-red-700 dark:text-red-400 mb-1">직렬 필수</p>
                <p className="text-gray-600 dark:text-gray-400">triage → plan → build</p>
                <p className="text-gray-600 dark:text-gray-400">build → verify</p>
              </div>
            </div>
          </div>
        </div>
      </Section>

      {/* ── Verify 판정 기준 ── */}
      <Section title="Verify 판정 기준" icon={GitBranch}>
        <div className="grid grid-cols-1 md:grid-cols-3 gap-3 mb-4">
          <div className="rounded-lg border border-green-200 dark:border-green-800 bg-green-50 dark:bg-green-950/20 p-4">
            <CheckCircle className="w-5 h-5 text-green-600 mb-2" />
            <strong className="text-green-700 dark:text-green-400 text-sm">PASS</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">Must Fix 없음, Should Fix 3개 이하 → review 진행</p>
          </div>
          <div className="rounded-lg border border-yellow-200 dark:border-yellow-800 bg-yellow-50 dark:bg-yellow-950/20 p-4">
            <AlertTriangle className="w-5 h-5 text-yellow-600 mb-2" />
            <strong className="text-yellow-700 dark:text-yellow-400 text-sm">PARTIAL</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">Must Fix 없음, Should Fix 4개 이상 → build에 Should Fix 전달</p>
          </div>
          <div className="rounded-lg border border-red-200 dark:border-red-800 bg-red-50 dark:bg-red-950/20 p-4">
            <XCircle className="w-5 h-5 text-red-600 mb-2" />
            <strong className="text-red-700 dark:text-red-400 text-sm">FAIL</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">Must Fix 1개 이상 → build retry, Iteration +1</p>
          </div>
        </div>
        <div className="rounded-xl border border-gray-200 dark:border-gray-700 overflow-hidden mb-4">
          <table className="w-full text-xs">
            <thead className="bg-gray-50 dark:bg-gray-800">
              <tr>
                <th className="text-left px-3 py-2 font-semibold text-gray-700 dark:text-gray-300">게이트</th>
                <th className="text-left px-3 py-2 font-semibold text-gray-700 dark:text-gray-300">검증 내용</th>
                <th className="text-left px-3 py-2 font-semibold text-gray-700 dark:text-gray-300">프로브</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-gray-100 dark:divide-gray-700/50">
              {[
                { gate: 'quality', desc: '코드 품질, 복잡도, 린트', probe: 'cargo clippy -- -D warnings' },
                { gate: 'security', desc: 'OWASP Top 10, 시크릿 노출', probe: 'grep -rn "unwrap()" + 하드코딩 검색' },
                { gate: 'spec', desc: 'EARS + RFC 2119 준수', probe: '구현 vs spec 1:1 대조' },
                { gate: 'verify', desc: '테스트 통과, 빌드 성공', probe: 'cargo test -- --nocapture' },
              ].map(row => (
                <tr key={row.gate} className="hover:bg-gray-50 dark:hover:bg-gray-800/50">
                  <td className="px-3 py-2 font-medium text-gray-700 dark:text-gray-300">{row.gate}</td>
                  <td className="px-3 py-2 text-gray-500 dark:text-gray-400">{row.desc}</td>
                  <td className="px-3 py-2 text-gray-500 dark:text-gray-400 font-mono">{row.probe}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <div className="rounded-lg border border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-800 p-3 text-xs text-gray-600 dark:text-gray-400">
          <strong>증거 원칙:</strong> 모든 지적에 <code className="bg-white dark:bg-gray-700 px-1 rounded">file:line</code> 또는 터미널 출력을 첨부해야 유효. 주장만 있는 지적은 무효 처리.
        </div>
      </Section>

      {/* ── UX 모드 분기 ── */}
      <Section title="UX 트랙 — 두 모드" icon={GitBranch}>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div className="rounded-xl border-2 border-orange-300 dark:border-orange-700 bg-orange-50 dark:bg-orange-950/20 p-4">
            <div className="flex items-center gap-2 mb-2">
              <Badge text="Mode A" color="yellow" />
              <span className="text-sm font-semibold text-orange-700 dark:text-orange-300">FDE Prototype</span>
            </div>
            <p className="text-xs text-gray-600 dark:text-gray-400 mb-3">고객 시연/PT용 독립 HTML 목업</p>
            <ul className="text-xs text-gray-600 dark:text-gray-400 space-y-1">
              <li>• 기술 스택: HTML/CSS/JS (_vendor/fde) <strong>고정</strong></li>
              <li>• 출력: <code className="bg-white/60 dark:bg-black/20 px-1 rounded">.gido/prototypes/</code></li>
              <li>• 실제 프로젝트 코드베이스와 무관</li>
              <li>• fde:brainstorm → fde:generate → fde:serve</li>
            </ul>
          </div>
          <div className="rounded-xl border-2 border-teal-300 dark:border-teal-700 bg-teal-50 dark:bg-teal-950/20 p-4">
            <div className="flex items-center gap-2 mb-2">
              <Badge text="Mode B" color="blue" />
              <span className="text-sm font-semibold text-teal-700 dark:text-teal-300">Spec-Driven Implementation</span>
            </div>
            <p className="text-xs text-gray-600 dark:text-gray-400 mb-3">스펙에 정의된 시스템 UI 실제 구현</p>
            <ul className="text-xs text-gray-600 dark:text-gray-400 space-y-1">
              <li>• 기술 스택: 스펙/프로젝트 파일에서 결정</li>
              <li>• FDE 스킬 <strong>미사용</strong></li>
              <li>• 출력: 컴포넌트 설계 문서 → build 핸드오프</li>
              <li>• 스택 미명시 시 plan 트랙 선행 필요</li>
            </ul>
          </div>
        </div>
      </Section>
    </div>
  );
}

function FdeTab() {
  const fdeSkills = [
    { cmd: 'gido:fde:brainstorm', desc: 'BRIEF 입력 → UX 전략, UI 구조, 컴포넌트 체계 설계' },
    { cmd: 'gido:fde:generate', desc: '설계 문서 → 프레젠테이션급 HTML/CSS/JS 프로토타입 생성' },
    { cmd: 'gido:fde:serve', desc: '생성된 프로토타입을 로컬 서버에서 미리보기' },
    { cmd: 'gido:fde:export', desc: '프로토타입을 정적 HTML로 내보내기' },
    { cmd: 'gido:fde:verify', desc: 'FDE 산출물 검증' },
    { cmd: 'gido:fde:list', desc: 'FDE 프로젝트 목록 조회' },
  ];

  return (
    <div>
      <Section title="FDE (Frontend Design Engineering)" icon={Boxes}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-4">
          FDE는 BRIEF(요구사항)를 받아 UX 전략, UI 구조, 컴포넌트 체계를 설계하고,
          프레젠테이션급 HTML/CSS/JS 프로토타입을 직접 생성하는 시스템입니다.
        </p>
      </Section>

      <Section title="FDE 워크플로우" icon={Boxes}>
        <div className="space-y-3 mb-4">
          <div className="flex gap-3 items-start">
            <span className="shrink-0 w-7 h-7 rounded-full bg-blue-500 text-white flex items-center justify-center text-sm font-bold">1</span>
            <div>
              <h4 className="font-medium text-gray-900 dark:text-gray-100 text-sm">Brainstorm (설계)</h4>
              <p className="text-xs text-gray-500">BRIEF 분석 → 트랙 분류 → UX 전략 → UI 구조 → 컴포넌트 체계 설계</p>
            </div>
          </div>
          <div className="flex gap-3 items-start">
            <span className="shrink-0 w-7 h-7 rounded-full bg-green-500 text-white flex items-center justify-center text-sm font-bold">2</span>
            <div>
              <h4 className="font-medium text-gray-900 dark:text-gray-100 text-sm">Generate (생성)</h4>
              <p className="text-xs text-gray-500">설계 문서 기반 → HTML/CSS/JS 프로토타입 자동 생성</p>
            </div>
          </div>
          <div className="flex gap-3 items-start">
            <span className="shrink-0 w-7 h-7 rounded-full bg-purple-500 text-white flex items-center justify-center text-sm font-bold">3</span>
            <div>
              <h4 className="font-medium text-gray-900 dark:text-gray-100 text-sm">Serve & Export (미리보기/내보내기)</h4>
              <p className="text-xs text-gray-500">로컬 서버에서 실시간 미리보기 또는 정적 HTML로 내보내기</p>
            </div>
          </div>
        </div>
        <CodeBlock lang="bash">{`# 전체 워크플로우
gido:fde:brainstorm → gido:fde:generate → gido:fde:serve

# 개별 실행
gido:fde:brainstorm    # BRIEF → 설계 문서
gido:fde:generate      # 설계 → 프로토타입
gido:fde:export        # 정적 HTML 내보내기`}</CodeBlock>
      </Section>

      <Section title="실행 트랙" icon={Boxes}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-3">
          서비스 유형에 따라 3개 트랙으로 자동 분류됩니다:
        </p>
        <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
          <div className="rounded-lg border border-blue-200 dark:border-blue-900/50 bg-blue-50 dark:bg-blue-950/20 p-3">
            <strong className="text-blue-700 dark:text-blue-400">Track 1</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">웹 애플리케이션 — SPA, 대시보드, 관리도구</p>
          </div>
          <div className="rounded-lg border border-green-200 dark:border-green-900/50 bg-green-50 dark:bg-green-950/20 p-3">
            <strong className="text-green-700 dark:text-green-400">Track 2</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">랜딩/마케팅 — 소개 페이지, 프로모션</p>
          </div>
          <div className="rounded-lg border border-purple-200 dark:border-purple-900/50 bg-purple-50 dark:bg-purple-950/20 p-3">
            <strong className="text-purple-700 dark:text-purple-400">Track 3</strong>
            <p className="text-xs text-gray-600 dark:text-gray-400 mt-1">문서/리포트 — 기술 문서, 분석 리포트</p>
          </div>
        </div>
      </Section>

      <Section title="FDE 스킬 목록" icon={Boxes}>
        <div className="space-y-1">
          {fdeSkills.map(s => (
            <div key={s.cmd} className="flex items-start gap-3 py-1.5 border-b border-gray-100 dark:border-gray-700/50 last:border-0">
              <code className="shrink-0 text-xs font-mono text-purple-600 dark:text-purple-400 bg-purple-50 dark:bg-purple-950/30 px-2 py-0.5 rounded">{s.cmd}</code>
              <span className="text-sm text-gray-500 dark:text-gray-400">{s.desc}</span>
            </div>
          ))}
        </div>
      </Section>
    </div>
  );
}

// ─── 비교 분석 탭 ──────────────────────────────────────────

function CompareTab() {
  type CellColor = 'green' | 'blue' | 'yellow' | 'red' | 'gray' | 'purple' | null;
  type Row = { dim: string; gido: string; gstack: string; superpowers: string; ecc: string };

  function ComparisonTable({ title, icon: Icon, rows }: { title: string; icon: React.ElementType; rows: Row[] }) {
    return (
      <Section title={title} icon={Icon}>
        <div className="overflow-x-auto">
          <table className="w-full text-xs border-collapse">
            <thead>
              <tr className="bg-gray-50 dark:bg-gray-800">
                <th className="text-left px-3 py-2 font-semibold text-gray-700 dark:text-gray-300 border-b border-gray-200 dark:border-gray-700 w-[120px]">차원</th>
                <th className="text-left px-3 py-2 font-semibold text-blue-700 dark:text-blue-400 border-b border-gray-200 dark:border-gray-700">GIDO</th>
                <th className="text-left px-3 py-2 font-semibold text-gray-700 dark:text-gray-300 border-b border-gray-200 dark:border-gray-700">gstack</th>
                <th className="text-left px-3 py-2 font-semibold text-gray-700 dark:text-gray-300 border-b border-gray-200 dark:border-gray-700">superpowers</th>
                <th className="text-left px-3 py-2 font-semibold text-gray-700 dark:text-gray-300 border-b border-gray-200 dark:border-gray-700">ECC</th>
              </tr>
            </thead>
            <tbody>
              {rows.map((r, i) => (
                <tr key={i} className="hover:bg-gray-50 dark:hover:bg-gray-800/50 border-b border-gray-100 dark:border-gray-700/50">
                  <td className="px-3 py-2 font-medium text-gray-900 dark:text-gray-100 whitespace-nowrap">{r.dim}</td>
                  <td className="px-3 py-2 text-blue-700 dark:text-blue-400 font-medium">{r.gido}</td>
                  <td className="px-3 py-2 text-gray-600 dark:text-gray-400">{r.gstack}</td>
                  <td className="px-3 py-2 text-gray-600 dark:text-gray-400">{r.superpowers}</td>
                  <td className="px-3 py-2 text-gray-600 dark:text-gray-400">{r.ecc}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Section>
    );
  }

  const identityRows: Row[] = [
    { dim: '정체성', gido: '스펙 주도 개발 CLI', gstack: '가상 엔지니어링 팀', superpowers: 'AI 행동 교정 프로토콜', ecc: '플러그인 생태계' },
    { dim: '작성자', gido: 'acc0mplish', gstack: 'Garry Tan (YC)', superpowers: 'Jesse Vincent', ecc: 'Affaan Mustafa' },
    { dim: '언어', gido: 'Rust (네이티브)', gstack: 'Shell/Markdown', superpowers: 'Markdown 스킬', ecc: 'TypeScript/Shell' },
    { dim: '런타임', gido: '독립 CLI + Claude Code', gstack: 'Claude Code 전용', superpowers: '6개 플랫폼', ecc: '6개 플랫폼' },
  ];

  const archRows: Row[] = [
    { dim: '에이전트', gido: '13 전문 에이전트', gstack: '6 가상 역할', superpowers: '스킬 체인 (0)', ecc: '48 에이전트' },
    { dim: '스킬/명령', gido: '27 스킬 + 24 명령', gstack: '23 슬래시 명령', superpowers: '14 스킬', ecc: '183 스킬 + 79 명령' },
    { dim: '독립성', gido: 'Rust 바이너리 독립', gstack: 'Claude Code 종속', superpowers: 'Claude Code 종속', ecc: 'npm + Claude 플러그인' },
  ];

  const specRows: Row[] = [
    { dim: '요구사항 표기', gido: 'EARS + RFC 2119', gstack: '없음', superpowers: '없음', ecc: '없음' },
    { dim: '티어 시스템', gido: 'MVP/Core/Product/RFP', gstack: '없음', superpowers: '없음', ecc: '없음' },
    { dim: '스펙-코드 매핑', gido: '자동 추적', gstack: '없음', superpowers: '없음', ecc: '없음' },
    { dim: '품질 분석', gido: 'TRUST+ 10차원', gstack: '없음', superpowers: '없음', ecc: 'AgentShield 보안' },
  ];

  const devRows: Row[] = [
    { dim: 'TDD', gido: '헌법 강제', gstack: '권장', superpowers: 'Iron Law 강제', ecc: '권장' },
    { dim: '브레인스토밍', gido: 'HADA 5에이전트', gstack: 'office-hours (가상 회의)', superpowers: 'Socratic 1:1 대화', ecc: '다수 스킬' },
    { dim: '코드 리뷰', gido: 'HADA 3단계', gstack: '/review + /qa 이중', superpowers: '2단계 (spec+quality)', ecc: 'AgentShield 자동' },
    { dim: '병렬 개발', gido: 'Sponte 자율 실험', gstack: 'Conductor 10-15 스프린트', superpowers: 'git worktree', ecc: 'PM2 멀티 에이전트' },
  ];

  const compRows: Row[] = [
    { dim: '법적 준수', gido: 'K-LAW (한국 AI 기본법)', gstack: 'OpenClaw 보안 감사', superpowers: '없음', ecc: 'AgentShield 보안' },
    { dim: 'PII 보호', gido: 'ABSOLUTE 차단 (7개 규칙)', gstack: '없음', superpowers: '없음', ecc: 'AgentShield' },
    { dim: '딥페이크', gido: 'ABSOLUTE 표시 의무', gstack: '없음', superpowers: '없음', ecc: '없음' },
    { dim: '위험 평가', gido: '자동 위험도 스코어링', gstack: '없음', superpowers: '없음', ecc: '없음' },
  ];

  const learnRows: Row[] = [
    { dim: '학습 시스템', gido: 'MUSE (Rust 네이티브)', gstack: 'taste memory', superpowers: '없음', ecc: 'Instinct v2' },
    { dim: '학습 임계값', gido: '500회 / 95% (엄격)', gstack: '사용자 취향', superpowers: '없음', ecc: '3회 / 0.7+ (민첩)' },
    { dim: '자동 진화', gido: '스킬/규칙/훅 생성', gstack: '없음', superpowers: '없음', ecc: 'command/skill/agent' },
    { dim: '실험 루프', gido: 'Sponte (KEEP/DISCARD/CRASH)', gstack: '없음', superpowers: '없음', ecc: '없음' },
  ];

  const rankRows = [
    { dim: '스펙 관리', ranks: ['GIDO', '—', '—', '—'] },
    { dim: '법적 컴플라이언스', ranks: ['GIDO', 'ECC', '—', '—'] },
    { dim: '자기 학습 (엄격)', ranks: ['GIDO', '—', '—', '—'] },
    { dim: '자기 학습 (민첩)', ranks: ['ECC', '—', '—', '—'] },
    { dim: '병렬 개발', ranks: ['gstack', 'ECC', 'superpowers', 'GIDO'] },
    { dim: '크로스 플랫폼', ranks: ['ECC', 'superpowers', '—', '—'] },
    { dim: 'TDD 강제', ranks: ['superpowers', 'GIDO', '—', '—'] },
    { dim: 'UI 프로토타이핑', ranks: ['GIDO', 'gstack', '—', '—'] },
    { dim: '생태계 규모', ranks: ['ECC', '—', '—', '—'] },
    { dim: '독립성', ranks: ['GIDO', '—', '—', '—'] },
  ];

  const diffItems = [
    'EARS + RFC 2119 요구사항 표기법',
    '티어 시스템 (MVP/Core/Product/RFP)',
    'K-LAW 한국 AI 기본법 준수',
    'TRUST+ 10차원 품질 분석',
    'Sponte 자율 실험 루프',
    '스펙-코드 매핑 추적',
    'Rust 네이티브 독립 실행',
    'FDE 프로토타이핑 파이프라인',
  ];

  return (
    <div>
      <Section title="4자 비교: GIDO vs gstack vs superpowers vs ECC" icon={GitCompare}>
        <p className="text-sm text-gray-600 dark:text-gray-400 mb-2">
          gstack (Garry Tan), superpowers (Jesse Vincent), everything-claude-code (Affaan Mustafa)와 GIDO의 기능 비교.
        </p>
      </Section>

      <ComparisonTable title="핵심 정체성" icon={GitCompare} rows={identityRows} />
      <ComparisonTable title="아키텍처" icon={GitCompare} rows={archRows} />
      <ComparisonTable title="스펙 관리" icon={GitCompare} rows={specRows} />
      <ComparisonTable title="개발 방법론" icon={GitCompare} rows={devRows} />
      <ComparisonTable title="컴플라이언스/보안" icon={GitCompare} rows={compRows} />
      <ComparisonTable title="자기 학습" icon={GitCompare} rows={learnRows} />

      <Section title="종합 랭킹" icon={GitCompare}>
        <div className="overflow-x-auto">
          <table className="w-full text-xs border-collapse">
            <thead>
              <tr className="bg-gray-50 dark:bg-gray-800">
                <th className="text-left px-3 py-2 font-semibold text-gray-700 dark:text-gray-300 border-b border-gray-200 dark:border-gray-700">차원</th>
                <th className="text-center px-3 py-2 font-semibold text-yellow-600 dark:text-yellow-400 border-b border-gray-200 dark:border-gray-700">1위</th>
                <th className="text-center px-3 py-2 font-semibold text-gray-500 border-b border-gray-200 dark:border-gray-700">2위</th>
                <th className="text-center px-3 py-2 font-semibold text-gray-500 border-b border-gray-200 dark:border-gray-700">3위</th>
                <th className="text-center px-3 py-2 font-semibold text-gray-500 border-b border-gray-200 dark:border-gray-700">4위</th>
              </tr>
            </thead>
            <tbody>
              {rankRows.map((r, i) => (
                <tr key={i} className="hover:bg-gray-50 dark:hover:bg-gray-800/50 border-b border-gray-100 dark:border-gray-700/50">
                  <td className="px-3 py-2 font-medium text-gray-900 dark:text-gray-100">{r.dim}</td>
                  {r.ranks.map((rank, j) => (
                    <td key={j} className="px-3 py-2 text-center">
                      {rank === '—' ? (
                        <span className="text-gray-300 dark:text-gray-600">—</span>
                      ) : rank === 'GIDO' ? (
                        <Badge text={rank} color="blue" />
                      ) : (
                        <span className="text-gray-600 dark:text-gray-400">{rank}</span>
                      )}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Section>

      <Section title="GIDO만의 고유 차별점 (8가지)" icon={GitCompare}>
        <p className="text-sm text-gray-500 dark:text-gray-400 mb-3">
          gstack, superpowers, ECC 어디에도 없는 GIDO 독자 기능:
        </p>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
          {diffItems.map((item, i) => (
            <div key={i} className="flex items-center gap-2 rounded-lg border border-blue-200 dark:border-blue-800 bg-blue-50 dark:bg-blue-950/20 px-3 py-2">
              <span className="shrink-0 w-5 h-5 rounded-full bg-blue-500 text-white flex items-center justify-center text-[10px] font-bold">{i + 1}</span>
              <span className="text-xs font-medium text-blue-700 dark:text-blue-300">{item}</span>
            </div>
          ))}
        </div>
      </Section>

      <Section title="시사점" icon={GitCompare}>
        <div className="space-y-3">
          {[
            { tool: 'gstack', learn: 'Conductor 병렬 스프린트, 브라우저 QA, taste memory', give: 'EARS 스펙 표준, K-LAW 컴플라이언스' },
            { tool: 'superpowers', learn: 'Iron Law TDD, 2단계 코드 리뷰, git worktree', give: 'HADA 다각화, Sponte 자율 실험' },
            { tool: 'ECC', learn: '크로스 플랫폼 어댑터, 민첩한 Instinct 학습, 마켓플레이스', give: 'TRUST+ 품질 분석, Rust 네이티브 성능' },
          ].map(row => (
            <div key={row.tool} className="rounded-xl border border-gray-200 dark:border-gray-700 p-4">
              <h4 className="font-semibold text-gray-900 dark:text-gray-100 text-sm mb-2">{row.tool}</h4>
              <div className="grid grid-cols-1 md:grid-cols-2 gap-3 text-xs">
                <div>
                  <span className="font-medium text-gray-700 dark:text-gray-300">배울 점: </span>
                  <span className="text-gray-500 dark:text-gray-400">{row.learn}</span>
                </div>
                <div>
                  <span className="font-medium text-blue-700 dark:text-blue-400">기여할 점: </span>
                  <span className="text-gray-500 dark:text-gray-400">{row.give}</span>
                </div>
              </div>
            </div>
          ))}
        </div>
      </Section>
    </div>
  );
}

// ─── 메인 페이지 ──────────────────────────────────────────

const tabContent: Record<TabId, () => React.ReactNode> = {
  start: StartTab,
  spec: SpecTab,
  cli: CliTab,
  ids: IdsTab,
  tiers: TiersTab,
  trust: TrustTab,
  constitution: ConstitutionTab,
  skills: SkillsTab,
  harness: HarnessTab,
  fde: FdeTab,
  muse: MuseTab,
  copula: CopulaTab,
  sponte: SponteTab,
  ailaw: AiLawTab,
  compare: CompareTab,
};

export function Guide() {
  const [activeTab, setActiveTab] = useState<TabId>('start');

  const Content = tabContent[activeTab];

  return (
    <div className="h-full flex flex-col">
      <Header title="가이드" />

      <div className="flex-1 overflow-hidden flex">
        {/* 콘텐츠 */}
        <div className="flex-1 overflow-y-auto p-6">
          <div className="max-w-4xl">
            <Content />
          </div>
        </div>

        {/* 우측 네비게이터 */}
        <nav className="shrink-0 w-48 border-l border-gray-200 dark:border-gray-700 bg-gray-50/50 dark:bg-gray-800/30 overflow-y-auto">
          <div className="p-3">
            <p className="text-[10px] font-semibold uppercase tracking-wider text-gray-400 dark:text-gray-500 mb-2 px-2">목차</p>
            <ul className="space-y-0.5">
              {tabs.map(tab => {
                const Icon = tab.icon;
                const active = activeTab === tab.id;
                return (
                  <li key={tab.id}>
                    <button
                      onClick={() => setActiveTab(tab.id)}
                      className={clsx(
                        'w-full flex items-center gap-2 rounded-md px-2.5 py-2 text-[13px] font-medium transition-colors text-left',
                        active
                          ? 'bg-blue-500 text-white'
                          : 'text-gray-600 dark:text-gray-400 hover:bg-gray-100 dark:hover:bg-gray-700/50'
                      )}
                    >
                      <Icon className="w-3.5 h-3.5 shrink-0" />
                      {tab.label}
                    </button>
                  </li>
                );
              })}
            </ul>
          </div>
        </nav>
      </div>
    </div>
  );
}

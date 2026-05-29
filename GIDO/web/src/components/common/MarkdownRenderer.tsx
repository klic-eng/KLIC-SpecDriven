import { useState } from 'react';
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import type { Components } from 'react-markdown';
import { MermaidDiagram } from './MermaidDiagram';
import { CanonicalMarkdown } from './markdown/CanonicalMarkdown';
import { extractText, stripFrontmatter } from './markdown/text';
import { ChevronDown, ChevronRight } from 'lucide-react';
import {
  FileText,
  Database,
  Link2,
  AlertTriangle,
  Gauge,
  Shield,
  TestTube,
  Accessibility,
  Server,
  Wrench,
  User,
  Layers,
} from 'lucide-react';
import clsx from 'clsx';

interface MarkdownRendererProps {
  content: string;
  highlightRequirements?: boolean;
  collapsibleSections?: boolean;  // h2 섹션을 접기 가능하게
  defaultCollapsed?: boolean;     // 기본값: 접힌 상태
  compact?: boolean;              // 패널/사이드바용 작은 글씨
}

// 카테고리별 아이콘 매핑 (12-카테고리 시스템)
const CATEGORY_ICONS: Record<string, React.ReactNode> = {
  'G-SFR': <FileText className="w-4 h-4" />,   // 기능 (Functional)
  'G-DAR': <Database className="w-4 h-4" />,   // 데이터 (Data)
  'G-INR': <Link2 className="w-4 h-4" />,      // 인터페이스 (Interface)
  'G-SIR': <Link2 className="w-4 h-4" />,      // 인터페이스 별칭 (System Interface)
  'G-COR': <AlertTriangle className="w-4 h-4" />, // 제약 (Constraint)
  'G-PER': <Gauge className="w-4 h-4" />,      // 성능 (Performance)
  'G-SER': <Shield className="w-4 h-4" />,     // 보안 (Security)
  'G-TER': <TestTube className="w-4 h-4" />,   // 테스트 (Test)
  'G-ACR': <Accessibility className="w-4 h-4" />, // 접근성 (Accessibility)
  'G-OPR': <Server className="w-4 h-4" />,     // 운영 (Operations)
  'G-MNR': <Wrench className="w-4 h-4" />,     // 유지보수 (Maintenance)
  'G-USR': <User className="w-4 h-4" />,       // 사용자경험 (UX)
  'G-SUR': <Layers className="w-4 h-4" />,     // 지속가능성 (Sustainability)
};

// 티어별 스타일
const TIER_STYLES: Record<string, { bg: string; border: string; icon: string }> = {
  mvp: { bg: 'bg-green-50 dark:bg-green-900/20', border: 'border-green-300 dark:border-green-700', icon: '🟢' },
  core: { bg: 'bg-blue-50 dark:bg-blue-900/20', border: 'border-blue-300 dark:border-blue-700', icon: '🔵' },
  product: { bg: 'bg-yellow-50 dark:bg-yellow-900/20', border: 'border-yellow-300 dark:border-yellow-700', icon: '🟡' },
  rfp: { bg: 'bg-red-50 dark:bg-red-900/20', border: 'border-red-300 dark:border-red-700', icon: '🔴' },
};

// 요구사항 ID 하이라이트 함수
function highlightRequirementIds(text: string): string {
  // G-XXX-YYY-NNN 패턴 감지
  return text.replace(
    /\[?(G-[A-Z]{3}-[A-Z]+-\d{3})\]?/g,
    (_match, id) => {
      // 티어 판단 (이모지 기반)
      if (text.includes('🟢') && text.includes(id)) {
        return `<span class="req-mvp">${id}</span>`;
      } else if (text.includes('🔵') && text.includes(id)) {
        return `<span class="req-core">${id}</span>`;
      } else if (text.includes('🟡') && text.includes(id)) {
        return `<span class="req-product">${id}</span>`;
      } else if (text.includes('🔴') && text.includes(id)) {
        return `<span class="req-rfp">${id}</span>`;
      }
      return `<span class="req-mvp">${id}</span>`;
    }
  );
}

// EARS 키워드 하이라이트 함수 (요구사항 카드 외부에서 사용)
function highlightEarsKeywords(text: string): string {
  return text
    .replace(/\b(WHEN)\b/g, '<span class="ears-when">$1</span>')
    .replace(/\b(THE SYSTEM)\b/gi, '<span class="ears-system">$1</span>')
    .replace(/\b(SHALL|MUST)\b/g, '<span class="ears-must">$1</span>')
    .replace(/\b(SHOULD)\b/g, '<span class="ears-should">$1</span>')
    .replace(/\b(MAY)\b/g, '<span class="ears-may">$1</span>');
}

// 요구사항 텍스트에서 EARS/RFC 2119 보일러플레이트 제거 → 핵심 내용만 추출
function stripEarsBoilerplate(text: string): { reqId: string; cleanText: string } {
  // 요구사항 ID 추출
  const idMatch = text.match(/\*{0,2}\[(G-[A-Z]{2,5}(?:-[A-Z]+)*-\d{3})\]\*{0,2}/);
  const reqId = idMatch ? idMatch[1] : '';

  // RFC 2119 키워드 (bold/괄호/단독 모든 형태)
  const RFC_KW = '\\*{0,2}(?:SHALL\\s+NOT|MUST\\s+NOT|SHALL|MUST|SHOULD|MAY)\\*{0,2}';

  const cleaned = text
    // 티어 이모지 제거
    .replace(/^[🟢🔵🟡🔴]\s*/u, '')
    // 요구사항 ID 제거 (뱃지로 분리 표시)
    .replace(/\*{0,2}\[G-[A-Z]{2,5}(?:-[A-Z]+)*-\d{3}\]\*{0,2}/g, '')
    // 티어 라벨 제거
    .replace(/\b(MVP|Core|Product|RFP)\b/g, '')
    // EARS 트리거 키워드 제거 (뒤의 조건 텍스트는 유지)
    .replace(/\bWhen\s+/gi, '')
    .replace(/\bWhile\s+/gi, '')
    .replace(/\bWhere\s+/gi, '')
    .replace(/\bIf\s+/gi, '')
    // 한국어: "시스템은 **SHALL**" 패턴
    .replace(new RegExp(`,?\\s*시스템은\\s*${RFC_KW}\\s*`, 'gi'), '')
    // 영어: ", the system **SHALL**" / ", THE SYSTEM **SHALL**" 패턴
    .replace(new RegExp(`,?\\s*(?:the\\s+)?system\\s*${RFC_KW}\\s*`, 'gi'), '')
    .replace(new RegExp(`,?\\s*THE\\s+SYSTEM\\s*${RFC_KW}\\s*`, 'gi'), '')
    // 독립 RFC 키워드: "(SHALL)", "**SHALL**", "(SHOULD)" 등
    .replace(new RegExp(`\\(?${RFC_KW}\\)?\\s*`, 'gi'), ' ')
    // 끝맺음 제거
    .replace(/해야\s*한다\.?\s*$/g, '')
    .replace(/할\s*수\s*있다\.?\s*$/g, '')
    .replace(/\.\s*$/g, '')
    // 정리
    .replace(/\s{2,}/g, ' ')
    .replace(/^[,\s]+/, '')
    .trim();

  return { reqId, cleanText: cleaned };
}

// 요구사항 카드 컴포넌트
function RequirementCard({ children, tier, reqId }: { children: React.ReactNode; tier: string; reqId?: string }) {
  const style = TIER_STYLES[tier] || TIER_STYLES.mvp;
  const text = extractText(children);
  const categoryMatch = text.match(/G-([A-Z]{3})/);
  const category = categoryMatch ? `G-${categoryMatch[1]}` : 'G-SFR';
  const icon = CATEGORY_ICONS[category] || <FileText className="w-4 h-4" />;

  return (
    <div className={`req-card ${style.bg} ${style.border} border-l-4 rounded-r-lg p-4 my-3`} data-req-id={reqId}>
      <div className="flex items-start gap-3">
        <div className="flex-shrink-0 mt-0.5 text-gray-500 dark:text-gray-400">
          {icon}
        </div>
        <div className="flex-1 min-w-0">
          {children}
        </div>
      </div>
    </div>
  );
}

// 섹션별 접기 가능한 렌더러
function CollapsibleSection({
  title,
  content,
  defaultOpen,
  isReference,
  components,
}: {
  title: string;
  content: string;
  defaultOpen: boolean;
  isReference?: boolean;
  components: Components;
}) {
  const [isOpen, setIsOpen] = useState(defaultOpen);
  const sectionNumber = title.match(/^\d+/)?.[0];
  const sectionTitle = title.replace(/^\d+\.\s*/, '');

  // 요구사항 개수 카운트
  const reqCount = (content.match(/G-[A-Z]+-[A-Z]+-\d{3}/g) || []).length;

  return (
    <div className={clsx('collapsible-section mb-4', isReference && 'reference-section')}>
      <button type="button" aria-label="섹션 접기/펼치기"
        onClick={() => setIsOpen(!isOpen)}
        className={clsx(
          'w-full flex items-center justify-between gap-2 py-2 px-3 rounded-lg transition-colors cursor-pointer select-none',
          isReference
            ? 'bg-gray-50 dark:bg-gray-800/50 hover:bg-gray-100 dark:hover:bg-gray-800 border border-dashed border-gray-300 dark:border-gray-600'
            : 'bg-gray-100 dark:bg-gray-700/50 hover:bg-gray-200 dark:hover:bg-gray-700'
        )}
      >
        <div className="flex items-center gap-2">
          {isOpen ? (
            <ChevronDown className="w-5 h-5 text-gray-500" />
          ) : (
            <ChevronRight className="w-5 h-5 text-gray-500" />
          )}
          {sectionNumber && (
            <span className="bg-blue-500 text-white px-2 py-0.5 rounded text-sm font-bold">
              {sectionNumber}
            </span>
          )}
          <span className="font-bold text-lg text-gray-900 dark:text-gray-100">
            {sectionTitle}
          </span>
        </div>
        {reqCount > 0 && (
          <span className="px-2 py-0.5 rounded-full text-xs font-medium bg-blue-100 text-blue-800 dark:bg-blue-900/30 dark:text-blue-400">
            {reqCount}개 요구사항
          </span>
        )}
      </button>

      <div
        className={clsx(
          'overflow-hidden transition-all duration-75',
          isOpen ? 'max-h-[10000px] opacity-100' : 'max-h-0 opacity-0'
        )}
      >
        <div className="pt-3 pl-2 border-l-2 border-gray-200 dark:border-gray-700 ml-2">
          <ReactMarkdown remarkPlugins={[remarkGfm]} components={components}>
            {content}
          </ReactMarkdown>
        </div>
      </div>
    </div>
  );
}

// 콘텐츠를 h2 섹션별로 분할
function splitBySections(content: string): { intro: string; sections: { title: string; content: string; autoCollapsed: boolean }[] } {
  // 먼저 frontmatter 제거
  const cleanContent = stripFrontmatter(content);
  const lines = cleanContent.split('\n');
  const sections: { title: string; content: string; autoCollapsed: boolean }[] = [];
  let intro = '';
  let currentSection: { title: string; lines: string[]; autoCollapsed: boolean } | null = null;

  for (const line of lines) {
    const h2Match = line.match(/^##\s+(.+)$/);
    if (h2Match) {
      if (currentSection) {
        sections.push({ title: currentSection.title, content: currentSection.lines.join('\n'), autoCollapsed: currentSection.autoCollapsed });
      }
      const rawTitle = h2Match[1];
      const autoCollapsed = /<!--\s*collapsible\s*-->/.test(rawTitle);
      const cleanTitle = rawTitle.replace(/\s*<!--\s*collapsible\s*-->\s*/g, '').replace(/<!--\s*end-collapsible\s*-->/g, '').trim();
      currentSection = { title: cleanTitle, lines: [], autoCollapsed };
    } else if (currentSection) {
      // end-collapsible 마커는 렌더링에서 제거
      if (!/^\s*<!--\s*end-collapsible\s*-->\s*$/.test(line)) {
        currentSection.lines.push(line);
      }
    } else {
      intro += line + '\n';
    }
  }

  if (currentSection) {
    sections.push({ title: currentSection.title, content: currentSection.lines.join('\n'), autoCollapsed: currentSection.autoCollapsed });
  }

  return { intro, sections };
}

export function MarkdownRenderer({
  content,
  highlightRequirements = false,
  collapsibleSections = false,
  defaultCollapsed = false,
  compact = false,
}: MarkdownRendererProps) {
  // User Story (US-XXX: As a ... I want ... So that ...) 라인 제거
  const filteredContent = content.replace(/^US-\d+:.+$\n?/gm, '');

  const components: Components = {
    // 코드 블록 - Mermaid 감지
    code({ className, children, ...props }) {
      const match = /language-(\w+)/.exec(className || '');
      const language = match ? match[1] : '';
      const codeString = String(children).replace(/\n$/, '');

      // Mermaid 다이어그램 렌더링
      if (language === 'mermaid') {
        return <MermaidDiagram chart={codeString} className="my-4" />;
      }

      return (
        <code className={className} {...props}>
          {children}
        </code>
      );
    },
    // pre 태그 - Mermaid일 경우 div로 변환
    pre({ children }) {
      // Mermaid 코드 블록이면 pre 없이 바로 children 반환
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      const child = children as any;
      if (child?.props?.className?.includes('language-mermaid')) {
        return <>{children}</>;
      }
      return (
        <pre className="bg-gray-100 dark:bg-gray-800 rounded-lg p-4 overflow-x-auto">
          {children}
        </pre>
      );
    },
    // h2 - 접기/펼치기 섹션
    h2({ children }) {
      const text = extractText(children);
      if (/^\d+\./.test(text)) {
        return (
          <h2 className={`section-header font-bold mt-4 mb-2 flex items-center gap-2 ${compact ? 'text-sm' : 'text-xl mt-6 mb-3'}`}>
            <span className={`section-number bg-blue-500 text-white px-1.5 py-0.5 rounded ${compact ? 'text-[11px]' : 'text-sm'}`}>
              {text.match(/^\d+/)?.[0]}
            </span>
            <span>{text.replace(/^\d+\.\s*/, '')}</span>
          </h2>
        );
      }
      return <h2 className={`font-bold mt-4 mb-2 pb-1 border-b border-gray-200 dark:border-gray-700 ${compact ? 'text-sm' : 'text-xl mt-5 mb-3'}`}>{children}</h2>;
    },
    // h3 - 서브섹션 아이콘
    h3({ children }) {
      const text = extractText(children);
      const categoryMatch = text.match(/G-([A-Z]{3})/);
      if (categoryMatch) {
        const category = `G-${categoryMatch[1]}`;
        const icon = CATEGORY_ICONS[category];
        return (
          <h3 className={`font-semibold mt-3 mb-1.5 flex items-center gap-2 ${compact ? 'text-xs' : 'text-lg mt-4 mb-2'}`}>
            {icon && <span className="text-gray-500 dark:text-gray-400">{icon}</span>}
            <span>{children}</span>
          </h3>
        );
      }
      return <h3 className={`font-semibold mt-3 mb-1.5 ${compact ? 'text-xs' : 'text-lg mt-4 mb-2'}`}>{children}</h3>;
    },
    // p 태그 - 요구사항 감지 및 카드 렌더링
    p({ children }) {
      const text = extractText(children);

      // 요구사항 라인 감지 (티어 이모지 + ID 패턴)
      const isRequirement = /^[🟢🔵🟡🔴]\s*\*?\*?\[?G-[A-Z]{3}/u.test(text);

      if (highlightRequirements && isRequirement) {
        // 티어 판단
        let tier = 'mvp';
        if (text.startsWith('🔵')) tier = 'core';
        else if (text.startsWith('🟡')) tier = 'product';
        else if (text.startsWith('🔴')) tier = 'rfp';
        else if (text.startsWith('🟢')) tier = 'mvp';

        // EARS/RFC 2119 보일러플레이트 제거 → 핵심 내용만 추출
        const { reqId, cleanText } = stripEarsBoilerplate(text);

        return (
          <RequirementCard tier={tier} reqId={reqId || undefined}>
            <div className="flex items-start gap-2 flex-wrap">
              {reqId && (
                <code className="text-xs font-mono px-1.5 py-0.5 rounded bg-white/60 dark:bg-black/20 text-gray-700 dark:text-gray-300 border border-gray-200 dark:border-gray-600 shrink-0">
                  {reqId}
                </code>
              )}
              <span className="flex-1 text-sm leading-relaxed">{cleanText}</span>
            </div>
          </RequirementCard>
        );
      }

      // EARS 키워드만 하이라이트 (요구사항 설명 등)
      if (highlightRequirements && (text.includes('WHEN') || text.includes('SHALL') || text.includes('MUST') || text.includes('SHOULD') || text.includes('MAY'))) {
        const highlightedText = highlightEarsKeywords(text);
        return <p className="my-3 leading-relaxed" dangerouslySetInnerHTML={{ __html: highlightedText }} />;
      }

      return <p className={`leading-relaxed ${compact ? 'my-1.5 text-xs' : 'my-3'}`}>{children}</p>;
    },
    // 강조 텍스트에서 요구사항 ID 하이라이트
    strong({ children }) {
      const text = extractText(children);
      if (highlightRequirements && text.includes('G-')) {
        return (
          <strong
            dangerouslySetInnerHTML={{
              __html: highlightRequirementIds(text),
            }}
          />
        );
      }
      return <strong>{children}</strong>;
    },
    // 리스트 아이템 - 요구사항 감지
    li({ children }) {
      const text = extractText(children);

      // 요구사항 라인 감지
      if (highlightRequirements && /[🟢🔵🟡🔴]\s*\*?\*?\[?G-[A-Z]{3}/u.test(text)) {
        let tier = 'mvp';
        if (text.includes('🔵')) tier = 'core';
        else if (text.includes('🟡')) tier = 'product';
        else if (text.includes('🔴')) tier = 'rfp';
        else if (text.includes('🟢')) tier = 'mvp';

        const { reqId, cleanText } = stripEarsBoilerplate(text);

        return (
          <li className="list-none -ml-6">
            <RequirementCard tier={tier} reqId={reqId || undefined}>
              <div className="flex items-start gap-2 flex-wrap">
                {reqId && (
                  <code className="text-xs font-mono px-1.5 py-0.5 rounded bg-white/60 dark:bg-black/20 text-gray-700 dark:text-gray-300 border border-gray-200 dark:border-gray-600 shrink-0">
                    {reqId}
                  </code>
                )}
                <span className="flex-1 text-sm leading-relaxed">{cleanText}</span>
              </div>
            </RequirementCard>
          </li>
        );
      }

      // EARS 키워드 하이라이트
      if (highlightRequirements && (text.includes('WHEN') || text.includes('SHALL') || text.includes('MUST'))) {
        const highlightedText = highlightEarsKeywords(text);
        return <li dangerouslySetInnerHTML={{ __html: highlightedText }} />;
      }

      return <li>{children}</li>;
    },
  };

  // 접기 모드
  if (collapsibleSections) {
    const { intro, sections } = splitBySections(filteredContent);

    return (
      <div className="markdown-body">
        {/* 인트로 (h2 이전 내용) */}
        {intro.trim() && (
          <ReactMarkdown remarkPlugins={[remarkGfm]} components={components}>
            {intro}
          </ReactMarkdown>
        )}

        {/* 섹션별 접기 */}
        {sections.map((section, index) => (
          <CollapsibleSection
            key={index}
            title={section.title}
            content={section.content}
            defaultOpen={section.autoCollapsed ? false : !defaultCollapsed}
            isReference={section.autoCollapsed}
            components={components}
          />
        ))}
      </div>
    );
  }

  // 일반 모드 (frontmatter 제거)
  return (
    <CanonicalMarkdown
      content={filteredContent}
      mode="full"
      stripFrontmatter
      highlightRequirements={highlightRequirements}
      components={components}
    />
  );
}

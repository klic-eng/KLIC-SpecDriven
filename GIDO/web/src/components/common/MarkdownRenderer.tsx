import { useState } from 'react';
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import type { Components } from 'react-markdown';
import { MermaidDiagram } from './MermaidDiagram';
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

// React children에서 텍스트 추출 (재귀적)
function extractText(children: React.ReactNode): string {
  if (children === null || children === undefined) {
    return '';
  }
  if (typeof children === 'string' || typeof children === 'number') {
    return String(children);
  }
  if (Array.isArray(children)) {
    return children.map(extractText).join('');
  }
  // React element인 경우
  if (typeof children === 'object' && 'props' in children) {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const element = children as any;
    if (element.props?.children) {
      return extractText(element.props.children);
    }
  }
  return '';
}

interface MarkdownRendererProps {
  content: string;
  highlightRequirements?: boolean;
  collapsibleSections?: boolean;  // h2 섹션을 접기 가능하게
  defaultCollapsed?: boolean;     // 기본값: 접힌 상태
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

// EARS 키워드 하이라이트 함수
function highlightEarsKeywords(text: string): string {
  return text
    .replace(/\b(WHEN)\b/g, '<span class="ears-when">$1</span>')
    .replace(/\b(THE SYSTEM)\b/gi, '<span class="ears-system">$1</span>')
    .replace(/\b(SHALL|MUST)\b/g, '<span class="ears-must">$1</span>')
    .replace(/\b(SHOULD)\b/g, '<span class="ears-should">$1</span>')
    .replace(/\b(MAY)\b/g, '<span class="ears-may">$1</span>');
}

// 요구사항 카드 컴포넌트
function RequirementCard({ children, tier }: { children: React.ReactNode; tier: string }) {
  const style = TIER_STYLES[tier] || TIER_STYLES.mvp;
  const text = extractText(children);
  const categoryMatch = text.match(/G-([A-Z]{3})/);
  const category = categoryMatch ? `G-${categoryMatch[1]}` : 'G-SFR';
  const icon = CATEGORY_ICONS[category] || <FileText className="w-4 h-4" />;

  return (
    <div className={`req-card ${style.bg} ${style.border} border-l-4 rounded-r-lg p-4 my-3`}>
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
  components,
}: {
  title: string;
  content: string;
  defaultOpen: boolean;
  components: Components;
}) {
  const [isOpen, setIsOpen] = useState(defaultOpen);
  const sectionNumber = title.match(/^\d+/)?.[0];
  const sectionTitle = title.replace(/^\d+\.\s*/, '');

  // 요구사항 개수 카운트
  const reqCount = (content.match(/G-[A-Z]+-[A-Z]+-\d{3}/g) || []).length;

  return (
    <div className="collapsible-section mb-4">
      <button
        type="button"
        onClick={() => setIsOpen(!isOpen)}
        className="w-full flex items-center justify-between gap-2 py-2 px-3 rounded-lg bg-gray-100 dark:bg-gray-700/50 hover:bg-gray-200 dark:hover:bg-gray-700 transition-colors cursor-pointer select-none"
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
          'overflow-hidden transition-all duration-200',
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

// YAML Frontmatter 및 자동화 테이블 제거
function stripFrontmatter(content: string): string {
  let result = content;

  // 모든 연속된 frontmatter 블록 제거 (---로 시작해서 ---로 끝나는 패턴)
  // 템플릿 메타데이터 + 스펙 프론트메터 두 개가 연속될 수 있음
  const frontmatterPattern = /^---\s*\r?\n[\s\S]*?\r?\n---\s*(\r?\n)?/;
  while (frontmatterPattern.test(result)) {
    result = result.replace(frontmatterPattern, '');
  }

  // 여전히 프론트메터가 남아있거나, # 제목 이전의 YAML 블록이 있는 경우
  // 첫 번째 실제 마크다운 제목(# 또는 ##)을 찾아서 그 앞부분 제거
  const titleMatch = result.match(/(\r?\n)(#{1,2}\s)/);
  if (titleMatch && titleMatch.index !== undefined) {
    // 제목 앞에 남은 YAML-like 내용이 있으면 제거
    const beforeTitle = result.slice(0, titleMatch.index);
    // YAML 키:값 패턴이 많으면 프론트메터로 간주
    const yamlLines = beforeTitle.split('\n').filter(line =>
      /^\s*[a-z_]+:\s*.+/i.test(line) || line.trim() === '---'
    );
    if (yamlLines.length > 3) {
      result = result.slice(titleMatch.index + titleMatch[1].length);
    }
  }

  return result.trimStart();
}

// 콘텐츠를 h2 섹션별로 분할
function splitBySections(content: string): { intro: string; sections: { title: string; content: string }[] } {
  // 먼저 frontmatter 제거
  const cleanContent = stripFrontmatter(content);
  const lines = cleanContent.split('\n');
  const sections: { title: string; content: string }[] = [];
  let intro = '';
  let currentSection: { title: string; lines: string[] } | null = null;

  for (const line of lines) {
    const h2Match = line.match(/^##\s+(.+)$/);
    if (h2Match) {
      if (currentSection) {
        sections.push({ title: currentSection.title, content: currentSection.lines.join('\n') });
      }
      currentSection = { title: h2Match[1], lines: [] };
    } else if (currentSection) {
      currentSection.lines.push(line);
    } else {
      intro += line + '\n';
    }
  }

  if (currentSection) {
    sections.push({ title: currentSection.title, content: currentSection.lines.join('\n') });
  }

  return { intro, sections };
}

export function MarkdownRenderer({
  content,
  highlightRequirements = false,
  collapsibleSections = false,
  defaultCollapsed = false,
}: MarkdownRendererProps) {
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
      // 요구사항 섹션인 경우 (숫자. 로 시작)
      if (/^\d+\./.test(text)) {
        return (
          <h2 className="section-header text-xl font-bold mt-6 mb-3 flex items-center gap-2">
            <span className="section-number bg-blue-500 text-white px-2 py-0.5 rounded text-sm">
              {text.match(/^\d+/)?.[0]}
            </span>
            <span>{text.replace(/^\d+\.\s*/, '')}</span>
          </h2>
        );
      }
      return <h2 className="text-xl font-bold mt-5 mb-3 pb-1 border-b border-gray-200 dark:border-gray-700">{children}</h2>;
    },
    // h3 - 서브섹션 아이콘
    h3({ children }) {
      const text = extractText(children);
      // 카테고리 감지
      const categoryMatch = text.match(/G-([A-Z]{3})/);
      if (categoryMatch) {
        const category = `G-${categoryMatch[1]}`;
        const icon = CATEGORY_ICONS[category];
        return (
          <h3 className="text-lg font-semibold mt-4 mb-2 flex items-center gap-2">
            {icon && <span className="text-gray-500 dark:text-gray-400">{icon}</span>}
            <span>{children}</span>
          </h3>
        );
      }
      return <h3 className="text-lg font-semibold mt-4 mb-2">{children}</h3>;
    },
    // p 태그 - 요구사항 감지 및 카드 렌더링
    p({ children }) {
      const text = extractText(children);

      // 요구사항 라인 감지 (티어 이모지 + ID 패턴)
      const isRequirement = /^[🟢🔵🟡🔴]\s*\*?\*?\[?G-[A-Z]{3}/.test(text);

      if (highlightRequirements && isRequirement) {
        // 티어 판단
        let tier = 'mvp';
        if (text.startsWith('🔵')) tier = 'core';
        else if (text.startsWith('🟡')) tier = 'product';
        else if (text.startsWith('🔴')) tier = 'rfp';
        else if (text.startsWith('🟢')) tier = 'mvp';

        // EARS + 요구사항 ID 하이라이트 적용
        const highlightedText = highlightEarsKeywords(highlightRequirementIds(text));

        return (
          <RequirementCard tier={tier}>
            <div
              className="requirement-content"
              dangerouslySetInnerHTML={{ __html: highlightedText }}
            />
          </RequirementCard>
        );
      }

      // EARS 키워드만 하이라이트 (요구사항 설명 등)
      if (highlightRequirements && (text.includes('WHEN') || text.includes('SHALL') || text.includes('MUST') || text.includes('SHOULD') || text.includes('MAY'))) {
        const highlightedText = highlightEarsKeywords(text);
        return <p className="my-3 leading-relaxed" dangerouslySetInnerHTML={{ __html: highlightedText }} />;
      }

      return <p className="my-3 leading-relaxed">{children}</p>;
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
      if (highlightRequirements && /[🟢🔵🟡🔴]\s*\*?\*?\[?G-[A-Z]{3}/.test(text)) {
        let tier = 'mvp';
        if (text.includes('🔵')) tier = 'core';
        else if (text.includes('🟡')) tier = 'product';
        else if (text.includes('🔴')) tier = 'rfp';
        else if (text.includes('🟢')) tier = 'mvp';

        const highlightedText = highlightEarsKeywords(highlightRequirementIds(text));

        return (
          <li className="list-none -ml-6">
            <RequirementCard tier={tier}>
              <div
                className="requirement-content"
                dangerouslySetInnerHTML={{ __html: highlightedText }}
              />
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
    const { intro, sections } = splitBySections(content);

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
            defaultOpen={!defaultCollapsed}
            components={components}
          />
        ))}
      </div>
    );
  }

  // 일반 모드 (frontmatter 제거)
  const cleanContent = stripFrontmatter(content);
  return (
    <div className="markdown-body">
      <ReactMarkdown remarkPlugins={[remarkGfm]} components={components}>
        {cleanContent}
      </ReactMarkdown>
    </div>
  );
}

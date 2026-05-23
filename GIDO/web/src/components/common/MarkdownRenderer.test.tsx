import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { MarkdownRenderer } from './MarkdownRenderer';
import { CanonicalMarkdown } from './markdown/CanonicalMarkdown';

vi.mock('./MermaidDiagram', () => ({
  MermaidDiagram: ({ chart }: { chart: string }) => <div data-testid="mermaid">{chart}</div>,
}));

describe('MarkdownRenderer canonical pipeline', () => {
  const content = [
    '---',
    'title: Demo',
    '---',
    '',
    '# Heading',
    '',
    '```mermaid',
    'graph TD; A-->B;',
    '```',
    '',
    '| Col |',
    '| --- |',
    '| Val |',
  ].join('\n');

  it('strips frontmatter and renders mermaid/code/table through the shared pipeline', () => {
    render(<CanonicalMarkdown content={content} />);

    expect(screen.queryByText('title: Demo')).not.toBeInTheDocument();
    expect(screen.getByText('Heading')).toBeInTheDocument();
    expect(screen.getByTestId('mermaid')).toHaveTextContent('graph TD; A-->B;');
    expect(screen.getByRole('table')).toBeInTheDocument();
  });

  it('keeps existing MarkdownRenderer behavior intact for the same content', () => {
    render(<MarkdownRenderer content={content} />);

    expect(screen.queryByText('title: Demo')).not.toBeInTheDocument();
    expect(screen.getByText('Heading')).toBeInTheDocument();
    expect(screen.getByTestId('mermaid')).toHaveTextContent('graph TD; A-->B;');
    expect(screen.getByRole('table')).toBeInTheDocument();
  });

  it('routes normal mode through the canonical renderer entry point', () => {
    render(<MarkdownRenderer content={content} />);

    expect(document.querySelector('[data-markdown-mode="full"]')).not.toBeNull();
  });

  it('renders requirement highlighting only through the wrapper layer', () => {
    // 정규 스펙 표기: ID는 대괄호로 감싸야 파서가 인식한다 (e.g. [G-SFR-AUTH-001]).
    render(
      <MarkdownRenderer
        content={'🟢 **[G-SFR-AUTH-001]** WHEN user submits valid credentials THE SYSTEM MUST issue a token'}
        highlightRequirements
      />
    );

    // 요구사항 라인은 RequirementCard로 감싸지며 ID 뱃지가 표시된다.
    // EARS 키워드(WHEN/MUST)는 cleanText 처리로 본문에서 제거된다.
    expect(screen.getByText('G-SFR-AUTH-001')).toBeInTheDocument();
    expect(document.querySelector('.req-card')).toBeInTheDocument();
  });

  it('highlights EARS keywords in non-requirement paragraphs', () => {
    render(
      <MarkdownRenderer
        content={'WHEN user submits valid credentials, the system MUST issue a token.'}
        highlightRequirements
      />
    );

    expect(document.querySelector('.ears-when')).not.toBeNull();
    expect(document.querySelector('.ears-must')).not.toBeNull();
  });

  it('does not apply requirement highlighting in the bare canonical renderer', () => {
    render(
      <CanonicalMarkdown
        content={'🟢 **G-SFR-AUTH-001** WHEN user submits valid credentials THE SYSTEM MUST issue a token'}
        highlightRequirements
      />
    );

    expect(document.querySelector('.req-card')).toBeNull();
  });

  it('strips frontmatter and keeps section splitting in collapsible mode', () => {
    render(
      <MarkdownRenderer
        content={[
          '---',
          'title: Demo',
          'status: draft',
          'owner: test',
          '---',
          '',
          '## 1. First Section',
          'Alpha content',
          '',
          '## 2. Second Section',
          'Beta content',
        ].join('\n')}
        collapsibleSections
      />
    );

    expect(screen.queryByText('title: Demo')).not.toBeInTheDocument();
    expect(screen.getByText('First Section')).toBeInTheDocument();
    expect(screen.getByText('Second Section')).toBeInTheDocument();
    expect(screen.getByText('Alpha content')).toBeInTheDocument();
    expect(screen.getByText('Beta content')).toBeInTheDocument();
  });
});

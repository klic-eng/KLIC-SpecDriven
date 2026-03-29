import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { StreamingResponse } from './StreamingResponse';

vi.mock('../common/MermaidDiagram', () => ({
  MermaidDiagram: ({ chart }: { chart: string }) => <div data-testid="mermaid">{chart}</div>,
}));

describe('StreamingResponse', () => {
  it('uses canonical markdown behavior for frontmatter and mermaid content', () => {
    render(
      <StreamingResponse
        status="done"
        content={'---\ntitle: hidden\n---\n```mermaid\ngraph TD; A-->B;\n```'}
      />
    );

    expect(screen.queryByText('title: hidden')).not.toBeInTheDocument();
    expect(screen.getByTestId('mermaid')).toHaveTextContent('graph TD; A-->B;');
  });

  it('keeps compact markdown rendering and streaming cursor together', () => {
    const { container } = render(
      <StreamingResponse
        status="streaming"
        content={'# Heading\n\nBody text'}
      />
    );

    expect(container.querySelector('[data-markdown-mode="compact"]')).not.toBeNull();
    expect(screen.getByText('Heading')).toBeInTheDocument();
    expect(screen.getByText('Body text')).toBeInTheDocument();
    expect(container.querySelector('.animate-pulse')).not.toBeNull();
  });
});

import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { ChatMessage } from './ChatMessage';

vi.mock('../common/MermaidDiagram', () => ({
  MermaidDiagram: ({ chart }: { chart: string }) => <div data-testid="mermaid">{chart}</div>,
}));

describe('ChatMessage', () => {
  it('uses canonical markdown behavior for assistant messages while keeping user messages plain text', () => {
    const assistant = render(
      <ChatMessage
        role="assistant"
        content={'---\ntitle: hidden\n---\n```mermaid\ngraph TD; A-->B;\n```'}
      />
    );

    expect(screen.queryByText('title: hidden')).not.toBeInTheDocument();
    expect(screen.getByTestId('mermaid')).toHaveTextContent('graph TD; A-->B;');
    assistant.unmount();

    render(<ChatMessage role="user" content={'# literal user text'} />);
    expect(screen.getByText('# literal user text')).toBeInTheDocument();
  });

  it('renders assistant messages in compact canonical mode', () => {
    const { container } = render(
      <ChatMessage role="assistant" content={'# Heading\n\nBody text'} />
    );

    expect(container.querySelector('[data-markdown-mode="compact"]')).not.toBeNull();
    expect(screen.getByText('Heading')).toBeInTheDocument();
    expect(screen.getByText('Body text')).toBeInTheDocument();
  });
});

import type { Components } from 'react-markdown';
import { MermaidDiagram } from '../MermaidDiagram';
import { extractText } from './text';
import type { CanonicalMarkdownOptions } from './types';

export function createMarkdownComponents(
  options: CanonicalMarkdownOptions,
  overrides: Partial<Components> = {}
): Components {
  const proseClass = options.mode === 'compact' ? 'text-sm leading-6' : 'leading-relaxed';

  const baseComponents: Components = {
    code({ className, children, ...props }) {
      const match = /language-(\w+)/.exec(className || '');
      const language = match ? match[1] : '';
      const codeString = String(children).replace(/\n$/, '');

      if (language === 'mermaid') {
        return <MermaidDiagram chart={codeString} className="my-4" />;
      }

      return (
        <code className={className} {...props}>
          {children}
        </code>
      );
    },
    pre({ children }) {
      const child = children as { props?: { className?: string } };

      if (child?.props?.className?.includes('language-mermaid')) {
        return <>{children}</>;
      }

      return <pre className="bg-gray-100 dark:bg-gray-800 p-4 overflow-x-auto rounded-md">{children}</pre>;
    },
    table({ children }) {
      return (
        <div className="overflow-x-auto my-4">
          <table className="min-w-full border-collapse text-left">{children}</table>
        </div>
      );
    },
    h1({ children }) {
      return <h1 className="text-2xl font-bold mt-0 mb-4">{children}</h1>;
    },
    h2({ children }) {
      return <h2 className="text-xl font-bold mt-5 mb-3 pb-1 border-b border-gray-200 dark:border-gray-700">{children}</h2>;
    },
    p({ children }) {
      const text = extractText(children);
      return <p className={`my-3 ${proseClass}`}>{text ? children : null}</p>;
    },
  };

  return {
    ...baseComponents,
    ...overrides,
  };
}

import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import { createMarkdownComponents } from './components';
import { stripFrontmatter } from './text';
import type { CanonicalMarkdownOptions } from './types';

interface CanonicalMarkdownProps extends CanonicalMarkdownOptions {
  content: string;
}

export function CanonicalMarkdown({
  content,
  mode = 'full',
  stripFrontmatter: shouldStripFrontmatter = true,
  highlightRequirements = false,
  components: componentOverrides,
}: CanonicalMarkdownProps) {
  const components = createMarkdownComponents(
    {
      mode,
      stripFrontmatter: shouldStripFrontmatter,
      highlightRequirements,
    },
    componentOverrides
  );
  const normalized = shouldStripFrontmatter ? stripFrontmatter(content) : content;

  return (
    <div className="markdown-body" data-markdown-mode={mode}>
      <ReactMarkdown remarkPlugins={[remarkGfm]} components={components}>
        {normalized}
      </ReactMarkdown>
    </div>
  );
}

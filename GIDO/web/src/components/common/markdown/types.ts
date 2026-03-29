export type MarkdownMode = 'full' | 'compact';

import type { Components } from 'react-markdown';

export interface CanonicalMarkdownOptions {
  mode?: MarkdownMode;
  stripFrontmatter?: boolean;
  highlightRequirements?: boolean;
  components?: Partial<Components>;
}

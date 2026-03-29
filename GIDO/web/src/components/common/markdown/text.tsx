import type React from 'react';

export function extractText(children: React.ReactNode): string {
  if (children == null) {
    return '';
  }

  if (typeof children === 'string' || typeof children === 'number') {
    return String(children);
  }

  if (Array.isArray(children)) {
    return children.map(extractText).join('');
  }

  if (typeof children === 'object' && 'props' in children) {
    const element = children as { props?: { children?: React.ReactNode } };
    return extractText(element.props?.children);
  }

  return '';
}

export function stripFrontmatter(content: string): string {
  let result = content;

  const frontmatterPattern = /^---\s*\r?\n[\s\S]*?\r?\n---\s*(\r?\n)?/;
  while (frontmatterPattern.test(result)) {
    result = result.replace(frontmatterPattern, '');
  }

  const titleMatch = result.match(/(\r?\n)(#{1,2}\s)/);
  if (titleMatch && titleMatch.index !== undefined) {
    const beforeTitle = result.slice(0, titleMatch.index);
    const yamlLines = beforeTitle.split('\n').filter((line) =>
      /^\s*[a-z_]+:\s*.+/i.test(line) || line.trim() === '---'
    );

    if (yamlLines.length > 3) {
      result = result.slice(titleMatch.index + titleMatch[1].length);
    }
  }

  return result.trimStart();
}

import type { FixIssue } from '../types/autofix';

export interface FixIssueGroup {
  specId: string;
  issueIds: string[];
}

interface GroupOptions {
  autoFixableOnly?: boolean;
}

export function groupSelectedIssuesBySpec(
  issues: FixIssue[],
  selectedIds: Set<string>,
  options: GroupOptions = {},
): FixIssueGroup[] {
  const grouped = new Map<string, string[]>();

  for (const issue of issues) {
    if (!selectedIds.has(issue.id)) continue;
    if (options.autoFixableOnly && !issue.auto_fixable) continue;
    if (!issue.spec_id) continue;

    const issueIds = grouped.get(issue.spec_id) ?? [];
    issueIds.push(issue.id);
    grouped.set(issue.spec_id, issueIds);
  }

  return Array.from(grouped.entries()).map(([specId, issueIds]) => ({
    specId,
    issueIds,
  }));
}

export function countGroupedIssues(groups: FixIssueGroup[]): number {
  return groups.reduce((count, group) => count + group.issueIds.length, 0);
}

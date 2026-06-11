import { describe, expect, it } from 'vitest';
import type { FixIssue } from '../types/autofix';
import { countGroupedIssues, groupSelectedIssuesBySpec } from './autofix-selection';

function issue(id: string, specId: string, autoFixable: boolean): FixIssue {
  return {
    id,
    spec_id: specId,
    issue_type: 'rfc_keyword_error',
    severity: 'warning',
    title: id,
    description: id,
    suggestion: {
      content: '',
      reason: '',
      alternatives: [],
    },
    auto_fixable: autoFixable,
  };
}

describe('autofix selection grouping', () => {
  it('groups selected issues by spec id', () => {
    const groups = groupSelectedIssuesBySpec(
      [
        issue('a-1', 'auth', true),
        issue('a-2', 'auth', false),
        issue('b-1', 'billing', true),
      ],
      new Set(['a-1', 'a-2', 'b-1']),
    );

    expect(groups).toEqual([
      { specId: 'auth', issueIds: ['a-1', 'a-2'] },
      { specId: 'billing', issueIds: ['b-1'] },
    ]);
  });

  it('can keep only auto-fixable selected issues', () => {
    const groups = groupSelectedIssuesBySpec(
      [issue('a-1', 'auth', true), issue('a-2', 'auth', false)],
      new Set(['a-1', 'a-2']),
      { autoFixableOnly: true },
    );

    expect(groups).toEqual([{ specId: 'auth', issueIds: ['a-1'] }]);
    expect(countGroupedIssues(groups)).toBe(1);
  });
});

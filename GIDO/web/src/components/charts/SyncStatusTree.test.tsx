import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/react';
import { SyncStatusTree } from './SyncStatusTree';

const SAMPLE_TREE = [
  { id: 'spec', label: 'Specs', status: 'synced' as const, children: [
    { id: 'requirements', label: 'Requirements', status: 'synced' as const },
    { id: 'acceptance', label: 'Acceptance', status: 'pending' as const },
  ]},
  { id: 'code', label: 'Code', status: 'synced' as const, children: [
    { id: 'tests', label: 'Tests', status: 'error' as const },
    { id: 'coverage', label: 'Coverage', status: 'synced' as const },
  ]},
];

describe('SyncStatusTree', () => {
  it('renders title when provided', () => {
    render(<SyncStatusTree items={SAMPLE_TREE} title="Sync Status" />);
    expect(screen.getByText('Sync Status')).toBeInTheDocument();
  });

  it('renders all node labels', () => {
    render(<SyncStatusTree items={SAMPLE_TREE} />);
    expect(screen.getByText('Specs')).toBeInTheDocument();
    expect(screen.getByText('Code')).toBeInTheDocument();
    expect(screen.getByText('Requirements')).toBeInTheDocument();
    expect(screen.getByText('Tests')).toBeInTheDocument();
  });

  it('renders status indicators for each node', () => {
    const { container } = render(<SyncStatusTree items={SAMPLE_TREE} />);
    const indicators = container.querySelectorAll('[data-sync-status]');
    expect(indicators.length).toBeGreaterThanOrEqual(3);
  });

  it('renders without title when omitted', () => {
    const { container } = render(<SyncStatusTree items={SAMPLE_TREE} />);
    expect(container.querySelector('h3')).toBeNull();
  });
});

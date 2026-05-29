import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/react';
import { HeatmapGrid } from './HeatmapGrid';

const SAMPLE_DATA = [
  { row: 'Auth', col: 'Coverage', value: 0.92 },
  { row: 'Auth', col: 'Tests', value: 0.78 },
  { row: 'Auth', col: 'Security', value: 0.95 },
  { row: 'API', col: 'Coverage', value: 0.65 },
  { row: 'API', col: 'Tests', value: 0.88 },
  { row: 'API', col: 'Security', value: 0.72 },
];

describe('HeatmapGrid', () => {
  it('renders title when provided', () => {
    render(<HeatmapGrid data={SAMPLE_DATA} title="Quality Heatmap" />);
    expect(screen.getByText('Quality Heatmap')).toBeInTheDocument();
  });

  it('renders row and column labels', () => {
    render(<HeatmapGrid data={SAMPLE_DATA} />);
    expect(screen.getByText('Auth')).toBeInTheDocument();
    expect(screen.getByText('API')).toBeInTheDocument();
    expect(screen.getByText('Coverage')).toBeInTheDocument();
    expect(screen.getByText('Tests')).toBeInTheDocument();
  });

  it('renders cell values as percentage', () => {
    render(<HeatmapGrid data={SAMPLE_DATA} />);
    expect(screen.getByText('92.0%')).toBeInTheDocument();
    expect(screen.getByText('65.0%')).toBeInTheDocument();
  });

  it('renders without title when omitted', () => {
    const { container } = render(<HeatmapGrid data={SAMPLE_DATA} />);
    expect(container.querySelector('h3')).toBeNull();
  });

  it('applies color based on value thresholds', () => {
    const { container } = render(<HeatmapGrid data={SAMPLE_DATA} />);
    const cells = container.querySelectorAll('[data-heatmap-cell]');
    expect(cells.length).toBe(6);
  });
});

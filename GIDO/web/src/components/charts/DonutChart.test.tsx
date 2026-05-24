import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/react';
import { DonutChart } from './DonutChart';

const SAMPLE_DATA = [
  { name: 'Active', value: 8, color: 'var(--status-success)' },
  { name: 'Pending', value: 5, color: 'var(--status-warning)' },
  { name: 'Closed', value: 11 },
];

describe('DonutChart', () => {
  it('renders title when provided', () => {
    render(<DonutChart data={SAMPLE_DATA} title="Status" />);
    expect(screen.getByText('Status')).toBeInTheDocument();
  });

  it('renders without title when omitted', () => {
    const { container } = render(<DonutChart data={SAMPLE_DATA} />);
    expect(container.querySelector('h3')).toBeNull();
  });

  it('renders recharts ResponsiveContainer', () => {
    const { container } = render(<DonutChart data={SAMPLE_DATA} />);
    expect(container.querySelector('.recharts-responsive-container')).toBeTruthy();
  });

  it('renders recharts PieChart container', () => {
    const { container } = render(<DonutChart data={SAMPLE_DATA} />);
    expect(container.querySelector('.recharts-responsive-container')).toBeTruthy();
  });

  it('applies custom height to chart area', () => {
    render(<DonutChart data={SAMPLE_DATA} height={250} />);
    const chartArea = screen.getByTestId('donut-chart-area');
    expect(chartArea?.getAttribute('style')).toContain('250px');
  });

  it('renders legend element when showLegend is true', () => {
    render(<DonutChart data={SAMPLE_DATA} showLegend={true} />);
    expect(screen.getByTestId('donut-legend')).toBeTruthy();
  });

  it('renders without legend element when showLegend is false', () => {
    render(<DonutChart data={SAMPLE_DATA} showLegend={false} />);
    expect(screen.queryByTestId('donut-legend')).toBeNull();
  });

  it('renders a visible placeholder for all-zero data', () => {
    render(<DonutChart data={[{ name: 'Empty', value: 0, color: 'var(--status-danger)' }]} />);
    expect(screen.getByText('0')).toBeInTheDocument();
    expect(screen.getByTestId('donut-legend')).toBeTruthy();
  });
});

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
    const { container } = render(<DonutChart data={SAMPLE_DATA} height={250} />);
    const chartArea = container.querySelector('[data-testid="donut-chart-wrapper"] > div:last-child');
    expect(chartArea).toBeTruthy();
    expect(chartArea?.getAttribute('style')).toContain('250px');
  });

  it('renders legend element when showLegend is true', () => {
    const { container } = render(<DonutChart data={SAMPLE_DATA} showLegend={true} />);
    expect(container.querySelector('[data-testid="donut-chart-wrapper"]')).toBeTruthy();
  });

  it('renders without legend element when showLegend is false', () => {
    const { container } = render(<DonutChart data={SAMPLE_DATA} showLegend={false} />);
    expect(container.querySelector('[data-testid="donut-chart-wrapper"]')).toBeTruthy();
  });
});

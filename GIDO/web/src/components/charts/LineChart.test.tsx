import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/react';
import { LineChart } from './LineChart';

const SAMPLE_DATA = [
  { month: 'Jan', revenue: 4000, cost: 2400 },
  { month: 'Feb', revenue: 3000, cost: 1398 },
  { month: 'Mar', revenue: 5000, cost: 3800 },
];

const LINES = [
  { dataKey: 'revenue', color: 'var(--brand-primary)', name: 'Revenue' },
  { dataKey: 'cost', color: 'var(--status-danger)', name: 'Cost' },
];

describe('LineChart', () => {
  it('renders title when provided', () => {
    render(<LineChart data={SAMPLE_DATA} xAxisKey="month" lines={LINES} title="Performance" />);
    expect(screen.getByText('Performance')).toBeInTheDocument();
  });

  it('renders without title when omitted', () => {
    const { container } = render(<LineChart data={SAMPLE_DATA} xAxisKey="month" lines={LINES} />);
    expect(container.querySelector('h3')).toBeNull();
  });

  it('renders recharts ResponsiveContainer', () => {
    const { container } = render(<LineChart data={SAMPLE_DATA} xAxisKey="month" lines={LINES} />);
    expect(container.querySelector('.recharts-responsive-container')).toBeTruthy();
  });

  it('applies custom height via wrapper style', () => {
    const { container } = render(
      <LineChart data={SAMPLE_DATA} xAxisKey="month" lines={LINES} height={400} />
    );
    const wrapper = container.querySelector('[data-testid="line-chart-wrapper"]');
    expect(wrapper).toBeTruthy();
    expect(wrapper?.getAttribute('style')).toContain('400px');
  });

  it('renders with single line config', () => {
    const { container } = render(
      <LineChart
        data={SAMPLE_DATA}
        xAxisKey="month"
        lines={[{ dataKey: 'revenue', color: 'var(--brand-primary)' }]}
      />
    );
    expect(container.querySelector('.recharts-responsive-container')).toBeTruthy();
  });
});

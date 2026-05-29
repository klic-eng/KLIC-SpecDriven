import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/react';
import { BarChart } from './BarChart';

const SAMPLE_DATA = [
  { day: 'Mon', completed: 12, pending: 5 },
  { day: 'Tue', completed: 8, pending: 9 },
  { day: 'Wed', completed: 15, pending: 3 },
];

const BARS = [
  { dataKey: 'completed', color: 'var(--status-success)', name: 'Completed' },
  { dataKey: 'pending', color: 'var(--status-warning)', name: 'Pending' },
];

describe('BarChart', () => {
  it('renders title when provided', () => {
    render(<BarChart data={SAMPLE_DATA} xAxisKey="day" bars={BARS} title="Weekly Progress" />);
    expect(screen.getByText('Weekly Progress')).toBeInTheDocument();
  });

  it('renders without title when omitted', () => {
    const { container } = render(<BarChart data={SAMPLE_DATA} xAxisKey="day" bars={BARS} />);
    expect(container.querySelector('h3')).toBeNull();
  });

  it('renders recharts ResponsiveContainer', () => {
    const { container } = render(<BarChart data={SAMPLE_DATA} xAxisKey="day" bars={BARS} />);
    expect(container.querySelector('.recharts-responsive-container')).toBeTruthy();
  });

  it('applies custom height to chart area', () => {
    const { container } = render(
      <BarChart data={SAMPLE_DATA} xAxisKey="day" bars={BARS} height={400} />
    );
    const chartArea = container.querySelector('[data-testid="bar-chart-wrapper"] > div:last-child');
    expect(chartArea).toBeTruthy();
    expect(chartArea?.getAttribute('style')).toContain('400px');
  });

  it('renders with vertical layout', () => {
    const { container } = render(
      <BarChart data={SAMPLE_DATA} xAxisKey="day" bars={BARS} layout="vertical" />
    );
    expect(container.querySelector('.recharts-responsive-container')).toBeTruthy();
  });
});

import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/react';
import { CircularProgress } from './CircularProgress';

describe('CircularProgress', () => {
  it('renders label and percentage value', () => {
    render(<CircularProgress value={67} label="Memory Usage" />);
    expect(screen.getByText('Memory Usage')).toBeInTheDocument();
    expect(screen.getByText('67.0%')).toBeInTheDocument();
  });

  it('renders an SVG with role="img" and accessible label', () => {
    render(<CircularProgress value={42} label="CPU Load" />);
    const svg = screen.getByRole('img');
    expect(svg).toBeInTheDocument();
    expect(svg.getAttribute('aria-label')).toBe('CPU Load 42.0%');
  });

  it('uses a display label override for unavailable values', () => {
    render(<CircularProgress value={0} label="CPU Load" valueLabel="--" />);
    expect(screen.getByText('--')).toBeInTheDocument();
    expect(screen.getByRole('img').getAttribute('aria-label')).toBe('CPU Load --');
    expect(screen.queryByText('0.0%')).not.toBeInTheDocument();
  });

  it('applies success color for values above 66', () => {
    const { container } = render(<CircularProgress value={80} label="OK" />);
    const circle = container.querySelector('circle[data-arc="progress"]') as SVGCircleElement;
    expect(circle).toBeTruthy();
    const stroke = circle.getAttribute('stroke');
    expect(stroke).toBe('var(--status-success)');
  });

  it('uses a visible chart track color', () => {
    const { container } = render(<CircularProgress value={0} label="Empty" />);
    const track = container.querySelector('circle[data-arc="track"]') as SVGCircleElement;
    expect(track).toBeTruthy();
    expect(track.getAttribute('stroke')).toBe('var(--border-subtle)');
  });

  it('applies warning color for values between 33 and 66', () => {
    const { container } = render(<CircularProgress value={50} label="Mid" />);
    const circle = container.querySelector('circle[data-arc="progress"]') as SVGCircleElement;
    const stroke = circle.getAttribute('stroke');
    expect(stroke).toBe('var(--status-warning)');
  });

  it('applies danger color for values below 33', () => {
    const { container } = render(<CircularProgress value={10} label="Low" />);
    const circle = container.querySelector('circle[data-arc="progress"]') as SVGCircleElement;
    const stroke = circle.getAttribute('stroke');
    expect(stroke).toBe('var(--status-danger)');
  });

  it('renders subtitle when provided', () => {
    render(<CircularProgress value={75} label="Progress" subtitle="3 of 4 done" />);
    expect(screen.getByText('3 of 4 done')).toBeInTheDocument();
  });

  it('hides value text when showValue is false', () => {
    render(<CircularProgress value={50} label="Hidden" showValue={false} />);
    expect(screen.queryByText('50.0%')).not.toBeInTheDocument();
  });

  it('clamps value to 0–100 range', () => {
    render(<CircularProgress value={150} label="Clamped" />);
    expect(screen.getByText('100.0%')).toBeInTheDocument();
  });
});

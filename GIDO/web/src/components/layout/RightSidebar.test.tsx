import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/react';
import { RightSidebar } from './RightSidebar';

describe('RightSidebar', () => {
  const SECTIONS = [
    { title: 'Recent Activity', content: <p>Activity item 1</p> },
    { title: 'Quick Stats', content: <span>42 projects</span> },
  ];

  it('renders all section titles', () => {
    render(<RightSidebar sections={SECTIONS} />);
    expect(screen.getByText('Recent Activity')).toBeInTheDocument();
    expect(screen.getByText('Quick Stats')).toBeInTheDocument();
  });

  it('renders section content', () => {
    render(<RightSidebar sections={SECTIONS} />);
    expect(screen.getByText('Activity item 1')).toBeInTheDocument();
    expect(screen.getByText('42 projects')).toBeInTheDocument();
  });

  it('renders with empty sections array', () => {
    const { container } = render(<RightSidebar sections={[]} />);
    expect(container.querySelector('[data-testid="right-sidebar"]')).toBeTruthy();
  });

  it('applies default width', () => {
    const { container } = render(<RightSidebar sections={SECTIONS} />);
    const sidebar = container.querySelector('[data-testid="right-sidebar"]');
    expect(sidebar?.getAttribute('style')).toContain('280px');
  });

  it('applies custom width', () => {
    const { container } = render(<RightSidebar sections={SECTIONS} width="320px" />);
    const sidebar = container.querySelector('[data-testid="right-sidebar"]');
    expect(sidebar?.getAttribute('style')).toContain('320px');
  });

  it('applies custom className', () => {
    const { container } = render(<RightSidebar sections={SECTIONS} className="custom-class" />);
    const sidebar = container.querySelector('[data-testid="right-sidebar"]');
    expect(sidebar?.classList.contains('custom-class')).toBe(true);
  });
});

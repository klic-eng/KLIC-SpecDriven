import { describe, expect, it } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/react';
import { PARENT_HOVER_ATTR } from 'lucide-react-motion';
import { RightSidebar } from './RightSidebar';

describe('RightSidebar', () => {
  const SECTIONS = [
    { title: 'Recent Activity', content: <p>Activity item 1</p> },
    { title: 'Quick Stats', content: <span>42 projects</span> },
  ];

  it('renders all section titles', () => {
    render(<RightSidebar sections={SECTIONS} />);
    fireEvent.click(screen.getByTestId('right-sidebar-expand'));
    expect(screen.getByText('Recent Activity')).toBeInTheDocument();
    expect(screen.getByText('Quick Stats')).toBeInTheDocument();
  });

  it('renders section content', () => {
    render(<RightSidebar sections={SECTIONS} />);
    fireEvent.click(screen.getByTestId('right-sidebar-expand'));
    expect(screen.getByText('Activity item 1')).toBeInTheDocument();
    expect(screen.getByText('42 projects')).toBeInTheDocument();
  });

  it('renders with empty sections array', () => {
    const { container } = render(<RightSidebar sections={[]} />);
    expect(container.querySelector('[data-testid="right-sidebar"]')).toBeTruthy();
  });

  it('renders collapsed by default with a hover expand control', () => {
    const { container } = render(<RightSidebar sections={SECTIONS} />);
    const sidebar = container.querySelector('[data-testid="right-sidebar"]');
    expect(sidebar).toHaveAttribute('data-state', 'collapsed');
    expect(sidebar?.getAttribute('style')).toContain('1px');
    expect(screen.getByTestId('right-sidebar-hover-zone')).toHaveClass('items-center');
    expect(screen.getByTestId('right-sidebar-expand')).toHaveClass('group-hover:opacity-100');
    expect(screen.getByTestId('right-sidebar-expand')).toHaveClass('rounded-full');
  });

  it('uses lucide-react-motion for expand and collapse controls', () => {
    render(<RightSidebar sections={SECTIONS} />);
    const expand = screen.getByTestId('right-sidebar-expand');
    expect(expand).toHaveAttribute(PARENT_HOVER_ATTR, '');
    expect(expand.querySelector('svg[data-motion-state]')).toBeTruthy();
    expect(expand.querySelector('svg[data-motion-state]')?.getAttribute('style')).toContain('color-mix');

    fireEvent.click(expand);

    const collapse = screen.getByTestId('right-sidebar-collapse');
    expect(collapse).toHaveAttribute(PARENT_HOVER_ATTR, '');
    expect(collapse.querySelector('svg[data-motion-state]')).toBeTruthy();
    expect(collapse.querySelector('svg[data-motion-state]')?.getAttribute('style')).toContain('color-mix');
  });

  it('expands to the default width after clicking the flow panel control', () => {
    const { container } = render(<RightSidebar sections={SECTIONS} />);
    fireEvent.click(screen.getByTestId('right-sidebar-expand'));
    const sidebar = container.querySelector('[data-testid="right-sidebar"]');
    expect(sidebar).toHaveAttribute('data-state', 'expanded');
    expect(sidebar?.getAttribute('style')).toContain('280px');
    expect(screen.getByText('상세정보')).toBeInTheDocument();
  });

  it('applies custom width when expanded', () => {
    const { container } = render(<RightSidebar sections={SECTIONS} width="320px" />);
    fireEvent.click(screen.getByTestId('right-sidebar-expand'));
    const sidebar = container.querySelector('[data-testid="right-sidebar"]');
    expect(sidebar?.getAttribute('style')).toContain('320px');
  });

  it('collapses again from the centered side control', () => {
    const { container } = render(<RightSidebar sections={SECTIONS} />);
    fireEvent.click(screen.getByTestId('right-sidebar-expand'));
    expect(screen.getByTestId('right-sidebar-collapse')).toHaveClass('top-1/2');
    expect(screen.getByTestId('right-sidebar-collapse')).toHaveClass('-translate-y-1/2');
    expect(screen.getByTestId('right-sidebar-collapse')).toHaveClass('rounded-full');
    expect(screen.getByTestId('right-sidebar-collapse')).toHaveClass('opacity-0');
    expect(screen.getByTestId('right-sidebar-collapse')).toHaveClass('group-hover:opacity-100');
    fireEvent.click(screen.getByTestId('right-sidebar-collapse'));
    const sidebar = container.querySelector('[data-testid="right-sidebar"]');
    expect(sidebar).toHaveAttribute('data-state', 'collapsed');
  });

  it('applies custom className', () => {
    const { container } = render(<RightSidebar sections={SECTIONS} className="custom-class" />);
    const sidebar = container.querySelector('[data-testid="right-sidebar"]');
    expect(sidebar?.classList.contains('custom-class')).toBe(true);
  });
});

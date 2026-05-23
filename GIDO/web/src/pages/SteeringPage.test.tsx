import { describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, within } from '@testing-library/react';
import { MemoryRouter, Route, Routes } from 'react-router-dom';
import { SteeringPage } from './SteeringPage';
import { ThemeProvider } from '@/hooks/useTheme';

const steeringHooks = vi.hoisted(() => ({
  useSteering: vi.fn(),
  useUpdateSteering: vi.fn(),
  useGeneratePreSteering: vi.fn(),
}));

vi.mock('../hooks/useSteering', () => steeringHooks);

function renderPage() {
  return render(
    <ThemeProvider>
      <MemoryRouter initialEntries={['/steering/spec-demo']}>
        <Routes>
          <Route path="/steering/:id" element={<SteeringPage />} />
        </Routes>
      </MemoryRouter>
    </ThemeProvider>
  );
}

describe('SteeringPage markdown paths', () => {
  it('renders only the approval section through MarkdownRenderer when the approval panel is shown', () => {
    steeringHooks.useSteering.mockReturnValue({
      data: {
        exists: true,
        content: [
          '## A-1. 제품 목적 (Problem → Outcome)',
          '본문 A',
          '',
          '## Steering 승인',
          '- [ ] 체크 1',
          '- [x] 체크 2',
        ].join('\n'),
      },
      isLoading: false,
      error: null,
    });

    steeringHooks.useUpdateSteering.mockReturnValue({ mutateAsync: vi.fn() });
    steeringHooks.useGeneratePreSteering.mockReturnValue({ mutateAsync: vi.fn(), isPending: false });

    renderPage();

    fireEvent.click(screen.getByText('Steering 승인 체크리스트'));

    expect(screen.getByText('체크 1')).toBeInTheDocument();
    expect(screen.getByText('체크 2')).toBeInTheDocument();
    expect(screen.queryByText('본문 A')).not.toBeInTheDocument();
  });

  it('renders only the selected axis slice in collapsible mode', () => {
    steeringHooks.useSteering.mockReturnValue({
      data: {
        exists: true,
        content: [
          '## A. Product 축',
          '### A-1. 제품 목적 (Problem → Outcome)',
          '제품 목적 본문',
          '',
          '### A-2. 타깃 사용자 / 이해관계자',
          '타깃 사용자 본문',
          '',
          '## B. Tech 축',
          '### B-1. 표준 기술 스택',
          '기술 스택 본문',
          '',
          '## Steering 승인',
          '- [ ] 승인 체크',
        ].join('\n'),
      },
      isLoading: false,
      error: null,
    });

    steeringHooks.useUpdateSteering.mockReturnValue({ mutateAsync: vi.fn() });
    steeringHooks.useGeneratePreSteering.mockReturnValue({ mutateAsync: vi.fn(), isPending: false });

    renderPage();

    const productButton = screen.getAllByRole('button').find((button) =>
      button.textContent?.includes('A. Product 축')
    );

    expect(productButton).toBeTruthy();
    const productCard = productButton?.parentElement;
    expect(productCard).toBeTruthy();
    const productScope = within(productCard as HTMLElement);

    expect(productScope.getByText('제품 목적 본문')).toBeInTheDocument();
    expect(productScope.getByText('타깃 사용자 본문')).toBeInTheDocument();
    expect(productScope.queryByText('기술 스택 본문')).not.toBeInTheDocument();
    expect(productScope.queryByText('승인 체크')).not.toBeInTheDocument();
  });
});

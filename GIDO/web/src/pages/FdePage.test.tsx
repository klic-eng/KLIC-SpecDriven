import { describe, expect, it, vi, beforeEach } from 'vitest';
import { fireEvent, render, screen, within } from '@testing-library/react';
import { FdePage } from './FdePage';
import type { FdePrototype } from '../api/fde';
import { ThemeProvider } from '@/hooks/useTheme';

const hooks = vi.hoisted(() => ({
  useFdePrototypes: vi.fn(),
  useFdeBrief: vi.fn(),
  useCreatePrototype: vi.fn(),
  useDeletePrototype: vi.fn(),
  useRenamePrototype: vi.fn(),
  useSaveBrief: vi.fn(),
  useDeleteBrief: vi.fn(),
  useDeleteVariant: vi.fn(),
}));

vi.mock('../hooks/useFde', () => hooks);

const prototype: FdePrototype = {
  name: 'demo-prototype',
  variant_count: 0,
  brief_count: 1,
  variants: [],
  briefs: ['2026-03-07-BRIEF.md'],
};

const prototypeWithAssets: FdePrototype = {
  name: 'asset-prototype',
  variant_count: 1,
  brief_count: 1,
  variants: [{ id: 'variant-a', preview_url: null }],
  briefs: ['2026-03-08-BRIEF.md'],
};

function createMutationStub() {
  return {
    mutate: vi.fn(),
    isPending: false,
    isError: false,
  };
}

describe('FdePage read-only markdown surface', () => {
  beforeEach(() => {
    vi.clearAllMocks();

    hooks.useFdePrototypes.mockReturnValue({
      data: {
        total: 1,
        prototypes: [prototype],
      },
      isLoading: false,
      error: null,
    });

    hooks.useFdeBrief.mockReturnValue({
      data: {
        content: '# Read-only brief\n\nBody copy',
      },
      isLoading: false,
    });

    hooks.useCreatePrototype.mockReturnValue(createMutationStub());
    hooks.useDeletePrototype.mockReturnValue(createMutationStub());
    hooks.useRenamePrototype.mockReturnValue(createMutationStub());
    hooks.useSaveBrief.mockReturnValue(createMutationStub());
    hooks.useDeleteBrief.mockReturnValue(createMutationStub());
    hooks.useDeleteVariant.mockReturnValue(createMutationStub());
  });

  it('wraps read-only brief markdown in the shared prose container', () => {
    const { container } = render(
      <ThemeProvider>
        <FdePage />
      </ThemeProvider>
    );

    fireEvent.click(screen.getByText('demo-prototype'));
    fireEvent.click(screen.getByText('2026-03-07-BRIEF.md'));

    expect(screen.getByText('Read-only brief')).toBeInTheDocument();
    expect(container.querySelector('.prose')).not.toBeNull();
    expect(screen.getByText('Read-only brief').closest('.prose')).not.toBeNull();
    expect(hooks.useFdeBrief).toHaveBeenLastCalledWith('demo-prototype', '2026-03-07-BRIEF.md');
  });

  it('deletes a prototype through inline confirmation', () => {
    const confirmSpy = vi.spyOn(window, 'confirm').mockImplementation(() => true);
    const deletePrototype = createMutationStub();
    hooks.useDeletePrototype.mockReturnValue(deletePrototype);
    hooks.useFdePrototypes.mockReturnValue({
      data: {
        total: 1,
        prototypes: [prototypeWithAssets],
      },
      isLoading: false,
      error: null,
    });

    render(
      <ThemeProvider>
        <FdePage />
      </ThemeProvider>
    );

    const card = screen.getByTestId('fde-prototype-card-asset-prototype');
    fireEvent.click(within(card).getByLabelText('asset-prototype 프로토타입 삭제'));

    expect(within(card).getByTestId('fde-delete-confirmation')).toHaveTextContent('포트폴리오 1개 포함');
    expect(confirmSpy).not.toHaveBeenCalled();

    fireEvent.click(within(card).getByRole('button', { name: '삭제 확인' }));

    expect(deletePrototype.mutate).toHaveBeenCalledWith('asset-prototype');
    expect(confirmSpy).not.toHaveBeenCalled();
  });

  it('deletes a variant through inline confirmation', () => {
    const confirmSpy = vi.spyOn(window, 'confirm').mockImplementation(() => true);
    const deleteVariant = createMutationStub();
    hooks.useDeleteVariant.mockReturnValue(deleteVariant);
    hooks.useFdePrototypes.mockReturnValue({
      data: {
        total: 1,
        prototypes: [prototypeWithAssets],
      },
      isLoading: false,
      error: null,
    });

    render(
      <ThemeProvider>
        <FdePage />
      </ThemeProvider>
    );

    const card = screen.getByTestId('fde-prototype-card-asset-prototype');
    fireEvent.click(within(card).getByLabelText('variant-a 포트폴리오 삭제'));
    fireEvent.click(within(card).getByRole('button', { name: '삭제 확인' }));

    expect(deleteVariant.mutate).toHaveBeenCalledWith({ name: 'asset-prototype', variant: 'variant-a' });
    expect(confirmSpy).not.toHaveBeenCalled();
  });

  it('deletes a brief through inline confirmation', () => {
    const confirmSpy = vi.spyOn(window, 'confirm').mockImplementation(() => true);
    const deleteBrief = createMutationStub();
    hooks.useDeleteBrief.mockReturnValue(deleteBrief);
    hooks.useFdePrototypes.mockReturnValue({
      data: {
        total: 1,
        prototypes: [prototypeWithAssets],
      },
      isLoading: false,
      error: null,
    });

    render(
      <ThemeProvider>
        <FdePage />
      </ThemeProvider>
    );

    const card = screen.getByTestId('fde-prototype-card-asset-prototype');
    fireEvent.click(within(card).getByLabelText('2026-03-08-BRIEF.md 브리프 삭제'));
    fireEvent.click(within(card).getByRole('button', { name: '삭제 확인' }));

    expect(deleteBrief.mutate).toHaveBeenCalledWith({ name: 'asset-prototype', brief: '2026-03-08-BRIEF.md' });
    expect(confirmSpy).not.toHaveBeenCalled();
  });
});

import { describe, expect, it, vi, beforeEach } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/react';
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
});

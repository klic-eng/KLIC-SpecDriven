import { describe, expect, it, vi, beforeEach } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MuseMemory } from './MuseMemory';

const museApi = vi.hoisted(() => ({
  getMemorySummary: vi.fn(),
  getMemoryContent: vi.fn(),
  updateMemoryContent: vi.fn(),
  museKeys: {
    memory: ['muse', 'memory'] as const,
    markdown: (type: 'soul' | 'memory' | 'heartbeat') => ['muse', 'markdown', type] as const,
  },
}));

vi.mock('../api/muse', () => museApi);

function createWrapper() {
  const queryClient = new QueryClient({
    defaultOptions: {
      queries: {
        retry: false,
      },
    },
  });

  return function Wrapper({ children }: { children: React.ReactNode }) {
    return <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>;
  };
}

describe('MuseMemory read-only markdown surface', () => {
  beforeEach(() => {
    vi.clearAllMocks();

    museApi.getMemorySummary.mockResolvedValue({
      total_sessions: 3,
      memory_size: 2048,
      recent_sessions: [{ date: '2026-03-29', tasks: [], problems_solved: [], learnings: [] }],
    });

    museApi.getMemoryContent.mockImplementation(async (type: 'soul' | 'memory' | 'heartbeat') => {
      if (type === 'memory') {
        return '# Memory Notes\n\nRead-only memory body';
      }

      if (type === 'heartbeat') {
        return '# Activity Log\n\nRead-only heartbeat body';
      }

      return '# Identity\n\nRead-only soul body';
    });

    museApi.updateMemoryContent.mockResolvedValue(undefined);
  });

  it('keeps the shared prose wrapper for both read-only branches', async () => {
    const wrapper = createWrapper();
    const { container } = render(<MuseMemory />, { wrapper });

    await screen.findByText('Memory Notes');
    expect(screen.getByText('편집')).toBeInTheDocument();
    expect(container.querySelectorAll('.prose')).toHaveLength(1);
    expect(container.querySelector('.prose')?.textContent).toContain('Memory Notes');
    expect(container.querySelector('.prose [data-markdown-mode="full"]')).not.toBeNull();

    fireEvent.click(screen.getByText('활동 로그'));

    await screen.findByText('Activity Log');
    expect(screen.queryByText('편집')).not.toBeInTheDocument();
    expect(container.querySelectorAll('.prose')).toHaveLength(1);
    expect(container.querySelector('.prose')?.textContent).toContain('Activity Log');
    expect(container.querySelector('.prose [data-markdown-mode="full"]')).not.toBeNull();
  });
});

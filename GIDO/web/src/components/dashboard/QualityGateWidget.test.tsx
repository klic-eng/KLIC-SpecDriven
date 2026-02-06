/**
 * QualityGateWidget Component Tests
 *
 * TDD: Tests first for the Quality Gate widget component
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, renderHook } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { waitFor } from '@testing-library/dom';
import { QualityGateWidget } from './QualityGateWidget';

// Mock fetch API
const mockFetch = vi.fn();
globalThis.fetch = mockFetch;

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

describe('QualityGateWidget', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('renders loading state initially', () => {
    mockFetch.mockImplementation(
      () => new Promise(() => {}) // Never resolves - keeps loading state
    );

    const wrapper = createWrapper();
    const { container } = render(<QualityGateWidget />, { wrapper });

    // Should show loading indicator
    expect(container.textContent).toContain('품질 게이트');
  });

  it('renders passed state when gate passes', async () => {
    const mockResponse = {
      passed: true,
      failed_count: 0,
      failed_checks: [],
      timestamp: '2024-01-01T00:00:00Z',
      trust_score: 0.8,
      test_coverage: 0.7,
      mapping_coverage: 0.9,
      summary: 'Quality gate passed',
    };

    mockFetch.mockResolvedValue({
      ok: true,
      json: async () => mockResponse,
    });

    const wrapper = createWrapper();
    const { container } = render(<QualityGateWidget />, { wrapper });

    await waitFor(() => {
      expect(container.textContent).toContain('통과');
    });
  });

  it('renders failed state with count when gate fails', async () => {
    const mockResponse = {
      passed: false,
      failed_count: 2,
      failed_checks: [
        {
          check_name: 'Test Coverage',
          expected: '>=0.6',
          actual: '0.4',
          severity: 'high',
        },
        {
          check_name: 'TRUST Score',
          expected: '>=0.7',
          actual: '0.5',
          severity: 'critical',
        },
      ],
      timestamp: '2024-01-01T00:00:00Z',
      trust_score: 0.5,
      test_coverage: 0.4,
      mapping_coverage: 0.9,
      summary: 'Quality gate failed',
    };

    mockFetch.mockResolvedValue({
      ok: true,
      json: async () => mockResponse,
    });

    const wrapper = createWrapper();
    const { container } = render(<QualityGateWidget />, { wrapper });

    await waitFor(() => {
      expect(container.textContent).toContain('실패');
      expect(container.textContent).toContain('2');
    });
  });

  it('shows error state on fetch failure', async () => {
    mockFetch.mockRejectedValue(new Error('Failed to fetch'));

    const wrapper = createWrapper();
    const { container } = render(<QualityGateWidget />, { wrapper });

    await waitFor(() => {
      expect(container.textContent).toContain('오류');
    });
  });

  it('displays component without crashing', async () => {
    const mockResponse = {
      passed: false,
      failed_count: 1,
      failed_checks: [
        {
          check_name: 'Test Coverage',
          expected: '>=0.6',
          actual: '0.4',
          severity: 'high',
        },
      ],
      timestamp: '2024-01-01T00:00:00Z',
      trust_score: 0.8,
      test_coverage: 0.4,
      mapping_coverage: 0.9,
      summary: 'Quality gate failed',
    };

    mockFetch.mockResolvedValue({
      ok: true,
      json: async () => mockResponse,
    });

    const wrapper = createWrapper();
    const { container } = render(<QualityGateWidget />, { wrapper });

    await waitFor(() => {
      expect(container.textContent).toContain('실패');
      expect(container.querySelector('.border-red-500')).toBeInTheDocument();
    });
  });
});

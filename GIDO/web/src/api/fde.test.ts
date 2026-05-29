import { afterEach, describe, expect, it, vi } from 'vitest';
import { fetchFdeBrief, deleteFdeVariant, fetchFdeDesignTokens, fetchFdeExport, fetchFdeShare } from './fde';

function mockJsonResponse(body: unknown) {
  return Promise.resolve({
    ok: true,
    json: () => Promise.resolve(body),
  } as Response);
}

describe('fde api paths', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('encodes generated brief file names and unicode prototype names', async () => {
    const fetch = vi.fn(() => mockJsonResponse({ name: '시니어', brief: '2026-04-24-BRIEF.md', content: '# Brief' }));
    vi.stubGlobal('fetch', fetch);

    await fetchFdeBrief('시니어 일자리 플랫폼', '2026-04-24-BRIEF.md');

    expect(fetch).toHaveBeenCalledWith(
      '/api/fde/brief/%EC%8B%9C%EB%8B%88%EC%96%B4%20%EC%9D%BC%EC%9E%90%EB%A6%AC%20%ED%94%8C%EB%9E%AB%ED%8F%BC/2026-04-24-BRIEF.md',
      expect.objectContaining({ headers: expect.any(Object) }),
    );
  });

  it('encodes prototype and variant path segments for preview operations', async () => {
    const fetch = vi.fn(() => mockJsonResponse({ message: 'ok' }));
    vi.stubGlobal('fetch', fetch);

    await deleteFdeVariant('시니어 일자리 플랫폼', 'variant-a');

    expect(fetch).toHaveBeenCalledWith(
      '/api/fde/variant/%EC%8B%9C%EB%8B%88%EC%96%B4%20%EC%9D%BC%EC%9E%90%EB%A6%AC%20%ED%94%8C%EB%9E%AB%ED%8F%BC/variant-a',
      expect.objectContaining({ method: 'DELETE' }),
    );
  });

  it('encodes prototype names for dashboard action endpoints', async () => {
    const fetch = vi.fn(() => mockJsonResponse({ message: 'ok' }));
    vi.stubGlobal('fetch', fetch);

    await fetchFdeExport('시니어 일자리 플랫폼');
    await fetchFdeDesignTokens('시니어 일자리 플랫폼');
    await fetchFdeShare('시니어 일자리 플랫폼');

    expect(fetch).toHaveBeenNthCalledWith(
      1,
      '/api/fde/prototypes/%EC%8B%9C%EB%8B%88%EC%96%B4%20%EC%9D%BC%EC%9E%90%EB%A6%AC%20%ED%94%8C%EB%9E%AB%ED%8F%BC/export',
      expect.objectContaining({ headers: expect.any(Object) }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      2,
      '/api/fde/prototypes/%EC%8B%9C%EB%8B%88%EC%96%B4%20%EC%9D%BC%EC%9E%90%EB%A6%AC%20%ED%94%8C%EB%9E%AB%ED%8F%BC/tokens',
      expect.objectContaining({ headers: expect.any(Object) }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      3,
      '/api/fde/prototypes/%EC%8B%9C%EB%8B%88%EC%96%B4%20%EC%9D%BC%EC%9E%90%EB%A6%AC%20%ED%94%8C%EB%9E%AB%ED%8F%BC/share',
      expect.objectContaining({ headers: expect.any(Object) }),
    );
  });
});

import React from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { renderHook, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { useMappingDetail } from "./mapping";

const SPEC_ID = "시니어 일자리 플랫폼";
const ENCODED_SPEC_ID =
  "%EC%8B%9C%EB%8B%88%EC%96%B4%20%EC%9D%BC%EC%9E%90%EB%A6%AC%20%ED%94%8C%EB%9E%AB%ED%8F%BC";

function mockJsonResponse(body: unknown) {
  return Promise.resolve({
    ok: true,
    json: () => Promise.resolve(body),
  } as Response);
}

function wrapper({ children }: { children: React.ReactNode }) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return React.createElement(QueryClientProvider, { client: queryClient }, children);
}

describe("mapping api paths", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("encodes spec ids for mapping detail queries", async () => {
    const fetch = vi.fn(() =>
      mockJsonResponse({
        spec_id: SPEC_ID,
        files: [],
        functions: [],
        tests: [],
        quality_rules: [],
      }),
    );
    vi.stubGlobal("fetch", fetch);

    const { result } = renderHook(() => useMappingDetail(SPEC_ID), { wrapper });

    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(fetch).toHaveBeenCalledWith(
      `/api/mapping/${ENCODED_SPEC_ID}`,
      expect.objectContaining({ headers: expect.any(Object) }),
    );
  });
});

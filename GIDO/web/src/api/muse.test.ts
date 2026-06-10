import { afterEach, describe, expect, it, vi } from "vitest";
import {
  acceptSuggestion,
  disableRule,
  enableRule,
  generateErrorHook,
  getError,
  getInstinct,
  getPattern,
  rejectSuggestion,
  removeRule,
} from "./muse";

const ENTITY_ID = "domain 2026/시니어";
const ENCODED_ENTITY_ID = "domain%202026%2F%EC%8B%9C%EB%8B%88%EC%96%B4";

function mockResponse() {
  return Promise.resolve(new Response(JSON.stringify({ id: ENTITY_ID }), { status: 200 }));
}

describe("muse api paths", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("encodes pattern and instinct ids", async () => {
    const fetch = vi.fn(() => mockResponse());
    vi.stubGlobal("fetch", fetch);

    await getPattern(ENTITY_ID);
    await getInstinct(ENTITY_ID);

    expect(fetch).toHaveBeenNthCalledWith(
      1,
      `/api/muse/patterns/${ENCODED_ENTITY_ID}`,
      expect.objectContaining({ headers: expect.any(Object) }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      2,
      `/api/muse/instincts/${ENCODED_ENTITY_ID}`,
      expect.objectContaining({ headers: expect.any(Object) }),
    );
  });

  it("encodes suggestion ids for decision endpoints", async () => {
    const fetch = vi.fn(() => mockResponse());
    vi.stubGlobal("fetch", fetch);

    await acceptSuggestion(ENTITY_ID);
    await rejectSuggestion(ENTITY_ID);

    expect(fetch).toHaveBeenNthCalledWith(
      1,
      `/api/muse/suggestions/${ENCODED_ENTITY_ID}/accept`,
      expect.objectContaining({ method: "POST" }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      2,
      `/api/muse/suggestions/${ENCODED_ENTITY_ID}/reject`,
      expect.objectContaining({ method: "POST" }),
    );
  });

  it("encodes rule ids for mutation endpoints", async () => {
    const fetch = vi.fn(() => mockResponse());
    vi.stubGlobal("fetch", fetch);

    await removeRule(ENTITY_ID);
    await enableRule(ENTITY_ID);
    await disableRule(ENTITY_ID);

    expect(fetch).toHaveBeenNthCalledWith(
      1,
      `/api/muse/rules/${ENCODED_ENTITY_ID}`,
      expect.objectContaining({ method: "DELETE" }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      2,
      `/api/muse/rules/${ENCODED_ENTITY_ID}/enable`,
      expect.objectContaining({ method: "POST" }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      3,
      `/api/muse/rules/${ENCODED_ENTITY_ID}/disable`,
      expect.objectContaining({ method: "POST" }),
    );
  });

  it("encodes error ids for inspection and hook generation", async () => {
    const fetch = vi.fn(() => mockResponse());
    vi.stubGlobal("fetch", fetch);

    await getError(ENTITY_ID);
    await generateErrorHook(ENTITY_ID);

    expect(fetch).toHaveBeenNthCalledWith(
      1,
      `/api/muse/errors/${ENCODED_ENTITY_ID}`,
      expect.objectContaining({ headers: expect.any(Object) }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      2,
      `/api/muse/errors/${ENCODED_ENTITY_ID}/generate-hook`,
      expect.objectContaining({ method: "POST" }),
    );
  });
});

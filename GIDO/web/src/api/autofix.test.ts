import { afterEach, describe, expect, it, vi } from "vitest";
import { autofixApi } from "./autofix";

const SESSION_ID = "session 2026/시니어";
const ENCODED_SESSION_ID = "session%202026%2F%EC%8B%9C%EB%8B%88%EC%96%B4";

function mockJsonResponse(body: unknown) {
  return Promise.resolve({
    ok: true,
    json: () => Promise.resolve(body),
  } as Response);
}

describe("autofix api paths", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("encodes session ids for session detail endpoints", async () => {
    const fetch = vi.fn(() => mockJsonResponse({ id: SESSION_ID }));
    vi.stubGlobal("fetch", fetch);

    await autofixApi.getSession(SESSION_ID);

    expect(fetch).toHaveBeenCalledWith(
      `/api/autofix/sessions/${ENCODED_SESSION_ID}`,
      expect.objectContaining({ headers: expect.any(Object) }),
    );
  });
});

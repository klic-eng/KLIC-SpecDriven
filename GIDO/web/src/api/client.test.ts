import { afterEach, describe, expect, it, vi } from "vitest";
import { fetchApi } from "./client";

describe("fetchApi", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("returns undefined for successful no-content responses", async () => {
    const fetch = vi.fn(() => Promise.resolve(new Response(null, { status: 204 })));
    vi.stubGlobal("fetch", fetch);

    await expect(fetchApi<void>("/hada/reviews/demo", { method: "DELETE" })).resolves.toBeUndefined();
    expect(fetch).toHaveBeenCalledWith(
      "/api/hada/reviews/demo",
      expect.objectContaining({ method: "DELETE" }),
    );
  });
});

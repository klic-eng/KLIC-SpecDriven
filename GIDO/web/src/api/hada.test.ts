import { afterEach, describe, expect, it, vi } from "vitest";
import { deleteReview, getReview } from "./hada";

const REVIEW_ID = "review 2026/시니어";
const ENCODED_REVIEW_ID = "review%202026%2F%EC%8B%9C%EB%8B%88%EC%96%B4";

function mockJsonResponse(body: unknown) {
  return Promise.resolve({
    ok: true,
    json: () => Promise.resolve(body),
  } as Response);
}

describe("hada api paths", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("encodes review ids for read and delete endpoints", async () => {
    const fetch = vi
      .fn()
      .mockImplementationOnce(() => mockJsonResponse({ id: REVIEW_ID }))
      .mockImplementationOnce(() => Promise.resolve(new Response(null, { status: 204 })));
    vi.stubGlobal("fetch", fetch);

    await getReview(REVIEW_ID);
    await expect(deleteReview(REVIEW_ID)).resolves.toBeUndefined();

    expect(fetch).toHaveBeenNthCalledWith(
      1,
      `/api/hada/reviews/${ENCODED_REVIEW_ID}`,
      expect.objectContaining({ headers: expect.any(Object) }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      2,
      `/api/hada/reviews/${ENCODED_REVIEW_ID}`,
      expect.objectContaining({ method: "DELETE" }),
    );
  });
});

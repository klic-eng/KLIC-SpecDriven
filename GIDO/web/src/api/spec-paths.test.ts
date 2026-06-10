import { afterEach, describe, expect, it, vi } from "vitest";
import { fetchDiff } from "./diff";
import { fetchExport } from "./export";
import { fetchImpact } from "./impact";
import { deleteSpec, fetchSpec, updateSpec } from "./specs";
import { fetchSteering, generatePreSteering, updateSteering } from "./steering";

const SPEC_ID = "시니어 일자리 플랫폼";
const ENCODED_SPEC_ID =
  "%EC%8B%9C%EB%8B%88%EC%96%B4%20%EC%9D%BC%EC%9E%90%EB%A6%AC%20%ED%94%8C%EB%9E%AB%ED%8F%BC";

function mockJsonResponse(body: unknown) {
  return Promise.resolve({
    ok: true,
    json: () => Promise.resolve(body),
  } as Response);
}

describe("spec api paths", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("encodes spec ids for spec CRUD endpoints", async () => {
    const fetch = vi.fn(() => mockJsonResponse({ success: true, spec_id: SPEC_ID, message: "ok" }));
    vi.stubGlobal("fetch", fetch);

    await fetchSpec(SPEC_ID);
    await updateSpec(SPEC_ID, { title: "Senior Jobs" });
    await deleteSpec(SPEC_ID);

    expect(fetch).toHaveBeenNthCalledWith(
      1,
      `/api/specs/${ENCODED_SPEC_ID}`,
      expect.objectContaining({ headers: expect.any(Object) }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      2,
      `/api/specs/${ENCODED_SPEC_ID}`,
      expect.objectContaining({ method: "PUT" }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      3,
      `/api/specs/${ENCODED_SPEC_ID}`,
      expect.objectContaining({ method: "DELETE" }),
    );
  });

  it("encodes spec ids for analysis and export endpoints", async () => {
    const fetch = vi.fn(() => mockJsonResponse({}));
    vi.stubGlobal("fetch", fetch);

    await fetchDiff(SPEC_ID);
    await fetchImpact(SPEC_ID);
    await fetchExport(SPEC_ID, "html");

    expect(fetch).toHaveBeenNthCalledWith(
      1,
      `/api/diff/${ENCODED_SPEC_ID}`,
      expect.objectContaining({ headers: expect.any(Object) }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      2,
      `/api/impact/${ENCODED_SPEC_ID}`,
      expect.objectContaining({ headers: expect.any(Object) }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      3,
      `/api/export/${ENCODED_SPEC_ID}?format=html`,
      expect.objectContaining({ headers: expect.any(Object) }),
    );
  });

  it("encodes spec ids for steering endpoints", async () => {
    const fetch = vi.fn(() => mockJsonResponse({ success: true, message: "ok" }));
    vi.stubGlobal("fetch", fetch);

    await fetchSteering(SPEC_ID);
    await updateSteering(SPEC_ID, "content");
    await generatePreSteering(SPEC_ID);

    expect(fetch).toHaveBeenNthCalledWith(
      1,
      `/api/specs/${ENCODED_SPEC_ID}/steering`,
      expect.objectContaining({ headers: expect.any(Object) }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      2,
      `/api/specs/${ENCODED_SPEC_ID}/steering`,
      expect.objectContaining({ method: "PUT" }),
    );
    expect(fetch).toHaveBeenNthCalledWith(
      3,
      `/api/specs/${ENCODED_SPEC_ID}/pre-steering`,
      expect.objectContaining({ method: "POST" }),
    );
  });
});

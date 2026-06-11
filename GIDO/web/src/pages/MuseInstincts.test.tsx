import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { importInstincts } from "../api/muse";
import { MuseInstincts } from "./MuseInstincts";

vi.mock("../api/muse", () => ({
  getInstincts: vi.fn(() => Promise.resolve([])),
  exportInstincts: vi.fn(),
  importInstincts: vi.fn(),
  museKeys: {
    instincts: (filters?: unknown) => ["muse", "instincts", filters],
  },
}));

function renderPage() {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={queryClient}>
      <MuseInstincts />
    </QueryClientProvider>,
  );
}

describe("MuseInstincts", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    vi.mocked(importInstincts).mockReset();
  });

  it("shows import success inline instead of using browser alert", async () => {
    const user = userEvent.setup();
    const alertSpy = vi.spyOn(window, "alert").mockImplementation(() => undefined);
    vi.mocked(importInstincts).mockResolvedValueOnce({ imported: 2 });

    renderPage();

    await user.upload(
      screen.getByLabelText("본능 가져오기"),
      new File([JSON.stringify([{ id: "one" }, { id: "two" }])], "instincts.json", { type: "application/json" }),
    );

    expect(await screen.findByRole("status")).toHaveTextContent("2개 본능을 가져왔습니다.");
    expect(alertSpy).not.toHaveBeenCalled();
  });

  it("shows invalid import files inline instead of using browser alert", async () => {
    const user = userEvent.setup();
    const alertSpy = vi.spyOn(window, "alert").mockImplementation(() => undefined);

    renderPage();

    await user.upload(
      screen.getByLabelText("본능 가져오기"),
      new File(["not-json"], "instincts.json", { type: "application/json" }),
    );

    expect(await screen.findByRole("alert")).toHaveTextContent("본능 파일을 읽지 못했습니다.");
    expect(importInstincts).not.toHaveBeenCalled();
    expect(alertSpy).not.toHaveBeenCalled();
  });

  it("does not expose evolution as an alert action", async () => {
    const user = userEvent.setup();
    const alertSpy = vi.spyOn(window, "alert").mockImplementation(() => undefined);

    renderPage();

    await user.click(screen.getByRole("button", { name: "testing" }));

    expect(screen.getByRole("button", { name: "진화" })).toBeDisabled();
    expect(alertSpy).not.toHaveBeenCalled();
  });
});

import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { fetchExport } from "../../api/export";
import { ExportButton } from "./ExportButton";

vi.mock("../../api/export", () => ({
  fetchExport: vi.fn(),
  downloadExport: vi.fn(),
}));

describe("ExportButton", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    vi.mocked(fetchExport).mockReset();
  });

  it("shows export failures inline instead of using browser alert", async () => {
    const user = userEvent.setup();
    const alertSpy = vi.spyOn(window, "alert").mockImplementation(() => undefined);
    vi.mocked(fetchExport).mockRejectedValueOnce(new Error("network unavailable"));

    render(<ExportButton specId="auth" />);

    await user.click(screen.getByRole("button", { name: "내보내기" }));
    await user.click(screen.getByRole("button", { name: "HTML로 내보내기" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("내보내기에 실패했습니다: network unavailable");
    expect(alertSpy).not.toHaveBeenCalled();
  });
});

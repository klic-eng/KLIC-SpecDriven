import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { I18nProvider, translateElementTree, useI18n } from "./I18nProvider";
import { LANGUAGE_STORAGE_KEY, translateText } from "./dictionary";

function Probe() {
  const { language, setLanguage, t } = useI18n();
  return (
    <div>
      <p data-testid="active-language">{language}</p>
      <p>{t("Environment")}</p>
      <button onClick={() => setLanguage("en")}>en</button>
    </div>
  );
}

describe("i18n", () => {
  it("translates static text between English and Korean", () => {
    expect(translateText("Environment", "ko")).toBe("환경");
    expect(translateText("환경", "en")).toBe("Environment");
    expect(translateText("프로젝트", "en")).toBe("Projects");
    expect(translateText("새 스펙", "en")).toBe("New Spec");
    expect(translateText("Validate", "ko")).toBe("검증");
    expect(translateText("invalid", "ko")).toBe("invalid");
    expect(translateText("critical — K-LAW_029 위반 감지 — 2분 전", "en")).toBe(
      "critical — K-LAW_029 Violation Detected — 2m ago",
    );
    expect(translateText("Spec, requirement, keyword, file search... (⌘K)", "ko")).toBe(
      "스펙, 요구사항, 키워드, 파일 검색... (⌘K)",
    );
    expect(translateText("Collapse sidebar", "ko")).toBe("사이드바 접기");
    expect(translateText("사이드바 펼치기", "en")).toBe("Expand sidebar");
    expect(translateText("Collapse Workflow menu", "ko")).toBe("접기 워크플로우 메뉴");
    expect(translateText("Expand Workflow menu", "ko")).toBe("펼치기 워크플로우 메뉴");
  });

  it("provides the active language and persists changes", () => {
    localStorage.removeItem(LANGUAGE_STORAGE_KEY);
    render(
      <I18nProvider>
        <Probe />
      </I18nProvider>,
    );

    expect(screen.getByTestId("active-language")).toHaveTextContent("ko");
    expect(screen.getByText("환경")).toBeTruthy();

    fireEvent.click(screen.getByText("en"));

    expect(screen.getByTestId("active-language")).toHaveTextContent("en");
    expect(screen.getByText("Environment")).toBeTruthy();
    expect(localStorage.getItem(LANGUAGE_STORAGE_KEY)).toBe("en");
    localStorage.removeItem(LANGUAGE_STORAGE_KEY);
  });

  it("translates element text and accessibility attributes", () => {
    const root = document.createElement("div");
    root.innerHTML = '<button aria-label="메뉴 열기" title="알림">Workflow</button>';

    translateElementTree(root, "en");

    const button = root.querySelector("button")!;
    expect(button.textContent).toBe("Workflow");
    expect(button.getAttribute("aria-label")).toBe("Open menu");
    expect(button.getAttribute("title")).toBe("Notifications");

    translateElementTree(root, "ko");

    expect(button.textContent).toBe("워크플로우");
    expect(button.getAttribute("aria-label")).toBe("메뉴 열기");
    expect(button.getAttribute("title")).toBe("알림");
  });
});

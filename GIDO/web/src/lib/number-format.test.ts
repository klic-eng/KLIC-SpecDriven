import { describe, expect, it } from "vitest";
import { formatDecimal, formatPercent, formatScore, formatSignedDecimal, formatUnit } from "./number-format";

describe("number format helpers", () => {
  it("formats decimals to one place by default", () => {
    expect(formatDecimal(87.654)).toBe("87.7");
    expect(formatDecimal("12")).toBe("12.0");
  });

  it("formats score and rate labels with one decimal", () => {
    expect(formatPercent(66.666)).toBe("66.7%");
    expect(formatScore(91)).toBe("91.0점");
    expect(formatUnit(3.141, "h")).toBe("3.1h");
  });

  it("keeps signed deltas compact and finite", () => {
    expect(formatSignedDecimal(1.234)).toBe("+1.2");
    expect(formatSignedDecimal(-0.4)).toBe("-0.4");
    expect(formatSignedDecimal(undefined)).toBe("0.0");
  });
});

/**
 * no-hardcoded-colors — Tailwind 임의 색·hex 사용 감지
 *
 * fulfills: G-COR-CONST-002 (K-INV-001 정규소스)
 *
 * className 내 `[#hex]`, `[rgb(...)]`, `[hsl(...)]` 및
 * style 내 `#hex` 색상 값을 감지한다.
 * `var(--...)` 참조와 표준 Tailwind 클래스는 허용.
 */

export interface ColorViolation {
  line: number;
  col: number;
  value: string;
  type: "hex-bracket" | "rgb-bracket" | "hsl-bracket" | "hex-style";
}

const HEX_BRACKET = /\[([#][0-9a-fA-F]{3,8})\]/g;
const RGB_BRACKET = /\[(rgb\([^)]*\))\]/g;
const HSL_BRACKET = /\[(hsl\([^)]*\))\]/g;
const HEX_STYLE = /["'`]#[0-9a-fA-F]{3,8}["'`]/g;

const ALLOWED_ARBITRARY = /\[var\(--/;

export function lintColorCompliance(source: string): ColorViolation[] {
  const violations: ColorViolation[] = [];
  const lines = source.split("\n");

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];

    // Skip lines that use CSS variables in brackets
    if (ALLOWED_ARBITRARY.test(line)) continue;

    // className bracket hex: bg-[#ff0000]
    for (const match of line.matchAll(HEX_BRACKET)) {
      violations.push({
        line: i + 1,
        col: (match.index ?? 0) + 1,
        value: match[1],
        type: "hex-bracket",
      });
    }

    // className bracket rgb
    for (const match of line.matchAll(RGB_BRACKET)) {
      violations.push({
        line: i + 1,
        col: (match.index ?? 0) + 1,
        value: match[1],
        type: "rgb-bracket",
      });
    }

    // className bracket hsl
    for (const match of line.matchAll(HSL_BRACKET)) {
      violations.push({
        line: i + 1,
        col: (match.index ?? 0) + 1,
        value: match[1],
        type: "hsl-bracket",
      });
    }

    // style hex: color: "#ff0000"
    for (const match of line.matchAll(HEX_STYLE)) {
      // Skip if it's inside a var() — already handled above
      const before = line.substring(0, match.index);
      if (before.includes("var(") && !before.includes(")")) continue;
      violations.push({
        line: i + 1,
        col: (match.index ?? 0) + 1,
        value: match[0].replace(/["'`]/g, ""),
        type: "hex-style",
      });
    }
  }

  return violations;
}

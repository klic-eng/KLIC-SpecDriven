/**
 * Token JSON Export — CSS custom properties → JSON
 *
 * fulfills: G-DAR-TOKEN-006
 * 빌드 시 5계층 CSS 토큰을 JSON으로 export.
 * 다른 플랫폼(Native, Figma)에서 동일 토큰 사용 가능.
 */

export function parseTokenLayers(css: string): Record<string, string> {
  const tokens: Record<string, string> = {};
  const rootMatch = css.match(/:root\s*\{([^}]+)\}/s);
  if (!rootMatch) return tokens;

  const decls = rootMatch[1];
  const propRegex = /^\s*(--[a-zA-Z0-9-]+)\s*:\s*(.+?)\s*;?\s*$/gm;
  let match: RegExpExecArray | null;
  while ((match = propRegex.exec(decls)) !== null) {
    tokens[match[1]] = match[2].trim();
  }
  return tokens;
}

export function exportTokensJSON(tokens: Record<string, string>): string {
  const sorted = Object.keys(tokens)
    .sort()
    .reduce(
      (acc, key) => {
        acc[key] = tokens[key];
        return acc;
      },
      {} as Record<string, string>,
    );
  return JSON.stringify(sorted, null, 2);
}

/**
 * CLI entry: bun run scripts/token-export.ts
 */
if (import.meta.main) {
  const fs = await import("fs");
  const path = await import("path");

  const tokenDir = path.resolve(import.meta.dir, "../src/styles/tokens");
  const allTokens: Record<string, string> = {};

  for (const file of fs.readdirSync(tokenDir).filter((f) => f.endsWith(".css"))) {
    const css = fs.readFileSync(path.join(tokenDir, file), "utf-8");
    Object.assign(allTokens, parseTokenLayers(css));
  }

  const output = exportTokensJSON(allTokens);
  const outPath = path.resolve(import.meta.dir, "../dist/tokens.json");
  fs.mkdirSync(path.dirname(outPath), { recursive: true });
  fs.writeFileSync(outPath, output + "\n");
  console.log(`Exported ${Object.keys(allTokens).length} tokens to ${outPath}`);
}

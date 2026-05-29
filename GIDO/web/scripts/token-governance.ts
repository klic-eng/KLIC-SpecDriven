/// <reference types="node" />
/**
 * Token Governance — gido-ux-refactor / T0-7
 * fulfills: G-DAR-TOKEN-007, AC-5
 *
 * Pure logic. CI invokes runFromEnv() with PR context.
 */

export type TokenLayer =
  | "primitive"
  | "reference"
  | "system"
  | "component"
  | "variant";

export type GovernanceVerdict = "approved" | "blocked";

export interface GovernanceInput {
  changedFiles: string[];
  labels: string[];
}

export interface GovernanceResult {
  verdict: GovernanceVerdict;
  reason: string;
  touchedLayers: TokenLayer[];
  requiredLabels: string[];
  missingLabels: string[];
}

const LAYER_RULES: Array<{
  pattern: RegExp;
  layer: TokenLayer;
  requiredLabel: string | null;
}> = [
  {
    pattern: /\/styles\/tokens\/1-primitive\.css$/,
    layer: "primitive",
    requiredLabel: "design-system-owner",
  },
  {
    pattern: /\/styles\/tokens\/2-reference\.css$/,
    layer: "reference",
    requiredLabel: "brand-owner",
  },
  {
    pattern: /\/styles\/tokens\/3-system(-light)?\.css$/,
    layer: "system",
    requiredLabel: "design-system-owner",
  },
  {
    pattern: /\/styles\/tokens\/4-component\.css$/,
    layer: "component",
    requiredLabel: null,
  },
  {
    pattern: /\/styles\/tokens\/5-variant\.css$/,
    layer: "variant",
    requiredLabel: null,
  },
];

export function classifyTokenLayer(path: string): TokenLayer | null {
  for (const rule of LAYER_RULES) {
    if (rule.pattern.test(path)) return rule.layer;
  }
  return null;
}

function requiredLabelFor(layer: TokenLayer): string | null {
  return LAYER_RULES.find((r) => r.layer === layer)?.requiredLabel ?? null;
}

export function evaluateGovernance(input: GovernanceInput): GovernanceResult {
  const touchedLayers = Array.from(
    new Set(
      input.changedFiles
        .map(classifyTokenLayer)
        .filter((l): l is TokenLayer => l !== null)
    )
  );

  if (touchedLayers.length === 0) {
    return {
      verdict: "approved",
      reason: "no token files touched",
      touchedLayers: [],
      requiredLabels: [],
      missingLabels: [],
    };
  }

  const requiredLabels = Array.from(
    new Set(
      touchedLayers
        .map(requiredLabelFor)
        .filter((l): l is string => l !== null)
    )
  );

  const labelSet = new Set(input.labels);
  const missingLabels = requiredLabels.filter((l) => !labelSet.has(l));

  if (missingLabels.length === 0) {
    return {
      verdict: "approved",
      reason:
        requiredLabels.length === 0
          ? `only ungated layers touched: ${touchedLayers.join(", ")}`
          : `all required labels present: ${requiredLabels.join(", ")}`,
      touchedLayers,
      requiredLabels,
      missingLabels: [],
    };
  }

  return {
    verdict: "blocked",
    reason: `missing required label(s) for token layer change: ${missingLabels.join(", ")}`,
    touchedLayers,
    requiredLabels,
    missingLabels,
  };
}

/** CI entry — reads stdin JSON `{changedFiles, labels}` and exits 0/1. */
export async function runFromStdin(): Promise<void> {
  const { stdin } = await import("node:process");
  let raw = "";
  for await (const chunk of stdin) raw += chunk;
  const input: GovernanceInput = JSON.parse(raw);
  const result = evaluateGovernance(input);
  process.stdout.write(JSON.stringify(result, null, 2) + "\n");
  process.exit(result.verdict === "approved" ? 0 : 1);
}

const isMain =
  typeof process !== "undefined" &&
  process.argv[1] &&
  /token-governance\.(ts|js|mjs)$/.test(process.argv[1]);
if (isMain) {
  runFromStdin().catch((err) => {
    console.error(err);
    process.exit(2);
  });
}

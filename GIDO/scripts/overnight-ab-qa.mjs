#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import process from "node:process";

const scriptDir = path.dirname(new URL(import.meta.url).pathname);
const gidoRoot = path.resolve(scriptDir, "..");
const repoRoot = path.resolve(gidoRoot, "..");
const webRoot = path.join(gidoRoot, "web");

const defaultRoutes = [
  "/",
  "/workflow",
  "/quality",
  "/quality?tab=sync-status",
  "/web-analysis",
  "/specs",
  "/projects",
];

const variants = [
  { id: "A-desktop", width: 1440, height: 1000 },
  { id: "B-mobile", width: 390, height: 844 },
];

function parseArgs(argv) {
  const opts = {
    baseUrl: "http://127.0.0.1:5555",
    intervalSec: 900,
    iterations: null,
    until: null,
    once: false,
    routes: defaultRoutes,
  };

  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    const next = () => {
      i += 1;
      if (i >= argv.length) throw new Error(`Missing value for ${arg}`);
      return argv[i];
    };

    if (arg === "--base-url") opts.baseUrl = next().replace(/\/$/, "");
    else if (arg === "--interval-sec") opts.intervalSec = Number(next());
    else if (arg === "--iterations") opts.iterations = Number(next());
    else if (arg === "--until") opts.until = next();
    else if (arg === "--once") opts.once = true;
    else if (arg === "--routes") opts.routes = next().split(",").map((route) => route.trim()).filter(Boolean);
    else if (arg === "--help" || arg === "-h") {
      printHelp();
      process.exit(0);
    } else {
      throw new Error(`Unknown argument: ${arg}`);
    }
  }

  if (!Number.isFinite(opts.intervalSec) || opts.intervalSec < 1) {
    throw new Error("--interval-sec must be a positive number");
  }
  if (opts.iterations != null && (!Number.isInteger(opts.iterations) || opts.iterations < 1)) {
    throw new Error("--iterations must be a positive integer");
  }
  return opts;
}

function printHelp() {
  console.log(`Usage: GIDO/scripts/overnight-ab-qa.mjs [options]

Options:
  --once                 Run exactly one cycle
  --until HH:MM          Run until local time HH:MM, rolling to tomorrow if needed
  --iterations N         Run N cycles
  --interval-sec N       Wait N seconds between cycles (default: 900)
  --base-url URL         Dashboard URL (default: http://127.0.0.1:5555)
  --routes a,b,c         Comma-separated route list
`);
}

function timestamp() {
  return new Date().toISOString();
}

function localRunId() {
  const d = new Date();
  const pad = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}${pad(d.getMonth() + 1)}${pad(d.getDate())}-${pad(d.getHours())}${pad(d.getMinutes())}${pad(d.getSeconds())}`;
}

function untilDate(hhmm) {
  if (!hhmm) return null;
  const match = /^(\d{1,2}):(\d{2})$/.exec(hhmm);
  if (!match) throw new Error("--until must use HH:MM");
  const target = new Date();
  target.setHours(Number(match[1]), Number(match[2]), 0, 0);
  if (target <= new Date()) target.setDate(target.getDate() + 1);
  return target;
}

function ensureDir(dir) {
  fs.mkdirSync(dir, { recursive: true });
}

function append(file, text) {
  fs.appendFileSync(file, text.endsWith("\n") ? text : `${text}\n`);
}

function runCommand({ label, command, args, cwd, logsDir, cycle }) {
  const safe = label.replace(/[^a-z0-9_.-]+/gi, "-").toLowerCase();
  const outFile = path.join(logsDir, `${String(cycle).padStart(3, "0")}-${safe}.log`);
  const startedAt = timestamp();
  const result = spawnSync(command, args, {
    cwd,
    encoding: "utf8",
    maxBuffer: 1024 * 1024 * 20,
    env: { ...process.env, CI: process.env.CI ?? "1" },
  });
  const endedAt = timestamp();
  const output = [
    `$ ${command} ${args.join(" ")}`,
    `cwd=${cwd}`,
    `started_at=${startedAt}`,
    `ended_at=${endedAt}`,
    `exit_code=${result.status ?? "signal"}`,
    "",
    result.stdout ?? "",
    result.stderr ?? "",
  ].join("\n");
  fs.writeFileSync(outFile, output);
  return {
    label,
    command: `${command} ${args.join(" ")}`,
    cwd,
    exitCode: result.status,
    signal: result.signal,
    ok: result.status === 0,
    log: path.relative(repoRoot, outFile),
  };
}

function parseAgentBrowserJson(stdout) {
  const trimmed = stdout.trim();
  if (!trimmed) return null;
  try {
    return JSON.parse(trimmed);
  } catch {
    const first = trimmed.indexOf("{");
    const last = trimmed.lastIndexOf("}");
    if (first >= 0 && last > first) {
      return JSON.parse(trimmed.slice(first, last + 1));
    }
    throw new Error(`Could not parse agent-browser JSON: ${trimmed.slice(0, 200)}`);
  }
}

function runAgentBrowser(args, label, logsDir, cycle) {
  const result = runCommand({
    label,
    command: "npx",
    args: ["agent-browser", ...args],
    cwd: repoRoot,
    logsDir,
    cycle,
  });
  const logText = fs.readFileSync(path.join(repoRoot, result.log), "utf8");
  const body = logText.split("\n\n").slice(1).join("\n\n");
  return { ...result, body };
}

function browserEvalScript() {
  return `(() => {
    const bodyText = document.body ? document.body.innerText : "";
    const longScoreDecimals = [...new Set(bodyText.match(/\\d+\\.\\d{2,}(?:%|점|\\/100)/g) || [])];
    const oneDecimalSamples = [...new Set(bodyText.match(/\\d+\\.\\d(?:%|점|\\/100)/g) || [])].slice(0, 20);
    const visibleOverflow = Array.from(document.querySelectorAll("body *"))
      .map((el) => {
        const rect = el.getBoundingClientRect();
        const style = getComputedStyle(el);
        const text = (el.innerText || el.textContent || "").trim().replace(/\\s+/g, " ");
        return {
          tag: el.tagName.toLowerCase(),
          text: text.slice(0, 80),
          delta: Math.round(el.scrollWidth - el.clientWidth),
          width: Math.round(rect.width),
          height: Math.round(rect.height),
          display: style.display,
          visibility: style.visibility
        };
      })
      .filter((item) => item.delta > 2 && item.width > 0 && item.height > 0 && item.display !== "none" && item.visibility !== "hidden" && item.text.length > 0)
      .slice(0, 10);
    return {
      url: location.href,
      title: document.title,
      visibleTextLength: bodyText.length,
      longScoreDecimals,
      oneDecimalSamples,
      visibleOverflow
    };
  })()`;
}

function runBrowserVariant({ variant, baseUrl, routes, logsDir, cycle, runDir }) {
  const session = `overnight-ab-${variant.id}`;
  const routeResults = [];
  const setup = runAgentBrowser(["--session", session, "set", "viewport", String(variant.width), String(variant.height)], `${variant.id}-viewport`, logsDir, cycle);
  let ok = setup.ok;

  for (const route of routes) {
    const routeKey = route.replace(/[^a-z0-9]+/gi, "-").replace(/^-|-$/g, "") || "root";
    const url = `${baseUrl}${route}`;
    const open = runAgentBrowser(["--session", session, "open", url], `${variant.id}-${routeKey}-open`, logsDir, cycle);
    const wait = runAgentBrowser(["--session", session, "wait", "--load", "networkidle"], `${variant.id}-${routeKey}-wait`, logsDir, cycle);
    const evalResult = runAgentBrowser(["--session", session, "eval", browserEvalScript()], `${variant.id}-${routeKey}-eval`, logsDir, cycle);
    const errors = runAgentBrowser(["--session", session, "errors", "--clear"], `${variant.id}-${routeKey}-errors`, logsDir, cycle);

    let metrics = null;
    let parseError = null;
    try {
      metrics = parseAgentBrowserJson(evalResult.body);
    } catch (error) {
      parseError = error instanceof Error ? error.message : String(error);
    }

    const pageErrors = errors.body.trim() === "ok" ? [] : errors.body.trim().split("\n").filter(Boolean);
    const routeOk = open.ok &&
      wait.ok &&
      evalResult.ok &&
      errors.ok &&
      !parseError &&
      metrics &&
      metrics.visibleTextLength > 0 &&
      metrics.longScoreDecimals.length === 0 &&
      pageErrors.length === 0;

    ok = ok && routeOk;
    routeResults.push({
      route,
      url,
      ok: Boolean(routeOk),
      commandOk: { open: open.ok, wait: wait.ok, eval: evalResult.ok, errors: errors.ok },
      parseError,
      pageErrors,
      metrics,
      logs: [open.log, wait.log, evalResult.log, errors.log],
    });
  }

  runAgentBrowser(["--session", session, "close"], `${variant.id}-close`, logsDir, cycle);

  const report = {
    variant: variant.id,
    viewport: { width: variant.width, height: variant.height },
    ok,
    routes: routeResults,
  };
  const file = path.join(runDir, `browser-${String(cycle).padStart(3, "0")}-${variant.id}.json`);
  fs.writeFileSync(file, `${JSON.stringify(report, null, 2)}\n`);
  return { ...report, file: path.relative(repoRoot, file) };
}

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  const deadline = untilDate(opts.until);
  const runId = localRunId();
  const runDir = path.join(repoRoot, ".gido", "artifacts", "overnight-ab", runId);
  const logsDir = path.join(runDir, "logs");
  ensureDir(logsDir);
  const eventsLog = path.join(runDir, "events.log");
  const summaryPath = path.join(runDir, "summary.json");
  const maxCycles = opts.once ? 1 : opts.iterations;
  const cycles = [];

  append(eventsLog, `[${timestamp()}] start run_id=${runId} base_url=${opts.baseUrl}`);
  append(eventsLog, `[${timestamp()}] variants=${variants.map((v) => `${v.id}:${v.width}x${v.height}`).join(",")}`);
  append(eventsLog, `[${timestamp()}] routes=${opts.routes.join(",")}`);

  let cycle = 0;
  while (true) {
    if (deadline && new Date() >= deadline) break;
    if (maxCycles && cycle >= maxCycles) break;
    cycle += 1;
    append(eventsLog, `[${timestamp()}] cycle ${cycle} start`);

    const commands = [
      runCommand({ label: "http-head", command: "curl", args: ["-fsSI", opts.baseUrl], cwd: repoRoot, logsDir, cycle }),
      runCommand({ label: "web-test", command: "bun", args: ["run", "test:run"], cwd: webRoot, logsDir, cycle }),
      runCommand({ label: "web-build", command: "bun", args: ["run", "build"], cwd: webRoot, logsDir, cycle }),
      runCommand({ label: "cargo-build", command: "cargo", args: ["build"], cwd: gidoRoot, logsDir, cycle }),
    ];

    const browser = variants.map((variant) => runBrowserVariant({
      variant,
      baseUrl: opts.baseUrl,
      routes: opts.routes,
      logsDir,
      cycle,
      runDir,
    }));

    const ok = commands.every((entry) => entry.ok) && browser.every((entry) => entry.ok);
    const cycleRecord = { cycle, startedAt: timestamp(), ok, commands, browser };
    cycles.push(cycleRecord);
    fs.writeFileSync(summaryPath, `${JSON.stringify({ runId, baseUrl: opts.baseUrl, deadline, cycles }, null, 2)}\n`);
    append(eventsLog, `[${timestamp()}] cycle ${cycle} ${ok ? "pass" : "fail"}`);

    if (!ok) {
      append(eventsLog, `[${timestamp()}] stopping on failure for immediate inspection`);
      process.exitCode = 1;
      break;
    }
    if (opts.once || (maxCycles && cycle >= maxCycles)) break;
    if (deadline && Date.now() + opts.intervalSec * 1000 > deadline.getTime()) break;
    await sleep(opts.intervalSec * 1000);
  }

  append(eventsLog, `[${timestamp()}] done cycles=${cycles.length} status=${process.exitCode === 1 ? "fail" : "pass"}`);
  console.log(`run_dir=${path.relative(repoRoot, runDir)}`);
  console.log(`summary=${path.relative(repoRoot, summaryPath)}`);
  console.log(`status=${process.exitCode === 1 ? "fail" : "pass"}`);
}

main().catch((error) => {
  console.error(error instanceof Error ? error.stack || error.message : error);
  process.exit(1);
});

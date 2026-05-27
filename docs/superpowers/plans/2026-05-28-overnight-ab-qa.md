# Overnight A/B QA Plan

Date: 2026-05-28 KST

## Objective

Run an unattended overnight A/B-style QA pass on the local GIDO dashboard and keep evidence for morning review.

## Variants

Variant A: desktop baseline

- Viewport: 1440 x 1000
- Purpose: verify the normal operator layout after the score-formatting changes.

Variant B: mobile stress

- Viewport: 390 x 844
- Purpose: verify the same workflows under a narrow viewport where text overflow and compact score labels are more likely to fail.

## Scope

Routes:

- `/`
- `/workflow`
- `/quality`
- `/quality?tab=sync-status`
- `/web-analysis`
- `/specs`
- `/projects`

Gates per cycle:

- `bun run test:run` in `GIDO/web`
- `bun run build` in `GIDO/web`
- `cargo build` in `GIDO`
- HTTP 200 check on the configured dashboard base URL
- Browser scan for both variants with `agent-browser`

Browser assertions:

- No visible score/rate text with two or more decimal places, such as `12.34%`, `12.34점`, or `12.34/100`
- No browser page errors reported by `agent-browser errors --clear`
- Each route produces visible body text
- Overflow samples are recorded for review, but not used as a hard fail unless paired with page errors or broken content

## Evidence

The runner writes to:

- `.gido/artifacts/overnight-ab/<run-id>/events.log`
- `.gido/artifacts/overnight-ab/<run-id>/summary.json`
- `.gido/artifacts/overnight-ab/<run-id>/browser-*.json`
- `.gido/artifacts/overnight-ab/<run-id>/logs/*.log`

These outputs are runtime evidence and are not committed.

## Runbook

One cycle:

```bash
GIDO/scripts/overnight-ab-qa.mjs --once
```

Overnight run until 08:00 local time:

```bash
GIDO/scripts/overnight-ab-qa.mjs --until 08:00 --interval-sec 900
```

Background run:

```bash
nohup GIDO/scripts/overnight-ab-qa.mjs --until 08:00 --interval-sec 900 > .gido/artifacts/overnight-ab/runner.out 2>&1 &
```

## Morning Review

1. Check that the runner is still active or completed cleanly.
2. Open the newest `.gido/artifacts/overnight-ab/<run-id>/summary.json`.
3. If any cycle failed, inspect the matching log files and browser JSON file.
4. Fix the failure, rerun `GIDO/scripts/overnight-ab-qa.mjs --once`, then commit and push the fix.

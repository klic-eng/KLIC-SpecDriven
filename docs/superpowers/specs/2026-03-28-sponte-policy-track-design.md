# Sponte Policy Track Design

Date: 2026-03-28
Status: proposed
Scope: first implementation slice only

## Goal

Add a new `policy` track to Sponte so GIDO can run measured experiments on governing text artifacts instead of only on specs or code.

The first slice is intentionally narrow:
- experiment on policy text only
- use minimal-diff edits only
- evaluate with a fixed regression task set
- keep existing Sponte loop structure where possible

This design translates the paper idea of self-evolving runtime context into a GIDO-native workflow:
- ratio proposes a policy patch hypothesis
- corpus applies a minimal textual patch
- evaluation scores the new policy on fixed tasks
- veritas decides KEEP / DISCARD / CRASH
- memory stores validated and failed policy patterns

## Why this belongs in Sponte

Sponte already has the right loop shape:
- iterative rounds
- hypothesis generation
- bounded implementation
- metric-based verdicts
- memory updates
- strategy escalation when progress stalls

That makes Sponte the right home for policy evolution experiments.

Using `code` or `spec` for this would blur semantics:
- `spec` should stay focused on requirements and planning artifacts
- `code` should stay focused on implementation changes
- `policy` should own constitution, skill, and agent prompt evolution

## Recommended Scope

### New track

Add a third track:
- `spec`
- `code`
- `policy`

`policy` experiments target only governing text artifacts such as:
- `.gido/config/constitution.toml`
- `GIDO/marketplace/plugins/gido/skills/**/SKILL.md`
- selected agent prompt markdown files

The first implementation SHOULD start with a very small allowlist rather than broad discovery.

## Architecture

### Track model

Extend the existing Sponte track model so `policy` behaves like `spec` and `code` at the storage and orchestration level.

The following existing per-track files remain the source of truth:
- `goal.md`
- `metric.toml`
- `memory.md`
- `session.md`
- `experiments.jsonl`
- `strategies.jsonl`

The design intentionally reuses the current Sponte directory and lifecycle model instead of introducing a parallel subsystem.

### Agent roles in the policy track

#### ratio
Generates the next hypothesis from:
- recent experiment results
- confirmed and rejected memory
- a summary of policy failures and successes
- the current goal and metric definition

For `policy`, ratio MUST propose:
- one target file or a tightly bounded set of files
- one small wording or structure change
- an expected behavioral improvement
- a falsification condition

#### corpus
Implements the hypothesis as a minimal textual patch.

For `policy`, corpus MUST:
- edit only allowlisted files named by the hypothesis
- avoid broad rewrites
- avoid exploratory browsing
- prefer one logical patch per round
- stop after the bounded change is applied

#### veritas
Compares the before/after evaluation result and returns:
- `KEEP`
- `DISCARD`
- `CRASH`

#### contra / radix
Remain escalation tools for stalled policy evolution:
- contra questions whether the current policy direction is wrong
- radix proposes a constrained strategic pivot when repeated rounds stagnate

## Data Flow

A single `policy` round works like this:

1. Load current policy state
   - constitution rules
   - selected skill docs
   - selected agent prompt docs

2. Load recent experiment history
   - recent KEEP / DISCARD / CRASH outcomes
   - memory-confirmed useful patterns
   - memory-listed bad patterns

3. Build a failure summary
   Typical categories:
   - unsupported claims
   - missing evidence
   - over-editing beyond requested scope
   - wrong tool selection
   - implementation before design approval
   - mismatch between docs and real behavior

4. ratio proposes a hypothesis
   Example shape:
   - file: `constitution.toml`
   - change: tighten one evidence rule or reduce ambiguity in one wording block
   - expectation: fewer unsupported claims on regression tasks
   - falsifier: no score gain or increased refusal / confusion rate

5. corpus applies the patch
   - minimal diff only
   - no unrelated cleanup

6. evaluation runs the fixed regression set
   - same task set before and after the patch
   - same scoring criteria

7. veritas issues verdict
   - KEEP if net improvement is real
   - DISCARD if no improvement or regression
   - CRASH if the change breaks the workflow or produces invalid behavior

8. belief update persists what was learned
   - useful wording patterns
   - harmful wording patterns
   - known failure signatures
   - reusable strategy skills

## Evaluation Model

The first slice SHOULD use a simple weighted score instead of RL or search-based training.

### Proposed regression dimensions

- `task_success_rate`
  - whether the agent completes the task correctly
- `evidence_coverage`
  - whether claims are backed by concrete evidence or execution output
- `unsupported_claim_penalty`
  - penalty for conclusions without evidence
- `over_edit_penalty`
  - penalty for broad or unnecessary changes
- `wrong_tool_penalty`
  - penalty for violating expected tool-use discipline

### Example weighted score

- task success rate: 40%
- evidence coverage: 25%
- unsupported claim penalty: 15%
- over-edit penalty: 10%
- wrong tool penalty: 10%

The exact weights can change later, but the first slice SHOULD optimize for:
- correctness first
- evidence discipline second
- minimal-diff behavior third

## First Experiment Slice

The first experiment set MUST stay small.

### Initial target set

1. `.gido/config/constitution.toml`
   Focus on:
   - evidence rules
   - verification rules
   - minimal-diff / scope-control rules

2. one or two core skill docs
   Recommended starting point:
   - `init`
   - one additional high-traffic workflow skill

3. one policy-editing agent prompt
   This agent proposes bounded wording changes based on failure summaries.

### First-pass evaluation tasks

Use a small fixed suite of representative tasks such as:
- review a doc-vs-code mismatch and recommend only verified corrections
- propose a minimal-diff policy patch for an evidence failure
- refuse broad rewrite behavior when only a narrow fix is justified
- choose the right process skill before implementation
- explain uncertainty when evidence is incomplete

These tasks should be stable enough to compare policy versions over time.

## Guardrails

The first slice MUST NOT include:
- RL training
- UCB or tree search orchestration
- live auto-adoption from production traffic
- broad multi-file policy rewrites
- simultaneous optimization across all skill packs
- mixed optimization of code, spec, and policy in one round

The first slice exists to answer a narrower question:

> Can a dedicated `policy` track improve governing text artifacts through small measured patches better than ad-hoc manual edits?

## Success Criteria

The first slice is successful if it demonstrates all of the following:

1. `policy` track can run end-to-end inside Sponte
2. policy patches are bounded and reviewable
3. the regression set can distinguish better vs worse policy variants
4. at least one policy patch is kept because it measurably improves results
5. memory captures reusable policy evolution patterns

## Risks

### 1. Metric gaming
Policy wording may overfit the regression set.

Mitigation:
- keep tasks diverse
- keep penalties for brittle behavior
- periodically rotate or expand the holdout set

### 2. Ambiguous scoring
Some failures may be subjective.

Mitigation:
- start with narrow, operational metrics
- prefer binary or rubric-based checks where possible

### 3. Policy churn
Too many policy edits can create instability.

Mitigation:
- one logical patch per round
- explicit KEEP / DISCARD memory
- small allowlist for first slice

### 4. Semantic overlap with existing tracks
Users may confuse `policy` with `spec` or `code`.

Mitigation:
- define `policy` as governing text only
- keep target files explicit in setup and goal docs

## Recommended Implementation Order

1. Add `policy` to the track model and storage paths
2. Scaffold a `policy` track directory layout identical to existing tracks
3. Define allowlisted target files for the first slice
4. Add policy-specific ratio and corpus prompt constraints
5. Add a fixed regression evaluator for policy tasks
6. Wire verdicts into the normal memory/session update flow
7. Run a very small pilot on constitution + one skill

## Decision

Proceed with a dedicated `policy` track inside Sponte, beginning with a narrow experiment slice centered on constitution and skill-document evolution.

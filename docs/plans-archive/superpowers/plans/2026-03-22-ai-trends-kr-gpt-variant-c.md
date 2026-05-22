# AI Trends KR GPT Variant C Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a new Variant C brief and prototype for `ai-trends-kr-GPT` that converts the product from a trend-reading magazine into a judgment-first action board.

**Architecture:** The work proceeds in three layers: first translate the approved Variant C design spec into a dated BRIEF-C document, then generate `.gido/prototypes/ai-trends-kr-GPT/variant-c/` from that BRIEF, then review and refine the generated prototype until the judgment-board identity is visually and structurally clear. The prototype must preserve one canonical board state, judgment-card-first IA, re-judgment controls, and action-first CTA hierarchy.

**Tech Stack:** Markdown BRIEF files, FDE prototype generator workflow, static HTML/CSS/JS, local `_vendor` assets, existing `/gido:fde:generate` command flow.

---

## File Structure

### Existing files to read and use as source of truth
- `docs/superpowers/specs/2026-03-22-ai-trends-kr-gpt-variant-c-design.md` — Variant C design spec that must be treated as the source of truth after explicit readiness verification
- `.gido/prototypes/ai-trends-kr-GPT/2026-03-21-BRIEF-A.md` — existing Variant A brief pattern and field structure
- `.gido/prototypes/ai-trends-kr-GPT/2026-03-21-BRIEF-B.md` — existing Variant B brief pattern and field structure
- `.claude/agents/gido/fde-designer.md` — generator constraints and FDE prototype output rules

### Read-only files during execution
- `docs/superpowers/specs/2026-03-22-ai-trends-kr-gpt-variant-c-design.md` — do not modify during implementation unless the user explicitly asks for spec changes
- `.claude/agents/gido/fde-designer.md` — reference only

### Execution gate
Before implementation begins, confirm the spec is ready for execution by verifying that it is the latest reviewed Variant C design document and that no unresolved review blockers remain.
If the spec is not execution-ready, stop and resolve the spec state first.

### Review note format
Whenever this plan says to create a failing checklist or record review failures, write the notes in the current task/session notes using explicit `PASS` / `FAIL` bullets. Do not keep them implicit.
Example:
- FAIL: first screen is still hero-dominant
- PASS: all three board columns are visible above the fold
- FAIL: save CTA is visually stronger than action CTA
- PASS: local `_vendor` assets load from relative paths

This is required so that a low-context worker can tell what was checked and what changed.

### Core pass/fail rules for Variant C
Use these criteria whenever the plan asks for structural verification:
- PASS if `즉시행동`, `추적`, `보류` column headers are all visible in the first board view without needing secondary navigation
- PASS if the first screen is dominated by the board, not by an editorial hero or article grid
- PASS if representative cards expose both a rationale signal and a hesitation/counterpoint signal in the first interaction layer
- PASS if the primary visual CTA is action-oriented rather than save/bookmark-oriented
- PASS if frame or re-judgment changes visibly alter at least two of: column placement, rationale emphasis, risk emphasis, or derived board reflection
- PASS if local `_vendor` asset loading works without CDN dependence
- FAIL if the UI reads primarily like a magazine, newsletter, or article-first feed
- FAIL if re-judgment behaves like cosmetic sorting only
- FAIL if save/bookmark is more visually dominant than action CTA
- FAIL if tracking / hold / daily briefing / meeting agenda feel like disconnected mini-products rather than derived board states

### Action-to-state verification mapping
Use this expected mapping in review steps:
- `Escalate now` → visible path into Meeting Agenda Board or equivalent high-priority state
- `Keep under watch` → visible Track / Tracking Board relationship
- `Defer intentionally` → visible Hold / caution relationship
- `Save to judgment memory` → visible Workspace memory relationship, but not as the dominant CTA

This mapping must be visible in labels, structure, or interaction logic.

### Canonical state verification rule
When re-judgment changes frame, the prototype should visibly reinterpret board placement or emphasis without duplicating the underlying issue into disconnected parallel systems. User action state should remain conceptually canonical.

This means a worker should reject any implementation where frame switching behaves like a decorative filter with no meaningful board reinterpretation.

### Recommended review/fix order
1. `index.html` — information architecture, visible labels, board dominance
2. `css/layout.css`, `css/pages.css` — board hierarchy, CTA hierarchy, anti-magazine layout corrections
3. `js/components.js` — judgment-card structure, rationale/hesitation exposure
4. `js/interactions.js`, `js/app.js` — re-judgment behavior, state movement, derived board behavior

Always fix in this order unless a narrower change is clearly sufficient.

### Browser verification minimums
Any browser verification step should explicitly check:
- console errors = 0
- broken local asset loads = 0
- dead primary CTA clicks = 0
- visible three-column board dominance preserved
- no regression into article-grid-first layout

These checks are required, not optional.

### Handoff note requirement
At final handoff, record a short summary with:
- what passed
- what was fixed
- any remaining non-critical follow-ups

This summary should make it possible for another agent to continue without rereading the whole session.

### Scope guard
Do not expand this plan into unrelated refactors, new analytics features, data backends, or collaboration systems beyond what is needed to express Variant C in a static prototype.
Keep the work focused on BRIEF creation, prototype generation, review, and refinement.

### Commit policy note
Only create commits if the user explicitly asks for commits during execution. The example commit commands below are reference checkpoints, not automatic instructions.

### Skill reminders
- Use `superpowers:subagent-driven-development` for subagent-per-task execution
- Use `superpowers:executing-plans` for inline execution
- Keep the work TDD-minded where practical, but for static BRIEF/prototype review steps, prefer explicit pass/fail review loops over fake tests

### Naming clarification
- `Daily Briefing View` is a product surface
- `BRIEF` refers to the dated Markdown generation document such as `2026-03-22-BRIEF-C.md`

Keep these distinct during execution to avoid confusion.

### State readiness clarification
This plan assumes the design spec is execution-ready after the final cleanup performed in this session. If the spec changes again later, re-run the readiness check before executing.

### Minimal review artifacts to produce during execution
For each major review checkpoint, capture:
- the checklist used
- the FAIL items found
- the files changed to fix them
- the PASS result after re-check

Do not leave review reasoning implicit.

### Critical distinction for Task 1
Task 1 writes a new Variant C BRIEF. It does not revise the design spec unless the user explicitly requests a spec change.

### Critical distinction for Task 2+
Generation and review should treat the BRIEF as the immediate source document and the design spec as the governing constraint document.

### File output sanity checks for generated prototype
After generation, verify at minimum that:
- the first screen contains the three board columns in visible text
- action-first labels appear in the UI
- no dominant full-width editorial hero pushes the board below the fold
- at least one card interaction suggests rationale + hesitation duality
- re-judgment controls are present and labeled in a non-cosmetic way

These checks must happen before any deeper polish work.

### Final execution objective
The delivered Variant C should be unmistakably readable as a judgment-first action board and should not be plausibly mistaken for Variant B with minor styling changes.

### Final gate
If, after generation and correction, the result can still be reasonably described as a "trend magazine" first and a "judgment engine" second, the plan has not been successfully executed.

### Additional plan note
Frequent commits are recommended by the skill, but follow the repository rule: only commit when explicitly requested by the user.

### Additional testing note
For static prototype work, review loops are the primary verification method. Do not invent fake unit tests where direct structural verification is the correct validation method.

### Additional sequencing note
Do not start generation until the BRIEF-C text has been explicitly verified against the mandatory Variant C rule list in Task 1.

### Additional design fidelity rule
If the generator output conflicts with the BRIEF and spec, prefer post-generation correction over silently accepting generator drift.

### Additional derived-view rule
Tracking Board, Hold Board, Meeting Agenda Board, Workspace, and Daily Briefing View should read as views of one judgment system, not independent navigation silos.

### Additional CTA rule
In any ambiguous UI decision, prefer action clarity over content richness.

### Additional interaction rule
The first meaningful click in the product should deepen judgment, not merely open reading mode.

### Additional anti-regression rule
Do not reintroduce magazine-like featured story blocks unless they are clearly subordinate to the board.

### Additional completion rule
Execution is not complete until the prototype has been re-opened after final edits and all required pass/fail checks are marked PASS.

### Additional documentation rule
If execution reveals a structural mismatch between plan and prototype, update the implementation notes or handoff summary rather than silently deviating.

### Additional ownership rule
Each task should leave behind enough explicit notes that a fresh worker can take over at the next task boundary.

### Additional visual rule
Board boundaries, state movement, and CTA hierarchy must be visually legible without reading long explanatory copy.

### Additional reasoning rule
When a FAIL occurs, prefer the smallest change that restores Variant C identity instead of broad visual rewrites.

### Additional constraint rule
Do not add backend assumptions, live data dependencies, or server-side requirements unless the user explicitly expands scope.

### Additional drift rule
If any screen starts to prioritize article density over judgment clarity, treat it as a regression.

### Additional frame rule
A frame toggle that does not change meaning is considered broken for Variant C.

### Additional acceptance rule
The output should support a reviewer saying: "this is a judgment-first board" before they say: "this is an AI trends site."

### Additional artifact rule
Any remaining optional polish items must be clearly separated from required fixes at handoff.

### Additional closure rule
Do not declare success until the final review checklist contains no FAIL items.

### Additional commit clarification
If the user never asks for commits, skip all commit steps and treat them as documentation of suggested checkpoints only.

### Additional spec-status clarification
Interpret the spec’s final readiness note as execution-ready for this session, even if older status wording remains in the document body. The readiness gate still requires a quick confirmation read before execution.

### Additional first-screen rule
Above-the-fold board dominance matters more than decorative density or explanatory copy.

### Additional cluster rule
The visible board object should represent clustered judgment, not raw article inventory.

### Additional memory rule
Workspace should behave like judgment memory, not a generic bookmark drawer.

### Additional fallback rule
If the generator produces a polished but ambiguous output, treat ambiguity itself as a failure and refine until Variant C identity is unmistakable.

### Additional execution threshold
A result that needs explanation to be understood as Variant C is not yet good enough.

### Additional review standard
The prototype should communicate its triage logic visually before the user reads long prose.

### Additional board-state rule
Any state change worth showing should be reflected in card position, emphasis, label, or derived board relationship.

### Additional label rule
Labels should prefer judgment/action language over editorial/content language.

### Additional final-summary rule
The final handoff summary should fit in one screen and highlight only decisive facts.

### Additional plan discipline
Do not skip the re-open/re-check step after edits.

### Additional instruction hierarchy
When this plan and the repository rules conflict, follow the repository rules.

### Additional execution assumption
Assume the future executor has little context and needs explicit, literal interpretation guidance.

### Additional end-state definition
The plan succeeds when Variant C looks and behaves like a judgment-first action board with clear contradiction-aware triage, not when it merely contains similar words.

### Additional plan boundary
No worktree setup is included here; assume it has already been handled by the surrounding skill workflow.

### Additional command note
Where commands are shown, adapt them only if the repository state demands it, but preserve their intent.

### Additional review severity rule
Treat magazine-regression, cosmetic-only re-judgment, and save-first CTA prominence as critical failures.

### Additional output rule
At the end of execution, the worker should be able to point to the exact files that establish Variant C identity.

### Additional final verification rule
Final verification should happen on the actual generated files, not only by comparing BRIEF/spec text.

### Additional prototype sanity rule
If the generated UI can be mistaken for a news dashboard at first glance, continue refining.

### Additional board-object rule
A judgment card should answer "what should I do?" before "what happened?"

### Additional derived-state rule
Derived views should feel like filtered or reprojected states of the main board, not fresh content silos.

### Additional explicitness rule
Whenever a step says verify, record what passed and what failed.

### Additional pass condition
The board must visually and structurally communicate triage, evidence tension, and action priority together.

### Additional failure condition
Any output that is mainly optimized for reading more content rather than deciding faster should be considered off-target.

### Additional execution closure
If any critical FAIL remains, stop and report rather than claiming completion.

### Additional prototype review note
A short but explicit review log is more important than a long vague description.

### Additional coordination note
This plan is written for execution discipline, not elegance; prefer explicitness over terseness.

### Additional anti-assumption note
Do not assume the generator will infer Variant C correctly from high-level language alone.

### Additional hierarchy reminder
First board, then card, then interaction, then polish.

### Additional output quality note
The final result should not need verbal defense to prove it is different from Variant B.

### Additional strictness note
If in doubt, choose the interpretation that preserves stronger Variant C differentiation.

### Additional final criterion
The first-time reviewer should perceive action triage before content browsing.

### Additional execution reminder
Do not mutate the scope from "new brief + static prototype" into platform/product expansion.

### Additional plan usability goal
A mediocre worker should still produce the correct direction if they follow this literally.

### Additional review objective
Each review step should reduce ambiguity, not just catch breakage.

### Additional semantic rule
Judgment language outranks editorial language throughout the prototype.

### Additional closing rule
When the last review pass is all PASS, provide the handoff summary and stop.

### Additional consistency rule
Use the same Variant C identity language consistently across BRIEF, UI labels, and review notes.

### Additional first-principles rule
Variant C exists to resolve product contradictions, not to decorate them.

### Additional anti-drift closing note
If the prototype becomes visually impressive but strategically ambiguous, it is still failing the plan.

### Additional success shorthand
"Board first, judgment first, action first" is the mental checksum for every major execution decision.

### Additional execution mnemonic
If a change makes the output easier to browse but weaker to judge, reject it.

### Additional clarity rule
Prefer visible state logic over hidden sophistication.

### Additional final mental model
The user should feel they are entering a signal triage room, not an AI trend magazine.

### Additional no-shortcut rule
Do not skip any explicit verification step because the result "looks fine."

### Additional practical rule
When uncertain where to change, start at the highest-level file that controls the mistaken behavior.

### Additional terminal rule
Completion means the output can stand on its own without explanation.

### Additional alignment rule
The BRIEF and prototype should tell the same story at different levels of abstraction.

### Additional last-mile rule
Polish only after identity is secure.

### Additional identity rule
Variant C must privilege judgment clarity over showcase aesthetics.

### Additional finish line
If a reviewer can say "I know what to do next" within seconds, the design is working.

### Additional caution
Do not let optional visual polish delay required identity fixes.

### Additional execution simplifier
When overwhelmed, ask: does this change make triage clearer? If not, it probably does not belong.

### Additional plan robustness goal
This plan should remain usable even if executed by a fresh subagent with no conversation context.

### Additional final sentence
The implementation should end with a generated static prototype that clearly embodies Variant C as a contradiction-aware judgment engine.

### Task 0: Verify spec execution readiness

**Files:**
- Read: `docs/superpowers/specs/2026-03-22-ai-trends-kr-gpt-variant-c-design.md`

- [ ] **Step 1: Read the latest spec status and final readiness note**

Check:
- final readiness wording
- no unresolved structural duplicates
- no open review blockers carried into the file

Expected: the spec is execution-ready for this session.

- [ ] **Step 2: Record the readiness result explicitly**

Write a short PASS/FAIL note in task/session notes.

Expected: PASS before continuing to Task 1.

---

### Task 1: Write the Variant C BRIEF

**Files:**
- Read: `docs/superpowers/specs/2026-03-22-ai-trends-kr-gpt-variant-c-design.md`
- Read: `.gido/prototypes/ai-trends-kr-GPT/2026-03-21-BRIEF-A.md`
- Read: `.gido/prototypes/ai-trends-kr-GPT/2026-03-21-BRIEF-B.md`
- Create: `.gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md`

- [ ] **Step 1: Read the execution-ready Variant C design spec**

Read:
- `docs/superpowers/specs/2026-03-22-ai-trends-kr-gpt-variant-c-design.md`

Expected: clear extraction of Variant C identity, judgment model, action taxonomy, re-judgment mechanics, and screen structure.

- [ ] **Step 2: Read the existing Variant A/B brief formats**

Read:
- `.gido/prototypes/ai-trends-kr-GPT/2026-03-21-BRIEF-A.md`
- `.gido/prototypes/ai-trends-kr-GPT/2026-03-21-BRIEF-B.md`

Expected: preserve naming conventions, header layout, approval marker format, screen map style, and brief tone.

- [ ] **Step 3: Create the pre-draft PASS/FAIL checklist**

Record a checklist in task/session notes using PASS/FAIL bullets for these required BRIEF elements:
- approval marker
- project overview
- UX strategy
- contradiction-solving product definition
- action-priority board first screen
- cluster-backed judgment cards
- re-judgment controls
- screen map
- variant-specific differences vs A/B
- palette and tone
- action-first CTA rules

Expected: FAIL on at least one item before drafting.

- [ ] **Step 4: Draft the new Variant C BRIEF**

Write `.gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md` with:
- `<!-- APPROVED: 2026-03-22T... -->` marker
- a distinct palette decision for C
- mode aligned to judgment board / decision support
- 10-screen structure centered on judgment board, drill-down, re-judgment, tracking, hold, daily briefing, meeting agenda, workspace memory, and source trust support
- explicit statement that the first screen is a three-column `즉시행동 / 추적 / 보류` board
- explicit ban on article-grid-first or magazine-first fallback

Expected: a full BRIEF-C that could be fed directly into `/gido:fde:generate --variant C`.

- [ ] **Step 5: Re-read the BRIEF and mark all required Variant C rules PASS**

Check for exact presence of:
- canonical judgment board
- cluster-backed judgment card
- rationale + hesitation together
- re-judgment changes placement, not cosmetic sort only
- action-first over save-first
- derived board relationship

Expected: all PASS. If any are FAIL, edit immediately before moving on.

- [ ] **Step 6: Commit checkpoint if and only if the user explicitly asks for commits**

Reference checkpoint only:

```bash
git add .gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md
git commit -m "feat: add ai-trends variant c brief"
```

---

### Task 2: Generate the Variant C prototype from the BRIEF

**Files:**
- Read: `.gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md`
- Read: `.claude/agents/gido/fde-designer.md`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/index.html`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/css/layout.css`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/css/pages.css`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/data.js`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/components.js`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/interactions.js`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/app.js`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/assets/favicon.svg`

- [ ] **Step 1: Verify the BRIEF-C is the latest C brief**

Run a BRIEF lookup confirming:
- `.gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md` exists
- it is the newest `*-BRIEF-C.md`

Expected: Variant C generation targets the correct file.

- [ ] **Step 2: Run generation via the established FDE flow**

Run:
- `/gido:fde:generate --name ai-trends-kr-GPT --variant C`

Expected: `.gido/prototypes/ai-trends-kr-GPT/variant-c/` is created with HTML/CSS/JS/assets.

- [ ] **Step 3: Verify file output shape**

Check for exact file presence:
- `index.html`
- `css/layout.css`
- `css/pages.css`
- `js/data.js`
- `js/components.js`
- `js/interactions.js`
- `js/app.js`
- `assets/favicon.svg`

Expected: all files exist, no missing base output.

- [ ] **Step 4: Run the first structural PASS/FAIL check on generated output**

Record PASS/FAIL for:
- three board columns visible in the first board view
- no dominant magazine-first hero above the fold
- correct local `_vendor` references
- explicit `즉시행동 / 추적 / 보류` presence
- action-first CTA labels present
- at least one visible rationale + hesitation duality on representative cards
- re-judgment controls present and meaningfully labeled

Expected: enough PASS/FAIL clarity to decide whether correction is needed.

- [ ] **Step 5: Run browser sanity verification**

Open the generated prototype and verify:
- console errors = 0
- broken local asset loads = 0
- dead primary CTA clicks = 0

Expected: no basic runtime blockers before correction work.

- [ ] **Step 6: Commit checkpoint if and only if the user explicitly asks for commits**

Reference checkpoint only:

```bash
git add .gido/prototypes/ai-trends-kr-GPT/variant-c
git commit -m "feat: generate ai-trends variant c prototype"
```

---

### Task 3: Review and correct the generated Variant C prototype

**Files:**
- Modify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/index.html`
- Modify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/css/layout.css`
- Modify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/css/pages.css`
- Modify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/components.js`
- Modify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/interactions.js`
- Modify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/app.js`
- Test: manual browser verification of `.gido/prototypes/ai-trends-kr-GPT/variant-c/index.html`

- [ ] **Step 1: Write the first failing review checklist in PASS/FAIL form**

Record PASS/FAIL for:
- board is the dominant first-screen structure
- top signals are cluster-backed judgment cards, not article summary cards
- each important card shows rationale and hesitation in the first interaction layer
- re-judgment visibly changes at least two of: column placement, rationale emphasis, risk emphasis, derived board reflection
- action CTAs are more prominent than save CTAs
- tracking / hold / daily briefing / meeting agenda feel derived from one canonical system
- the first meaningful click deepens judgment rather than merely opening reading mode

Expected: at least one FAIL on the first review pass.

- [ ] **Step 2: Perform the first prototype review pass and write the failures down**

Inspect generated files and record exact FAIL items with file targets.

Expected: precise notes about where the generator drifted toward magazine/grid behavior or lost Variant C structure.

- [ ] **Step 3: Correct `index.html` first if information architecture or labels are wrong**

Focus on:
- board-first structure
- visible labels
- dominant CTA wording
- derived-view relationship cues

Expected: no first-screen IA confusion remains.

- [ ] **Step 4: Correct `css/layout.css` and `css/pages.css` if visual hierarchy is wrong**

Focus on:
- above-the-fold board dominance
- de-emphasizing editorial hero patterns
- strengthening board boundaries and CTA hierarchy

Expected: the prototype no longer reads like a magazine-first layout.

- [ ] **Step 5: Correct `js/components.js` if card structure is too article-like**

Focus on:
- cluster-backed judgment card shape
- rationale + hesitation visibility
- action-first card body structure

Expected: representative cards read like judgment objects.

- [ ] **Step 6: Correct `js/interactions.js` and `js/app.js` if re-judgment or state behavior is weak**

Focus on:
- frame-based reinterpretation
- visible state movement
- canonical/derived board behavior cues
- first-click judgment deepening

Expected: Variant C interaction identity is preserved.

- [ ] **Step 7: Re-open and re-run the same PASS/FAIL checklist**

Expected: all required checks PASS.

- [ ] **Step 8: Run a focused review pass**

Dispatch review focused on:
- Variant C fidelity
- broken local asset paths
- obvious dead interactions
- confusing labels that revert to reading-first mental model

Expected: no critical blockers remain.

- [ ] **Step 9: Commit checkpoint if and only if the user explicitly asks for commits**

Reference checkpoint only:

```bash
git add \
  .gido/prototypes/ai-trends-kr-GPT/variant-c/index.html \
  .gido/prototypes/ai-trends-kr-GPT/variant-c/css/layout.css \
  .gido/prototypes/ai-trends-kr-GPT/variant-c/css/pages.css \
  .gido/prototypes/ai-trends-kr-GPT/variant-c/js/components.js \
  .gido/prototypes/ai-trends-kr-GPT/variant-c/js/interactions.js \
  .gido/prototypes/ai-trends-kr-GPT/variant-c/js/app.js
git commit -m "refactor: align variant c prototype with judgment board design"
```

---

### Task 4: Final verification and handoff

**Files:**
- Verify: `.gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md`
- Verify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/index.html`
- Verify: `docs/superpowers/specs/2026-03-22-ai-trends-kr-gpt-variant-c-design.md`

- [ ] **Step 1: Verify BRIEF, spec, and prototype alignment**

Confirm these documents agree on:
- first-screen board dominance
- judgment-card-first IA
- action-first CTA hierarchy
- contradiction + hesitation visibility
- re-judgment semantics

Expected: no major conceptual mismatch between design doc, BRIEF, and prototype.

- [ ] **Step 2: Re-open the actual prototype and run the final browser checks**

Verify:
- local CSS/JS loads
- no dependency on CDN
- console errors = 0
- broken local asset loads = 0
- dead primary CTA clicks = 0
- judgment board remains understandable without server logic

Expected: prototype opens directly and demonstrates the intended structure.

- [ ] **Step 3: Record remaining non-critical follow-ups separately from required fixes**

If present, capture only small future refinements such as:
- animation polish
- denser card motion feedback
- richer derived board transitions

Expected: no unresolved critical issues, only optional improvements.

- [ ] **Step 4: Write the final one-screen handoff summary**

Include:
- what passed
- what was fixed
- remaining non-critical follow-ups
- exact files that establish Variant C identity

Expected: another worker could continue from this summary alone.

- [ ] **Step 5: Commit checkpoint if and only if the user explicitly asks for commits**

Reference checkpoint only:

```bash
git add \
  .gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md \
  .gido/prototypes/ai-trends-kr-GPT/variant-c
 git commit -m "chore: finalize ai-trends variant c handoff"
```

---

## Testing Notes

- Prefer manual structural verification for the static prototype
- If any automated checks exist in the FDE workflow, run them after generation
- For every major correction, re-open the generated prototype instead of assuming edits are visually correct
- Preserve offline-only behavior and local `_vendor` usage at all times
- For static prototype work, explicit PASS/FAIL review loops are the primary verification method

## Implementation Notes

- Do not let Variant C drift back into Variant B’s magazine grammar
- Do not allow article cards to become the primary visual unit
- Do not make save/bookmark more prominent than action decisions
- Re-judgment must visibly reinterpret the board, not act as decorative sorting
- Tracking Board, Hold Board, Daily Briefing View, and Meeting Agenda Board should feel derived from the canonical board state
- If the generated UI can still be mistaken for a news dashboard at first glance, continue refining
- Board first, judgment first, action first

## Recommended Execution Order

0. Verify spec execution readiness
1. Write BRIEF-C
2. Generate variant-c
3. Review/fix variant-c
4. Final verify and handoff

## Completion Standard

The plan succeeds only when the resulting output is unmistakably readable as a contradiction-aware, judgment-first action board rather than a polished trend magazine.

No task is complete while any critical FAIL remains.

## Execution Handoff

Plan complete and saved to `docs/superpowers/plans/2026-03-22-ai-trends-kr-gpt-variant-c.md`. Two execution options:

**1. Subagent-Driven (recommended)** - I dispatch a fresh subagent per task, review between tasks, fast iteration

**2. Inline Execution** - Execute tasks in this session using executing-plans, batch execution with checkpoints

Which approach?

### Files to create
- `.gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md` — new Variant C brief

### Files expected to be created by generation
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/index.html`
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/css/layout.css`
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/css/pages.css`
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/data.js`
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/components.js`
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/interactions.js`
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/app.js`
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/assets/favicon.svg`

### Files likely to be modified during review/fix pass
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/index.html`
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/css/layout.css`
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/css/pages.css`
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/components.js`
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/interactions.js`
- `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/app.js`

---

### Task 1: Write the Variant C BRIEF

**Files:**
- Read: `docs/superpowers/specs/2026-03-22-ai-trends-kr-gpt-variant-c-design.md`
- Read: `.gido/prototypes/ai-trends-kr-GPT/2026-03-21-BRIEF-A.md`
- Read: `.gido/prototypes/ai-trends-kr-GPT/2026-03-21-BRIEF-B.md`
- Create: `.gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md`

- [ ] **Step 1: Read the approved Variant C design spec**

Read:
- `docs/superpowers/specs/2026-03-22-ai-trends-kr-gpt-variant-c-design.md`

Expected: clear extraction of Variant C identity, judgment model, action taxonomy, re-judgment mechanics, and screen structure.

- [ ] **Step 2: Read the existing Variant A/B brief formats**

Read:
- `.gido/prototypes/ai-trends-kr-GPT/2026-03-21-BRIEF-A.md`
- `.gido/prototypes/ai-trends-kr-GPT/2026-03-21-BRIEF-B.md`

Expected: preserve naming conventions, header layout, approval marker format, screen map style, and brief tone.

- [ ] **Step 3: Write the failing structural checklist before drafting**

Create an explicit checklist in scratch notes and verify the future BRIEF includes all of these:
- approval marker
- project overview
- UX strategy
- contradiction-solving product definition
- action-priority board first screen
- cluster-backed judgment cards
- re-judgment controls
- screen map
- variant-specific differences vs A/B
- palette and tone
- action-first CTA rules

Expected: at least one missing item before drafting, proving the checklist catches omissions.

- [ ] **Step 4: Draft the new Variant C BRIEF**

Write `.gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md` with:
- `<!-- APPROVED: 2026-03-22T... -->` marker
- a distinct palette decision for C
- mode aligned to judgment board / decision support
- 10-screen structure centered on judgment board, drill-down, re-judgment, tracking, hold, daily briefing, meeting agenda, workspace memory, and source trust support
- explicit statement that the first screen is a three-column `즉시행동 / 추적 / 보류` board
- explicit ban on article-grid-first or magazine-first fallback

Expected: a full BRIEF-C that could be fed directly into `/gido:fde:generate --variant C`.

- [ ] **Step 5: Re-read the BRIEF and verify all mandatory Variant C rules are present**

Check for exact presence of:
- canonical judgment board
- cluster-backed judgment card
- rationale + hesitation together
- re-judgment changes placement, not cosmetic sort only
- action-first over save-first
- derived board relationship

Expected: all present. If any are missing, edit immediately before moving on.

- [ ] **Step 6: Commit**

```bash
git add \
  docs/superpowers/specs/2026-03-22-ai-trends-kr-gpt-variant-c-design.md \
  .gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md
git commit -m "feat: add ai-trends variant c brief"
```

---

### Task 2: Generate the Variant C prototype from the BRIEF

**Files:**
- Read: `.gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md`
- Read: `.claude/agents/gido/fde-designer.md`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/index.html`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/css/layout.css`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/css/pages.css`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/data.js`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/components.js`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/interactions.js`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/app.js`
- Create: `.gido/prototypes/ai-trends-kr-GPT/variant-c/assets/favicon.svg`

- [ ] **Step 1: Verify the BRIEF-C is the latest C brief**

Run a BRIEF lookup confirming:
- `.gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md`
exists and is the newest `*-BRIEF-C.md`

Expected: Variant C generation targets the correct file.

- [ ] **Step 2: Run generation via the established FDE flow**

Run:
- `/gido:fde:generate --name ai-trends-kr-GPT --variant C`

Expected: `.gido/prototypes/ai-trends-kr-GPT/variant-c/` is created with HTML/CSS/JS/assets.

- [ ] **Step 3: Verify file output shape**

Check for exact file presence:
- `index.html`
- `css/layout.css`
- `css/pages.css`
- `js/data.js`
- `js/components.js`
- `js/interactions.js`
- `js/app.js`
- `assets/favicon.svg`

Expected: all files exist, no missing base output.

- [ ] **Step 4: Run a fast structural check of the generated HTML**

Inspect for:
- judgment-board-first layout
- no magazine-first hero dominance
- correct local `_vendor` references
- explicit `즉시행동 / 추적 / 보류` presence
- action-first CTA labels

Expected: generated prototype visually maps to Variant C rather than falling back to B-style grid-first patterns.

- [ ] **Step 5: Commit**

```bash
git add .gido/prototypes/ai-trends-kr-GPT/variant-c
git commit -m "feat: generate ai-trends variant c prototype"
```

---

### Task 3: Review and correct the generated Variant C prototype

**Files:**
- Modify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/index.html`
- Modify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/css/layout.css`
- Modify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/css/pages.css`
- Modify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/components.js`
- Modify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/interactions.js`
- Modify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/js/app.js`
- Test: manual browser verification of `.gido/prototypes/ai-trends-kr-GPT/variant-c/index.html`

- [ ] **Step 1: Write the failing review checklist**

Create a review checklist that should fail unless all of these are true:
- board is the dominant first-screen structure
- top signals are cluster-backed judgment cards, not article summary cards
- each important card shows rationale and hesitation
- re-judgment visibly changes interpretation/state emphasis
- action CTAs are more prominent than save CTAs
- tracking / hold / daily briefing / meeting agenda feel derived from one canonical system

Expected: at least one item fails on the first review pass.

- [ ] **Step 2: Perform the first prototype review pass**

Inspect generated files and record failures against the checklist.

Expected: precise notes about where the generator drifted toward magazine/grid behavior or lost Variant C structure.

- [ ] **Step 3: Make the smallest focused corrections**

Edit only the files necessary to restore Variant C identity.
Typical fixes may include:
- reducing hero/editorial weight
- strengthening three-column board hierarchy
- renaming or reordering CTAs
- adding hesitation/counterargument surfaces
- clarifying re-judgment controls and visible state movement
- tightening derived board/workspace relationships in labels and layout

Expected: the prototype reads unmistakably as a judgment engine.

- [ ] **Step 4: Re-open and re-verify the corrected prototype**

Check again against the same checklist.

Expected: all checklist items pass.

- [ ] **Step 5: Run a code review / design review pass**

Dispatch review focused on:
- Variant C fidelity
- broken local asset paths
- obvious dead interactions
- confusing labels that revert to reading-first mental model

Expected: no critical blockers remain.

- [ ] **Step 6: Commit**

```bash
git add \
  .gido/prototypes/ai-trends-kr-GPT/variant-c/index.html \
  .gido/prototypes/ai-trends-kr-GPT/variant-c/css/layout.css \
  .gido/prototypes/ai-trends-kr-GPT/variant-c/css/pages.css \
  .gido/prototypes/ai-trends-kr-GPT/variant-c/js/components.js \
  .gido/prototypes/ai-trends-kr-GPT/variant-c/js/interactions.js \
  .gido/prototypes/ai-trends-kr-GPT/variant-c/js/app.js
git commit -m "refactor: align variant c prototype with judgment board design"
```

---

### Task 4: Final verification and handoff

**Files:**
- Verify: `.gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md`
- Verify: `.gido/prototypes/ai-trends-kr-GPT/variant-c/index.html`
- Verify: `docs/superpowers/specs/2026-03-22-ai-trends-kr-gpt-variant-c-design.md`

- [ ] **Step 1: Verify BRIEF, spec, and prototype alignment**

Confirm these documents agree on:
- first-screen board dominance
- judgment-card-first IA
- action-first CTA hierarchy
- contradiction + hesitation visibility
- re-judgment semantics

Expected: no major conceptual mismatch between design doc, BRIEF, and prototype.

- [ ] **Step 2: Verify browser-openable offline behavior**

Open the prototype locally and confirm:
- local CSS/JS loads
- no dependency on CDN
- judgment board remains understandable without server logic

Expected: prototype opens directly and demonstrates the intended structure.

- [ ] **Step 3: Record any remaining non-critical follow-ups**

If present, capture only small future refinements such as:
- animation polish
- denser card motion feedback
- richer derived board transitions

Expected: no unresolved critical issues, only optional improvements.

- [ ] **Step 4: Commit**

```bash
git add \
  .gido/prototypes/ai-trends-kr-GPT/2026-03-22-BRIEF-C.md \
  .gido/prototypes/ai-trends-kr-GPT/variant-c \
  docs/superpowers/specs/2026-03-22-ai-trends-kr-gpt-variant-c-design.md
git commit -m "chore: finalize ai-trends variant c handoff"
```

---

## Testing Notes

- Prefer manual structural verification for the static prototype
- If any automated checks exist in the FDE workflow, run them after generation
- For every major correction, re-open the generated prototype instead of assuming edits are visually correct
- Preserve offline-only behavior and local `_vendor` usage at all times

## Implementation Notes

- Do not let Variant C drift back into Variant B’s magazine grammar
- Do not allow article cards to become the primary visual unit
- Do not make save/bookmark more prominent than action decisions
- Re-judgment must visibly reinterpret the board, not act as decorative sorting
- Tracking Board, Hold Board, Daily Briefing View, and Meeting Agenda Board should feel derived from the canonical board state

## Recommended Execution Order

1. Write BRIEF-C
2. Generate variant-c
3. Review/fix variant-c
4. Final verify and handoff

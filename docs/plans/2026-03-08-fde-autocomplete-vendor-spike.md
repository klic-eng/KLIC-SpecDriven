# FDE Autocomplete Vendor Spike Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Vendor one plain browser autocomplete library into the existing FDE prototype `_vendor` tree and prove it works offline through a standalone local test page.

**Architecture:** Keep this as a narrow spike. Add only the vendor assets required by the chosen autocomplete library under `.gido/prototypes/_vendor/`, then build a standalone verification page under `.gido/prototypes/_vendor-test/autocomplete/` that uses only relative local assets and a small in-memory dataset. Do not modify `fde:generate`, `fde-designer`, or plugin mirror instructions in this spike.

**Tech Stack:** Static HTML, vanilla JavaScript, local vendored browser library assets, existing `.gido/prototypes/_vendor/` convention, optional local static server for verification.

---

### Task 1: Confirm current vendor layout and exact target file names

**Files:**
- Inspect: `.gido/prototypes/_vendor/js/`
- Inspect: `.gido/prototypes/_vendor/css/`
- Inspect: `.gido/prototypes/_vendor/fde/MANIFEST.md`
- Inspect: `docs/plans/2026-03-08-fde-autocomplete-vendor-spike-design.md`

**Step 1: Inspect the existing vendor directories**

Run:
```bash
just-bash --root $(pwd) -c 'ls .gido/prototypes/_vendor/js && printf "\n---\n" && ls .gido/prototypes/_vendor/css'
```

Expected: existing vendor JS/CSS assets are listed and no autocomplete asset is already present under the intended filename.

**Step 2: Inspect the FDE vendor manifest and approved design doc**

Run:
```bash
just-bash --root $(pwd) -c 'head -120 .gido/prototypes/_vendor/fde/MANIFEST.md && printf "\n---\n" && head -120 docs/plans/2026-03-08-fde-autocomplete-vendor-spike-design.md'
```

Expected: the manifest confirms `_vendor` conventions and the design doc confirms scope and constraints.

**Step 3: Decide exact filenames for the spike**

Record the exact planned paths before editing:
- `.gido/prototypes/_vendor/js/<final-js-name>`
- `.gido/prototypes/_vendor/css/<final-css-name>` if required
- `.gido/prototypes/_vendor-test/autocomplete/index.html`
- `.gido/prototypes/_vendor-test/autocomplete/app.js` if needed

**Step 4: Commit planning checkpoint**

```bash
git add docs/plans/2026-03-08-fde-autocomplete-vendor-spike-design.md docs/plans/2026-03-08-fde-autocomplete-vendor-spike.md
git commit -m "docs: add autocomplete vendor spike plan"
```

---

### Task 2: Create the standalone test page skeleton first

**Files:**
- Create: `.gido/prototypes/_vendor-test/autocomplete/index.html`
- Create: `.gido/prototypes/_vendor-test/autocomplete/app.js`

**Step 1: Write the failing test page skeleton**

Create `index.html` with:
- one text input for search
- one result/status area
- references to the planned local vendor asset paths only
- reference to `./app.js`

Create `app.js` with:
- a local dataset array
- a temporary initialization guard that visibly reports missing library state if the library global is unavailable

Example structure:
```html
<input id="city-search" type="text" autocomplete="off">
<div id="selected-result">No selection</div>
<script src="../../_vendor/js/<final-js-name>"></script>
<script src="./app.js"></script>
```

```js
const items = ["Seoul", "Busan", "Incheon", "Daejeon"]
const result = document.getElementById('selected-result')
result.textContent = 'Library not initialized yet'
```

**Step 2: Run the page under a local static server to verify it fails meaningfully**

Run from repo root using a simple static server that does not rewrite paths. Example:
```bash
python3 -m http.server 8000
```

Open:
```text
http://localhost:8000/.gido/prototypes/_vendor-test/autocomplete/
```

Expected: the page loads but autocomplete functionality is absent because the vendor asset is not added yet or not initialized yet. The failure must be about the missing library behavior, not malformed HTML or broken relative paths.

**Step 3: Fix any path or HTML issues until the failure is correct**

Acceptance for RED:
- page renders
- local `app.js` runs
- any failure is specifically due to missing/unwired autocomplete library

**Step 4: Commit skeleton checkpoint**

```bash
git add .gido/prototypes/_vendor-test/autocomplete/index.html .gido/prototypes/_vendor-test/autocomplete/app.js
git commit -m "test: scaffold offline autocomplete vendor test page"
```

---

### Task 3: Vendor the autocomplete distribution assets

**Files:**
- Create: `.gido/prototypes/_vendor/js/<final-js-name>`
- Create: `.gido/prototypes/_vendor/css/<final-css-name>` if required

**Step 1: Add the minimum distribution assets only**

Place the exact browser-ready distribution files in the existing vendor directories.

Rules:
- prefer the plain browser bundle or UMD build
- do not add source maps unless required
- do not add package metadata, examples, or docs into `_vendor`
- add CSS only if the chosen library requires it for visible suggestions

**Step 2: Verify the files exist at the expected paths**

Run:
```bash
just-bash --root $(pwd) -c 'ls .gido/prototypes/_vendor/js/<final-js-name> && ls .gido/prototypes/_vendor/css/<final-css-name>'
```

If no CSS is needed, verify only the JS path.

Expected: the exact vendored files are present and readable.

**Step 3: Reload the test page and verify assets load without 404s**

Expected:
- browser network panel shows no 404 for the new vendor assets
- no CDN requests occur
- no MIME/path issues occur

**Step 4: Commit vendor asset checkpoint**

```bash
git add .gido/prototypes/_vendor/js/<final-js-name> .gido/prototypes/_vendor/css/<final-css-name>
git commit -m "feat: vendor autocomplete browser assets"
```

If CSS is not used, omit it from the commit command.

---

### Task 4: Implement minimal autocomplete initialization

**Files:**
- Modify: `.gido/prototypes/_vendor-test/autocomplete/app.js`
- Modify: `.gido/prototypes/_vendor-test/autocomplete/index.html` if CSS or markup adjustments are needed

**Step 1: Write the failing behavior expectation in the page logic**

Update `app.js` so the page explicitly expects:
- suggestions to appear while typing
- keyboard navigation to work
- selecting an item to update `#selected-result`

Pseudo-shape:
```js
const dataset = [
  { label: 'Seoul Station', value: 'seoul-station' },
  { label: 'Busan Port', value: 'busan-port' },
]

function handleSelect(item) {
  document.getElementById('selected-result').textContent = item.label
}
```

At this step, it is acceptable if the page still fails because the exact library API call is not wired correctly yet.

**Step 2: Open the page and verify the failure is now library-integration specific**

Expected: the input and result area render, but suggestions do not yet work correctly because initialization is incomplete or wrong.

**Step 3: Implement the minimal vendor-specific initialization**

Use the chosen library’s plain browser API only. Keep it minimal:
- bind to one input
- use one in-memory dataset
- render suggestion items
- update the selected result on choose

Do not add abstraction layers, reusable helpers, generator hooks, or theme integration in this spike.

**Step 4: Verify keyboard and click selection both work**

Expected:
- typing filters visible suggestions
- arrow keys + enter choose an item
- click selection also works if provided by the library
- chosen value is rendered in the result area

**Step 5: Commit behavior checkpoint**

```bash
git add .gido/prototypes/_vendor-test/autocomplete/index.html .gido/prototypes/_vendor-test/autocomplete/app.js
git commit -m "feat: wire offline autocomplete vendor spike"
```

---

### Task 5: Verify the spike end-to-end

**Files:**
- Verify: `.gido/prototypes/_vendor/js/<final-js-name>`
- Verify: `.gido/prototypes/_vendor/css/<final-css-name>` if used
- Verify: `.gido/prototypes/_vendor-test/autocomplete/index.html`
- Verify: `.gido/prototypes/_vendor-test/autocomplete/app.js`

**Step 1: Run a static server from the repository root**

Example:
```bash
python3 -m http.server 8000
```

Open:
```text
http://localhost:8000/.gido/prototypes/_vendor-test/autocomplete/
```

**Step 2: Verify all acceptance criteria manually**

Checklist:
- no 404s for vendor assets
- page references only local relative files
- suggestions appear while typing
- keyboard selection works
- chosen value visibly updates
- no remote network dependency exists

**Step 3: Capture the verification evidence**

Record:
- exact local URL used
- exact files loaded
- brief note of manual interaction result

**Step 4: Run a git diff review before claiming success**

Run:
```bash
git diff -- .gido/prototypes/_vendor .gido/prototypes/_vendor-test docs/plans
```

Expected: only the planned spike files changed.

**Step 5: Commit verification checkpoint**

```bash
git add .gido/prototypes/_vendor .gido/prototypes/_vendor-test docs/plans
git commit -m "test: verify offline autocomplete vendor spike"
```

---

### Task 6: Post-spike decision note

**Files:**
- Modify: `docs/plans/2026-03-08-fde-autocomplete-vendor-spike-design.md`
- Modify: `docs/plans/2026-03-08-fde-autocomplete-vendor-spike.md`

**Step 1: Add a short result note to the design or plan doc**

Document whether the spike proved:
- the library is vendorable
- the library works offline with relative paths
- the runtime API is simple enough for future `fde:generate` integration

**Step 2: Explicitly defer generator integration**

Add a note that any changes to:
- `GIDO/marketplace/plugins/gido/commands/fde/generate.md`
- `.gido/plugins/gido/commands/fde/generate.md`
- `GIDO/marketplace/plugins/gido/agents/fde-designer.md`

are follow-up work and out of scope for this spike.

**Step 3: Commit the result note**

```bash
git add docs/plans/2026-03-08-fde-autocomplete-vendor-spike-design.md docs/plans/2026-03-08-fde-autocomplete-vendor-spike.md
git commit -m "docs: record autocomplete vendor spike outcome"
```

# FDE autocomplete vendor spike design

Date: 2026-03-08
Status: approved

## Goal

Prove that a newly vendored vanilla JS autocomplete library can be integrated into the existing FDE prototype vendor workflow and run fully offline before any `gido:fde:generate` rule changes are made.

## Scope

This spike will:
- vendor exactly one autocomplete library as the first new candidate
- add only the minimum required distribution assets under `.gido/prototypes/_vendor/`
- create one standalone offline verification page under `.gido/prototypes/_vendor-test/`
- verify local relative-path loading and core autocomplete interactions

This spike will not:
- modify `GIDO/marketplace/plugins/gido/commands/fde/generate.md`
- modify `.gido/plugins/gido/commands/fde/generate.md`
- modify `GIDO/marketplace/plugins/gido/agents/fde-designer.md`
- wire the new library into generator defaults or allowed mappings yet

## Recommended approach

Use a narrow, low-risk spike.

1. Add one vendored `autocomplete` browser distribution file set into the existing `_vendor` tree.
2. Keep placement limited to `.gido/prototypes/_vendor/js/` and `.gido/prototypes/_vendor/css/` only if CSS is actually required.
3. Add a standalone test page at `.gido/prototypes/_vendor-test/autocomplete/`.
4. Make the test page depend only on local relative assets and a small local dataset.
5. Verify interactive behavior in isolation before any generator integration.

## File layout

Expected new files:
- `.gido/prototypes/_vendor/js/<autocomplete-dist-file>`
- `.gido/prototypes/_vendor/css/<autocomplete-dist-file>` if required by the chosen library
- `.gido/prototypes/_vendor-test/autocomplete/index.html`
- optional `.gido/prototypes/_vendor-test/autocomplete/app.js` if initialization logic is cleaner outside inline script

## Test page behavior

The standalone verification page must prove:
- typing shows suggestions
- suggestions are filtered from a local in-memory dataset
- keyboard navigation and selection work
- the chosen item is rendered clearly in a result area
- all assets load from relative local paths only
- no CDN or remote dependency exists

## Constraints

- Treat this as a vendor-workflow spike, not a generator feature.
- Reuse the existing prototype `_vendor` convention already present in the workspace.
- Prefer the plain browser bundle or UMD distribution of the chosen library.
- Keep the blast radius small and avoid touching canonical plugin instructions until runtime viability is proven.

## Verification checklist

- vendored asset files exist at the expected `_vendor` paths
- standalone page references only local relative files
- page loads under a local static server without 404s
- autocomplete suggestions appear while typing
- keyboard selection works
- selected value visibly updates in the page

## Follow-up after spike success

Only after this spike passes should the next task consider:
- updating `fde:generate` guidance
- updating `fde-designer` vendor assumptions
- documenting allowed vendor mapping and initialization patterns

# GIDO Markdown Experience Design

Date: 2026-03-29
Status: Reviewed Draft

## Problem Statement

GIDO looks inconsistent in the browser not because it fails to render Markdown, but because the system that interprets and presents Markdown is fragmented.

Today, Markdown is rendered through multiple paths:

- `GIDO/web/src/components/common/MarkdownRenderer.tsx:252`
- `GIDO/web/src/components/llm/StreamingResponse.tsx:11`
- `GIDO/web/src/components/assistant/ChatMessage.tsx:11`
- `GIDO/web/src/pages/SpecDetail.tsx:277`
- `GIDO/web/src/pages/FdePage.tsx:528`

This creates visible inconsistency across:

- typography and spacing
- code block presentation
- frontmatter handling
- requirement highlighting
- special block behavior
- overall document identity

As a result, users do not experience a single "GIDO document system." They experience separate page-local renderers.

AutoBE is currently a useful perceived benchmark for coherence in browser-facing documentation. Its README, linked documentation, example outputs, and staged generation story suggest a stronger product-level reading experience, but this document does not yet treat that comparison as a fully audited benchmark.

## Evidence Snapshot

| Surface | File | Rendering path | GIDO semantic transforms | Notes |
|---|---|---|---|---|
| Spec detail page | `GIDO/web/src/pages/SpecDetail.tsx:277` | `MarkdownRenderer` | Yes | Uses shared domain-aware renderer |
| FDE page | `GIDO/web/src/pages/FdePage.tsx:528` | `MarkdownRenderer` | Yes | Uses shared domain-aware renderer |
| Common renderer | `GIDO/web/src/components/common/MarkdownRenderer.tsx:252` | `react-markdown` + `remark-gfm` | Yes | Handles frontmatter stripping, Mermaid, requirement cards, EARS highlighting, collapsible sections |
| Streaming response | `GIDO/web/src/components/llm/StreamingResponse.tsx:11` | `@uiw/react-markdown-preview` | No observed GIDO-specific transforms | Separate preview-style rendering path |
| Chat message | `GIDO/web/src/components/assistant/ChatMessage.tsx:11` | `@uiw/react-markdown-preview` | No observed GIDO-specific transforms | Separate preview-style rendering path |

## Diagnosis

This section separates **observed facts** from **inferred causes**.

### Observed Facts

1. GIDO currently uses multiple Markdown rendering paths in the browser.
2. `MarkdownRenderer.tsx` contains GIDO-specific semantic behavior, while chat/streaming surfaces use a more generic preview renderer.
3. Therefore, the same Markdown can be presented differently depending on surface.

### Inferred Causes

#### 1. Presentation Layer Fragmentation

The strongest supported cause is rendering fragmentation.

GIDO currently mixes at least two Markdown presentation models:

- a GIDO-specific renderer with domain-aware transforms and UI behavior
- generic preview-style rendering for chat and streaming surfaces

This likely explains a meaningful portion of the visual inconsistency users perceive.

#### 2. Information Architecture Weakness (Hypothesis)

A second likely contributor is document information architecture, but this document currently treats it as a design hypothesis rather than a fully proven diagnosis.

GIDO outputs include multiple document types:

- specs
- analysis reports
- guides
- experiment logs
- chat responses

These are all Markdown, but they serve different reading goals. Without document-type rules, browser output is likely to remain visually and cognitively uneven even after rendering is standardized.

## Design Goal

The goal is not merely to "make Markdown prettier." The goal is to establish a unified GIDO document experience.

Users should feel that:

- they are reading one coherent product system
- document meaning is legible at a glance
- special GIDO semantics are consistently represented
- document types differ by purpose, not by arbitrary rendering behavior

## Target State

### 1. Single Markdown Presentation System

Every Markdown surface in GIDO should sit on top of one canonical presentation system.

That system should define:

- parser and plugin chain
- base typography
- element rendering for headings, lists, tables, quotes, and code
- special handling for Mermaid and other fenced content
- frontmatter visibility rules
- dark/light mode behavior

### 2. Explicit GIDO Semantic Layer

GIDO-specific meaning should be modeled as a distinct extension layer rather than being fused into one monolithic renderer.

This semantic layer includes:

- requirement ID recognition
- EARS/RFC 2119 emphasis
- tier interpretation
- requirement card rendering
- section affordances such as collapsible spec sections

### 3. Document-Type Structure Rules

Each major document type should have a predictable reading structure.

Examples:

- **Spec**: title → summary → tier/status → requirements → verification
- **Analysis**: conclusion → evidence → root cause → recommended actions
- **Guide**: audience → when to use → procedure → examples → cautions
- **Chat response**: conclusion → evidence → next action
- **Experiment log**: status → observations → hypothesis → next step

### 4. One System, Multiple Display Modes

Markdown should not be independently implemented for each surface.

Instead, GIDO should have:

- one document system
- multiple display modes

For example:

- full-page reading mode
- chat bubble mode
- streaming response mode
- side-panel preview mode

These modes may vary in padding, scale, or density, but they should remain intentional variants of the same system.

## Recommended Approach

A two-phase mixed approach is recommended.

### Phase 1: Standardize Rendering First

First unify the Markdown rendering pipeline so visible quality becomes stable across the highest-value browser surfaces.

**Primary surfaces for Phase 1**

- `SpecDetail`
- `StreamingResponse`
- `ChatMessage`

Why first:

- it delivers immediate UX consistency
- it reduces page-dependent divergence
- it creates a reliable base for later document improvements

**Phase 1 non-goals**

- redesigning every document type at once
- inventing new GIDO-specific blocks unless required for parity
- deep authoring-template reform across all generated outputs

**Phase 1 hard constraints**

- must preserve safe Markdown rendering behavior
- must support chat/streaming surfaces without forcing a heavy static-page experience
- must keep code block, table, frontmatter, and Mermaid behavior predictable
- must avoid introducing yet another surface-local renderer

**Allowed divergence in Phase 1**

All primary surfaces should share the same canonical rendering entry point and semantic rules, while display density, padding, and container chrome may differ by mode.

**Phase 1 exit criteria**

- the three primary surfaces use the same canonical rendering entry point
- frontmatter behavior is identical across those surfaces
- code block, table, and Mermaid behavior is materially aligned across those surfaces
- no new browser Markdown surface bypasses the canonical renderer

### Phase 2: Standardize Document Information Architecture

Then define structure rules and templates for key document types.

Why second:

- once presentation is stable, structure improvements become more legible
- document generation quality becomes less dependent on individual authors or surfaces
- GIDO outputs become easier to scan, compare, and trust

## Architectural Shape

The desired architecture is:

### Base Markdown Renderer

Responsible for:

- canonical Markdown parsing
- base HTML element mapping
- core typography and spacing
- fenced content handling
- general visual consistency

### GIDO Markdown Transforms

Responsible for:

- frontmatter stripping or controlled display
- requirement detection
- EARS keyword interpretation
- tier detection
- semantic annotation before rendering

### GIDO Markdown Blocks

Responsible for rendering specialized UI blocks such as:

- requirement cards
- spec section headers
- collapsible sections
- Mermaid wrappers
- future GIDO-specific callouts or badges

This separation prevents the renderer from continuing to grow as a single mixed-responsibility file.

## Immediate Design Actions

### Action 1. Create a Markdown Surface Inventory

List every browser surface where Markdown appears, including:

- which renderer it uses
- which transforms apply
- what visual constraints the container imposes
- whether it is canonical, legacy, or ad hoc

### Action 2. Choose a Canonical Renderer

Define the reference Markdown rendering stack for GIDO.

The critical decision is not only library choice, but also:

- AST/transform strategy
- component mapping strategy
- style token ownership
- extension mechanism for GIDO semantics

### Action 3. Define Document-Type Contracts

For each core document type, define the minimum required section order and emphasis rules.

### Action 4. Define Display Modes

Document the allowed container modes for the shared Markdown system, including:

- full-page mode
- compact mode
- chat mode
- streaming mode
- preview mode

## Success Criteria

### Functional Success

- `SpecDetail`, `StreamingResponse`, and `ChatMessage` converge on one canonical Markdown rendering entry point
- GIDO semantic features that are intentionally supported in a surface render through the same rule set rather than surface-local logic
- frontmatter, Mermaid, code blocks, and tables behave consistently across the primary Phase 1 surfaces
- no new browser Markdown surface is introduced with an ad hoc renderer

### UX Success

- a user can move between the three primary Phase 1 surfaces without encountering obviously different Markdown visual languages
- document purpose is identifiable from the first screenful in the major document types targeted in later phases
- long documents are scannable through heading hierarchy and consistent block treatment
- requirements are visually distinct from surrounding prose in every surface that renders specs

### Product Success

- GIDO browser outputs feel intentionally designed rather than page-specific
- new Markdown surfaces are expected to reuse the canonical system by default
- document quality becomes less dependent on which page or component happens to render the Markdown

## Core Conclusion

GIDO looks disorganized because it does not yet have a unified document experience system.

The priority order should be:

1. unify the rendering system
2. separate GIDO semantic extensions from base Markdown rendering
3. standardize document-type structure
4. standardize embedding/display modes

This order produces the fastest visible improvement while also creating a durable foundation for future generated content quality.

# AI Trends KR GPT Variant C Design

Date: 2026-03-22
Status: Draft for review
Target: `.gido/prototypes/ai-trends-kr-GPT/variant-c/`

## 1. Goal

Variant C redefines the AI trends experience from a trend magazine into a judgment engine.

- Variant A: professional exploration tool
- Variant B: trend magazine / curation flow
- Variant C: action-priority judgment board

The core objective is not to help users read more AI trend content, but to help them decide faster what deserves immediate action, continued monitoring, or explicit deferral.

## 2. Product Redefinition

Variant C is a board-based judgment interface that compresses conflicting AI signals into action priorities.

One-line positioning:

> Not a screen for reading AI trends, but a board that compresses conflicting AI signals into action priorities.

This direction is based on three innovation principles:

1. **Contradiction solving over optimization**
   - Do not merely improve browsing, filtering, and summarization.
   - Resolve key product contradictions directly.

2. **System-level integration over isolated feature quality**
   - Search, filters, source trust, analytics, collections, and report views should not feel like parallel screens.
   - They should reinforce one judgment flow.

3. **TRIZ-style pairing break**
   - Treat product/UX tensions as physical contradictions to break.
   - Example: fast scan vs deep understanding should become layered judgment objects, not separate pages.

## 3. Core Contradictions to Solve

### 3.1 Fast scan vs deep judgment
Resolve by making each judgment card support layered expansion:
- 3-second conclusion
- 30-second rationale
- source and evidence drill-down

### 3.2 High signal volume vs low cognitive load
Resolve by grouping content into trend clusters / judgment units rather than article-first lists.

### 3.3 Freshness vs trustworthiness
Resolve by exposing the tension itself rather than averaging it away.
Each important signal should show why it is rising and why it may still be unreliable.

### 3.4 Personalization vs echo chamber risk
Resolve by including counter-evidence and alternative perspectives by design.

### 3.5 Exploration freedom vs decision fatigue
Resolve by making the first screen conclusion-first, with exploration available as a lower-priority layer.

## 4. Primary User Outcome

A user should be able to enter the product and answer these questions quickly:
- What deserves action now?
- What should I continue tracking?
- What is overheated or not yet actionable?
- Why is the system making that judgment?

The target shift is:
- from article consumption
- to action-oriented signal triage

## 4.1 Variant C Judgment Model

Variant C needs an explicit judgment model so that the board is not merely visual.
Each cluster-backed judgment card should be evaluated through the following base axes:

- **Strategic impact** — how large the expected downstream effect is
- **Execution readiness** — how actionable the signal is in the near term
- **Evidence strength** — how strong the current supporting evidence is
- **Source trust** — how trustworthy the underlying source chain is
- **Market relevance** — how relevant the signal is for Korea, global markets, or both
- **Hype / instability risk** — how likely the signal is to be overheated, premature, or unstable

### Column placement rules

The primary board unit is a **cluster-backed judgment card**.
- **Signal** = raw incoming article, release, post, report, or event
- **Cluster** = grouped issue composed from related signals
- **Judgment card** = the cluster-level decision object shown on the board

Board placement should be determined at the judgment-card level, with signals acting as evidence inputs rather than the primary visible object.

#### Immediate Action
A judgment card belongs here when:
- strategic impact is high
- execution readiness is high enough for near-term response
- evidence strength and source trust meet a minimum threshold
- hype risk does not dominate the signal cluster

#### Track
A judgment card belongs here when:
- strategic potential is meaningful
- but readiness, evidence, or timing is not sufficient yet
- the signal cluster may move upward or downward depending on future evidence

#### Hold
A judgment card belongs here when:
- the cluster is overheated, premature, weakly grounded, or low in near-term action value
- or when the cost of reacting now is higher than the likely value

Hold may include two internal meanings:
- **intentional defer** — worth remembering, but not worth immediate response
- **caution / overheating** — visible, but currently too unstable or weakly grounded

The board should always be able to explain which axes caused the current placement, and why the card is not currently placed in the adjacent columns.

### Action-to-state mapping

Action is not just a CTA; it is a state transition rule.

- **Escalate now** → raises priority and can feed the Meeting Agenda Board
- **Add to meeting agenda** → sends the judgment card into a team discussion surface without changing the underlying cluster identity
- **Keep under watch** → reinforces or creates Tracking Board membership
- **Defer intentionally** → reinforces Hold-state with explicit intent
- **Compare with counter-signal** → opens contradiction inspection without forcing permanent state change
- **Save to judgment memory** → records the card in Workspace memory while preserving canonical board linkage

This mapping exists to keep Variant C action-first rather than save-first.

### Canonical state vs frame interpretation

Variant C maintains one canonical cluster/evidence/action record.

- **Frame changes** reinterpret judgment placement, rationale emphasis, and visible risk emphasis
- **User actions** update canonical action state
- **Frame changes must not duplicate the underlying cluster, evidence, or action record**
- **Derived boards** reflect canonical state plus the currently active interpretation frame where relevant

This prevents re-judgment from collapsing into cosmetic sorting while also preventing frame changes from becoming disconnected alternate products.

The board should always be able to explain which axes caused the current placement.

## 4.2 End-to-End Judgment Loop

Variant C should support a closed user flow:
1. user enters with a framing mode or default perspective
2. the board presents triaged signals
3. the user expands a judgment card
4. the system reveals rationale, hesitation, evidence, and trust chain
5. the user takes an action
6. the action updates judgment memory and visible state
7. downstream derived views such as briefing, tracking, hold, and meeting agenda reflect the updated state

This loop is critical because Variant C is not a reading surface; it is a decision workflow.

## 4.3 Action Taxonomy

Variant C should define action types explicitly.
Recommended action classes:

- **Escalate now** — high-priority action signal requiring immediate attention
- **Add to meeting agenda** — relevant for team review or leadership discussion
- **Keep under watch** — continue tracking without immediate execution
- **Defer intentionally** — explicit hold / postpone state
- **Compare with counter-signal** — inspect conflicting evidence before deciding
- **Save to judgment memory** — preserve as part of a longer-running decision trail

Save remains available, but should be subordinate to the action taxonomy above.

## 4.4 Core Data Objects

To keep later BRIEF writing stable, Variant C should distinguish the following objects:

- **Signal** — an incoming source-level event, article, release, post, or report
- **Cluster** — a grouped issue made from multiple related signals
- **Judgment** — the current board placement and rationale for a cluster
- **Evidence** — supporting proof or indicators behind the judgment
- **Counterargument** — opposing evidence or cautionary interpretation
- **Source trust chain** — trust lineage across primary and secondary sources
- **Action state** — the current user/team response state
- **Frame** — the active interpretation perspective used for re-judgment

These objects do not all need to be exposed equally in the UI, but they must exist conceptually in the design.

## 4.5 Required UI Contracts From Contradictions

Each contradiction must be translated into visible product rules.

### Fast scan vs deep judgment
- every judgment card front must show a 3-second conclusion
- every expansion must reveal 30-second rationale and evidence without losing board context

### High signal volume vs low cognitive load
- the homepage must present clusters, not article-first lists
- raw article lists must remain subordinate to cluster interpretation

### Freshness vs trustworthiness
- every featured card must show both a recency signal and a trust signal side by side
- no important signal should appear as pure hype without trust context

### Personalization vs echo chamber risk
- every strong recommendation must include at least one visible caution, hesitation, or opposing interpretation

### Exploration freedom vs decision fatigue
- the first screen must lead with triage conclusions before exposing secondary exploration surfaces

## 4.6 Re-Judgment Mechanics

Re-judgment is a core mechanism, not a secondary filter.

Variant C should support:
- **Preset frames** such as Korea-first, Global-first, execution-first, innovation-first
- optional future custom frames if needed

When the active frame changes, the system may change:
- column placement
- priority ordering inside columns
- rationale emphasis
- visible risk emphasis

Re-judgment should feel like a real reinterpretation of the same signal set, not just sorting.

## 4.7 Derived Board Relationships

The major views should be related clearly:

- **Main Judgment Board** is the canonical board state
- **Tracking Board** is a derived filtered view of Track-state judgments
- **Hold Board** is a derived filtered view of Hold-state judgments
- **Daily Briefing** is a compressed summary projection of the canonical board
- **Meeting Agenda Board** is a derived action view composed from escalated or meeting-bound judgments
- **Saved Board / Workspace** is a memory layer for preserved judgments and user/team state, not a separate content system

This relationship should prevent later BRIEF writers from treating these as disconnected products.

## 4.8 Variant C Hard Rules vs A/B

To keep Variant C distinct from Variants A and B, the following constraints apply:

- the first screen must not be dominated by editorial hero storytelling
- article-thumbnail-led grids must not be the primary information unit
- article reading feeds must be subordinate to the judgment board
- every top-priority signal must expose both rationale and hesitation in the first interaction layer
- board state changes must be visually legible as meaningful changes in action priority
- action CTAs must be more prominent than passive save behavior

These rules are intended to keep Variant C from collapsing back into a polished magazine or exploration dashboard.

## 4.9 Observable Success Criteria

Variant C should satisfy observable interaction criteria:

- within 5 seconds, a first-time viewer should understand the three-way triage structure
- a user should understand why a card is in its column without opening a separate article page
- card expansion should reveal opposing evidence without navigation loss
- changes in board state or frame should visibly alter priorities, not just reorder decoratively
- the board should feel like the primary product surface, not a gateway into reading mode

## 5. First-Screen Structure

The first screen must be centered on a three-column judgment board.
Hero storytelling or magazine layout must not dominate the experience.

### 5.1 Top control bar
Includes:
- service identity / logo
- search or question input
- time range control
- Korea vs Global toggle
- dark mode toggle
- saved board / workspace entry

### 5.2 Daily judgment summary strip
Compact overview showing counts such as:
- immediate action
- track
- hold
- newly rising
- overheated / unstable

### 5.3 Main judgment board
Three primary columns:
- **Immediate Action**
- **Track**
- **Hold**

This is the main stage of Variant C.
All featured signals must appear first as judgment objects, not as magazine cards.

### 5.4 Context expansion layer
Selecting a card opens an in-context expansion or side panel for:
- rationale
- counterargument
- source trust chain
- recent trend movement
- impacted roles
- related clusters

### 5.5 Judgment card schema
Each judgment card should define at least these fields conceptually:
- title
- current judgment
- judgment reason
- hesitation / counterpoint
- source trust indicator
- freshness indicator
- affected roles
- recommended next action
- recent state movement

Recommended visibility split:
- **Front-visible:** title, current judgment, judgment reason, source trust indicator, freshness indicator, recommended next action
- **Expanded-visible:** hesitation / counterpoint, affected roles, recent state movement, evidence chain, related cluster context

This keeps the card actionable at a glance while preserving deeper explanatory structure.

## 6. Judgment Card Definition

The fundamental unit of Variant C is a **judgment card**, not an article card.

Each card should contain:
- trend / issue title
- one-line judgment
- why it belongs in this column
- one counterargument or hesitation point
- affected role badges
- next action CTA

Preferred CTA examples:
- test now
- put in this week’s meeting
- keep tracking
- maintain hold

This is a deliberate move away from save-first behavior.
Saving may still exist, but it is not the primary product action.

## 7. Key Interactions

### 7.1 Judgment drill-down
Clicking a card should expand judgment depth in place rather than forcing a full navigation jump.

### 7.2 Re-judgment controls
Users should be able to reinterpret the same board through different frames such as:
- Korea vs Global
- execution ease vs strategic impact
- early signal vs validated signal

The same signal may move between columns depending on the selected frame.
This movement is part of the core product experience.

### 7.3 Action-first workflow
Cards should support direct decision actions rather than passive bookmarking.

### 7.4 Counterargument visibility
Every strong signal should surface a meaningful opposing interpretation.
Variant C should not amplify hype blindly.

### 7.5 State movement as meaningful signal
Manual or automatic movement of cards between columns should communicate that a signal’s action priority has changed.

### 7.6 Prohibited simplifications
The following reductions should be avoided in later BRIEF/prototype work:
- re-judgment must not collapse into a cosmetic sort toggle
- judgment cards must not collapse into simple article summary cards
- hold/track/action must not behave like static tags with no state meaning
- counterarguments must not be hidden so deeply that the board becomes hype-first again

## 8. Information Architecture

Variant C should restructure the existing concept around these screens.

### 8.1 JUDGE-001 — Main Judgment Board
The core homepage with three action-priority columns.

### 8.2 JUDGE-002 — Judgment Expansion Panel
Detailed contextual expansion for a selected card.

### 8.3 SHIFT-001 — Re-judgment View
Alternative evaluation frames that reorder the same signals.

### 8.4 CLUSTER-001 — Trend Cluster View
Cluster-based issue view that groups related sources and evidence under one judgment topic.

### 8.5 WAR-001 — Meeting Agenda Board
Converts selected Immediate Action items into team discussion / decision agenda items.

### 8.6 WATCH-001 — Tracking Board
Dedicated board for signals that are not actionable yet but must be monitored.

### 8.7 HOLD-001 — Hold / Overheated Signal Board
A place for signals that are noisy, premature, or overhyped.

### 8.8 SOURCE-001 — Source Trust Structure
A supporting view for understanding trust grading and evidence lineage.

### 8.9 DAILY-001 — Daily Briefing View
A compressed summary mode showing the top action, tracking, and caution signals.

### 8.10 ONBOARD-001 — Initial Framing Setup
Not just topic preference selection, but initial judgment-frame preference setup.
Examples:
- execution-first
- innovation-first
- Korea-market-first

### 8.11 Screen relationship note
These screens should not be treated as independent mini-products. They are coordinated surfaces of the same judgment system, with the canonical state anchored in the Main Judgment Board.

## 9. System Integration Rules

Variant C should integrate previously separated elements into a shared judgment system.

### 9.1 Onboarding + chips + search
These should become one evolving interest / judgment model, not separate tools.

### 9.2 Trend cards + source directory + grade guide
Trust and source interpretation should not live in separate distant surfaces. They should support the card directly.

### 9.3 Feed + analytics + report
Analytics should be embedded into the judgment context, not treated as a separate destination.

### 9.4 Saved collections + editor picks
Saved state should evolve into a judgment memory / action memory system, not a passive archive.

### 9.5 Hero + detail drawer
Summary and detail should become one object with multiple resolutions, not disconnected presentation layers.

### 9.6 Closed-loop system rule
Any future prototype should preserve the loop of:
board triage → rationale inspection → action selection → board state memory → derived board reflection.
Without this loop, Variant C risks degrading back into a reading interface.

## 10. How Variant C Differs from A and B

### Compared to Variant A
- A is exploration-first and tool-like.
- C is decision-first and board-like.

### Compared to Variant B
- B is magazine-first and reading-oriented.
- C is judgment-first and action-oriented.

### Variant C identity
- first screen dominated by action triage
- trend represented as judgment object
- contradiction shown explicitly
- action preferred over passive save
- integrated decision workflow over isolated feature pages

## 11. Visual / UX Tone

Variant C should feel like:
- a strategic operations board
- a signal triage cockpit
- a decision support surface

It should not feel like:
- a generic article grid
- a polished newsletter website
- a feed optimized only for scrolling

Suggested character:
- crisp hierarchy
- strong board boundaries
- visible state change
- dense but controlled judgment signals
- restrained, purposeful motion only when it reinforces state change

## 12. Success Criteria

Variant C is successful if a first-time viewer immediately understands:
1. this is not a normal trend news site
2. the product is helping decide what to do next
3. each signal contains both rationale and hesitation
4. the board itself is the product, not a gateway to article browsing

## 13. Prototype Translation Guidance

When this design becomes a BRIEF / prototype, the implementation should preserve these priorities:

1. First screen = three-column judgment board
2. Core card = judgment card, not article card
3. Card interaction = in-context expansion
4. Filters / toggles = re-judgment tools, not just category filters
5. Source / analytics = embedded support layers
6. Save = secondary, action = primary
7. Re-judgment changes interpretation, not cosmetic sorting only
8. Derived boards remain tied to one canonical judgment state

## 14. Recommended Variant C One-Liner

> Variant C is a board-based judgment engine that turns conflicting AI trend signals into immediate action, tracking, and hold decisions.

## 15. BRIEF Writing Note

When this document is translated into a BRIEF, the BRIEF writer should avoid rephrasing Variant C as a trend magazine, editorial dashboard, or article-led interface.
The correct target is a judgment-first board that exposes contradiction, evidence, hesitation, and action state in one integrated decision surface.

Status: Ready for user review.

## 12. Product Identity Success Criteria

Variant C is successful if a first-time viewer immediately understands:
1. this is not a normal trend news site
2. the product is helping decide what to do next
3. each signal contains both rationale and hesitation
4. the board itself is the product, not a gateway to article browsing

## 13. Prototype Translation Guidance

When this design becomes a BRIEF / prototype, the implementation should preserve these priorities:

1. First screen = three-column judgment board
2. Core card = judgment card, not article card
3. Card interaction = in-context expansion
4. Filters / toggles = re-judgment tools, not just category filters
5. Source / analytics = embedded support layers
6. Save = secondary, action = primary
7. Re-judgment changes interpretation, not cosmetic sorting only
8. Derived boards remain tied to one canonical judgment state

## 14. Recommended Variant C One-Liner

> Variant C is a board-based judgment engine that turns conflicting AI trend signals into immediate action, tracking, and hold decisions.

## 15. BRIEF Writing Note

When this document is translated into a BRIEF, the BRIEF writer should avoid rephrasing Variant C as a trend magazine, editorial dashboard, or article-led interface.
The correct target is a judgment-first board that exposes contradiction, evidence, hesitation, and action state in one integrated decision surface.

## 16. Workspace Definition Note

- **Workspace** is the user/team decision memory layer for preserved judgments, actions, and board-state history.
- **Saved Board** is one surface inside that workspace layer, not a separate content product.
- **Daily Briefing View** is a projection of canonical board state plus action memory, not an independent editorial surface.

This distinction exists to prevent Variant C from regressing into passive saved collections or disconnected briefing screens.

## 17. Final Readiness Note

This spec is intended to be BRIEF-writing ready.
The next document should translate these rules into a concrete Variant C brief without collapsing back into magazine, editorial, or article-first patterns.

Status: Ready for user review.

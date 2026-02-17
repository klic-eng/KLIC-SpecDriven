# Spec Template Depth Improvement Design

> Date: 2026-02-15
> Status: Approved
> Author: Claude (brainstorming session)

## Problem Statement

Current spec templates produce requirements that:
- Score well on quality metrics (95/100)
- Lack substantive implementation guidance
- Provide minimal context for LLMs to write detailed specs
- Result in specs that pass validation but have weak content

### Root Cause

Templates focus on format compliance (EARS + RFC 2119) rather than content depth. LLMs fill in minimal content to satisfy validation without providing meaningful implementation context.

## Solution: Enhanced Template Structure

### 1. Context Section (New)

Add a comprehensive context section at the beginning of every spec:

```markdown
## Context

### Current State
- What exists now (existing code, infrastructure, dependencies)
- Pain points or problems being addressed
- Why this feature is needed

### Dependencies
- External services, APIs, libraries
- Version requirements
- Integration points

### Related Files
- Existing code that will be modified
- Related specs
- Configuration files affected
```

### 2. Implementation Context (Per Requirement)

Each functional requirement should include:

```markdown
### [G-SFR-XXX-001] Requirement Title

WHEN [condition]
THE SYSTEM SHALL [action] (MUST)

**Implementation Context:**
- **Related Code**: `path/to/existing/code.rs`
- **Test File**: `tests/xxx_test.rs`
- **Error Handling**: How errors should be handled
- **Edge Cases**: Known edge cases to consider
- **Performance Notes**: Any performance requirements

**Acceptance Criteria:**
- [ ] Given [context], when [action], then [result]
- [ ] Given [context], when [action], then [result]
```

### 3. GIVEN-WHEN-THEN (Mandatory)

Change from optional to mandatory:

```markdown
## Test Scenarios

### Scenario 1: [Name]
GIVEN [initial context/preconditions]
WHEN [action/trigger]
THEN [expected outcome]

### Scenario 2: [Name]
GIVEN [initial context/preconditions]
WHEN [action/trigger]
THEN [expected outcome]
```

## Implementation Plan

### Phase 1: Update Default Template
- Modify `.gido/templates/gido/requirements.md`
- Add Context section
- Add Implementation Context structure
- Make GIVEN-WHEN-THEN mandatory

### Phase 2: Update Validation
- Add warning for missing Context section
- Require at least one GIVEN-WHEN-THEN scenario
- Validate Implementation Context completeness

### Phase 3: Update CLI
- `gido spec new` prompts for Context information
- Better guidance messages during spec creation

### Phase 4: Documentation
- Update skill documentation to reference new template structure
- Add examples of well-written specs

## Trade-offs

| Aspect | Before | After |
|--------|--------|-------|
| Spec length | Short (50-100 lines) | Longer (150-300 lines) |
| Creation time | Fast | More thoughtful |
| LLM guidance | Minimal | Comprehensive |
| Implementation clarity | Low | High |
| Onboarding value | Low | High |

## Success Criteria

1. New specs include Context section with meaningful content
2. Each functional requirement has Implementation Context
3. All specs have at least 2 GIVEN-WHEN-THEN scenarios
4. Quality score remains high (90+) while content depth increases
5. LLMs can implement directly from spec without additional questions

## References

- Analyzed tools: backup/.sdd-tool, backup/.moai-adk, backup/.bkit-claude-code
- MoAI-ADK: Environment section, traceability matrix
- bkit: Phase-based development pipeline
- SDD Tool: GIVEN-WHEN-THEN scenarios

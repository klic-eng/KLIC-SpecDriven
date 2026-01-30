---
name: spec
description: Write EARS + RFC 2119 specification (requirements)
argument-hint: <feature-name> [--21questions] [--template <name>]
allowed-tools: Read, Write, Edit, Glob, Grep
model: sonnet
skills: gido, gido/spec
---

# /gido:spec - Write Specification

Create or edit requirements specification using EARS + RFC 2119 format.

## Usage

```bash
/gido:spec <feature>                    # Write spec for feature
/gido:spec <feature> --21questions      # Guided 21-question mode
/gido:spec <feature> --template cli-cicd  # Use specific template
```

## EARS + RFC 2119 Format

```
WHEN [condition/event] THE SYSTEM SHALL/MUST/SHOULD/MAY [action]
```

| Keyword | Meaning | Exception Allowed |
|---------|---------|-------------------|
| MUST/SHALL | Absolutely required | No |
| SHOULD | Strongly recommended | With justification |
| MAY | Optional | Yes |

## Tier System

| Icon | Tier | Priority |
|------|------|----------|
| MVP | Minimum Viable | 1st (immediate) |
| Core | Core Feature | 2nd (after MVP) |
| Product | Product Feature | 3rd (later) |
| RFP | Future Proposal | 4th (review) |

## Template Reference

Check `.gido/templates/` for existing templates:
- cli-cicd, docs-site, spec-workflow, etc.

## Output Location

`.gido/specs/{feature}/requirements.md`

## Next Steps

1. `/gido:validate {feature}` - Validate spec
2. `/gido:plan {feature}` - Create implementation plan

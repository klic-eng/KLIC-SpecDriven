---
name: progress
description: View progress dashboard (Prayer Book)
argument-hint: [<feature>] [--detailed]
allowed-tools: Read, Glob, Grep
model: haiku
skills: gido
---

# /gido:progress - Progress Dashboard (Prayer Book)

View project/feature development progress.

> **Prayer Book** = Spec Dashboard

## Usage

```bash
/gido:progress              # All features overview
/gido:progress <feature>    # Specific feature
/gido:progress --detailed   # Detailed information
```

## Output Format

```markdown
## GIDO Prayer Book

### Feature Status
| Feature | Status | Progress | Tasks | Coverage |
|---------|--------|----------|-------|----------|
| post-editor | Done | 100% | 5/5 | 87% |
| media-gallery | WIP | 67% | 4/6 | 72% |
| revision-history | Pending | 0% | 0/4 | - |

### Summary
- Total features: 3
- Completed: 1 (33%)
- In progress: 1 (33%)
- Pending: 1 (33%)

### Quality Metrics
- Average coverage: 79.5%
- Spec compliance: 100%
- Constitution violations: 0
```

## Data Sources

- `.gido/specs/*/requirements.md` - Specs
- `.gido/specs/*/tasks.md` - Tasks
- Test coverage reports

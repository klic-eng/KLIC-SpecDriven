---
name: start
description: Initialize new feature development with GIDO spec structure
argument-hint: <feature-name> [--guided] [--from-legacy]
allowed-tools: Read, Write, Bash, Glob
model: sonnet
---

# /gido:start - Initialize Feature Development

Start a new feature development by creating the spec directory structure.

## Usage

```bash
/gido:start <feature-name>           # Basic initialization
/gido:start <feature-name> --guided  # 21-question guided mode
/gido:start --from-legacy            # Reverse engineer from existing code
```

## Process

1. Create `.gido/specs/{feature}/` directory
2. Generate `requirements.md` template (EARS + RFC 2119)
3. Generate `design.md` template
4. Generate `tasks.md` template

## Directory Structure

```
.gido/specs/{feature}/
├── requirements.md   # EARS + RFC 2119 requirements
├── design.md         # Design document
└── tasks.md          # Implementation tasks
```

## Next Steps

After initialization:
1. `/gido:spec {feature}` - Write detailed requirements
2. `/gido:validate {feature}` - Validate spec
3. `/gido:plan {feature}` - Create implementation plan

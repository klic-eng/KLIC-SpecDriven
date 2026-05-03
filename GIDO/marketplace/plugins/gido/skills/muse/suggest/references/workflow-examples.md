## Workflow Examples

### Daily Learning Workflow

```bash
# 1. Analyze recent code
gido muse analyze

# 2. Generate suggestions
gido muse suggest --confidence 85

# 3. Review suggestions
gido muse suggestions

# 4. Apply high-confidence
gido muse suggest --confidence 90 --apply

# 5. Evolve remaining
gido muse evolve --interactive
```

### Weekly Review Workflow

```bash
# 1. Full analysis
gido muse analyze --full

# 2. All suggestion types
gido muse suggest --type all

# 3. Interactive review
gido muse suggest --interactive

# 4. Update memory
gido muse append --type heartbeat --content "Weekly review: 12 new skills created"
```


## Entry Templates

### Pattern Entry Template

```bash
gido muse append --type memory \
  --title "Pattern: <name>" \
  --content '<description>

**Occurrences**: <number>
**Confidence**: <percentage>%
**Source**: <code/session analysis>
**Domain**: <auth/database/api/testing>' \
  --tags <domain>,<language>
```

### Lesson Learned Entry

```bash
gido muse append --type memory \
  --title "Session <date>: <topic>" \
  --content '**Pattern Learned**: <what>

**Key Insight**: <why it matters>

**Impact**: <how it affects work>' \
  --tags lessons-learned,<topic>
```

### Activity Log Entry

```bash
gido muse append --type heartbeat \
  --title "<event name>" \
  --content '<description of what happened>' \
  --priority <high/medium/low>
```


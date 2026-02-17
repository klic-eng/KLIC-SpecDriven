---
id: fixture-mixed
title: "Fixture Mixed"
version: "1.0.0"
status: draft
requirements:
  - { id: G-DAR-USER-101, tier: MVP, priority: MUST, status: pending, desc: "store user profile" }
  - { id: G-SER-SEC-102, tier: Core, priority: SHOULD, status: pending, desc: "encrypt sensitive fields" }
---

# Fixture Mixed Requirements

| ID | Tier | Priority |
| --- | --- | --- |
| G-TER-TEST-103 | 🟢 MVP | MUST |

### G-QUR-REL-104: Reliability baseline
WHEN database reconnect succeeds, THE SYSTEM SHOULD recover pending jobs.

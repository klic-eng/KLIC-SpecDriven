# RFC 2119 Keyword Reference

## Key Words for Requirement Levels

| Keyword | Korean | Meaning | Usage |
|---------|--------|---------|-------|
| **MUST** | **반드시** | Absolute requirement | No exceptions allowed |
| **MUST NOT** | **절대 ~해서는 안 된다** | Absolute prohibition | Never allowed |
| **SHALL** | **~할 것이다** | Same as MUST (formal/spec context) | Specification language |
| **SHALL NOT** | **~하지 않을 것이다** | Same as MUST NOT | Specification language |
| **SHOULD** | **~해야 한다** | Recommended but not mandatory | Acceptable with good reason to deviate |
| **SHOULD NOT** | **~하지 않는 것이 좋다** | Not recommended | Acceptable only with careful analysis |
| **MAY** | **~할 수 있다** | Optional | Truly optional feature |

## EARS Pattern Combinations

| Pattern | RFC 2119 Usage | Example |
|---------|---------------|---------|
| **Ubiquitous** | system SHALL/MUST | "시스템은 **MUST** X한다" |
| **Event-Driven** | WHEN ... system SHALL | "WHEN 이벤트 발생, 시스템은 **MUST** X한다" |
| **Unwanted Behavior** | IF ... system SHALL | "IF 예외 발생, 시스템은 **MUST** X한다" |
| **State-Driven** | WHILE ... system SHALL | "WHILE 상태 유지, 시스템은 **MUST** X한다" |
| **Optional Feature** | WHERE ... system SHALL | "WHERE 기능 활성, 시스템은 **MUST** X한다" |

## GIDO Convention

- Requirements use **MUST** for CRITICAL/HIGH severity rules
- Requirements use **SHOULD** for MEDIUM severity rules
- Requirements use **MAY** for optional features
- All requirement IDs follow `G-{CATEGORY}-{DOMAIN}-{NNN}` format

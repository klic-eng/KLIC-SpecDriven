## Compliance Scope

### Chapter 9: GIDO Development Principles

| Rule ID | Description | Severity |
|---------|-------------|----------|
| **K-TDD-001** | Test written before production code | CRITICAL |
| **K-TDD-002** | No merge without tests | CRITICAL |
| **K-SPEC-001** | Only implement features in spec | CRITICAL |
| **K-SPEC-002** | Use EARS + RFC 2119 notation | HIGH |
| **K-SEC-001** | No hardcoded secrets | CRITICAL |
| **K-QUAL-001** | Cyclomatic complexity < 10 | HIGH |
| **K-QUAL-002** | DRY principle - minimize duplication | MEDIUM |

### Chapter 10: Korean AI Basic Law (KLAW)

| Rule ID | Description | Severity |
|---------|-------------|----------|
| **KLAW-001** | PII (personal information) protection | ABSOLUTE |
| **KLAW-002** | Deepfake detection and labeling | CRITICAL |
| **KLAW-003** | AI-generated content watermarking | HIGH |
| **KLAW-004** | Bias filtering in AI outputs | HIGH |
| **KLAW-005** | Risk assessment for high-impact AI | CRITICAL |
| **KLAW-020** | Deepfake Red Zone - explicit labeling | ABSOLUTE |
| **KLAW-024** | No ID numbers in AI inputs | ABSOLUTE |
| **KLAW-029** | No medical data in AI inputs | ABSOLUTE |

## Actions

| Action | Description | Use Case |
|--------|-------------|----------|
| `check` | Check single file | Quick file verification |
| `pii` | PII scan | Find personal information |
| `deepfake` | Deepfake scan | Detect synthetic content risks |
| `scan` | Directory scan | Multi-file check |
| `project` | Entire project | Full compliance audit |
| `report` | Generate report | Documentation, PR |
| `constitution` | Full validation | All chapters check |

## 준수 검사: 프로젝트

### 제9장: GIDO 개발 원칙
✅ K-TDD-001: 코드 전에 테스트 작성
✅ K-TDD-002: 테스트 커버리지 ≥ 80%
✅ K-SPEC-001: 스펙 기반 구현
✅ K-SEC-001: 하드코딩된 시크릿 없음

### 제10장: 한국 AI 기본법
✅ KLAW-001: PII 보호 준수
✅ KLAW-002: 딥페이크 콘텐츠 감지 안됨
⚠️ KLAW-003: AI 콘텐츠 워터마킹 권장

### 점수: 95/100
### 결과: ✅ 통과 (3개 경고)
```

### PII Scan

```bash
gido check compliance pii src/user/
```

Scans for:
- Resident registration numbers (주민등록번호)
- Passport numbers
- Account/card numbers
- Contact info with names
- Medical records

### Deepfake Check

```bash
gido check compliance deepfake media/
```

Checks for:
- Synthetic media detection
- AI generation labeling
- Consent verification
- Watermark presence

### Constitution Validation

```bash
# Full check (both chapters)
gido check compliance constitution .

# Chapter 9 only (GIDO development)
gido check compliance constitution . --chapter9

# Chapter 10 only (Korean AI Law)
gido check compliance constitution . --chapter10

# Strict mode
gido check compliance constitution . --strict --verbose
```

### Generate Report

```bash
gido check compliance report my-feature --output compliance-report.md
```

Creates detailed compliance report for PR attachment.

## Severity Levels

| Level | Icon | Action | Description |
|-------|------|--------|-------------|
| ABSOLUTE | 🔴 | Block permanently | Absolute prohibition |
| CRITICAL | 🚨 | Block | Must fix before proceed |
| HIGH | ⚠️ | Warn and confirm | Should fix, document if not |
| MEDIUM | 📝 | Warning | Improvement recommended |

## PII Detection Patterns

| Pattern | Example | Risk Level |
|---------|---------|------------|
| 주민번호 | `\d{2}[0-1]\d[0-3]\d-\d{7}` | ABSOLUTE |
| 여권번호 | `M[A-Z]\d{7}` | ABSOLUTE |
| 계좌번호 | `\d{3}-\d{2}-\d{5}` | ABSOLUTE |
| 카드번호 | `\d{4}-\d{4}-\d{4}-\d{4}` | ABSOLUTE |
| 전화번호+이름 | `김.*010-\d{4}-\d{4}` | CRITICAL |
| 이메일+이름 | `홍.*@.*\.com` | CRITICAL |

## Deepfake Red Zone

**ABSOLUTE violations:**

1. **KLAW-020**: Synthetic content of real people's face/voice MUST be explicitly labeled as deepfake
2. **KLAW-021**: Content portraying events that didn't happen as "real" is PROHIBITED
3. **KLAW-022**: Face/voice synthesis requires EXPLICIT consent
4. **KLAW-023**: Even with synthesis, must prevent person identification and provide clear explanation

## CLI Integration

```bash
# Direct CLI execution
gido check compliance src/main.rs
gido check compliance scan . --verbose
gido check compliance constitution . --chapter9 --strict
```

## Constitution Compliance

During check, verify these rules:

| Rule | Severity | Check |
|------|----------|-------|
| **K-TDD-001** | CRITICAL | Tests exist before implementation |
| **K-TDD-002** | CRITICAL | No merge without tests |
| **K-SPEC-001** | CRITICAL | Only features in requirements.md |
| **K-SEC-001** | CRITICAL | No hardcoded secrets |
| **KLAW-001** | ABSOLUTE | No PII in code/AI inputs |
| **KLAW-020** | ABSOLUTE | Deepfake labeling |

## Workflow Context

```mermaid
graph LR
    A["/gido:code:create"] --> B["/gido:check:compliance"]
    B -->|PASS| C["/gido:check:security"]
    B -->|FAIL| D["Fix violations"]
    C -->|PASS| E["/gido:verify"]
    C -->|FAIL| D
```

## CI/CD Integration

```yaml
# .github/workflows/compliance.yml
name: GIDO Compliance Check
on: [pull_request]
jobs:
  compliance:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: GIDO Compliance
        run: |
          cargo install gido
          gido check compliance project --strict
```

## Self-Assessment Checklist

Before committing:
- [ ] No PII in code or AI inputs
- [ ] AI-generated content labeled
- [ ] Deepfake content marked if applicable
- [ ] Tests written before code (K-TDD-001)
- [ ] Test coverage ≥ 80% (K-TDD-002)
- [ ] Only spec features implemented (K-SPEC-001)
- [ ] No hardcoded secrets (K-SEC-001)

> 📎 [Exit Codes](references/exit-codes.md)

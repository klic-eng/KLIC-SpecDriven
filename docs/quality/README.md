# `/gido:quality` namespace

**역할**: 통합 품질 리포트

**커맨드 수**: 1

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/quality/*.md`.
> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.

## 🔎 빠른 인덱스

| 커맨드 | 설명 |
|--------|------|
| [`/gido:quality:report`](#gido-quality-report) | 프로젝트 전체 품질 종합 리포트 |

---

## `/gido:quality:report`

> Generate comprehensive quality reports with TRUST+ 5 metrics, spec compliance analysis, and actionable recommendations. Multiple output formats for different use cases.

**CLI**: `gido quality report [options]`

**💡 사용 시점**:

- Sprint reviews and retrospectives
- Management reporting
- Pull request summary

**인자**:

| 이름 | 타입 | 필수 | 설명 |
|------|------|:---:|------|
| `--format` | string | — | Output format (json, markdown, html) |
| `--output` | string | — | Output file path |
| `--path` | string | — | Spec directory to analyze |
| `--include-details` | boolean | — | Include detailed violation lists |

**예시**:

```bash
# Generate markdown quality report
gido quality report
# Generate HTML report file
gido quality report --format html --output report.html
# Export JSON for CI/CD
gido quality report --format json --output quality.json
```

**연관 커맨드**: `/gido:check:quality` · `/gido:check:compliance` · `/gido:check:security` · `/gido:code:review`

**워크플로우** — *Quality Reporting Workflow*:

`/gido:check:quality` → `/gido:quality:report` → `/Share report with team` → `/Track improvements over time`

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)

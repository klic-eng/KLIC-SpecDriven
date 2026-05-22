#!/usr/bin/env python3
"""Generate docs/<namespace>/README.md from command source files.

Single source of truth: GIDO/marketplace/plugins/gido/commands/<ns>/*.md
Extracts frontmatter (name, description, cli_command, arguments, examples,
related, workflows) and body Overview to produce rich per-namespace docs.

Run manually: python3 GIDO/scripts/gen-namespace-docs.py
"""

from __future__ import annotations
import re
import sys
from pathlib import Path
from typing import Optional

REPO = Path(__file__).resolve().parents[2]
CMD_DIR = REPO / "GIDO" / "marketplace" / "plugins" / "gido" / "commands"
DOC_DIR = REPO / "docs"

# Namespace → role description (mirrors docs/COMMANDS.md index)
NS_ROLE: dict[str, str] = {
    "spec": "스펙 CRUD·검증·인터뷰",
    "code": "TDD·디버깅·리뷰·출하",
    "check": "품질·보안·규제·합리화 검사",
    "analyze": "갭·영향·매핑·리뷰 분석",
    "project": "초기화·상태·진행률·워크트리",
    "harness": "자연어 요청 → 트랙 자동 라우팅",
    "fde": "UI 프로토타입 생성·검증",
    "sponte": "가설→실험→판정 자율 루프",
    "muse": "코드 패턴 학습·스킬 자동 생성",
    "hooks": "이벤트 훅 등록·실행",
    "util": "검색·목록·내보내기",
    "quality": "통합 품질 리포트",
    "tools": "사용 가능 도구·스킬 목록",
}

NAMESPACES = list(NS_ROLE.keys())

# Namespace-level concept diagrams (mermaid). Hand-curated per namespace —
# auto-generation would over-couple to command count. None means skip.
NS_OVERVIEW: dict[str, str] = {
    "spec": """```mermaid
flowchart LR
    interview([/gido:spec:interview/]) -.->|or| new
    new([/gido:spec:new/]) --> edit([/gido:spec:edit/])
    edit --> validate([/gido:spec:validate/])
    validate -->|approved| status([/gido:spec:status/])
    status --> sync([/gido:spec:sync/])
    validate --> parse([/gido:spec:parse/])
    parse --> export([/gido:spec:export/])
    new -.-> list([/gido:spec:list/])
```""",
    "code": """```mermaid
flowchart LR
    spec([스펙 승인됨]) --> create([/gido:code:create/])
    create --> tdd([/gido:code:tdd/])
    tdd -->|test fail| debug([/gido:code:debug/])
    debug --> fix([/gido:code:fix/])
    fix --> tdd
    tdd -->|test pass| review([/gido:code:review/])
    review --> analyze([/gido:code:analyze/])
    analyze --> ship([/gido:code:ship/])
```""",
    "check": """```mermaid
flowchart TD
    target([구현 완료]) --> spec([/gido:check:spec/])
    target --> quality([/gido:check:quality/])
    target --> security([/gido:check:security/])
    target --> compliance([/gido:check:compliance/])
    target --> redflags([/gido:check:red-flags/])
    spec --> gate([/gido:check:gate/])
    quality --> gate
    security --> gate
    compliance --> gate
    redflags --> gate
    gate -->|pass| ship([code:ship])
    gate -.->|fail| target
```""",
    "analyze": """```mermaid
flowchart TD
    spec_only([스펙만 있음]) --> gap([/gido:analyze:gap/])
    spec_only --> impact([/gido:analyze:impact/])
    code_only([코드만 있음]) --> reverse([/gido:analyze:reverse/])
    code_only --> learn([/gido:analyze:learn/])
    both([스펙+코드]) --> sync([/gido:analyze:sync/])
    sync --> diff([/gido:analyze:diff/])
    sync --> mapping([/gido:analyze:mapping/])
    both --> review([/gido:analyze:review/])
```""",
    "project": """```mermaid
flowchart LR
    init([/gido:project:init/]) --> workflow([/gido:project:workflow/])
    workflow --> worktree([/gido:project:worktree/])
    worktree --> implement([/gido:project:implement/])
    implement --> status([/gido:project:status/])
    status --> progress([/gido:project:progress/])
```""",
    "harness": """```mermaid
flowchart TD
    user([🗣️ 사용자 자연어 요청]) --> harness([/gido:harness/])
    harness --> triage([/gido:harness:triage/])
    triage -->|신규 기능| plan([/gido:harness:plan/])
    triage -->|UI 작업| ux([/gido:harness:ux/])
    triage -->|구현 작업| build([/gido:harness:build/])
    triage -->|검증 작업| verify([/gido:harness:verify/])
    triage -->|회고/리뷰| review([/gido:harness:review/])
    plan --> coord([/gido:harness:coord/])
    ux --> coord
    build --> coord
    verify --> coord
    review --> coord
    coord --> done([✅ 완료])
```""",
    "fde": """```mermaid
flowchart LR
    brainstorm([/gido:fde:brainstorm/]) --> generate([/gido:fde:generate/])
    generate --> verify([/gido:fde:verify/])
    verify --> serve([/gido:fde:serve/])
    serve --> list([/gido:fde:list/])
    list --> export([/gido:fde:export/])
    export -.->|스펙으로 역추출| reverse([analyze:reverse])
```""",
    "sponte": """```mermaid
flowchart LR
    setup([/gido:sponte:setup/]) --> run([/gido:sponte:run/])
    subgraph cycle [실험 사이클]
        direction LR
        ratio[Ratio<br/>가설] --> corpus[Corpus<br/>구현]
        corpus --> veritas[Veritas<br/>판정]
        veritas -->|KEEP / DISCARD / CRASH| ratio
    end
    run --> cycle
    cycle -.->|정체 감지| strategy([/gido:sponte:strategy/])
    strategy --> run
    cycle --> status([/gido:sponte:status/])
    status --> query([/gido:sponte:query/])
    query --> report([/gido:sponte:report/])
    status -.->|중단 후 재개| resume([/gido:sponte:resume/])
```""",
    "muse": """```mermaid
flowchart LR
    init([/gido:muse:init/]) --> analyze([/gido:muse:analyze/])
    analyze --> append([/gido:muse:append/])
    analyze --> suggest([/gido:muse:suggest/])
    suggest --> suggestions([/gido:muse:suggestions/])
    suggestions --> write([/gido:muse:write/])
    write --> claude([/gido:muse:claude/])
    claude --> inject([/gido:muse:inject-context/])
    analyze --> list([/gido:muse:list/])
    list --> read([/gido:muse:read/])
```""",
    "hooks": """```mermaid
flowchart LR
    list([/gido:hooks:list/]) --> register([/gido:hooks:register/])
    register --> run([/gido:hooks:run/])
    register -.-> remove([/gido:hooks:remove/])
```""",
    "util": """```mermaid
flowchart LR
    search([/gido:util:search/]) --> list([/gido:util:list/])
    list --> export([/gido:util:export/])
```""",
}


def split_frontmatter(text: str) -> tuple[str, str]:
    """Return (frontmatter_text, body_text). Empty fm if not present."""
    m = re.match(r"^---\r?\n(.*?)\r?\n---\r?\n(.*)", text, re.DOTALL)
    if not m:
        return "", text
    return m.group(1), m.group(2)


def strip_quotes(s: str) -> str:
    s = s.strip()
    if len(s) >= 2 and s[0] == s[-1] and s[0] in ("'", '"'):
        return s[1:-1]
    return s


def parse_simple_field(fm: str, field: str) -> Optional[str]:
    """Extract a top-level scalar field (e.g. `description: foo`)."""
    pat = rf"(?m)^{re.escape(field)}:[ \t]+(.+?)$"
    m = re.search(pat, fm)
    if not m:
        return None
    return strip_quotes(m.group(1).strip())


def parse_list_block(fm: str, field: str) -> list[str]:
    """Extract a list of nested items under `field:`. Returns raw item blocks
    (each starting with `- `). Handles nested mappings via indentation."""
    lines = fm.split("\n")
    items: list[str] = []
    current: list[str] = []
    in_block = False
    block_indent = None
    for line in lines:
        if not in_block:
            if re.match(rf"^{re.escape(field)}:[ \t]*$", line):
                in_block = True
                continue
            continue
        # Inside block — detect indentation level
        stripped = line.lstrip(" \t")
        indent = len(line) - len(stripped)
        if not line.strip():
            if current:
                current.append(line)
            continue
        if block_indent is None and stripped.startswith("- "):
            block_indent = indent
        # End of block? line with indent < block_indent and not empty
        if block_indent is not None and indent < block_indent:
            break
        if indent == block_indent and stripped.startswith("- "):
            if current:
                items.append("\n".join(current))
            current = [line]
        else:
            if current:
                current.append(line)
    if current:
        items.append("\n".join(current))
    return items


def parse_argument(block: str) -> dict:
    """Parse a single argument block like:
    - name: --tier
      description: 목표 티어
      required: false
      type: string
    """
    result = {"name": "", "description": "", "required": "false", "type": ""}
    lines = block.split("\n")
    for line in lines:
        s = line.strip()
        if s.startswith("- name:"):
            result["name"] = strip_quotes(s[len("- name:"):].strip())
        elif s.startswith("name:"):
            result["name"] = strip_quotes(s[len("name:"):].strip())
        elif s.startswith("description:"):
            result["description"] = strip_quotes(s[len("description:"):].strip())
        elif s.startswith("required:"):
            result["required"] = strip_quotes(s[len("required:"):].strip())
        elif s.startswith("type:"):
            result["type"] = strip_quotes(s[len("type:"):].strip())
    return result


def parse_example(block: str) -> dict:
    """Parse:
    - command: gido spec new user-auth
      description: Create new user authentication spec
    """
    result = {"command": "", "description": ""}
    for line in block.split("\n"):
        s = line.strip()
        if s.startswith("- command:"):
            result["command"] = strip_quotes(s[len("- command:"):].strip())
        elif s.startswith("command:"):
            result["command"] = strip_quotes(s[len("command:"):].strip())
        elif s.startswith("description:"):
            result["description"] = strip_quotes(s[len("description:"):].strip())
    return result


def parse_related(fm: str) -> list[str]:
    """Related is a list of bare strings (no nested keys)."""
    out = []
    for block in parse_list_block(fm, "related"):
        s = block.strip()
        if s.startswith("- "):
            s = strip_quotes(s[2:].strip())
            if s:
                out.append(s)
    return out


def parse_workflows(fm: str) -> list[dict]:
    """Workflows: list of {name, steps}."""
    workflows = []
    for block in parse_list_block(fm, "workflows"):
        name = ""
        steps: list[str] = []
        in_steps = False
        for line in block.split("\n"):
            s = line.strip()
            if s.startswith("- name:") or (in_steps is False and s.startswith("name:")):
                name = strip_quotes(s.split(":", 1)[1].strip())
            elif s == "steps:":
                in_steps = True
            elif in_steps and s.startswith("- "):
                step = strip_quotes(s[2:].strip())
                if step:
                    steps.append(step)
            elif in_steps and not s.startswith("- ") and s and not s.startswith("#"):
                in_steps = False
        if name or steps:
            workflows.append({"name": name, "steps": steps})
    return workflows


def extract_overview(body: str) -> Optional[str]:
    """Find `## 개요` (or English `## Overview`) section, return first paragraph."""
    m = re.search(r"(?m)^##\s+(?:개요|Overview)\s*\n+(.+?)(?=\n\n|\n##|\Z)",
                  body, re.DOTALL)
    if not m:
        return None
    para = m.group(1).strip()
    first = para.split("\n\n")[0].strip()
    return re.sub(r"\s+", " ", first)


def extract_when_to_use(body: str) -> Optional[str]:
    """Find `## When to Use` or `## 사용 시점` section, return condensed content
    (up to first horizontal rule or next ##). Preserves bullet structure."""
    m = re.search(r"(?m)^##\s+(?:When to Use|사용 시점)\s*\n+(.+?)(?=\n##\s|\n---|\Z)",
                  body, re.DOTALL)
    if not m:
        return None
    raw = m.group(1).strip()
    # Keep only the first ~6 bullet lines or first 400 chars, whichever shorter
    lines = [l for l in raw.split("\n") if l.strip()]
    bullets = [l for l in lines if l.lstrip().startswith(("-", "*", "•"))]
    if bullets:
        keep = bullets[:6]
        out = "\n".join(keep)
    else:
        out = "\n".join(lines[:5])
    if len(out) > 500:
        out = out[:497] + "…"
    return out


def cmd_anchor(name: str) -> str:
    """Convert /gido:spec:new → gido-spec-new for markdown anchor."""
    return name.lstrip("/").replace(":", "-").lower()


def render_namespace(ns: str) -> str:
    ns_dir = CMD_DIR / ns
    files = sorted(ns_dir.glob("*.md"))
    parsed = []
    for f in files:
        text = f.read_text(encoding="utf-8")
        fm, body = split_frontmatter(text)
        name = parse_simple_field(fm, "name") or ""
        if not name:
            continue
        item = {
            "file": f.name,
            "name": name,
            "description": parse_simple_field(fm, "description") or "",
            "cli_command": parse_simple_field(fm, "cli_command") or "",
            "arguments": [parse_argument(b) for b in parse_list_block(fm, "arguments")],
            "examples": [parse_example(b) for b in parse_list_block(fm, "examples")],
            "related": parse_related(fm),
            "workflows": parse_workflows(fm),
            "overview": extract_overview(body),
            "when_to_use": extract_when_to_use(body),
        }
        parsed.append(item)

    role = NS_ROLE.get(ns, "")
    out: list[str] = []
    out.append(f"# `/gido:{ns}` namespace")
    out.append("")
    if role:
        out.append(f"**역할**: {role}")
        out.append("")
    out.append(f"**커맨드 수**: {len(parsed)}")
    out.append("")
    out.append(f"> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/{ns}/*.md`.")
    out.append("> 편집은 소스 파일에서 하고 `python3 GIDO/scripts/gen-namespace-docs.py`를 다시 실행하세요.")
    out.append("")
    # Namespace-level concept diagram (hand-curated)
    overview_mermaid = NS_OVERVIEW.get(ns)
    if overview_mermaid:
        out.append("## 🗺️ 한눈에 보는 흐름")
        out.append("")
        out.append(overview_mermaid)
        out.append("")

    out.append("## 🔎 빠른 인덱스")
    out.append("")
    out.append("| 커맨드 | 설명 |")
    out.append("|--------|------|")
    for item in parsed:
        desc = item["description"].replace("|", "\\|")
        out.append(f"| [`/{item['name']}`](#{cmd_anchor(item['name'])}) | {desc} |")
    out.append("")
    out.append("---")
    out.append("")

    for item in parsed:
        out.append(f"## `/{item['name']}`")
        out.append("")
        if item["overview"]:
            ov = item["overview"]
            if len(ov) > 280:
                ov = ov[:277] + "…"
            out.append(f"> {ov}")
            out.append("")
        elif item["description"]:
            out.append(f"> {item['description']}")
            out.append("")

        if item["cli_command"]:
            cli = item["cli_command"].replace("`", "")
            out.append(f"**CLI**: `{cli}`")
            out.append("")

        if item["when_to_use"]:
            out.append("**💡 사용 시점**:")
            out.append("")
            out.append(item["when_to_use"])
            out.append("")

        if item["arguments"]:
            out.append("**인자**:")
            out.append("")
            out.append("| 이름 | 타입 | 필수 | 설명 |")
            out.append("|------|------|:---:|------|")
            for arg in item["arguments"]:
                req = "✅" if arg["required"].lower() == "true" else "—"
                desc = arg["description"].replace("|", "\\|")
                out.append(f"| `{arg['name']}` | {arg['type']} | {req} | {desc} |")
            out.append("")

        if item["examples"]:
            out.append("**예시**:")
            out.append("")
            out.append("```bash")
            for ex in item["examples"][:4]:
                cmd = ex["command"]
                desc = ex["description"]
                if desc:
                    out.append(f"# {desc}")
                if cmd:
                    out.append(cmd)
            out.append("```")
            out.append("")

        if item["related"]:
            rel_links = " · ".join(f"`/{r}`" for r in item["related"])
            out.append(f"**연관 커맨드**: {rel_links}")
            out.append("")

        if item["workflows"]:
            for wf in item["workflows"]:
                if wf["name"] and wf["steps"]:
                    chain = " → ".join(f"`/{s}`" for s in wf["steps"])
                    out.append(f"**워크플로우** — *{wf['name']}*:")
                    out.append("")
                    out.append(f"{chain}")
                    out.append("")

        out.append("---")
        out.append("")

    out.append("**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)")
    return "\n".join(out) + "\n"


def main() -> int:
    if not CMD_DIR.is_dir():
        print(f"ERROR: command dir not found: {CMD_DIR}", file=sys.stderr)
        return 2

    count = 0
    for ns in NAMESPACES:
        ns_dir = CMD_DIR / ns
        if not ns_dir.is_dir():
            print(f"WARN: skipping {ns} (no command dir)")
            continue
        out_dir = DOC_DIR / ns
        out_dir.mkdir(parents=True, exist_ok=True)
        out_file = out_dir / "README.md"
        content = render_namespace(ns)
        out_file.write_text(content, encoding="utf-8")
        cmd_count = len(list(ns_dir.glob("*.md")))
        print(f"Generated: docs/{ns}/README.md ({cmd_count} commands)")
        count += 1
    print()
    print(f"Done. Generated {count} namespace README files.")
    print("Note: docs/copula/README.md is hand-maintained (CLI-only).")
    return 0


if __name__ == "__main__":
    sys.exit(main())

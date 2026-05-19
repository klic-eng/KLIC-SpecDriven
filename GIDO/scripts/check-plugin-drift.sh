#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SOURCE_DIR="${ROOT_DIR}/marketplace/plugins/gido"
MIRROR_DIR=""

for candidate in "${ROOT_DIR}/../.gido/plugins/gido" "${ROOT_DIR}/.gido/plugins/gido"; do
  if [[ -d "${candidate}" ]]; then
    MIRROR_DIR="${candidate}"
    break
  fi
done

if [[ ! -d "${SOURCE_DIR}" ]]; then
  printf "source directory not found: %s\n" "${SOURCE_DIR}" >&2
  exit 2
fi

if [[ -z "${MIRROR_DIR}" ]]; then
  printf "mirror directory not found: %s\n" "${ROOT_DIR}/../.gido/plugins/gido" >&2
  exit 2
fi

diff_output="$(diff -ruN --exclude='.git' --exclude='.DS_Store' "${SOURCE_DIR}" "${MIRROR_DIR}" || true)"

if [[ -n "${diff_output}" ]]; then
  printf "plugin drift detected between source and mirror\n" >&2
  printf "%s\n" "${diff_output}" >&2
  exit 1
fi

python3 - "${SOURCE_DIR}" <<'PY'
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
failures = []


def rel(path):
    return str(path.relative_to(root))


def require_file(path):
    if not path.is_file():
        failures.append(f"missing required file: {rel(path)}")
        return False
    return True


def require_contains(path, needle):
    if not require_file(path):
        return
    if needle not in path.read_text(encoding="utf-8", errors="ignore"):
        failures.append(f"{rel(path)}: missing required text: {needle}")


def frontmatter(path):
    text = path.read_text(encoding="utf-8", errors="ignore")
    if not text.startswith("---\n"):
        failures.append(f"{rel(path)}: missing frontmatter")
        return None
    parts = text.split("---\n", 2)
    if len(parts) < 3:
        failures.append(f"{rel(path)}: unterminated frontmatter")
        return None
    return parts[1]


def require_frontmatter_fields(path, fields):
    fm = frontmatter(path)
    if fm is None:
        return
    lines = fm.splitlines()
    for field in fields:
        if not any(line.startswith(f"{field}:") for line in lines):
            failures.append(f"{rel(path)}: frontmatter missing '{field}'")


def table_paths():
    paths = []
    for base in [root / "commands" / "harness", root / "skills" / "harness"]:
        if base.is_dir():
            paths.extend(base.rglob("*.md"))
    agents = root / "agents"
    if agents.is_dir():
        paths.extend(agents.glob("harness-*.md"))
    paths.extend([root / "commands" / "check" / "gate.md"])
    gate_skill = root / "skills" / "check" / "gate"
    if gate_skill.is_dir():
        paths.extend(gate_skill.rglob("*.md"))
    return [path for path in paths if path.is_file()]


def markdown_pipe_count(line):
    count = 0
    in_code_span = False
    i = 0
    while i < len(line):
        char = line[i]
        if char == "`":
            ticks = 1
            while i + ticks < len(line) and line[i + ticks] == "`":
                ticks += 1
            in_code_span = not in_code_span
            i += ticks
            continue
        if char == "|" and not in_code_span and (i == 0 or line[i - 1] != "\\"):
            count += 1
        i += 1
    return count


def check_markdown_tables(path):
    lines = path.read_text(encoding="utf-8", errors="ignore").splitlines()
    in_code = False
    block = []

    def flush():
        if len(block) < 2:
            return
        counts = [markdown_pipe_count(line) for _, line in block]
        if len(set(counts)) != 1:
            start = block[0][0]
            failures.append(f"{rel(path)}:{start}: markdown table has inconsistent column counts")

    for line_no, line in enumerate(lines + [""], 1):
        if line.strip().startswith("```"):
            in_code = not in_code
        if not in_code and line.lstrip().startswith("|") and line.rstrip().endswith("|"):
            block.append((line_no, line))
            continue
        flush()
        block = []


def check_local_links(path):
    text = path.read_text(encoding="utf-8", errors="ignore")
    for match in re.finditer(r"\[[^\]]+\]\(([^)]+)\)", text):
        target = match.group(1).strip()
        if re.match(r"^[a-z][a-z0-9+.-]*:", target) or target.startswith(("#", "/")):
            continue
        target = target.split("#", 1)[0]
        if not target:
            continue
        candidates = [path.parent / target]
        if path.parent.name == "references" and target.startswith("references/"):
            candidates.append(path.parent / target[len("references/" ) :])
        if not any(candidate.exists() for candidate in candidates):
            failures.append(f"{rel(path)}: broken local link: {target}")


command_gate = root / "commands" / "check" / "gate.md"
skill_gate = root / "skills" / "check" / "gate" / "SKILL.md"

for path in [command_gate, skill_gate]:
    require_frontmatter_fields(path, ["name", "description", "cli_command", "category"])
    require_contains(path, "cli_command: gido check gate check [options]")
    require_contains(path, "gido check gate check")
    text = path.read_text(encoding="utf-8", errors="ignore") if path.is_file() else ""
    stale_patterns = [r"gido check gate \[", r"--tier\b", r"--block\b", r"--skip-tests\b", r"--coverage\b"]
    for pattern in stale_patterns:
        if re.search(pattern, text):
            failures.append(f"{rel(path)}: stale check gate CLI pattern remains: {pattern}")

for path in [command_gate, *list((root / "skills" / "check" / "gate").rglob("*.md"))]:
    if path.is_file():
        check_local_links(path)

for path in table_paths():
    check_markdown_tables(path)

required_headings = {
    root / "commands" / "harness" / "build.md": [
        "## Build Evidence",
        "### 태스크별 mini-verify",
        "### Spec mapping",
    ],
    root / "commands" / "harness" / "verify.md": [
        "## Verify Result",
        "### Requirement Coverage",
    ],
    root / "agents" / "harness-build.md": [
        "## Build Report",
        "### Evidence Contract",
    ],
    root / "agents" / "harness-verify.md": [
        "## Verify Report",
        "### Verdict",
    ],
}

for path, headings in required_headings.items():
    for heading in headings:
        require_contains(path, heading)

if failures:
    print("plugin QC failed", file=sys.stderr)
    for failure in failures:
        print(f"- {failure}", file=sys.stderr)
    sys.exit(1)
PY

printf "plugin trees are in sync\n"
printf "plugin QC passed\n"

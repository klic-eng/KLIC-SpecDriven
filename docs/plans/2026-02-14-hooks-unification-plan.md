# Hooks 통합 Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Git hooks, GIDO event hooks, MUSE hooks를 `.gido/hooks/` 단일 디렉토리로 통합하고, dead code인 `hook.rs`를 `hooks.rs`에 `Trigger` 서브커맨드로 병합한다.

**Architecture:** `.gido/hooks/`를 모든 훅의 단일 관리 위치로 지정. Git hook 스크립트 원본을 `.gido/hooks/git/`에 두고 `.git/hooks/`에는 symlink만 유지. `scheduler.rs`의 `install_git_hooks()`도 symlink 방식으로 교체. dead code `hook.rs`(mod.rs 미등록, cli.rs 미노출)의 라이프사이클 로직을 `hooks.rs`에 `Trigger` 서브커맨드로 흡수.

**Tech Stack:** Rust (clap, serde, tokio), Shell scripts, Symlinks

**Design Doc:** `docs/plans/2026-02-14-hooks-unification-design.md`

---

## 현재 상태 요약 (탐색 결과 기반)

| # | 위치 | 상태 | 조치 |
|---|------|------|------|
| 1 | `.git/hooks/pre-commit` | 실제 파일 (15줄, quality gate + gido-sync 호출) | symlink로 교체 |
| 2 | `.git/hooks/pre-push` | 실제 파일 (11줄, quality gate) | symlink로 교체 |
| 3 | `.git/hooks/pre-commit-gido-sync` | symlink → `.gido/plugins/gido/.githook/pre-commit` | 삭제 (pre-commit.sh에 통합) |
| 4 | `.gido/plugins/gido/.githook/pre-commit` | skills sync 스크립트 (15줄) | 삭제 (pre-commit.sh에 통합) |
| 5 | `.gido/plugins/gido/build-skills.sh` | commands→skills 빌드 스크립트 | `.gido/hooks/scripts/`로 복사 |
| 6 | `.gido/plugins/gido/install-hooks.sh` | 레거시 설치 스크립트 (41줄) | 새 구조 반영 |
| 7 | `.gido/plugins/gido/hooks/hooks.json` | Claude Code 훅 설정 (비활성화, 빈 배열) | 삭제 |
| 8 | `.gido/plugins/gido/hooks/postinstall.sh` | 플러그인 설치용 | 유지 (변경 없음) |
| 9 | `.gido/hooks/` | **존재하지 않음** | 생성 |
| 10 | `GIDO/.gido/hooks/hooks.json` | `[]` (빈 배열, 2바이트) | 삭제 |
| 11 | `GIDO/.gido/muse/generated/hooks/post-build.json` | MUSE 생성 훅 1개 (비활성) | `.gido/hooks/muse/`로 이동 |
| 12 | `GIDO/src/commands/hook.rs` | **dead code** (mod.rs 미등록, cli.rs 미노출, 513줄) | hooks.rs에 흡수 후 삭제 |
| 13 | `GIDO/src/commands/hooks.rs` | 활성 CLI (list/register/run/remove, 302줄) | Trigger 서브커맨드 추가 |
| 14 | `GIDO/src/code_quality/scheduler.rs:389-458` | `GitHook` enum + `install_git_hooks()` — `.git/hooks/`에 직접 쓰기 | symlink 방식으로 교체 |
| 15 | `GIDO/src/hooks/` | 훅 런타임 엔진 (types, registry, runner, script) | 유지 (변경 없음) |
| 16 | `GIDO/src/muse/generators/hook.rs` | HookGenerator (에러 패턴→훅 생성) | 유지 (변경 없음) |
| 17 | `GIDO/web/src/hooks/` | React 커스텀 훅 | 유지 (다른 개념) |

---

### Task 1: `.gido/hooks/` 디렉토리 구조 생성

**Files:**
- Create: `.gido/hooks/git/.gitkeep`
- Create: `.gido/hooks/events/.gitkeep`
- Create: `.gido/hooks/muse/.gitkeep`

**Step 1: 디렉토리 생성**

```bash
mkdir -p .gido/hooks/git .gido/hooks/events .gido/hooks/muse
touch .gido/hooks/git/.gitkeep .gido/hooks/events/.gitkeep .gido/hooks/muse/.gitkeep
```

**Step 2: 확인**

Run: `ls .gido/hooks/`
Expected: `events/  git/  muse/`

**Step 3: Commit**

```bash
git add .gido/hooks/git/.gitkeep .gido/hooks/events/.gitkeep .gido/hooks/muse/.gitkeep
git commit -m "chore(hooks): create unified hooks directory structure under .gido/hooks/"
```

---

### Task 2: `build-skills.sh`를 `.gido/hooks/scripts/`로 복사

> Task 3의 pre-commit.sh가 이 스크립트를 참조하므로, 먼저 복사한다.

**Files:**
- Copy: `.gido/plugins/gido/build-skills.sh` → `.gido/hooks/scripts/build-skills.sh`

**Step 1: 복사**

```bash
mkdir -p .gido/hooks/scripts
cp .gido/plugins/gido/build-skills.sh .gido/hooks/scripts/build-skills.sh
chmod +x .gido/hooks/scripts/build-skills.sh
```

**Step 2: 확인**

Run: `ls -la .gido/hooks/scripts/build-skills.sh`
Expected: 실행 가능한 파일

**Step 3: Commit**

```bash
git add .gido/hooks/scripts/build-skills.sh
git commit -m "chore(hooks): copy build-skills.sh to .gido/hooks/scripts/"
```

---

### Task 3: Git hook 스크립트를 `.gido/hooks/git/`에 생성하고 symlink 교체

**Files:**
- Create: `.gido/hooks/git/pre-commit.sh`
- Create: `.gido/hooks/git/pre-push.sh`
- Replace: `.git/hooks/pre-commit` → symlink
- Replace: `.git/hooks/pre-push` → symlink
- Delete: `.git/hooks/pre-commit-gido-sync`

**Step 1: pre-commit.sh 생성**

현재 `.git/hooks/pre-commit` (quality gate + gido-sync 호출)과 `.gido/plugins/gido/.githook/pre-commit` (skills sync)을 통합한 단일 스크립트.

`.gido/hooks/git/pre-commit.sh`:
```bash
#!/bin/sh
# GIDO Pre-Commit Hook - Quality gate + skills sync
# Source: .gido/hooks/git/pre-commit.sh
# Linked from: .git/hooks/pre-commit

# 1. Quality gate (secrets check)
gido check gate check --max-critical 0 --continue-on-fail || {
    echo "⚠️  Critical issues found (secrets, etc.)"
    echo "Run 'gido check gate check' for details"
    exit 1
}

# 2. Skills sync (commands/ → skills/)
GIDO_ROOT="$(git rev-parse --show-toplevel)"
SYNC_SCRIPT="$GIDO_ROOT/.gido/hooks/scripts/build-skills.sh"

if git diff --cached --name-only | grep -q "^\.gido/plugins/gido/commands/"; then
    if [ -x "$SYNC_SCRIPT" ]; then
        echo "🔄 Commands changed, syncing to skills/..."
        cd "$GIDO_ROOT/.gido/plugins/gido" && "$SYNC_SCRIPT"
        git add skills/
        echo "✅ Skills synced and added to commit"
    fi
fi
```

**Step 2: pre-push.sh 생성**

`.gido/hooks/git/pre-push.sh`:
```bash
#!/bin/sh
# GIDO Pre-Push Hook - Full quality gate
# Source: .gido/hooks/git/pre-push.sh

echo "Running quality gate before push..."
gido check gate check --continue-on-fail

# Note: do not block push here.
# The quality gate still prints a full report and should be enforced in CI.
echo "✓ Quality gate completed"
```

**Step 3: 실행 권한 부여**

```bash
chmod +x .gido/hooks/git/pre-commit.sh .gido/hooks/git/pre-push.sh
```

**Step 4: `.git/hooks/` symlink 교체**

```bash
rm -f .git/hooks/pre-commit .git/hooks/pre-push .git/hooks/pre-commit-gido-sync
ln -s ../../.gido/hooks/git/pre-commit.sh .git/hooks/pre-commit
ln -s ../../.gido/hooks/git/pre-push.sh .git/hooks/pre-push
```

**Step 5: 동작 확인**

Run: `ls -la .git/hooks/pre-commit .git/hooks/pre-push`
Expected: 두 파일 모두 `→ ../../.gido/hooks/git/` 형태의 symlink

Run: `test -L .git/hooks/pre-commit && echo "SYMLINK" || echo "NOT SYMLINK"`
Expected: `SYMLINK`

Run: `test -f .git/hooks/pre-commit-gido-sync && echo "EXISTS" || echo "REMOVED"`
Expected: `REMOVED`

**Step 6: Commit**

```bash
git add .gido/hooks/git/pre-commit.sh .gido/hooks/git/pre-push.sh
git commit -m "refactor(hooks): move git hooks to .gido/hooks/git/ with symlinks"
```

---

### Task 4: `.gido/plugins/gido/.githook/` 제거

> 로직은 이미 Task 3의 pre-commit.sh에 통합됨.

**Files:**
- Delete: `.gido/plugins/gido/.githook/` (디렉토리 전체)

**Step 1: 삭제**

```bash
rm -rf .gido/plugins/gido/.githook
```

**Step 2: 확인**

Run: `test -d .gido/plugins/gido/.githook && echo "EXISTS" || echo "REMOVED"`
Expected: `REMOVED`

**Step 3: Commit**

```bash
git rm -r .gido/plugins/gido/.githook/
git commit -m "refactor(hooks): remove .githook/ (merged into .gido/hooks/git/pre-commit.sh)"
```

---

### Task 5: `install-hooks.sh`를 새 구조에 맞게 업데이트

**Files:**
- Modify: `.gido/plugins/gido/install-hooks.sh`

**Step 1: 새 경로로 전체 교체**

`.gido/plugins/gido/install-hooks.sh`:
```bash
#!/bin/bash
# Install Git hooks - creates symlinks from .git/hooks/ to .gido/hooks/git/
set -e

GIT_ROOT="$(git rev-parse --show-toplevel)"
HOOKS_SRC="$GIT_ROOT/.gido/hooks/git"
HOOKS_DST="$GIT_ROOT/.git/hooks"

echo "📦 Installing GIDO Git hooks..."

# pre-commit
if [ -f "$HOOKS_SRC/pre-commit.sh" ]; then
    ln -sf "$HOOKS_SRC/pre-commit.sh" "$HOOKS_DST/pre-commit"
    echo "  ✅ pre-commit → .gido/hooks/git/pre-commit.sh"
fi

# pre-push
if [ -f "$HOOKS_SRC/pre-push.sh" ]; then
    ln -sf "$HOOKS_SRC/pre-push.sh" "$HOOKS_DST/pre-push"
    echo "  ✅ pre-push → .gido/hooks/git/pre-push.sh"
fi

# Clean up legacy
rm -f "$HOOKS_DST/pre-commit-gido-sync"

echo ""
echo "🎉 Git hooks installed!"
echo "   All hooks managed in .gido/hooks/git/"
```

**Step 2: Commit**

```bash
git add .gido/plugins/gido/install-hooks.sh
git commit -m "refactor(hooks): update install-hooks.sh for unified .gido/hooks/git/ structure"
```

---

### Task 6: 중복 hooks.json 정리, config.json 생성, hooks.rs 파싱 로직 동시 업데이트

> **CRITICAL**: `hooks_json()` 반환값과 hooks.rs 파싱 로직을 **같은 커밋에서** 변경해야 한다.
> 분리하면 runtime parse failure 발생 (config.json은 nested object, hooks.rs는 `Vec<Hook>` 기대).
>
> hooks.json이 3곳에 존재: `.gido/plugins/gido/hooks/hooks.json`, `GIDO/.gido/hooks/hooks.json`, `.gido/hooks/hooks.json`(미존재).
>
> **round-trip 안전성**: `HooksConfig` 구조체가 config.json의 **모든 필드**를 모델링해야 한다.
> 빠진 필드가 있으면 `save_hooks()` 시 해당 섹션이 영구 삭제된다.

**Files:**
- Create: `.gido/hooks/config.json`
- Modify: `GIDO/src/gido_paths.rs:232-235` — `hooks_json()` 반환값 변경
- Modify: `GIDO/src/commands/hooks.rs` — config.json 파싱/직렬화 로직 업데이트
- Delete: `.gido/plugins/gido/hooks/hooks.json`
- Delete: `GIDO/.gido/hooks/hooks.json`

**Step 1: 통합 config.json 생성**

`.gido/hooks/config.json`:
```json
{
  "$schema": "https://gido.dev/schemas/hooks-config.json",
  "version": "1.0.0",
  "hooks": {
    "git": {
      "pre-commit": { "script": "git/pre-commit.sh", "enabled": true },
      "pre-push": { "script": "git/pre-push.sh", "enabled": true }
    },
    "events": [],
    "muse": {
      "auto_generate": true,
      "directory": "muse/"
    }
  }
}
```

**Step 2: 기존 hooks.json 삭제**

```bash
rm -f .gido/plugins/gido/hooks/hooks.json
rm -f GIDO/.gido/hooks/hooks.json
```

**Step 3: gido_paths.rs 업데이트**

`GIDO/src/gido_paths.rs:232-235` — 변경:

현재:
```rust
pub fn hooks_json() -> PathBuf {
    hooks_dir().join("hooks.json")
}
```

변경:
```rust
/// Hooks config JSON: `.gido/hooks/config.json`
pub fn hooks_json() -> PathBuf {
    hooks_dir().join("config.json")
}
```

**Step 4: hooks.rs에 HooksConfig 구조체 추가 (round-trip safe)**

hooks.rs 상단에 `use serde::{Deserialize, Serialize};` 추가 후:

```rust
/// config.json 전체 구조 — 모든 필드를 모델링하여 round-trip 안전성 보장
#[derive(Deserialize, Serialize, Debug, Default)]
struct HooksConfig {
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    schema: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    #[serde(default)]
    hooks: HooksConfigInner,
}

#[derive(Deserialize, Serialize, Debug, Default)]
struct HooksConfigInner {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    git: Option<serde_json::Value>,
    #[serde(default)]
    events: Vec<Hook>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    muse: Option<serde_json::Value>,
}
```

> `git`과 `muse`는 hooks.rs에서 조작하지 않으므로 `serde_json::Value`로 유지.
> 이렇게 하면 read→modify events→write 시 git/muse 섹션이 보존된다.

**Step 5: hooks.rs의 `list_hooks()` 파싱 변경**

현재:
```rust
let hooks: Vec<Hook> = serde_json::from_str(&content)
    .map_err(|e| format!("hooks.json 파싱 실패: {}", e))?;
```

변경:
```rust
let config: HooksConfig = serde_json::from_str(&content)
    .map_err(|e| format!("config.json 파싱 실패: {}", e))?;
let hooks = config.hooks.events;
```

**Step 6: `register_hook()` 파싱 변경**

현재:
```rust
let mut hooks: Vec<Hook> = if hooks_json.exists() {
    let content = fs::read_to_string(&hooks_json)...;
    serde_json::from_str(&content).unwrap_or_default()
} else {
    vec![]
};
// ...
hooks.push(hook.clone());
save_hooks(&hooks)?;
```

변경:
```rust
let mut config: HooksConfig = if hooks_json.exists() {
    let content = fs::read_to_string(&hooks_json)
        .map_err(|e| format!("config.json 읽기 실패: {}", e))?;
    serde_json::from_str(&content).unwrap_or_default()
} else {
    HooksConfig::default()
};
// ...
config.hooks.events.push(hook.clone());
save_hooks_config(&config)?;
```

**Step 7: `remove_hook()` 파싱 변경**

현재:
```rust
let mut hooks: Vec<Hook> = serde_json::from_str(...)...;
let original_len = hooks.len();
hooks.retain(|h| h.id != id);
if hooks.len() == original_len { ... }
save_hooks(&hooks)?;
```

변경:
```rust
let content = fs::read_to_string(&hooks_json)...;
let mut config: HooksConfig = serde_json::from_str(&content)...;
let original_len = config.hooks.events.len();
config.hooks.events.retain(|h| h.id != id);
if config.hooks.events.len() == original_len { ... }
save_hooks_config(&config)?;
```

**Step 8: `run_hook()` 파싱 변경**

현재:
```rust
let hooks: Vec<Hook> = serde_json::from_str(...)...;
```

변경:
```rust
let config: HooksConfig = serde_json::from_str(...)...;
let hooks = config.hooks.events;
```

**Step 9: `save_hooks()` → `save_hooks_config()` 변경**

현재:
```rust
fn save_hooks(hooks: &[Hook]) -> Result<(), String> {
    let hooks_json = gido_paths::hooks_json();
    if let Some(parent) = hooks_json.parent() {
        fs::create_dir_all(parent)...;
    }
    let content = serde_json::to_string_pretty(hooks)...;
    fs::write(&hooks_json, content)...;
    Ok(())
}
```

변경:
```rust
fn save_hooks_config(config: &HooksConfig) -> Result<(), String> {
    let config_path = gido_paths::hooks_json();
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("훅 디렉토리 생성 실패: {}", e))?;
    }
    let content = serde_json::to_string_pretty(config)
        .map_err(|e| format!("훅 직렬화 실패: {}", e))?;
    fs::write(&config_path, content)
        .map_err(|e| format!("config.json 쓰기 실패: {}", e))?;
    Ok(())
}
```

**Step 10: 빌드 확인**

Run: `cd GIDO && cargo build 2>&1 | tail -5`
Expected: 빌드 성공

**Step 11: 런타임 확인**

Run: `cd GIDO && cargo run -- hooks list 2>&1 | head -5`
Expected: 정상 출력 (빈 목록)

**Step 12: Commit**

```bash
git add .gido/hooks/config.json GIDO/src/gido_paths.rs GIDO/src/commands/hooks.rs
git rm -f .gido/plugins/gido/hooks/hooks.json
git commit -m "refactor(hooks): replace hooks.json with config.json and update parsing logic"
```

---

### Task 7: MUSE hooks 디렉토리 통합

**Files:**
- Move: `GIDO/.gido/muse/generated/hooks/post-build.json` → `.gido/hooks/muse/post-build.json`
- Delete: `GIDO/.gido/muse/generated/hooks/` (디렉토리)

**Step 1: MUSE 생성 훅 이동**

```bash
cp GIDO/.gido/muse/generated/hooks/post-build.json .gido/hooks/muse/post-build.json
```

**Step 2: 원본 디렉토리 제거**

```bash
rm -rf GIDO/.gido/muse/generated/hooks
```

**Step 3: gido_paths.rs에 muse hooks 경로 추가**

`GIDO/src/gido_paths.rs` — `hooks_logs_dir()` 아래에 추가:

```rust
/// MUSE hooks directory: `.gido/hooks/muse/`
pub fn hooks_muse_dir() -> PathBuf {
    hooks_dir().join("muse")
}
```

**Step 4: 확인**

Run: `ls .gido/hooks/muse/`
Expected: `post-build.json`

Run: `test -d GIDO/.gido/muse/generated/hooks && echo "EXISTS" || echo "REMOVED"`
Expected: `REMOVED`

**Step 5: Commit**

```bash
git add .gido/hooks/muse/post-build.json GIDO/src/gido_paths.rs
git commit -m "refactor(hooks): consolidate MUSE hooks into .gido/hooks/muse/"
```

---

### Task 8: `hook.rs` 라이프사이클 로직을 `hooks.rs`에 `Trigger` 서브커맨드로 병합

> **현재 상태**: `hook.rs`는 dead code — `GIDO/src/commands/mod.rs`에 `pub mod hook;`이 없고,
> `cli.rs`에도 `Hook` 서브커맨드가 없다. 513줄의 유용한 로직(세션 감지, 환경파일 보호 등)을
> `hooks.rs`에 흡수하고 `Trigger` 서브커맨드로 노출한다.

**Files:**
- Modify: `GIDO/src/commands/hooks.rs` — `HooksAction::Trigger` 추가, hook.rs 로직 흡수
- Modify: `GIDO/src/cli.rs:507-550` — Hooks long_about에 trigger 설명 추가
- Delete: `GIDO/src/commands/hook.rs`

**Step 1: hook.rs에서 hooks.rs로 타입/함수 이동**

hooks.rs 상단에 다음 use 추가:
```rust
use serde::{Deserialize, Serialize};
use std::io::{self, Read as IoRead};
use std::path::Path;
use std::env;
use crate::utils::{TaskSize, LanguageTier, classify_task_by_lines, get_pdca_level, get_language_tier};
```

hook.rs에서 그대로 복사할 항목:
- `HookInput`, `ToolInput` structs (Deserialize)
- `HookOutput`, `HookSpecificOutput` structs + impl (Serialize)
- `read_stdin_json()` → 이름을 `trigger_read_stdin()`으로 변경
- `detect_project_level()`, `detect_pdca_phase()`, `has_specs()`, `get_spec_list()`
- `handle_session_start()`, `handle_post_write()`, `handle_pre_tool()`, `handle_stop()`
- `is_source_file()`, `is_env_file()`
- 모든 `#[cfg(test)]` 테스트

> hooks.rs의 기존 `Hook` import (`use gido::hooks::Hook`)와 이름 충돌하지 않는다.
> hook.rs의 `HookInput/HookOutput`은 Claude Code JSON I/O용이고,
> hooks.rs의 `Hook`은 이벤트 훅 등록용이다.

> **주의 — handle_stop() 레거시 명령어**: hook.rs의 `handle_stop()` 함수 내에 `gido gap <spec-name>`
> 등 레거시 명령어가 사용자에게 표시된다. 복사 시 새 명령 체계로 변경:
> - `gido gap` → `gido analyze gap`
> - `gido status` → `gido project status`
> - `gido spec validate` → `gido check spec`

> **주의 — serde import**: Task 6에서 이미 `use serde::{Deserialize, Serialize};`를 추가했으므로,
> 여기서 중복 import하지 않도록 확인.

**Step 2: HooksAction에 Trigger variant 추가**

```rust
    /// 이벤트 트리거 (라이프사이클 훅 실행)
    Trigger {
        /// 이벤트 이름 (session-start, post-write, pre-tool, stop)
        event: String,
    },
```

**Step 3: handle_hooks에 Trigger 매칭 추가**

```rust
        HooksAction::Trigger { event } => {
            let input = trigger_read_stdin();
            let output = match event.as_str() {
                "session-start" => handle_session_start(),
                "post-write" => handle_post_write(&input),
                "pre-tool" => handle_pre_tool(&input),
                "stop" => handle_stop(),
                _ => return Err(format!(
                    "알 수 없는 이벤트: {}. 사용 가능: session-start, post-write, pre-tool, stop", event
                )),
            };

            let json = serde_json::to_string(&output)
                .map_err(|e| format!("JSON 직렬화 실패: {}", e))?;
            println!("{}", json);

            if output.decision.as_deref() == Some("block") {
                std::process::exit(2);
            }
            Ok(())
        }
```

**Step 4: cli.rs long_about 업데이트**

`GIDO/src/cli.rs` — Hooks 섹션의 long_about 끝에 trigger 추가:

```
  gido hooks trigger <event>           이벤트 트리거 (session-start, post-write, pre-tool, stop)
```

**Step 5: hook.rs 삭제**

```bash
rm GIDO/src/commands/hook.rs
```

> `mod.rs`에 `pub mod hook;`이 없으므로 삭제만 하면 된다. 빌드에 영향 없음.

**Step 6: 빌드 확인**

Run: `cd GIDO && cargo build 2>&1 | tail -5`
Expected: 빌드 성공

**Step 7: 테스트 확인**

Run: `cd GIDO && cargo test hooks 2>&1 | tail -15`
Expected: hook.rs에서 옮긴 테스트들 포함 전체 통과

**Step 8: Commit**

```bash
git add GIDO/src/commands/hooks.rs GIDO/src/cli.rs
git rm GIDO/src/commands/hook.rs
git commit -m "refactor(hooks): absorb hook.rs lifecycle logic into hooks.rs trigger subcommand"
```

---

### Task 9: `scheduler.rs`의 `install_git_hooks()`를 symlink 방식으로 교체

> **발견된 충돌**: `GIDO/src/code_quality/scheduler.rs:431-458`의 `install_git_hooks()`는
> `.git/hooks/`에 스크립트를 **직접 쓴다** (`fs::write`). 이는 Task 3에서 만든 symlink를
> 덮어쓸 수 있다. symlink를 존중하는 방식으로 교체한다.
>
> **Public API 변경**: `script_content()`는 `lib.rs`에서 `pub use`된 `GitHook`의 `pub` 메서드.
> 제거하면 semver breaking change. 이 프로젝트는 내부 도구이므로 실질적 위험은 낮지만,
> `GIDO/src/lib.rs`에서 `GitHook` export를 확인하고, 외부 소비자가 없음을 전제로 진행.

**Files:**
- Modify: `GIDO/src/code_quality/scheduler.rs:404-458` — `script_content()` 제거, symlink 방식으로 교체

**Step 1: `GitHook` impl 교체**

`GIDO/src/code_quality/scheduler.rs` — `script_content()` 메서드 제거, `source_path()` 추가:

현재 (삭제):
```rust
pub fn script_content(&self) -> &'static str { ... }
```

변경:
```rust
    /// Get the source script path in .gido/hooks/git/
    pub fn source_path(&self) -> PathBuf {
        crate::gido_paths::hooks_dir()
            .join("git")
            .join(format!("{}.sh", self.filename()))
    }
```

**Step 2: `install_git_hooks()` 교체**

현재 (`fs::write` 방식):
```rust
pub fn install_git_hooks(hooks: &[GitHook]) -> Result<()> {
    let git_dir = find_git_dir()?;
    for hook in hooks {
        let hook_file = git_dir.join("hooks").join(hook.filename());
        let content = hook.script_content();
        std::fs::write(&hook_file, content)...
```

변경 (symlink 방식):
```rust
pub fn install_git_hooks(hooks: &[GitHook]) -> Result<()> {
    let git_dir = find_git_dir()?;

    for hook in hooks {
        let src = hook.source_path();
        let dst = git_dir.join("hooks").join(hook.filename());

        if !src.exists() {
            println!("⚠️  {} 스크립트 없음: {}", hook.filename(), src.display());
            continue;
        }

        // Remove existing file/symlink
        if dst.exists() || dst.is_symlink() {
            std::fs::remove_file(&dst)
                .map_err(|e| SchedulerError::Io(format!("{} 제거 실패: {}", hook.filename(), e)))?;
        }

        // Create symlink
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&src, &dst)
                .map_err(|e| SchedulerError::Io(format!("symlink 생성 실패: {}", e)))?;
        }

        #[cfg(windows)]
        {
            std::os::windows::fs::symlink_file(&src, &dst)
                .map_err(|e| SchedulerError::Io(format!("symlink 생성 실패: {}", e)))?;
        }

        println!("Git 훅 설치됨: {} → {}", hook.filename(), src.display());
    }

    Ok(())
}
```

**Step 3: `script_content()` 참조 확인**

Run: `grep -rn "script_content" GIDO/src/ --include="*.rs"`
Expected: `scheduler.rs` 내부와 테스트에서만 참조

**Step 4: 테스트 업데이트**

`GIDO/src/code_quality/scheduler.rs` — `test_git_hook_script_content` 테스트를 `test_git_hook_source_path`로 교체:

현재 (삭제):
```rust
#[test]
fn test_git_hook_script_content() {
    let pre_commit = GitHook::PreCommit.script_content();
    assert!(pre_commit.contains("gido check gate check"));
    ...
}
```

변경:
```rust
#[test]
fn test_git_hook_source_path() {
    let pre_commit = GitHook::PreCommit.source_path();
    assert!(pre_commit.ends_with("git/pre-commit.sh"));

    let pre_push = GitHook::PrePush.source_path();
    assert!(pre_push.ends_with("git/pre-push.sh"));
}
```

**Step 5: 빌드 + 테스트**

Run: `cd GIDO && cargo build 2>&1 | tail -5`
Expected: 빌드 성공

Run: `cd GIDO && cargo test git_hook 2>&1 | tail -10`
Expected: 테스트 통과

**Step 6: Commit**

```bash
git add GIDO/src/code_quality/scheduler.rs
git commit -m "refactor(hooks): change install_git_hooks() from fs::write to symlink"
```

---

### Task 10: init.rs에 git hook symlink 설정 추가

**Files:**
- Modify: `GIDO/src/commands/init.rs:434-498` — `setup_unified_skill_links()` 함수

**Step 1: Git hook 설치 로직 추가**

`setup_unified_skill_links()` 함수 마지막(return Ok(()) 전)에 추가:

```rust
    // Git hooks symlink 설정
    let git_hooks_src = target_dir.join(".gido").join("hooks").join("git");
    let git_hooks_dst = target_dir.join(".git").join("hooks");

    if git_hooks_src.exists() && git_hooks_dst.exists() {
        if let Ok(entries) = fs::read_dir(&git_hooks_src) {
            for entry in entries.filter_map(|e| e.ok()) {
                let src = entry.path();
                if src.extension().map_or(false, |e| e == "sh") {
                    let hook_name = src.file_stem().unwrap().to_string_lossy().to_string();
                    let dst = git_hooks_dst.join(&hook_name);

                    // 기존 파일/symlink 제거
                    if dst.exists() || dst.is_symlink() {
                        let _ = fs::remove_file(&dst);
                    }

                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::symlink;
                        if symlink(&src, &dst).is_ok() {
                            println!("  {} {} → {}", "✓".green(), hook_name, src.display());
                        }
                    }

                    #[cfg(windows)]
                    {
                        use std::os::windows::fs::symlink_file;
                        if symlink_file(&src, &dst).is_ok() {
                            println!("  {} {} → {}", "✓".green(), hook_name, src.display());
                        }
                    }
                }
            }

            // 레거시 정리
            let legacy = git_hooks_dst.join("pre-commit-gido-sync");
            if legacy.exists() || legacy.is_symlink() {
                let _ = fs::remove_file(&legacy);
            }
        }
    }
```

**Step 2: 빌드 확인**

Run: `cd GIDO && cargo build 2>&1 | tail -5`
Expected: 빌드 성공

**Step 3: Commit**

```bash
git add GIDO/src/commands/init.rs
git commit -m "feat(hooks): add git hook symlink setup to gido init"
```

---

### Task 11: 문서 내 레거시 참조 업데이트

**Files:**
- Modify: `docs/plans/2026-02-06-hook-system-and-indexing.md` (참조 업데이트)
- Check: `docs/plans/GIDO_MUSE_Master_Plan.md` (존재 시 업데이트)

**Step 1: 레거시 참조 검색**

```bash
grep -rn "gido hook " docs/ --include="*.md" | grep -v "hooks-unification"
grep -rn "\.githook" docs/ --include="*.md" | grep -v "hooks-unification"
grep -rn "muse/hooks" docs/ --include="*.md" | grep -v "hooks-unification"
```

**Step 2: 참조 변경 매핑**

| 현재 참조 | 변경 |
|-----------|------|
| `gido hook session-start` | `gido hooks trigger session-start` |
| `gido hook post-write` | `gido hooks trigger post-write` |
| `gido hook pre-tool` | `gido hooks trigger pre-tool` |
| `gido hook stop` | `gido hooks trigger stop` |
| `.gido/plugins/gido/.githook/` | `.gido/hooks/git/` |
| `.gido/muse/hooks/` | `.gido/hooks/muse/` |
| `hooks.json` (hooks config context) | `config.json` |

**Step 3: Commit**

```bash
git add docs/
git commit -m "docs(hooks): update legacy hook references to unified structure"
```

---

### Task 12: 검증 및 최종 확인

**Step 1: 디렉토리 구조 확인**

Run: `find .gido/hooks/ -type f | sort`
Expected:
```
.gido/hooks/config.json
.gido/hooks/events/.gitkeep
.gido/hooks/git/pre-commit.sh
.gido/hooks/git/pre-push.sh
.gido/hooks/muse/post-build.json
.gido/hooks/scripts/build-skills.sh
```

**Step 2: 삭제 확인**

Run: `test -d .gido/plugins/gido/.githook && echo "FAIL" || echo "OK"`
Run: `test -f .gido/plugins/gido/hooks/hooks.json && echo "FAIL" || echo "OK"`
Run: `test -f GIDO/.gido/hooks/hooks.json && echo "FAIL" || echo "OK"`
Run: `test -f GIDO/src/commands/hook.rs && echo "FAIL" || echo "OK"`
Expected: 모두 `OK`

**Step 3: 유지 확인**

Run: `test -f .gido/plugins/gido/hooks/postinstall.sh && echo "OK" || echo "FAIL"`
Run: `test -f .gido/plugins/gido/build-skills.sh && echo "OK" || echo "FAIL"`
Expected: 모두 `OK` (원본 유지)

**Step 4: symlink 확인**

Run: `ls -la .git/hooks/pre-commit .git/hooks/pre-push`
Expected: `→ ../../.gido/hooks/git/pre-commit.sh` 및 `pre-push.sh`

**Step 5: CLI 확인**

Run: `cd GIDO && cargo run -- hooks list 2>&1 | head -5`
Expected: 정상 출력

Run: `cd GIDO && cargo run -- hooks trigger session-start < /dev/null 2>&1 | head -5`
Expected: JSON 출력 (세션 시작 응답)

**Step 6: 전체 빌드 + 테스트**

Run: `cd GIDO && cargo build && cargo test 2>&1 | tail -15`
Expected: 빌드 성공, 전체 테스트 통과

**Step 7: Git hook 동작 확인**

Run: `echo "test" >> /tmp/test.txt && git status`
Expected: pre-commit hook이 symlink를 통해 정상 참조 가능한 상태

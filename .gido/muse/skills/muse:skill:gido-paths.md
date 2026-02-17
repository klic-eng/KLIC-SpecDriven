---
name: gido-paths
description: gido_paths.rs 모듈을 통한 경로 접근 패턴
confidence: 98
patterns: 2
occurrences: 627
domain: module_organization
source: instinct_003
created_at: 2026-02-14
---

# GIDO Paths Skill

## When to Use

- .gido/ 디렉토리 내 파일에 접근할 때
- 새로운 .gido 하위 경로를 추가할 때
- 경로 관련 함수를 사용할 때

## Patterns

### Pattern 1: Always Use gido_paths Module (98%, 627 occurrences)

```rust
// CORRECT
use crate::gido_paths;
let specs_dir = gido_paths::specs_dir();
let hooks_config = gido_paths::hooks_json();
let muse_dir = gido_paths::hooks_muse_dir();

// WRONG - never hardcode
let specs_dir = PathBuf::from(".gido/specs");
```

### Pattern 2: Adding New Paths

```rust
// In gido_paths.rs
pub fn hooks_muse_dir() -> PathBuf {
    hooks_dir().join("muse")
}
```

## Rules

- **CRITICAL**: `.gido/` 경로를 하드코딩하지 않는다
- **예외**: init.rs, utils.rs, installers/ (초기화 코드)

## Related

- instinct_003: crate_reexport
- CLAUDE.md: .gido 디렉토리 경로 접근 섹션

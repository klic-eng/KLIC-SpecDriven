# Error Knowledge Base + Real-time Support Design

**Date**: 2026-02-23
**Status**: Approved
**Inspired by**: [Reflexion](https://github.com/JakeB-5/reflexion) Error KB + In-session Real-time Assistance

## Overview

GIDO MUSE에 에러 지식 베이스(Error KB)와 Claude Code 세션 내 실시간 지원 기능을 추가합니다.
Reflexion의 핵심 아이디어를 GIDO의 MUSE 아키텍처에 통합하는 방식입니다.

## Design Decisions

| 결정 | 선택 | 대안 | 사유 |
|------|------|------|------|
| 아키텍처 | MUSE 확장형 | 독립 데몬, 하이브리드 | 기존 인프라 재사용, 의존성 최소 |
| 에러 수집 범위 | Claude Code 세션 통합 | GIDO CLI만, 범용 빌드 | Reflexion과 동등한 기능 |
| 응답 방식 | Hook stdout 주입 | CLI 수동 조회 | 자동 실시간 지원 |
| 검색 엔진 | BM25 전용 | 로컬 임베딩, QMD 벡터 | 추가 의존성 없음, 빠름 |

## Data Model

### ErrorEntry (에러 이력)

```rust
pub struct ErrorEntry {
    pub id: String,                    // "err_<ulid>"
    pub timestamp: DateTime<Utc>,
    pub tool_name: String,             // "Bash", "Edit", "Write" etc.
    pub error_type: String,            // "compile", "runtime", "test", "lint"
    pub error_message: String,         // Original error message
    pub file_path: Option<String>,     // Related file path
    pub context: Option<String>,       // Surrounding code/command
    pub resolved: bool,                // Resolution status
    pub resolution: Option<String>,    // How it was resolved
    pub tags: Vec<String>,             // ["rust", "cargo", "E0308"]
}
```

Storage: `.gido/muse/errordb.jsonl` (append-only JSONL)

### ErrorSolution (검증된 해결책)

```rust
pub struct ErrorSolution {
    pub id: String,
    pub error_pattern: String,         // Regex or keyword pattern
    pub solution: String,              // Solution text
    pub confidence: f64,               // Success rate based
    pub apply_count: usize,            // Times applied
    pub success_count: usize,          // Times succeeded
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

Storage: `.gido/muse/error_solutions.jsonl`

## CLI Interface

```bash
gido muse errordb track       # Hook에서 에러 기록
gido muse errordb suggest     # 유사 에러 해결책 조회 (stdout)
gido muse errordb resolve     # 에러 해결 기록
gido muse errordb analyze     # 패턴 분석 → ErrorSolution 생성
gido muse errordb stats       # 에러 통계
gido muse errordb search      # 대화형 KB 검색
```

### track (에러 수집)

```bash
gido muse errordb track \
  --tool "Bash" \
  --type auto \
  --message "error[E0308]: mismatched types" \
  --file "src/main.rs" \
  --context "let x: u32 = \"hello\";"
```

`--type auto`: 에러 메시지 분석으로 자동 분류:
- `error[E` → compile
- `thread 'main' panicked` → runtime
- `test result: FAILED` → test
- `warning:` → lint

### suggest (실시간 제안)

```bash
gido muse errordb suggest --query "E0308 mismatched types" --limit 3
```

stdout 출력 (Claude Code Hook에 주입):
```
[GIDO ErrorDB] 유사 에러 3건:
1. [95%] E0308 타입 불일치 → `as` 캐스팅 또는 From 트레잇 (12회 해결)
2. [87%] E0308 Option<T> vs T → unwrap_or() 또는 패턴 매칭 (8회 해결)
3. [72%] E0308 &str vs String → .to_string() 변환 (23회 해결)
```

## Claude Code Hook Integration

### PostToolUse (에러 수집)

```json
{
  "event": "PostToolUse",
  "matcher": { "tool_name": "Bash" },
  "script": "if [ $EXIT_CODE -ne 0 ]; then gido muse errordb track --tool \"$TOOL_NAME\" --type auto --message \"$STDERR\" --file \"$FILE_PATH\" 2>/dev/null; fi"
}
```

### PreToolUse (실시간 제안)

```json
{
  "event": "PreToolUse",
  "matcher": { "tool_name": "Bash" },
  "script": "gido muse errordb suggest --file \"$FILE_PATH\" --limit 2 2>/dev/null || true"
}
```

### Stop (배치 분석)

```json
{
  "event": "Stop",
  "script": "gido muse errordb analyze --auto 2>/dev/null &"
}
```

All hooks: Non-blocking, 5s timeout, fail-safe (2>/dev/null, || true).

## Search Engine

BM25 keyword-based search on ErrorSolution corpus:
1. Load error_solutions.jsonl
2. Tokenize query (error message + tags)
3. TF-IDF scoring
4. Return top-N by `confidence × BM25_score` weighted average

### Auto-Resolution Detection

- After `track`, if same file has no errors within 5 minutes → record previous tool call as resolution
- Manual `resolve` also supported
- Solutions promoted to ErrorSolution after 3+ successful resolutions

### Pattern Evolution (analyze)

- Cluster similar errors (Jaccard ≥ 0.3)
- 3+ same solution successes → promote to ErrorSolution
- Failed solutions → decrease confidence

## Architecture

```
┌─────────────────────────────────────────────┐
│              Claude Code Session             │
│                                              │
│  PostToolUse(fail) ─→ gido muse errordb track│
│  PreToolUse        ─→ gido muse errordb suggest│
│  Stop              ─→ gido muse errordb analyze│
└──────────────────────┬──────────────────────┘
                       │
┌──────────────────────▼──────────────────────┐
│              GIDO CLI (Rust)                 │
│                                              │
│  src/commands/muse/errordb.rs   ← NEW       │
│  src/muse/errordb/                           │
│    ├─ mod.rs                                 │
│    ├─ types.rs       (ErrorEntry, ErrorSolution)│
│    ├─ store.rs       (ErrorDbStore - JSONL)  │
│    ├─ search.rs      (BM25 search)           │
│    ├─ classifier.rs  (Error type classifier) │
│    └─ resolver.rs    (Auto-resolution)       │
│                                              │
│  Modified:                                   │
│    src/muse/mod.rs    → add errordb module   │
│    src/commands/muse/mod.rs → ErrorDb subcommand│
└─────────────────────────────────────────────┘
```

## Files Changed

| File | Type | Description |
|------|------|-------------|
| `src/muse/errordb/mod.rs` | NEW | Module re-exports |
| `src/muse/errordb/types.rs` | NEW | ErrorEntry, ErrorSolution structs |
| `src/muse/errordb/store.rs` | NEW | JSONL storage operations |
| `src/muse/errordb/search.rs` | NEW | BM25 search engine |
| `src/muse/errordb/classifier.rs` | NEW | Error type auto-classifier |
| `src/muse/errordb/resolver.rs` | NEW | Auto-resolution detection |
| `src/commands/muse/errordb.rs` | NEW | CLI command handlers |
| `src/muse/mod.rs` | MODIFY | Add `pub mod errordb;` |
| `src/commands/muse/mod.rs` | MODIFY | Add ErrorDb variant to MuseCommand |

## Dependencies

None added. Reuses existing: serde, chrono, regex, ulid (or uuid).

## Testing Strategy

- Unit tests for classifier (error type detection)
- Unit tests for BM25 search scoring
- Integration tests for track → suggest → resolve cycle
- CLI integration tests for errordb subcommands

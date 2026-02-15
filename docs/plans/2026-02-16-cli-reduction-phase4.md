# CLI Reduction Phase 4: 레거시 제거

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** LLM 호출 CLI 코드 제거, CLI는 파일 관리만 담당

**Architecture:** CLI → 파일 CRUD만, LLM 작업 → Skills로 완전 이관

**Tech Stack:** Rust, 기존 CLI 구조 유지

---

## Task 1: Remove `gido amen` Command

**Files:**
- Remove: `GIDO/src/commands/amen/` directory
- Modify: `GIDO/src/commands/mod.rs` (remove amen module)
- Modify: `GIDO/src/cli.rs` (remove Amen variant)

**Step 1: Remove amen directory**

```bash
rm -rf GIDO/src/commands/amen/
```

**Step 2: Remove amen module from mod.rs**

Remove:
```rust
pub mod amen;
```

**Step 3: Remove Amen variant from CLI**

In `cli.rs`, remove the Amen variant and its handler.

**Step 4: Commit**

```bash
git add -A
git commit -m "refactor(cli): remove amen command

Users should use /gido:code:create skill instead.

Phase 4 Task 1 of CLI reduction."
```

---

## Task 2: Remove `gido autofix` Command

**Files:**
- Remove: `GIDO/src/commands/autofix.rs`
- Modify: `GIDO/src/commands/mod.rs`
- Modify: `GIDO/src/cli.rs`

**Step 1: Remove autofix.rs**

```bash
rm GIDO/src/commands/autofix.rs
```

**Step 2: Remove from mod.rs and cli.rs**

**Step 3: Commit**

```bash
git add -A
git commit -m "refactor(cli): remove autofix command

Users should use /gido:code:fix skill instead.

Phase 4 Task 2 of CLI reduction."
```

---

## Task 3: Remove `gido loop` Command

**Files:**
- Remove: `GIDO/src/commands/loop.rs` (if exists)
- Modify: `GIDO/src/commands/mod.rs`
- Modify: `GIDO/src/cli.rs`

**Step 1: Find and remove loop command**

Check if loop.rs exists and remove it.

**Step 2: Commit**

```bash
git add -A
git commit -m "refactor(cli): remove loop command (unused)

Phase 4 Task 3 of CLI reduction."
```

---

## Task 4: Remove LLM-calling code from check commands

**Files:**
- Modify: `GIDO/src/commands/check.rs` (remove LLM logic, keep static checks)

**Goal:** Check commands should only do static validation. LLM-powered checks moved to Skills.

**Changes:**
- `check compliance` → Static AI law checks only (no LLM)
- `check quality` → Static code analysis only (no LLM)
- `check security` → Static security patterns only (no LLM)

**Step 1: Review check.rs for LLM calls**

Look for `llm::` imports and calls, remove them.

**Step 2: Keep static analysis, remove LLM parts**

**Step 3: Commit**

```bash
git add GIDO/src/commands/check.rs
git commit -m "refactor(cli): remove LLM calls from check commands

Static validation only. For AI-powered checks, use Skills.

Phase 4 Task 4 of CLI reduction."
```

---

## Task 5: Remove LLM-calling code from analyze commands

**Files:**
- Modify: `GIDO/src/commands/gap.rs`
- Modify: `GIDO/src/commands/impact/mod.rs`

**Goal:** Analyze commands should only do local analysis. LLM-powered analysis moved to Skills.

**Step 1: Review for LLM calls**

**Step 2: Keep local analysis, remove LLM parts**

**Step 3: Commit**

```bash
git add GIDO/src/commands/gap.rs GIDO/src/commands/impact/
git commit -m "refactor(cli): remove LLM calls from analyze commands

Local analysis only. For AI-powered analysis, use Skills.

Phase 4 Task 5 of CLI reduction."
```

---

## Task 6: Update CLI Help and Docs

**Files:**
- Modify: `GIDO/README.md` (if exists)
- Modify: `GIDO/DEPRECATION.md`
- Update main CLI help to reflect reduced command set

**Step 1: Update documentation**

**Step 2: Commit**

```bash
git add GIDO/
git commit -m "docs: update CLI docs for reduced command set

Phase 4 Task 6 of CLI reduction."
```

---

## Task 7: Final Verification

**Step 1: Build**

```bash
cd GIDO && cargo build --release
```

**Step 2: Run tests**

```bash
cd GIDO && cargo test
```

**Step 3: Verify CLI help**

```bash
cd GIDO && cargo run -- --help
```

Expected: Only 12 commands visible.

**Step 4: Update plan document**

---

## Summary

| Task | Action | Description |
|------|--------|-------------|
| 1. Remove amen | Delete | Use /gido:code:create |
| 2. Remove autofix | Delete | Use /gido:code:fix |
| 3. Remove loop | Delete | Unused |
| 4. Clean check.rs | Modify | Static checks only |
| 5. Clean analyze | Modify | Local analysis only |
| 6. Update docs | Modify | Reflect reduced CLI |
| 7. Verify | Test | Build, test, help |

## Final CLI Structure

```
gido
├── init                      # 프로젝트 초기화
│
├── spec                      # 스펙 파일 관리
│   ├── new <name>            # 템플릿 생성
│   ├── edit <name>           # 에디터 실행
│   ├── validate [name]       # 정적 검증
│   ├── list [--filter]       # 목록 조회
│   ├── delete <name>         # 삭제
│   └── export <name>         # 내보내기
│
├── analyze                   # 로컬 분석 (LLM 없음)
│   ├── reverse <path>        # 코드→스펙 추출
│   ├── mapping [spec]        # 스펙-코드 매핑
│   ├── sync [spec]           # 동기화 상태
│   └── diff <spec>           # 변경사항 비교
│
└── web                       # 웹 대시보드
    ├── start [--port]        # 서버 시작
    └── stop                  # 서버 중지
```

**총 12개 명령어** (40+개에서 축소 완료)

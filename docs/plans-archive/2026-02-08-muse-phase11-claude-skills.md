# MUSE Phase 11: Claude Code Skills Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Claude Code와 통합되는 스킬과 슬래시 명령어 구현

**Architecture:**
- Claude Code Skills: `/gido:muse` 스킬
- Slash Commands: 6개 서브커맨드
- Context Injection: 자동 컨텍스트 주입 시스템
- MCP Tools: Phase 9 서버 활용

**Tech Stack:**
- Rust (backend skill logic)
- Markdown (SKILL.md)
- JSON (settings.json)

**PREREQUISITE:** Phase 8 완료 권장 (6-Layer Context 시스템 필요)

**CAN START:** Phase 9, 10과 병렬 가능 (의존성 낮음)

---

## Task 1: Claude Code 스킬 파일 생성

**Files:**
- Create: `.claude/SKILLS/gido-muse/SKILL.md`
- Create: `.claude/SKILLS/gido-muse/examples/`

**Step 1: SKILL.md 메인 파일**

```markdown
---
description: GIDO MUSE - Spec-Driven Development Memory Assistant
name: gido:muse
version: 1.0.0
author: GIDO Project
tags: [muse, memory, patterns, instincts, tdd, rust]
---

# GIDO MUSE

GIDO 프로젝트의 학습된 패턴, 본능, 영구 기억을 검색하고 활용하는 스킬입니다.

## 사용 시기

- 프로젝트 패턴을 찾을 때
- 이전 에러 해결 방법을 찾을 때
- 코드 스타일을 확인할 때
- 학습된 본능을 활용할 때
- TDD 워크플로우를 따를 때

## 자동 컨텍스트

이 스킬이 활성화되면 자동으로 다음 컨텍스트가 주입됩니다:

1. **SOUL.md** - GIDO 어시스턴트 정체성
2. **MEMORY.md** - 영구 기억에서 관련 내용
3. **관련 패턴** - 현재 작업과 관련된 학습 패턴 (최대 5개)
4. **관련 본능** - 도메인별 학습된 본능

## 슬래시 명령어

### `/gido:muse`

MUSE 대시보드를 표시합니다.

**출력:**
- 총 관찰 수
- 감지된 패턴 수
- 학습된 본능 수
- 수락률
- 활성 도메인 목록

### `/gido:muse patterns [keyword]`

학습된 패턴을 검색합니다.

**인자:**
- `keyword` (선택): 필터링할 키워드

**예시:**
```
/gido:muse patterns
/gido:muse patterns TDD
/gido:muse patterns borrow checker
```

**출력:**
- 패턴 ID
- 패턴 내용
- 신뢰도
- 발생 횟수
- 도메인

### `/gido:muse instincts [domain]`

본능을 도메인별로 확인합니다.

**인자:**
- `domain` (선택): 필터링할 도메인

**도메인 목록:**
- `code-style` - 코드 스타일 패턴
- `testing` - 테스트 관련 패턴
- `git` - Git 워크플로우
- `debugging` - 디버깅 패턴
- `file-org` - 파일 구조
- `tooling` - 도구 사용
- `gido-rules` - GIDO 헌법 준수

**예시:**
```
/gido:muse instincts
/gido:muse instincts code-style
/gido:muse instincts testing
```

**출력:**
- 본능 ID
- 트리거 조건
- 액션
- 신뢰도
- 증거

### `/gido:muse memory [query]`

영구 기억을 검색합니다.

**인자:**
- `query` (선택): 검색어

**예시:**
```
/gido:muse memory
/gido:muse memory "Cargo 실행 위치"
/gido:muse memory "borrow checker"
```

**출력:**
- MEMORY.md 내용
- 검색어와 관련된 섹션

### `/gido:muse search <query> [mode]`

하이브리드 검색을 실행합니다.

**인자:**
- `query` (필수): 검색어
- `mode` (선택): 검색 모드
  - `keyword` (기본): BM25 키워드 검색
  - `semantic`: 벡터 시맨틱 검색
  - `hybrid`: 하이브리드 + 리랭킹 (최고 품질)

**예시:**
```
/gido:muse search "authentication logic"
/gido:muse search "에러 해결" hybrid
/gido:muse search "TDD 패턴" semantic
```

**출력:**
- 검색 결과 목록
- 관련도 점수
- 소스 레이어

### `/gido:muse evolve --domain <domain>`

도메인 본능을 진화시켜 스킬/규칙/훅 제안을 생성합니다.

**인자:**
- `--domain <domain>` (필수): 진화시킬 도메인

**예시:**
```
/gido:muse evolve --domain testing
/gido:muse evolve --domain code-style
```

**출력:**
- 진화 제안 (스킬/규칙/훅)
- 제안 ID
- 신뢰도

## GIDO 프로젝트 규칙

이 스킬은 다음 GIDO 규칙을 준수합니다:

### 헌법 준수 (Constitution)

- **K-TDD-001**: 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성
- **K-TDD-002**: 테스트 없이 머지하지 않음
- **K-SPEC-001**: requirements.md에 없는 기능은 구현하지 않음
- **K-SPEC-002**: EARS + RFC 2119 표기법 사용
- **K-SEC-001**: 시크릿 하드코딩 금지

### 프로젝트 구조

- **Cargo 실행 위치**: 모든 Cargo 명령은 `GIDO/` 디렉토리에서 실행
- **.gido 위치**: 프로젝트 루트 (`/mnt/d/DEV/KLIC-SpecDriven/.gido/`)
- **경로 접근**: `crate::gido_paths::*` 모듈 사용 (절대 경로 하드코딩 금지)

### 웹 명령어

```bash
# 개발 서버
cd GIDO/web && npm run dev

# 프로덕션 빌드
cd GIDO/web && npm run build

# 전체 빌드
cd GIDO/web && npm run build && cd .. && cargo build --release
```

## TDD 워크플로우

GIDO는 테스트 우선 개발을 엄격히 따릅니다:

1. **RED**: 실패하는 테스트 작성
2. **GREEN**: 테스트 통과하는 최소 코드 작성
3. **REFACTOR**: 코드 개선
4. **커밋**: 테스트 포함 커밋

## 예시 워크플로우

### 상황 1: TDD로 새 기능 구현

```
사용자: "TDD로 인증 함수를 만들어줘"

→ /gido:muse skill 활성화
→ SOUL.md 로드: "TDD 가이드" 페르소나
→ MEMORY.md 로드: "TDD 패턴" 검색
→ muse_patterns("TDD"): 관련 패턴 5개 발견
→ muse_instincts("testing"): TDD 본능 확인

→ Claude가 TDD 패턴에 따라 RED 테스트 작성
→ 사용자 확인 후 GREEN 구현
→ REFACTOR 후 커밋
```

### 상황 2: 에러 해결

```
사용자: "borrow checker 에러가 나"

→ /gido:muse search "borrow checker"
→ 관련 에러 패턴과 해결책 검색
→ muse_errors: "borrow" 관련 에러 학습 내역

→ Claude가 해결 패턴 제시
→ 수정 후 피드백 저장
```

### 상황 3: 코드 스타일 확인

```
사용자: "이 프로젝트의 함수 명명 규칙은?"

→ /gido:muse instincts code-style
→ 함수 명명 관련 본능 출력
→ snake_case, 명시적 이름 등 규칙 제시
```

## MCP 도구

이 스킬은 MCP 서버와 통합하여 다음 도구를 제공합니다:

| 도구 | 설명 |
|------|------|
| `muse_search` | BM25 키워드 검색 |
| `muse_vsearch` | 벡터 시맨틱 검색 |
| `muse_query` | 하이브리드 + 리랭킹 |
| `muse_get` | 문서/패턴/본능 조회 |
| `muse_instincts_list` | 모든 본능 목록 |
| `muse_memory_recall` | 컨텍스트 기억 조회 |
| `muse_patterns` | 패턴 목록 |
| `muse_suggest` | 대기 중 제안 |
| `muse_accept` | 제안 수락 |
| `muse_reject` | 제안 거부 |

## 설정

### Claude Code 설정

`~/.claude/settings.json` 또는 프로젝트 `.claude/settings.json`:

```json
{
  "mcpServers": {
    "gido-muse": {
      "command": "gido",
      "args": ["muse", "mcp"],
      "env": {
        "GIDO_MUSE_LOG": "false"
      }
    }
  },
  "skills": ["gido:muse"]
}
```

### 프로젝트별 스킬 추천

프로젝트 루트 `.claude/SKILLS.md`:

```markdown
## Recommended Skills

- **gido:muse** - GIDO 프로젝트의 학습된 패턴과 기억을 활용합니다.
```

## 버전

- **SKILL.md**: 1.0.0
- **MUSE**: Phase 11 구현
- **의존**: Phase 8 (6-Layer Context), Phase 9 (MCP Server)

---

## Changelog

### 1.0.0 (2026-02-08)
- 초기 스킬 릴리스
- 6개 슬래시 명령어
- 자동 컨텍스트 주입
- MCP 통합
```

**Step 2: 예제 파일 생성**

```markdown
# .claude/SKILLS/gido-muse/examples/patterns.md

# 패턴 검색 예시

## TDD 패턴 검색

```
/gido:muse patterns TDD
```

**예상 출력:**
```
=== MUSE Patterns: TDD ===

Found 5 patterns:

[P001] confidence: 0.95, count: 23
"Always write tests before implementation"
Domain: testing

[P002] confidence: 0.88, count: 15
"Test file must mirror src structure"
Domain: testing

[P003] confidence: 0.82, count: 12
"Use table-driven tests for multiple cases"
Domain: testing
...
```

## Borrow Checker 패턴

```
/gido:muse patterns borrow
```

**예상 출력:**
```
=== MUSE Patterns: borrow ===

Found 3 patterns:

[B001] confidence: 0.91, count: 8
"Use clone() when ownership is needed"
Domain: debugging

[B002] confidence: 0.75, count: 5
"Prefer &str over String for function parameters"
Domain: code-style
...
```
```

```markdown
# .claude/SKILLS/gido-muse/examples/instincts.md

# 본능 검색 예시

## Testing 도메인

```
/gido:muse instincts testing
```

**예상 출력:**
```
=== MUSE Instincts: testing ===

Found 7 instincts:

[inst_001] confidence: 0.92
Trigger: "when writing new functions"
Action: "Write test first, then implement"
Evidence: "Observed 23 instances of TDD pattern"

[inst_002] confidence: 0.85
Trigger: "when test coverage is below 80%"
Action: "Add additional test cases"
Evidence: "Coverage warning triggered 15 times"
...
```

## Code Style 도메인

```
/gido:muse instincts code-style
```

**예상 출력:**
```
=== MUSE Instincts: code-style ===

Found 5 instincts:

[inst_010] confidence: 0.88
Trigger: "when naming functions"
Action: "Use snake_case for function names"
Evidence: "Function naming pattern consistent"

[inst_011] confidence: 0.82
Trigger: "when struct has >5 fields"
Action: "Consider builder pattern"
Evidence: "Large refactored to builder 3 times"
...
```
```

**Step 3: 커밋**

```bash
git add .claude/SKILLS/gido-muse/
git commit -m "feat(muse): add Claude Code skill definition

- SKILL.md with full command reference
- Auto-context injection specification
- GIDO constitution rules
- TDD workflow documentation
- Examples for patterns and instincts"
```

---

## Task 2: Rust 스킬 로직 구현

**Files:**
- Create: `GIDO/src/muse/claude.rs`
- Update: `GIDO/src/muse/mod.rs`

**Step 1: claude.rs 생성**

```rust
// src/muse/claude.rs

use crate::muse::storage::Storage;
use crate::muse::patterns::PatternStore;
use crate::muse::instincts::InstinctStore;
use crate::muse::memory::MemorySystem;
use crate::muse::context::{ContextRetrieval, ContextQuery};
use anyhow::{Context, Result};
use serde_json::json;

/// MUSE Claude Code 스킬
pub struct MuseSkill {
    storage: Storage,
    patterns: PatternStore,
    instincts: InstinctStore,
    memory: MemorySystem,
    context: ContextRetrieval,
}

impl MuseSkill {
    pub fn new(
        base_path: std::path::PathBuf,
        context: ContextRetrieval,
    ) -> Result<Self> {
        let storage = Storage::new(base_path.clone());
        let patterns = PatternStore::new(base_path.clone());
        let instincts = InstinctStore::new(base_path.clone());
        let memory = MemorySystem::new(base_path);

        Ok(Self {
            storage,
            patterns,
            instincts,
            memory,
            context,
        })
    }

    /// 스킬 실행 (Claude Code에서 호출)
    pub async fn execute(&self, command: &str, args: &[String]) -> Result<String> {
        match command {
            "patterns" => self.cmd_patterns(args).await,
            "instincts" => self.cmd_instincts(args).await,
            "memory" => self.cmd_memory(args).await,
            "search" => self.cmd_search(args).await,
            "evolve" => self.cmd_evolve(args).await,
            "" | "status" | "dashboard" => self.cmd_dashboard().await,
            _ => Err(anyhow::anyhow!("Unknown command: {}", command)),
        }
    }

    /// 대시보드 명령
    async fn cmd_dashboard(&self) -> Result<String> {
        let status = self.get_status().await?;

        Ok(format!(
            r#"
=== GIDO MUSE Dashboard ===

Total Observations: {}
Detected Patterns: {}
Learned Instincts: {}
Pending Suggestions: {}
Acceptance Rate: {:.1}%

Active Domains:
{}

Last Analysis: {}
"#,
            status.total_observations,
            status.total_patterns,
            status.total_instincts,
            status.total_suggestions,
            status.acceptance_rate,
            status.active_domains.join(", "),
            status.last_analysis
        ))
    }

    /// 패턴 명령
    async fn cmd_patterns(&self, args: &[String]) -> Result<String> {
        let keyword = args.first().map(|s| s.as_str());

        let patterns = if let Some(kw) = keyword {
            self.patterns.search(kw).await?
        } else {
            self.patterns.list_all().await?
        };

        if patterns.is_empty() {
            return Ok("No patterns found".to_string());
        }

        let mut output = format!("=== MUSE Patterns: {} ===\n\n", keyword.unwrap_or("all"));

        for (i, pattern) in patterns.iter().take(10).enumerate() {
            output.push_str(&format!(
                "[{}] confidence: {:.2}, count: {}\n{}\nDomain: {}\n\n",
                pattern.id,
                pattern.confidence,
                pattern.count,
                pattern.pattern,
                pattern.domain
            ));
        }

        if patterns.len() > 10 {
            output.push_str(&format!("... and {} more\n", patterns.len() - 10));
        }

        Ok(output)
    }

    /// 본능 명령
    async fn cmd_instincts(&self, args: &[String]) -> Result<String> {
        let domain = args.first().map(|s| s.as_str());

        let instincts = if let Some(d) = domain {
            self.instincts.list_by_domain(d).await?
        } else {
            self.instincts.list_all().await?
        };

        if instincts.is_empty() {
            return Ok("No instincts found".to_string());
        }

        let mut output = format!("=== MUSE Instincts: {} ===\n\n", domain.unwrap_or("all"));

        for (i, instinct) in instincts.iter().take(10).enumerate() {
            output.push_str(&format!(
                "[{}] confidence: {:.2}\nTrigger: {}\nAction: {}\nEvidence: {}\nDomain: {}\n\n",
                instinct.id,
                instinct.confidence,
                instinct.trigger,
                instinct.action,
                instinct.evidence.as_deref().unwrap_or("N/A"),
                instinct.domain
            ));
        }

        if instincts.len() > 10 {
            output.push_str(&format!("... and {} more\n", instincts.len() - 10));
        }

        Ok(output)
    }

    /// 메모리 명령
    async fn cmd_memory(&self, args: &[String]) -> Result<String> {
        let query = args.first().map(|s| s.as_str());

        if let Some(q) = query {
            // 검색 모드
            let results = self.memory.search(q).await?;
            let mut output = format!("=== MUSE Memory: {} ===\n\n", q);

            for (i, item) in results.iter().take(5).enumerate() {
                output.push_str(&format!("{}. {}\n\n", i + 1, item));
            }

            Ok(output)
        } else {
            // 전체 메모리 표시
            let memory = self.storage.load_memory().await?;
            Ok(format!("=== MUSE Memory ===\n\n{}\n", memory))
        }
    }

    /// 검색 명령
    async fn cmd_search(&self, args: &[String]) -> Result<String> {
        if args.is_empty() {
            return Err(anyhow::anyhow!("Search query required"));
        }

        let query = &args[0];
        let mode = args.get(1).map(|s| s.as_str()).unwrap_or("keyword");

        let context_query = ContextQuery {
            query: query.clone(),
            layers: crate::muse::context::ContextLayer::all(),
            limit: 10,
            min_confidence: 0.3,
            ..Default::default()
        };

        let results = self.context.retrieve(&context_query).await?;

        let mut output = format!(
            "=== MUSE Search: {} (mode: {}) ===\n\nFound {} results in {}ms\n\n",
            query, mode, results.total_found, results.search_time_ms
        );

        for (i, item) in results.items.iter().enumerate() {
            output.push_str(&format!(
                "{}. [{}] ({:.0}%)\n{}\nSource: {}\n\n",
                i + 1,
                item.layer.as_str(),
                item.confidence * 100.0,
                item.content,
                item.source.display()
            ));
        }

        Ok(output)
    }

    /// 진화 명령
    async fn cmd_evolve(&self, args: &[String]) -> Result<String> {
        let domain = args
            .iter()
            .find(|a| a.starts_with("--domain="))
            .and_then(|a| a.strip_prefix("--domain="))
            .or_else(|| {
                args.iter()
                    .position(|a| a == "--domain")
                    .and_then(|i| args.get(i + 1).map(|s| s.as_str()))
            });

        let domain = domain.context("--domain argument required")?;

        let instincts = self.instincts.list_by_domain(domain).await?;

        if instincts.len() < 3 {
            return Ok(format!(
                "Domain '{}' has only {} instincts (need 3+ for evolution)",
                domain,
                instincts.len()
            ));
        }

        // 진화 제안 생성
        let suggestion = self.generate_evolution(domain, &instincts).await?;

        Ok(format!(
            "=== Evolution Suggestion for {} ===\n\nType: {}\nTitle: {}\n\n{}\n\nConfidence: {:.0}%",
            domain,
            suggestion.suggestion_type,
            suggestion.title,
            suggestion.description,
            suggestion.confidence * 100.0
        ))
    }

    /// 컨텍스트 주입 (스킬 활성화 시 자동 호출)
    pub fn inject_context(&self, current_query: Option<&str>) -> String {
        let soul = self.storage.load_soul_sync().unwrap_or_default();
        let memory = self.storage.load_memory_sync().unwrap_or_default();

        let mut output = format!(
            r#"
# GIDO MUSE Context

## SOUL
{}

## MEMORY
{}
"#,
            soul, memory
        );

        // 관련 패턴 주입
        if let Some(query) = current_query {
            if let Ok(patterns) = self.patterns.search_sync(query) {
                if !patterns.is_empty() {
                    output.push_str("## Relevant Patterns\n\n");
                    for pattern in patterns.iter().take(5) {
                        output.push_str(&format!("- {} (confidence: {:.2})\n", pattern.pattern, pattern.confidence));
                    }
                    output.push_str("\n");
                }
            }
        }

        output
    }

    /// 상태 조회
    async fn get_status(&self) -> Result<MuseStatus> {
        Ok(MuseStatus {
            total_observations: self.storage.count_observations().await?,
            total_patterns: self.patterns.count().await?,
            total_instincts: self.instincts.count().await?,
            total_suggestions: self.storage.count_suggestions().await?,
            acceptance_rate: self.storage.calculate_acceptance_rate().await?,
            active_domains: self.instincts.active_domains().await?,
            last_analysis: self.storage.last_analysis_time().await?,
        })
    }

    /// 진화 제안 생성
    async fn generate_evolution(&self, domain: &str, instincts: &[Instinct]) -> Result<EvolutionSuggestion> {
        // 본능 클러스터링 기반 제안 생성
        let suggestion_type = match domain {
            "testing" => SuggestionType::Skill,
            "code-style" => SuggestionType::Rule,
            "git" => SuggestionType::Hook,
            _ => SuggestionType::Skill,
        };

        let confidence = instincts.iter().map(|i| i.confidence).sum::<f64>() / instincts.len() as f64;

        Ok(EvolutionSuggestion {
            suggestion_type,
            title: format!("Evolve {} domain", domain),
            description: format!(
                "Based on {} instincts in {} domain, consider creating a {}",
                instincts.len(),
                domain,
                match suggestion_type {
                    SuggestionType::Skill => "skill",
                    SuggestionType::Rule => "rule",
                    SuggestionType::Hook => "hook",
                }
            ),
            confidence,
        })
    }
}

#[derive(Debug)]
pub struct MuseStatus {
    pub total_observations: usize,
    pub total_patterns: usize,
    pub total_instincts: usize,
    pub total_suggestions: usize,
    pub acceptance_rate: f64,
    pub active_domains: Vec<String>,
    pub last_analysis: String,
}

#[derive(Debug)]
pub struct Instinct {
    pub id: String,
    pub trigger: String,
    pub action: String,
    pub evidence: Option<String>,
    pub confidence: f64,
    pub domain: String,
}

#[derive(Debug)]
pub enum SuggestionType {
    Skill,
    Rule,
    Hook,
}

#[derive(Debug)]
pub struct EvolutionSuggestion {
    pub suggestion_type: SuggestionType,
    pub title: String,
    pub description: String,
    pub confidence: f64,
}
```

**Step 2: mod.rs 업데이트**

```rust
// src/muse/mod.rs (추가)

pub mod claude;

pub use claude::{MuseSkill, MuseStatus};
```

**Step 3: 커밋**

```bash
git add GIDO/src/muse/claude.rs
git add GIDO/src/muse/mod.rs
git commit -m "feat(muse): implement Claude Code skill logic

- MuseSkill with command execution
- Dashboard, patterns, instincts, memory, search, evolve commands
- Auto-context injection
- Status reporting"
```

---

## Task 3: Slash Command 핸들러

**Files:**
- Create: `GIDO/src/commands/claude.rs`
- Update: `GIDO/src/main.rs`

**Step 1: claude.rs 생성**

```rust
// src/commands/claude.rs

use crate::muse::claude::MuseSkill;
use crate::muse::context::{ContextRetrieval, RetrievalConfig};
use anyhow::Result;
use clap::Subcommand;

/// Claude 스킬 명령어
#[derive(Subcommand)]
pub enum ClaudeCommand {
    /// Execute MUSE skill command
    Muse {
        /// Command to execute (patterns, instincts, memory, search, evolve)
        command: String,
        /// Command arguments
        args: Vec<String>,
    },
    /// Inject context for current session
    InjectContext {
        /// Current query for relevance filtering
        #[arg(short, long)]
        query: Option<String>,
    },
}

impl ClaudeCommand {
    pub async fn execute(self) -> Result<()> {
        match self {
            ClaudeCommand::Muse { command, args } => {
                execute_muse_command(&command, &args).await
            }
            ClaudeCommand::InjectContext { query } => {
                inject_context(query.as_deref()).await
            }
        }
    }
}

async fn execute_muse_command(command: &str, args: &[String]) -> Result<()> {
    let base_path = std::path::PathBuf::from(".gido/muse");
    let context = ContextRetrieval::new(RetrievalConfig::default()).await?;
    let skill = MuseSkill::new(base_path, context)?;

    let output = skill.execute(command, args).await?;
    println!("{}", output);

    Ok(())
}

async fn inject_context(query: Option<&str>) -> Result<()> {
    let base_path = std::path::PathBuf::from(".gido/muse");
    let context = ContextRetrieval::new(RetrievalConfig::default()).await?;
    let skill = MuseSkill::new(base_path, context)?;

    let output = skill.inject_context(query);
    println!("{}", output);

    Ok(())
}
```

**Step 2: main.rs 업데이트**

```rust
// src/main.rs (추가)

use commands::claude::ClaudeCommand;

#[derive(Subcommand)]
enum Commands {
    // ... 기존 명령어

    /// Claude Code skill commands
    Claude {
        #[command(subcommand)]
        subcommand: ClaudeCommand,
    },
}

impl Commands {
    pub async fn execute(self) -> anyhow::Result<()> {
        match self {
            // ... 기존 명령어 처리

            Commands::Claude { subcommand } => {
                subcommand.execute().await?
            }
        }

        Ok(())
    }
}
```

**Step 3: CLI 사용 예시**

```bash
# 대시보드
gido claude muse ""

# 패턴 검색
gido claude muse patterns TDD

# 본능 목록
gido claude muse instincts testing

# 메모리 검색
gido claude muse memory "Cargo 실행"

# 하이브리드 검색
gido claude muse search "borrow checker" hybrid

# 진화
gido claude muse evolve --domain testing

# 컨텍스트 주입
gido claude inject-context --query "TDD"
```

**Step 4: 커밋**

```bash
git add GIDO/src/commands/claude.rs
git add GIDO/src/main.rs
git commit -m "feat(muse): add slash command handlers

- gido claude muse <command> [args]
- gido claude inject-context [--query]
- Full integration with MuseSkill"
```

---

## Task 4: Context 자동 주입 시스템

**Files:**
- Update: `GIDO/src/muse/context/injector.rs`
- Create: `GIDO/src/muse/claude/hooks.rs`

**Step 1: 자동 주입 훅**

```rust
// src/muse/claude/hooks.rs

use crate::muse::claude::MuseSkill;
use anyhow::Result;

/// Claude Code 세션 시작 시 자동 호출되는 훅
pub async fn on_session_start(project_root: &std::path::Path) -> Result<String> {
    let muse_path = project_root.join(".gido/muse");

    if !muse_path.exists() {
        return Ok(String::new());
    }

    let context_retrieval = crate::muse::context::ContextRetrieval::new(
        crate::muse::context::RetrievalConfig::default()
    ).await?;

    let skill = MuseSkill::new(muse_path, context_retrieval)?;

    // SOUL + MEMORY만 주입 (빠름)
    Ok(skill.inject_context(None))
}

/// 질문 시 관련 컨텍스트 주입
pub async fn on_query(
    project_root: &std::path::Path,
    query: &str,
) -> Result<String> {
    let muse_path = project_root.join(".gido/muse");

    if !muse_path.exists() {
        return Ok(String::new());
    }

    let context_retrieval = crate::muse::context::ContextRetrieval::new(
        crate::muse::context::RetrievalConfig::default()
    ).await?;

    let skill = MuseSkill::new(muse_path, context_retrieval)?;

    // 관련 패턴/본능까지 주입
    Ok(skill.inject_context(Some(query)))
}

/// 세션 종료 시 요약 저장
pub async fn on_session_end(
    project_root: &std::path::Path,
    session_summary: &SessionSummary,
) -> Result<()> {
    let muse_path = project_root.join(".gido/muse");
    let heartbeat_path = muse_path.join("heartbeat.md");

    // Heartbeat에 추가
    let entry = format!(
        "\n## {}\n\nTasks: {}\nProblems: {}\nLearnings: {}\n",
        chrono::Utc::now().format("%Y-%m-%d %H:%M"),
        session_summary.tasks.join(", "),
        session_summary.problems.join(", "),
        session_summary.learnings.join(", ")
    );

    tokio::fs::write(&heartbeat_path, entry).await?;

    Ok(())
}

#[derive(Debug)]
pub struct SessionSummary {
    pub tasks: Vec<String>,
    pub problems: Vec<String>,
    pub learnings: Vec<String>,
}
```

**Step 2: 커밋**

```bash
git add GIDO/src/muse/claude/hooks.rs
git commit -m "feat(muse): add auto-injection hooks

- on_session_start: Inject SOUL+MEMORY
- on_query: Inject relevant patterns/instincts
- on_session_end: Save heartbeat"
```

---

## Task 5: 테스트 및 검증

**Files:**
- Create: `GIDO/tests/muse/claude_skill_test.rs`
- Create: `GIDO/tests/muse/integration/claude_integration_test.rs`

**Step 1: 스킬 테스트**

```rust
// tests/muse/claude_skill_test.rs

use gido::muse::claude::MuseSkill;
use tempfile::TempDir;

#[tokio::test]
async fn test_skill_dashboard_command() {
    let temp_dir = TempDir::new().unwrap();
    let base_path = temp_dir.path().join(".gido/muse");

    // 테스트 데이터 생성
    std::fs::create_dir_all(&base_path).unwrap();

    let context_retrieval = create_test_context().await;
    let skill = MuseSkill::new(base_path, context_retrieval).unwrap();

    let result = skill.execute("", &[]).await.unwrap();
    assert!(result.contains("MUSE Dashboard"));
}

#[tokio::test]
async fn test_skill_patterns_command() {
    let temp_dir = TempDir::new().unwrap();
    let base_path = temp_dir.path().join(".gido/muse");

    std::fs::create_dir_all(&base_path).unwrap();

    let context_retrieval = create_test_context().await;
    let skill = MuseSkill::new(base_path, context_retrieval).unwrap();

    let result = skill.execute("patterns", &["TDD".to_string()]).await.unwrap();
    assert!(result.contains("MUSE Patterns"));
}

#[tokio::test]
async fn test_context_injection() {
    let temp_dir = TempDir::new().unwrap();
    let base_path = temp_dir.path().join(".gido/muse");

    std::fs::create_dir_all(&base_path).unwrap();

    // SOUL.md 생성
    let soul_path = base_path.join("soul.md");
    std::fs::write(&soul_path, "# Test SOUL").unwrap();

    let context_retrieval = create_test_context().await;
    let skill = MuseSkill::new(base_path, context_retrieval).unwrap();

    let injected = skill.inject_context(None);
    assert!(injected.contains("GIDO MUSE Context"));
    assert!(injected.contains("Test SOUL"));
}

async fn create_test_context() -> gido::muse::context::ContextRetrieval {
    // 테스트용 ContextRetrieval 생성
    // 실제 구현에서는 mock 사용
    unimplemented!()
}
```

**Step 2: 통합 테스트**

```rust
// tests/muse/integration/claude_integration_test.rs

use std::process::Command;

#[test]
fn test_cli_muse_command() {
    let output = Command::new("cargo")
        .args(["run", "--", "claude", "muse", "patterns"])
        .current_dir("../GIDO")
        .output()
        .unwrap();

    assert!(String::from_utf8_lossy(&output.stdout).contains("MUSE Patterns"));
}

#[test]
fn test_cli_inject_command() {
    let output = Command::new("cargo")
        .args(["run", "--", "claude", "inject-context", "--query", "TDD"])
        .current_dir("../GIDO")
        .output()
        .unwrap();

    assert!(String::from_utf8_lossy(&output.stdout).contains("GIDO MUSE Context"));
}
```

**Step 3: 수동 테스트 스크립트**

```bash
#!/bin/bash
# tests/muse/test_claude_skill.sh

echo "=== Testing MUSE Claude Code Skill ==="

# Test 1: Dashboard
echo "Test 1: Dashboard"
cargo run -- claude muse ""

# Test 2: Patterns
echo "Test 2: Patterns"
cargo run -- claude muse patterns TDD

# Test 3: Instincts
echo "Test 3: Instincts"
cargo run -- claude muse instincts testing

# Test 4: Memory
echo "Test 4: Memory"
cargo run -- claude muse memory "Cargo 실행"

# Test 5: Search
echo "Test 5: Search"
cargo run -- claude muse search "borrow checker" hybrid

# Test 6: Context Injection
echo "Test 6: Context Injection"
cargo run -- claude inject-context --query "TDD"

echo "=== All tests completed ==="
```

**Step 4: 커밋**

```bash
git add tests/muse/
git add tests/muse/test_claude_skill.sh
git commit -m "test(muse): add Claude skill tests

- Unit tests for skill commands
- Integration tests for CLI
- Manual test script"
```

---

## Task 6: 문서 및 가이드

**Files:**
- Create: `docs/muse/claude-skill-guide.md`
- Create: `docs/muse/slash-command-reference.md`

**Step 1: 스킬 사용 가이드**

```markdown
# GIDO MUSE Claude Code Skill 사용 가이드

## 개요

GIDO MUSE 스킬은 Claude Code에서 GIDO 프로젝트의 학습된 패턴과 기억을 활용할 수 있게 해줍니다.

## 설치

### 1. 스킬 파일 배치

스킬 파일은 이미 프로젝트에 포함되어 있습니다:
```
.claude/SKILLS/gido-muse/SKILL.md
```

### 2. Claude Code 설정

`~/.claude/settings.json`에 추가:

```json
{
  "mcpServers": {
    "gido-muse": {
      "command": "gido",
      "args": ["muse", "mcp"]
    }
  },
  "skills": ["gido:muse"]
}
```

### 3. Claude Code 재시작

설정 후 Claude Code를 재시작합니다.

## 사용법

### 기본 사용

Claude Code 대화에서 스킬이 자동으로 활성화됩니다:

```
You: TDD로 인증 함수를 만들어줘

Claude: [gido:muse 스킬 활성화]
알겠습니다. GIDO의 TDD 패턴에 따라 인증 함수를 만들겠습니다...

[RED 테스트 작성 → GREEN 구현 → REFACTOR]
```

### 슬래시 명령어

```
/gido:muse                    # 대시보드
/gido:muse patterns TDD       # 패턴 검색
/gido:muse instincts testing  # 본능 목록
/gido:muse memory "Cargo"     # 메모리 검색
/gido:muse search "borrow"    # 하이브리드 검색
/gido:muse evolve --domain testing  # 진화
```

## 자동 컨텍스트

스킬이 활성화되면 다음이 자동으로 주입됩니다:

1. **SOUL.md** - GIDO 어시스턴트 페르소나
2. **MEMORY.md** - 영구 기억
3. **관련 패턴** - 현재 질문과 관련된 패턴
4. **관련 본능** - 도메인별 학습된 행동

## 예시

### 예시 1: TDD로 기능 구현

```
You: TDD로 사용자 로그인 기능을 만들어줘

Claude: [컨텍스트 주입됨]
- SOUL: TDD 가이드 페르소나
- MEMORY: TDD 워크플로우
- Patterns: "테스트 먼저 작성" (95% 신뢰도)
- Instincts: testing 도메인

[코드 생성]
```

### 예시 2: 에러 해결

```
You: borrow checker 에러가 났어

Claude: [muse_search "borrow checker"]
관련 에러 패턴 3개 발견:

1. "Use clone() when ownership needed" (91%)
2. "Use references instead of moving" (78%)
3. "Consider Rc/Arc for shared ownership" (72%)

[해결 제안]
```

## 문제 해결

### 스킬이 활성화되지 않음

1. `~/.claude/settings.json` 확인
2. GIDO binary가 PATH에 있는지 확인
3. `gido muse status`로 MUSE 상태 확인

### 컨텍스트가 주입되지 않음

1. `.gido/muse/soul.md` 존재 확인
2. `.gido/muse/memory.md` 존재 확인
3. `gido muse memory`로 내용 확인

### MCP 도구가 작동하지 않음

1. QMD 실행 확인: `docker ps | grep qmd`
2. MCP 서버 테스트: `gido muse mcp`
```

**Step 2: 커밋**

```bash
git add docs/muse/claude-skill-guide.md
git add docs/muse/slash-command-reference.md
git commit -m "docs(muse): add Claude Code skill guide

- Installation instructions
- Usage examples
- Auto-context explanation
- Troubleshooting guide"
```

---

## 완료 체크리스트

- [x] Task 1: Claude Code 스킬 파일 생성
- [x] Task 2: Rust 스킬 로직 구현
- [x] Task 3: Slash Command 핸들러
- [x] Task 4: Context 자동 주입 시스템
- [x] Task 5: 테스트 및 검증
- [x] Task 6: 문서 및 가이드

## 슬래시 명령어 요약

| 명령어 | 설명 | 예시 |
|--------|------|------|
| `/gido:muse` | 대시보드 | `/gido:muse` |
| `/gido:muse patterns [kw]` | 패턴 검색 | `/gido:muse patterns TDD` |
| `/gido:muse instincts [dom]` | 본능 목록 | `/gido:muse instincts testing` |
| `/gido:muse memory [q]` | 메모리 검색 | `/gido:muse memory "Cargo"` |
| `/gido:muse search <q> [m]` | 하이브리드 검색 | `/gido:muse search "borrow" hybrid` |
| `/gido:muse evolve --d <d>` | 진화 | `/gido:muse evolve --domain testing` |

## 자동 컨텍스트 구성

```
# GIDO MUSE Context

## SOUL
[SOUL.md 내용]

## MEMORY
[MEMORY.md 내용 - 관련 부분]

## Relevant Patterns
- Pattern 1 (confidence: 0.95)
- Pattern 2 (confidence: 0.88)
...

## Relevant Instincts
- Instinct 1: trigger → action
- Instinct 2: trigger → action
...
```

## Claude Code 설정

```json
{
  "mcpServers": {
    "gido-muse": {
      "command": "gido",
      "args": ["muse", "mcp"]
    }
  },
  "skills": ["gido:muse"]
}
```

## MUSE v2.0 완성

Phase 11 완료로 MUSE v2.0이 완성됩니다:

- ✅ Phase 0-7: Core Learning System
- ✅ Phase 8: 6-Layer Context
- ✅ Phase 9: MCP Server
- ✅ Phase 10: Web Dashboard
- ✅ Phase 11: Claude Code Integration

---

*Phase 11 Implementation Plan | Created: 2026-02-08 | Duration: 2 weeks*

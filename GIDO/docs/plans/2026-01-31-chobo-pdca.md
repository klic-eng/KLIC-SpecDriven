# Chobo PDCA Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 비개발자를 위한 간소화 PDCA 워크플로우를 기존 GIDO CLI에 통합 구현

**Architecture:** `gido chobo` 서브커맨드를 추가하여 `.gido/specs/chobo/{name}/` 경로에 5파일(requirements, design, tasks, acceptance, report) 구조로 스펙을 관리. 기존 `gido spec` 명령어와 동일한 패턴으로 구현하되 chobo 전용 명령어(next, guide, archive, convert) 추가.

**Tech Stack:** Rust, clap (CLI), colored (출력), chrono (날짜), dialoguer (대화형)

---

## Phase 1: 기반 구조 (모듈, CLI 등록)

### Task 1.1: chobo 모듈 디렉토리 및 mod.rs 생성

**Files:**
- Create: `src/commands/chobo/mod.rs`

**Step 1: 모듈 파일 생성**

```rust
//! Chobo - 초보자를 위한 간소화 PDCA 방법론
//!
//! ## 명령어
//!
//! 미러링 (gido spec과 동일):
//! - `gido chobo new {name}`      - chobo 스펙 생성
//! - `gido chobo list`            - chobo 프로젝트 목록
//! - `gido chobo status {name}`   - 상태 확인
//! - `gido chobo validate {name}` - 검증
//! - `gido chobo export {name}`   - 내보내기
//! - `gido chobo scan`            - chobo 폴더 스캔
//!
//! Chobo 전용:
//! - `gido chobo next {name}`     - 다음 PDCA 단계 안내
//! - `gido chobo guide`           - 워크플로우 가이드
//! - `gido chobo archive {name}`  - 완료 프로젝트 보관
//! - `gido chobo convert {name}`  - 정식 스펙으로 승격

use clap::Subcommand;

mod new;
mod list;
mod status;
mod validate;
mod export;
mod scan;
mod next;
mod guide;
mod archive;
mod convert;

/// Chobo 서브커맨드
#[derive(Subcommand, Clone)]
pub enum ChoboAction {
    /// 새 chobo 스펙 생성
    New {
        /// 프로젝트명
        name: String,
    },
    /// chobo 프로젝트 목록
    List {
        /// 상세 정보 표시
        #[arg(short, long)]
        verbose: bool,
    },
    /// chobo 스펙 상태 확인
    Status {
        /// 프로젝트명
        name: String,
    },
    /// chobo 스펙 검증
    Validate {
        /// 프로젝트명 (없으면 전체)
        name: Option<String>,
        /// 엄격 모드
        #[arg(long)]
        strict: bool,
    },
    /// chobo 스펙 내보내기
    Export {
        /// 프로젝트명
        name: String,
        /// 출력 형식 (html, json, md)
        #[arg(short, long, default_value = "html")]
        format: String,
        /// 출력 경로
        #[arg(short, long)]
        output: Option<String>,
    },
    /// chobo 폴더 스캔
    Scan,
    /// 다음 PDCA 단계 안내
    Next {
        /// 프로젝트명
        name: String,
    },
    /// PDCA 워크플로우 가이드
    Guide,
    /// 완료 프로젝트 보관
    Archive {
        /// 프로젝트명
        name: String,
        /// 강제 보관 (미완료여도)
        #[arg(short, long)]
        force: bool,
    },
    /// 정식 스펙으로 승격
    Convert {
        /// 프로젝트명
        name: String,
    },
}

/// chobo 명령어 핸들러
pub fn handle_chobo(action: ChoboAction) -> Result<(), String> {
    match action {
        ChoboAction::New { name } => new::handle_new(&name),
        ChoboAction::List { verbose } => list::handle_list(verbose),
        ChoboAction::Status { name } => status::handle_status(&name),
        ChoboAction::Validate { name, strict } => validate::handle_validate(name.as_deref(), strict),
        ChoboAction::Export { name, format, output } => export::handle_export(&name, &format, output.as_deref()),
        ChoboAction::Scan => scan::handle_scan(),
        ChoboAction::Next { name } => next::handle_next(&name),
        ChoboAction::Guide => guide::handle_guide(),
        ChoboAction::Archive { name, force } => archive::handle_archive(&name, force),
        ChoboAction::Convert { name } => convert::handle_convert(&name),
    }
}

/// Chobo 기본 경로
pub const CHOBO_BASE_DIR: &str = ".gido/specs/chobo";
pub const CHOBO_ARCHIVE_DIR: &str = ".gido/specs/chobo/_archive";
```

**Step 2: Commit**

```bash
git add src/commands/chobo/mod.rs
git commit -m "feat(chobo): add chobo module structure with ChoboAction enum"
```

---

### Task 1.2: commands/mod.rs에 chobo 모듈 등록

**Files:**
- Modify: `src/commands/mod.rs`

**Step 1: mod.rs에 chobo 추가**

`pub mod template;` 라인 아래에 추가:

```rust
// Phase Chobo: 초보자용 PDCA
pub mod chobo;
```

`pub use template::*;` 라인 아래에 추가:

```rust
// Phase Chobo: 초보자용 PDCA
pub use chobo::*;
```

**Step 2: Commit**

```bash
git add src/commands/mod.rs
git commit -m "feat(chobo): register chobo module in commands"
```

---

### Task 1.3: main.rs에 Chobo CLI 명령어 등록

**Files:**
- Modify: `src/main.rs`

**Step 1: imports에 ChoboAction, handle_chobo 추가**

`use commands::{` 블록에 추가:

```rust
    // Phase Chobo: 초보자용 PDCA
    ChoboAction, handle_chobo,
```

**Step 2: Commands enum에 Chobo 추가**

`Phase {` 아래에 추가:

```rust
    /// 초보자용 PDCA 워크플로우 (비개발자/PM/기획자용)
    #[command(long_about = r#"
비개발자, PM, 기획자를 위한 간소화 PDCA 방법론입니다.

서브커맨드 (미러링):
  new <name>       새 chobo 스펙 생성
  list             프로젝트 목록
  status <name>    상태 확인
  validate [name]  검증
  export <name>    내보내기
  scan             chobo 폴더 스캔

서브커맨드 (chobo 전용):
  next <name>      다음 PDCA 단계 안내
  guide            워크플로우 가이드
  archive <name>   완료 프로젝트 보관
  convert <name>   정식 스펙으로 승격

PDCA 단계:
  1. Plan (requirements.md)   기획
  2. Design (design.md)       설계
  3. Tasks (tasks.md)         작업 목록
  4. Check (acceptance.md)    검증
  5. Report (report.md)       완료 보고

예시:
  gido chobo new my-project      새 프로젝트 시작
  gido chobo next my-project     다음 단계 안내
  gido chobo guide               워크플로우 가이드
  gido chobo archive my-project  완료 후 보관
  gido chobo convert my-project  정식 스펙으로 승격
"#)]
    Chobo {
        #[command(subcommand)]
        action: ChoboAction,
    },
```

**Step 3: match 블록에 Chobo 핸들러 추가**

main 함수 내 match 블록에 추가:

```rust
        Some(Commands::Chobo { action }) => {
            if let Err(e) = handle_chobo(action) {
                eprintln!("{} {}", "오류:".red().bold(), e);
                std::process::exit(1);
            }
        }
```

**Step 4: Commit**

```bash
git add src/main.rs
git commit -m "feat(chobo): register Chobo command in CLI"
```

---

## Phase 2: 미러링 명령어 (new, list, status, validate, export, scan)

### Task 2.1: chobo/new.rs - 새 스펙 생성

**Files:**
- Create: `src/commands/chobo/new.rs`

**Step 1: new.rs 구현**

```rust
//! chobo new - 새 chobo 스펙 생성

use colored::Colorize;
use std::fs;
use std::path::PathBuf;
use chrono::Local;

use super::{CHOBO_BASE_DIR};

/// 새 chobo 스펙 생성
pub fn handle_new(name: &str) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📝 새 Chobo 프로젝트 생성".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = PathBuf::from(CHOBO_BASE_DIR).join(name);

    if spec_dir.exists() {
        return Err(format!("프로젝트가 이미 존재합니다: {}", spec_dir.display()));
    }

    // 디렉토리 생성
    fs::create_dir_all(&spec_dir)
        .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    let date = Local::now().format("%Y-%m-%d").to_string();

    // 5개 파일 생성
    fs::write(spec_dir.join("requirements.md"), generate_requirements_template(name, &date))
        .map_err(|e| format!("requirements.md 생성 실패: {}", e))?;

    fs::write(spec_dir.join("design.md"), generate_design_template(name, &date))
        .map_err(|e| format!("design.md 생성 실패: {}", e))?;

    fs::write(spec_dir.join("tasks.md"), generate_tasks_template(name, &date))
        .map_err(|e| format!("tasks.md 생성 실패: {}", e))?;

    fs::write(spec_dir.join("acceptance.md"), generate_acceptance_template(name, &date))
        .map_err(|e| format!("acceptance.md 생성 실패: {}", e))?;

    fs::write(spec_dir.join("report.md"), generate_report_template(name, &date))
        .map_err(|e| format!("report.md 생성 실패: {}", e))?;

    println!("\n  {} 프로젝트 생성 완료: {}", "✓".green(), spec_dir.display());
    println!("\n  {}", "📂 생성된 파일:".yellow());
    println!("    {} requirements.md  (Plan - 기획)", "📋".cyan());
    println!("    {} design.md        (Design - 설계)", "🎨".cyan());
    println!("    {} tasks.md         (작업 목록)", "📝".cyan());
    println!("    {} acceptance.md    (Check - 검증)", "✅".cyan());
    println!("    {} report.md        (Report - 완료 보고)", "📊".cyan());

    println!("\n  {}", "💡 다음 단계:".yellow());
    println!("    {} requirements.md를 작성하세요", "1.".cyan());
    println!("    {} gido chobo next {} 로 진행 상황 확인", "2.".cyan(), name);

    Ok(())
}

fn generate_requirements_template(name: &str, date: &str) -> String {
    format!(r#"# {name} 기획서

---
spec_id: "{name}"
version: "1.0.0"
status: draft
created_at: "{date}"
updated_at: "{date}"

requirements:
  functional:
    - {{ id: C-SFR-001, tier: MVP, priority: MUST, status: pending, desc: "[핵심 기능] 설명을 입력하세요" }}
  interface:
    - {{ id: C-INR-001, tier: MVP, priority: MUST, status: pending, desc: "[인터페이스] 설명을 입력하세요" }}
  data:
    - {{ id: C-DAR-001, tier: MVP, priority: MUST, status: pending, desc: "[데이터] 설명을 입력하세요" }}
---

## 1. 개요

### 1.1 배경

(이 프로젝트가 필요한 이유를 설명하세요)

### 1.2 목표

- 목표 1: (구체적이고 측정 가능한 목표)
- 목표 2: (사용자에게 제공하는 가치)

---

## 2. 주요 기능

| 우선순위 | 기능명 | 설명 | 필수 |
|---------|--------|------|:----:|
| P0 | (기능 1) | (설명) | ✅ |
| P0 | (기능 2) | (설명) | ✅ |
| P1 | (기능 3) | (설명) | ⭕ |
| P2 | (기능 4) | (설명) | ○ |

### 2.1 핵심 기능 상세

🟢 **[C-SFR-001]** MVP
**WHEN** (조건/이벤트)
**THE SYSTEM SHALL** (필수 행동)해야 한다 (**MUST**)
- [ ] (인수 조건 1)
- [ ] (인수 조건 2)

---

## 3. 대상 사용자

### 3.1 주요 사용자
- 사용자 유형: (누가 사용하나요?)
- 사용 환경: (언제, 어디서?)

### 3.2 사용자 스토리

**US-001: (사용자 목표)**
- **AS A** (사용자 유형)
- **I WANT TO** (원하는 기능)
- **SO THAT** (가치/목적)

---

## 4. 데이터 개요

### 4.1 주요 데이터

| 항목 | 타입 | 필수 | 설명 |
|-----|------|:----:|-----|
| id | 문자열 | ✅ | 고유 식별자 |
| name | 문자열 | ✅ | 이름 |
| created_at | 날짜 | ✅ | 생성일 |

---

## 5. 성공 기준

프로젝트가 성공했다고 판단할 수 있는 기준:

- [ ] (측정 가능한 목표 1)
- [ ] (측정 가능한 목표 2)
- [ ] (측정 가능한 목표 3)

---

## 6. 제약 사항

### 6.1 일정
- 시작일: {date}
- 목표 완료일: (입력)

### 6.2 예산/리소스
- (제약 사항 기술)

### 6.3 기술적 제약
- (기술 스택, 호환성 등)

---

## 7. 참고 자료

- (참고 사이트, 경쟁 서비스 등)

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 0.1 | {date} | 초기 작성 | |
"#, name = name, date = date)
}

fn generate_design_template(name: &str, date: &str) -> String {
    format!(r#"# {name} 설계서

---
spec_id: "{name}"
phase: "design"
version: "1.0.0"
status: draft
created_at: "{date}"
updated_at: "{date}"

components:
  - {{ id: COMP-001, name: Core, type: service, status: pending }}
---

## 1. 아키텍처 개요

### 1.1 시스템 구성

(전체 시스템 구조를 설명하세요)

```
┌─────────────┐     ┌─────────────┐
│   사용자    │ ──→ │   시스템    │
└─────────────┘     └─────────────┘
```

---

## 2. 화면 구성

### 2.1 화면 목록

| 화면명 | 설명 | 우선순위 |
|--------|------|---------|
| (화면 1) | (설명) | P0 |
| (화면 2) | (설명) | P1 |

### 2.2 화면 상세

#### 화면: (화면명)
- **목적**: (이 화면의 용도)
- **주요 요소**:
  - (요소 1)
  - (요소 2)

---

## 3. 데이터 설계

### 3.1 데이터 모델

```
[Entity]
  id: string (PK)
  name: string
  created_at: datetime
```

### 3.2 데이터 관계

(엔티티 간 관계 설명)

---

## 4. 사용자 흐름

### 4.1 주요 시나리오

```
시작 → 단계1 → 단계2 → 완료
```

### 4.2 예외 처리

| 상황 | 처리 방법 |
|------|----------|
| (오류 상황) | (대응 방법) |

---

## 5. 기술 스택

| 구분 | 선택 | 이유 |
|------|------|------|
| 프론트엔드 | (기술) | (이유) |
| 백엔드 | (기술) | (이유) |
| 데이터베이스 | (기술) | (이유) |

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 0.1 | {date} | 초기 작성 | |
"#, name = name, date = date)
}

fn generate_tasks_template(name: &str, date: &str) -> String {
    format!(r#"# {name} 작업 목록

---
spec_id: "{name}"
phase: "tasks"
version: "1.0.0"
status: draft
created_at: "{date}"
updated_at: "{date}"

milestones:
  - {{ id: M1, name: "MVP", target_date: "", status: pending }}

tasks:
  - {{ id: TASK-001, milestone: M1, status: pending, desc: "기본 구조 설정" }}
---

## 1. 마일스톤

| ID | 마일스톤 | 목표일 | 상태 |
|----|----------|--------|------|
| M1 | MVP | (입력) | ⏳ |
| M2 | Core | (입력) | ⏳ |

---

## 2. 작업 목록

### M1: MVP

- [ ] **TASK-001**: (작업 설명)
- [ ] **TASK-002**: (작업 설명)
- [ ] **TASK-003**: (작업 설명)

### M2: Core

- [ ] **TASK-010**: (작업 설명)
- [ ] **TASK-011**: (작업 설명)

---

## 3. 의존성

```
TASK-001 → TASK-002 → TASK-003
              ↓
           TASK-010
```

---

## 4. 진행 상황

| 마일스톤 | 완료 | 진행 중 | 대기 | 진행률 |
|---------|:----:|:------:|:----:|:------:|
| M1 | 0 | 0 | 3 | 0% |
| M2 | 0 | 0 | 2 | 0% |

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 0.1 | {date} | 초기 작성 | |
"#, name = name, date = date)
}

fn generate_acceptance_template(name: &str, date: &str) -> String {
    format!(r#"# {name} 검증서

---
spec_id: "{name}"
phase: "acceptance"
version: "1.0.0"
status: draft
created_at: "{date}"
updated_at: "{date}"

acceptance:
  - {{ id: AC-001, req_id: C-SFR-001, status: pending, desc: "핵심 기능 검증" }}

definition_of_done:
  test_coverage: 80
  lint_pass: true
---

## 1. 인수 조건

### AC-001: (핵심 기능 검증)

**관련 요구사항**: C-SFR-001

```gherkin
Feature: (기능명)
  As a (사용자)
  I want to (기능)
  So that (가치)

  Scenario: 정상 케이스
    Given (사전 조건)
    When (행동)
    Then (기대 결과)

  Scenario: 예외 케이스
    Given (사전 조건)
    When (예외 상황)
    Then (에러 처리)
```

---

## 2. 검증 체크리스트

### 2.1 기능 검증

- [ ] **AC-001**: (검증 항목)
- [ ] **AC-002**: (검증 항목)

### 2.2 비기능 검증

- [ ] 성능: 응답 시간 < 2초
- [ ] 보안: 입력 검증 완료
- [ ] 접근성: 키보드 네비게이션 지원

---

## 3. 테스트 결과

| 항목 | 결과 | 비고 |
|------|:----:|------|
| 단위 테스트 | ⏳ | |
| 통합 테스트 | ⏳ | |
| 사용자 테스트 | ⏳ | |

---

## 4. 문제점 및 개선

| ID | 문제 | 심각도 | 상태 |
|----|------|:------:|------|
| | | | |

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 0.1 | {date} | 초기 작성 | |
"#, name = name, date = date)
}

fn generate_report_template(name: &str, date: &str) -> String {
    format!(r#"# {name} 완료 보고

---
spec_id: "{name}"
phase: "report"
version: "1.0.0"
status: draft
created_at: "{date}"
updated_at: "{date}"
completed_at: ""
---

## 1. 프로젝트 요약

| 항목 | 내용 |
|------|------|
| 프로젝트명 | {name} |
| 시작일 | {date} |
| 완료일 | (입력) |
| 참여자 | (입력) |

### 1.1 목표 달성 선언

(프로젝트가 성공적으로 완료되었음을 선언하는 문단)

---

## 2. 달성 현황

### 2.1 목표 vs 실적

| 항목 | 계획 | 실제 | 달성률 |
|------|------|------|:------:|
| 기능 수 | | | % |
| 일정 | | | % |

### 2.2 P0 기능 완료

| 기능 | 상태 |
|------|:----:|
| (기능 1) | ✅ |
| (기능 2) | ✅ |

---

## 3. 주요 성과

- (성과 1: 구체적 결과)
- (성과 2: 정량적 지표)
- (성과 3: 사용자 피드백)

---

## 4. 배운 점

### 4.1 잘한 점

- (잘한 점 1)
- (잘한 점 2)

### 4.2 개선할 점

| 항목 | 문제 | 다음에는 |
|------|------|----------|
| | | |

---

## 5. 향후 계획

### 5.1 추가 기능 (Backlog)

| 우선순위 | 기능 | 예상 일정 |
|---------|------|----------|
| P1 | | |
| P2 | | |

### 5.2 운영 계획

- 모니터링: (방법)
- 유지보수: (계획)

---

## 6. 문서 링크

- [기획서](./requirements.md)
- [설계서](./design.md)
- [작업 목록](./tasks.md)
- [검증서](./acceptance.md)

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0 | (완료일) | 완료 보고 | |
"#, name = name, date = date)
}
```

**Step 2: Commit**

```bash
git add src/commands/chobo/new.rs
git commit -m "feat(chobo): implement chobo new command with 5-file templates"
```

---

### Task 2.2: chobo/list.rs - 프로젝트 목록

**Files:**
- Create: `src/commands/chobo/list.rs`

**Step 1: list.rs 구현**

```rust
//! chobo list - chobo 프로젝트 목록

use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use super::CHOBO_BASE_DIR;

/// chobo 프로젝트 목록
pub fn handle_list(verbose: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📋 Chobo 프로젝트 목록".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let base_dir = PathBuf::from(CHOBO_BASE_DIR);

    if !base_dir.exists() {
        println!("\n  {} 아직 프로젝트가 없습니다.", "ℹ".blue());
        println!("    {} gido chobo new <name> 으로 시작하세요", "→".cyan());
        return Ok(());
    }

    let entries = fs::read_dir(&base_dir)
        .map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    let mut projects: Vec<(String, String, u8)> = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Unknown")
                .to_string();

            // _archive 폴더 제외
            if name.starts_with('_') {
                continue;
            }

            let (status, progress) = get_project_status(&path);
            projects.push((name, status, progress));
        }
    }

    if projects.is_empty() {
        println!("\n  {} 아직 프로젝트가 없습니다.", "ℹ".blue());
        println!("    {} gido chobo new <name> 으로 시작하세요", "→".cyan());
        return Ok(());
    }

    // 상태별 정렬 (진행 중 > 미시작 > 완료)
    projects.sort_by(|a, b| b.2.cmp(&a.2));

    println!("\n  {:<20} {:<15} {}", "프로젝트".bold(), "상태".bold(), "진행률".bold());
    println!("  {}", "─".repeat(50));

    for (name, status, progress) in &projects {
        let status_icon = match status.as_str() {
            "완료" => "✅",
            "진행 중" => "🔄",
            _ => "📝",
        };
        let bar = progress_bar(*progress);
        println!("  {:<20} {} {:<10} {}", name.cyan(), status_icon, status, bar);

        if verbose {
            let path = base_dir.join(name);
            print_file_status(&path);
        }
    }

    println!("\n  {} 총 {} 프로젝트", "📊".cyan(), projects.len());

    Ok(())
}

fn get_project_status(path: &PathBuf) -> (String, u8) {
    let files = ["requirements.md", "design.md", "tasks.md", "acceptance.md", "report.md"];
    let mut done_count = 0;

    for file in &files {
        let file_path = path.join(file);
        if file_path.exists() {
            if let Ok(content) = fs::read_to_string(&file_path) {
                if content.contains("status: done") {
                    done_count += 1;
                }
            }
        }
    }

    let progress = (done_count * 100 / 5) as u8;
    let status = match done_count {
        5 => "완료".to_string(),
        0 => "시작 전".to_string(),
        _ => "진행 중".to_string(),
    };

    (status, progress)
}

fn progress_bar(percent: u8) -> String {
    let filled = (percent / 10) as usize;
    let empty = 10 - filled;
    format!("[{}{}] {}%", "█".repeat(filled).green(), "░".repeat(empty), percent)
}

fn print_file_status(path: &PathBuf) {
    let files = [
        ("requirements.md", "Plan"),
        ("design.md", "Design"),
        ("tasks.md", "Tasks"),
        ("acceptance.md", "Check"),
        ("report.md", "Report"),
    ];

    for (file, phase) in &files {
        let file_path = path.join(file);
        let status = if file_path.exists() {
            if let Ok(content) = fs::read_to_string(&file_path) {
                if content.contains("status: done") {
                    "✅ done".green().to_string()
                } else {
                    "📝 draft".yellow().to_string()
                }
            } else {
                "❓ unknown".to_string()
            }
        } else {
            "⬜ missing".dimmed().to_string()
        };
        println!("    {} {}: {}", "·".dimmed(), phase, status);
    }
}
```

**Step 2: Commit**

```bash
git add src/commands/chobo/list.rs
git commit -m "feat(chobo): implement chobo list command"
```

---

### Task 2.3: chobo/status.rs - 상태 확인

**Files:**
- Create: `src/commands/chobo/status.rs`

**Step 1: status.rs 구현**

```rust
//! chobo status - 특정 프로젝트 상태 확인

use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use super::CHOBO_BASE_DIR;

/// chobo 스펙 상태 확인
pub fn handle_status(name: &str) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", format!("       📊 {} 상태", name).cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = PathBuf::from(CHOBO_BASE_DIR).join(name);

    if !spec_dir.exists() {
        return Err(format!("프로젝트를 찾을 수 없습니다: {}", name));
    }

    let files = [
        ("requirements.md", "Plan (기획)", "📋"),
        ("design.md", "Design (설계)", "🎨"),
        ("tasks.md", "Tasks (작업)", "📝"),
        ("acceptance.md", "Check (검증)", "✅"),
        ("report.md", "Report (완료)", "📊"),
    ];

    println!("\n  {:<25} {:<10} {}", "단계".bold(), "상태".bold(), "파일".bold());
    println!("  {}", "─".repeat(55));

    let mut done_count = 0;
    let mut current_phase = None;

    for (file, phase, icon) in &files {
        let file_path = spec_dir.join(file);
        let (status, status_str) = if file_path.exists() {
            if let Ok(content) = fs::read_to_string(&file_path) {
                if content.contains("status: done") {
                    done_count += 1;
                    ("done", "✅ 완료".green().to_string())
                } else {
                    if current_phase.is_none() {
                        current_phase = Some(*phase);
                    }
                    ("draft", "📝 작성 중".yellow().to_string())
                }
            } else {
                ("unknown", "❓ 알 수 없음".to_string())
            }
        } else {
            ("missing", "⬜ 없음".dimmed().to_string())
        };

        println!("  {} {:<20} {:<15} {}", icon, phase, status_str, file.dimmed());
    }

    let progress = (done_count * 100 / 5) as u8;
    println!("\n  {} 진행률: {}%", "📈".cyan(), progress);

    if let Some(phase) = current_phase {
        println!("  {} 현재 단계: {}", "→".cyan(), phase.yellow());
    } else if done_count == 5 {
        println!("  {} 모든 단계 완료! {} 또는 {} 가능",
            "🎉".green(),
            "gido chobo archive".cyan(),
            "gido chobo convert".cyan()
        );
    }

    Ok(())
}
```

**Step 2: Commit**

```bash
git add src/commands/chobo/status.rs
git commit -m "feat(chobo): implement chobo status command"
```

---

### Task 2.4: chobo/validate.rs - 검증

**Files:**
- Create: `src/commands/chobo/validate.rs`

**Step 1: validate.rs 구현**

```rust
//! chobo validate - chobo 스펙 검증

use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use super::CHOBO_BASE_DIR;

/// chobo 스펙 검증
pub fn handle_validate(name: Option<&str>, strict: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🔍 Chobo 스펙 검증".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let base_dir = PathBuf::from(CHOBO_BASE_DIR);

    if !base_dir.exists() {
        return Err("chobo 프로젝트가 없습니다.".to_string());
    }

    let projects: Vec<String> = if let Some(n) = name {
        vec![n.to_string()]
    } else {
        fs::read_dir(&base_dir)
            .map_err(|e| format!("디렉토리 읽기 실패: {}", e))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| !n.starts_with('_'))
            .collect()
    };

    let mut total_errors = 0;
    let mut total_warnings = 0;

    for project in &projects {
        let (errors, warnings) = validate_project(&base_dir.join(project), strict)?;
        total_errors += errors;
        total_warnings += warnings;
    }

    println!("\n  {}", "─".repeat(50));
    if total_errors > 0 {
        println!("  {} 검증 실패: {} 오류, {} 경고", "❌".red(), total_errors, total_warnings);
        if strict {
            return Err(format!("{} 오류 발견", total_errors));
        }
    } else if total_warnings > 0 {
        println!("  {} 검증 통과 (경고 {}개)", "⚠".yellow(), total_warnings);
    } else {
        println!("  {} 검증 통과!", "✅".green());
    }

    Ok(())
}

fn validate_project(path: &PathBuf, strict: bool) -> Result<(u32, u32), String> {
    let name = path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Unknown");

    println!("\n  {} {}", "📁".cyan(), name.bold());

    let mut errors = 0;
    let mut warnings = 0;

    // requirements.md 검증
    let req_path = path.join("requirements.md");
    if req_path.exists() {
        let content = fs::read_to_string(&req_path)
            .map_err(|e| format!("파일 읽기 실패: {}", e))?;

        // EARS 패턴 체크
        if !content.contains("WHEN") && !content.contains("THE SYSTEM SHALL") {
            warnings += 1;
            println!("    {} requirements.md: EARS 패턴 미사용", "⚠".yellow());
        }

        // RFC 2119 키워드 체크
        if !content.contains("MUST") && !content.contains("SHOULD") && !content.contains("MAY") {
            warnings += 1;
            println!("    {} requirements.md: RFC 2119 키워드 미사용", "⚠".yellow());
        }

        // 요구사항 ID 체크
        if !content.contains("C-SFR-") && !content.contains("G-SFR-") {
            warnings += 1;
            println!("    {} requirements.md: 요구사항 ID 미사용", "⚠".yellow());
        }

        // Frontmatter 체크
        if !content.contains("spec_id:") {
            errors += 1;
            println!("    {} requirements.md: spec_id 누락", "❌".red());
        }
    } else {
        errors += 1;
        println!("    {} requirements.md 없음", "❌".red());
    }

    // 다른 파일들 존재 여부 체크
    let files = ["design.md", "tasks.md", "acceptance.md", "report.md"];
    for file in &files {
        let file_path = path.join(file);
        if !file_path.exists() {
            warnings += 1;
            println!("    {} {} 없음", "⚠".yellow(), file);
        }
    }

    if errors == 0 && warnings == 0 {
        println!("    {} 모든 검증 통과", "✅".green());
    }

    if strict && warnings > 0 {
        errors += warnings;
        warnings = 0;
    }

    Ok((errors, warnings))
}
```

**Step 2: Commit**

```bash
git add src/commands/chobo/validate.rs
git commit -m "feat(chobo): implement chobo validate command"
```

---

### Task 2.5: chobo/export.rs - 내보내기

**Files:**
- Create: `src/commands/chobo/export.rs`

**Step 1: export.rs 구현**

```rust
//! chobo export - chobo 스펙 내보내기

use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use super::CHOBO_BASE_DIR;

/// chobo 스펙 내보내기
pub fn handle_export(name: &str, format: &str, output: Option<&str>) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", format!("       📤 {} 내보내기", name).cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = PathBuf::from(CHOBO_BASE_DIR).join(name);

    if !spec_dir.exists() {
        return Err(format!("프로젝트를 찾을 수 없습니다: {}", name));
    }

    let output_path = output.map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(format!("{}-export.{}", name, format))
    });

    match format {
        "html" => export_html(&spec_dir, name, &output_path)?,
        "json" => export_json(&spec_dir, name, &output_path)?,
        "md" => export_markdown(&spec_dir, name, &output_path)?,
        _ => return Err(format!("지원하지 않는 형식: {} (html, json, md 지원)", format)),
    }

    println!("\n  {} 내보내기 완료: {}", "✅".green(), output_path.display());

    Ok(())
}

fn export_html(spec_dir: &PathBuf, name: &str, output: &PathBuf) -> Result<(), String> {
    let mut html = format!(r#"<!DOCTYPE html>
<html lang="ko">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{} - Chobo 스펙</title>
    <style>
        body {{ font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; max-width: 900px; margin: 0 auto; padding: 2rem; }}
        h1 {{ color: #2563eb; border-bottom: 2px solid #2563eb; padding-bottom: 0.5rem; }}
        h2 {{ color: #1e40af; margin-top: 2rem; }}
        pre {{ background: #f3f4f6; padding: 1rem; border-radius: 0.5rem; overflow-x: auto; }}
        .phase {{ display: inline-block; padding: 0.25rem 0.75rem; border-radius: 1rem; font-size: 0.875rem; margin-right: 0.5rem; }}
        .done {{ background: #dcfce7; color: #166534; }}
        .draft {{ background: #fef9c3; color: #854d0e; }}
    </style>
</head>
<body>
    <h1>📋 {} 스펙</h1>
"#, name, name);

    let files = [
        ("requirements.md", "Plan (기획)"),
        ("design.md", "Design (설계)"),
        ("tasks.md", "Tasks (작업)"),
        ("acceptance.md", "Check (검증)"),
        ("report.md", "Report (완료)"),
    ];

    for (file, title) in &files {
        let file_path = spec_dir.join(file);
        if file_path.exists() {
            if let Ok(content) = fs::read_to_string(&file_path) {
                let status = if content.contains("status: done") { "done" } else { "draft" };
                html.push_str(&format!(r#"
    <h2>{} <span class="phase {}">{}</span></h2>
    <pre>{}</pre>
"#, title, status, status, html_escape(&content)));
            }
        }
    }

    html.push_str("</body></html>");

    fs::write(output, html)
        .map_err(|e| format!("파일 쓰기 실패: {}", e))?;

    Ok(())
}

fn export_json(spec_dir: &PathBuf, name: &str, output: &PathBuf) -> Result<(), String> {
    let mut json = format!(r#"{{"name": "{}","#, name);

    let files = ["requirements.md", "design.md", "tasks.md", "acceptance.md", "report.md"];

    for (i, file) in files.iter().enumerate() {
        let file_path = spec_dir.join(file);
        let content = if file_path.exists() {
            fs::read_to_string(&file_path).unwrap_or_default()
        } else {
            String::new()
        };
        let key = file.replace(".md", "");
        json.push_str(&format!(r#""{}": {}"#, key, serde_json_escape(&content)));
        if i < files.len() - 1 {
            json.push(',');
        }
    }

    json.push('}');

    fs::write(output, json)
        .map_err(|e| format!("파일 쓰기 실패: {}", e))?;

    Ok(())
}

fn export_markdown(spec_dir: &PathBuf, name: &str, output: &PathBuf) -> Result<(), String> {
    let mut md = format!("# {} 스펙 통합 문서\n\n", name);

    let files = [
        ("requirements.md", "Plan (기획)"),
        ("design.md", "Design (설계)"),
        ("tasks.md", "Tasks (작업)"),
        ("acceptance.md", "Check (검증)"),
        ("report.md", "Report (완료)"),
    ];

    for (file, title) in &files {
        let file_path = spec_dir.join(file);
        if file_path.exists() {
            if let Ok(content) = fs::read_to_string(&file_path) {
                md.push_str(&format!("\n---\n\n## {}\n\n{}\n", title, content));
            }
        }
    }

    fs::write(output, md)
        .map_err(|e| format!("파일 쓰기 실패: {}", e))?;

    Ok(())
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn serde_json_escape(s: &str) -> String {
    format!("\"{}\"",
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    )
}
```

**Step 2: Commit**

```bash
git add src/commands/chobo/export.rs
git commit -m "feat(chobo): implement chobo export command (html, json, md)"
```

---

### Task 2.6: chobo/scan.rs - 폴더 스캔

**Files:**
- Create: `src/commands/chobo/scan.rs`

**Step 1: scan.rs 구현**

```rust
//! chobo scan - chobo 폴더 스캔

use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use super::CHOBO_BASE_DIR;

/// chobo 폴더 스캔
pub fn handle_scan() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       🔍 Chobo 폴더 스캔".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let base_dir = PathBuf::from(CHOBO_BASE_DIR);

    if !base_dir.exists() {
        println!("\n  {} chobo 폴더가 없습니다: {}", "ℹ".blue(), CHOBO_BASE_DIR);
        println!("    {} gido chobo new <name> 으로 시작하세요", "→".cyan());
        return Ok(());
    }

    let mut total_projects = 0;
    let mut total_files = 0;
    let mut archived = 0;

    // 활성 프로젝트
    println!("\n  {} 활성 프로젝트:", "📂".cyan());
    for entry in fs::read_dir(&base_dir).map_err(|e| format!("읽기 실패: {}", e))?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Unknown");

            if name == "_archive" {
                // 아카이브 카운트
                if let Ok(entries) = fs::read_dir(&path) {
                    archived = entries.count();
                }
                continue;
            }

            total_projects += 1;
            let file_count = count_md_files(&path);
            total_files += file_count;

            println!("    {} {} ({} 파일)", "·".dimmed(), name.cyan(), file_count);
        }
    }

    // 아카이브
    let archive_dir = PathBuf::from(super::CHOBO_ARCHIVE_DIR);
    if archive_dir.exists() {
        println!("\n  {} 보관된 프로젝트: {}", "📦".dimmed(), archived);
    }

    println!("\n  {}", "─".repeat(40));
    println!("  {} 총 {} 프로젝트, {} 파일", "📊".cyan(), total_projects, total_files);

    Ok(())
}

fn count_md_files(path: &PathBuf) -> usize {
    fs::read_dir(path)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| {
                    e.path()
                        .extension()
                        .map(|ext| ext == "md")
                        .unwrap_or(false)
                })
                .count()
        })
        .unwrap_or(0)
}
```

**Step 2: Commit**

```bash
git add src/commands/chobo/scan.rs
git commit -m "feat(chobo): implement chobo scan command"
```

---

## Phase 3: 전용 명령어 (next, guide, archive, convert)

### Task 3.1: chobo/next.rs - 다음 단계 안내

**Files:**
- Create: `src/commands/chobo/next.rs`

**Step 1: next.rs 구현**

```rust
//! chobo next - 다음 PDCA 단계 안내

use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use super::CHOBO_BASE_DIR;

/// 다음 PDCA 단계 안내
pub fn handle_next(name: &str) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", format!("       🚀 {} 다음 단계", name).cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = PathBuf::from(CHOBO_BASE_DIR).join(name);

    if !spec_dir.exists() {
        println!("\n  {} 프로젝트가 없습니다.", "❌".red());
        println!("    {} gido chobo new {} 으로 시작하세요", "→".cyan(), name);
        return Ok(());
    }

    let phases = [
        ("requirements.md", "Plan (기획)", "기획서를 작성하세요. 프로젝트의 목표와 요구사항을 정의합니다."),
        ("design.md", "Design (설계)", "설계서를 작성하세요. 화면 구성과 데이터 구조를 정의합니다."),
        ("tasks.md", "Tasks (작업)", "작업 목록을 작성하세요. 구현할 태스크를 나열합니다."),
        ("acceptance.md", "Check (검증)", "검증서를 작성하세요. 인수 조건과 테스트 결과를 기록합니다."),
        ("report.md", "Report (완료)", "완료 보고서를 작성하세요. 프로젝트 결과를 정리합니다."),
    ];

    let mut current_phase = None;
    let mut all_done = true;

    for (file, phase, guidance) in &phases {
        let file_path = spec_dir.join(file);

        if !file_path.exists() {
            current_phase = Some((file, phase, guidance, "create"));
            all_done = false;
            break;
        }

        if let Ok(content) = fs::read_to_string(&file_path) {
            if !content.contains("status: done") {
                current_phase = Some((file, phase, guidance, "complete"));
                all_done = false;
                break;
            }
        }
    }

    if all_done {
        println!("\n  {} 모든 단계 완료!", "🎉".green());
        println!("\n  {} 다음 선택지:", "💡".yellow());
        println!("    {} {} {} - 프로젝트 보관", "1.".cyan(), "gido chobo archive".bold(), name);
        println!("    {} {} {} - 정식 스펙으로 승격", "2.".cyan(), "gido chobo convert".bold(), name);
        return Ok(());
    }

    if let Some((file, phase, guidance, action)) = current_phase {
        let action_text = if action == "create" { "생성 필요" } else { "완성 필요" };

        println!("\n  {} 현재 단계: {} ({})", "→".cyan(), phase.yellow().bold(), action_text);
        println!("\n  {} {}", "📝".cyan(), guidance);

        println!("\n  {} 작업할 파일:", "📂".cyan());
        println!("    {}", spec_dir.join(file).display().to_string().cyan());

        println!("\n  {} 완료 후:", "💡".yellow());
        println!("    1. 파일 내 {} 를 {} 로 변경", "status: draft".dimmed(), "status: done".green());
        println!("    2. {} {} 로 다음 단계 확인", "gido chobo next".cyan(), name);
    }

    Ok(())
}
```

**Step 2: Commit**

```bash
git add src/commands/chobo/next.rs
git commit -m "feat(chobo): implement chobo next command for PDCA guidance"
```

---

### Task 3.2: chobo/guide.rs - 워크플로우 가이드

**Files:**
- Create: `src/commands/chobo/guide.rs`

**Step 1: guide.rs 구현**

```rust
//! chobo guide - PDCA 워크플로우 가이드

use colored::Colorize;

/// PDCA 워크플로우 가이드
pub fn handle_guide() -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════════════════".cyan());
    println!("{}", "       📚 Chobo PDCA 워크플로우 가이드".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════════════════".cyan());

    println!(r#"
  {} Chobo는 비개발자를 위한 간소화 PDCA 방법론입니다.

  ┌─────────────────────────────────────────────────────────────┐
  │                      PDCA 워크플로우                          │
  ├─────────────────────────────────────────────────────────────┤
  │                                                             │
  │   ① Plan        ② Design       ③ Tasks        ④ Check     │
  │   ┌─────────┐   ┌─────────┐   ┌─────────┐   ┌─────────┐   │
  │   │require- │ → │ design  │ → │ tasks   │ → │accept-  │   │
  │   │ments.md │   │   .md   │   │   .md   │   │ance.md  │   │
  │   └─────────┘   └─────────┘   └─────────┘   └─────────┘   │
  │                                                   │         │
  │                                                   ▼         │
  │                                            ⑤ Report         │
  │                                            ┌─────────┐     │
  │                                            │ report  │     │
  │                                            │   .md   │     │
  │                                            └─────────┘     │
  │                                                   │         │
  │                                     ┌─────────────┴──────┐ │
  │                                     ▼                    ▼ │
  │                               {} archive        {} convert │
  │                                (보관)             (승격)   │
  │                                                             │
  └─────────────────────────────────────────────────────────────┘
"#, "ℹ".blue(), "gido chobo".cyan(), "gido chobo".cyan());

    println!("  {} 각 단계 설명:", "📋".cyan().bold());
    println!(r#"
  ┌────────────┬────────────────────────────────────────────────┐
  │ {} Plan     │ 프로젝트 목표, 요구사항, 성공 기준 정의          │
  │            │ 파일: requirements.md                           │
  ├────────────┼────────────────────────────────────────────────┤
  │ {} Design  │ 화면 구성, 데이터 구조, 기술 스택 설계           │
  │            │ 파일: design.md                                 │
  ├────────────┼────────────────────────────────────────────────┤
  │ {} Tasks   │ 구현할 작업 목록, 마일스톤, 의존성 정의          │
  │            │ 파일: tasks.md                                  │
  ├────────────┼────────────────────────────────────────────────┤
  │ {} Check   │ 인수 조건, 테스트 시나리오, 검증 결과 기록        │
  │            │ 파일: acceptance.md                             │
  ├────────────┼────────────────────────────────────────────────┤
  │ {} Report  │ 완료 보고, 성과, 배운 점, 향후 계획 정리          │
  │            │ 파일: report.md                                 │
  └────────────┴────────────────────────────────────────────────┘
"#, "①".cyan(), "②".cyan(), "③".cyan(), "④".cyan(), "⑤".cyan());

    println!("  {} 명령어 요약:", "⌨".cyan().bold());
    println!(r#"
  {} gido chobo new <name>       새 프로젝트 시작
  {} gido chobo list             프로젝트 목록
  {} gido chobo status <name>    상태 확인
  {} gido chobo next <name>      다음 단계 안내 ⭐
  {} gido chobo validate <name>  스펙 검증
  {} gido chobo export <name>    내보내기 (HTML/JSON/MD)
  {} gido chobo archive <name>   완료 후 보관
  {} gido chobo convert <name>   정식 스펙으로 승격
"#,
        "→".green(), "→".green(), "→".green(), "→".green(),
        "→".green(), "→".green(), "→".green(), "→".green()
    );

    println!("  {} 단계 완료 방법:", "💡".yellow().bold());
    println!(r#"
    각 파일의 frontmatter에서:
    {}  →  {}

    완료 후 {} 로 다음 단계 확인
"#, "status: draft".dimmed(), "status: done".green(), "gido chobo next <name>".cyan());

    Ok(())
}
```

**Step 2: Commit**

```bash
git add src/commands/chobo/guide.rs
git commit -m "feat(chobo): implement chobo guide command"
```

---

### Task 3.3: chobo/archive.rs - 프로젝트 보관

**Files:**
- Create: `src/commands/chobo/archive.rs`

**Step 1: archive.rs 구현**

```rust
//! chobo archive - 완료 프로젝트 보관

use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use super::{CHOBO_BASE_DIR, CHOBO_ARCHIVE_DIR};

/// 완료 프로젝트 보관
pub fn handle_archive(name: &str, force: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", format!("       📦 {} 보관", name).cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = PathBuf::from(CHOBO_BASE_DIR).join(name);
    let archive_dir = PathBuf::from(CHOBO_ARCHIVE_DIR);

    if !spec_dir.exists() {
        return Err(format!("프로젝트를 찾을 수 없습니다: {}", name));
    }

    // 완료 여부 확인
    if !force {
        let report_path = spec_dir.join("report.md");
        if !report_path.exists() {
            println!("\n  {} 아직 완료되지 않은 프로젝트입니다.", "⚠".yellow());
            println!("    report.md가 없습니다.");
            println!("\n    강제 보관: {} {} {}", "gido chobo archive".cyan(), name, "--force".yellow());
            return Ok(());
        }

        if let Ok(content) = fs::read_to_string(&report_path) {
            if !content.contains("status: done") {
                println!("\n  {} 아직 완료되지 않은 프로젝트입니다.", "⚠".yellow());
                println!("    report.md의 status가 done이 아닙니다.");
                println!("\n    강제 보관: {} {} {}", "gido chobo archive".cyan(), name, "--force".yellow());
                return Ok(());
            }
        }
    }

    // 아카이브 디렉토리 생성
    fs::create_dir_all(&archive_dir)
        .map_err(|e| format!("아카이브 디렉토리 생성 실패: {}", e))?;

    // 이동
    let dest = archive_dir.join(name);
    if dest.exists() {
        return Err(format!("이미 보관된 프로젝트가 있습니다: {}", dest.display()));
    }

    fs::rename(&spec_dir, &dest)
        .map_err(|e| format!("이동 실패: {}", e))?;

    println!("\n  {} 프로젝트를 보관했습니다.", "✅".green());
    println!("    {} → {}", spec_dir.display().to_string().dimmed(), dest.display().to_string().cyan());

    Ok(())
}
```

**Step 2: Commit**

```bash
git add src/commands/chobo/archive.rs
git commit -m "feat(chobo): implement chobo archive command"
```

---

### Task 3.4: chobo/convert.rs - 정식 스펙으로 승격

**Files:**
- Create: `src/commands/chobo/convert.rs`

**Step 1: convert.rs 구현**

```rust
//! chobo convert - 정식 스펙으로 승격

use colored::Colorize;
use std::fs;
use std::path::PathBuf;

use super::{CHOBO_BASE_DIR, CHOBO_ARCHIVE_DIR};
use super::validate::handle_validate;

/// 정식 스펙으로 승격
pub fn handle_convert(name: &str) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", format!("       🚀 {} 정식 스펙 승격", name).cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let chobo_dir = PathBuf::from(CHOBO_BASE_DIR).join(name);
    let specs_dir = PathBuf::from(".gido/specs").join(name);
    let archive_dir = PathBuf::from(CHOBO_ARCHIVE_DIR);

    if !chobo_dir.exists() {
        return Err(format!("프로젝트를 찾을 수 없습니다: {}", name));
    }

    if specs_dir.exists() {
        return Err(format!("이미 정식 스펙이 존재합니다: {}", specs_dir.display()));
    }

    // Step 1: 검증
    println!("\n  {} Step 1: 스펙 검증", "→".cyan());
    if let Err(e) = handle_validate(Some(name), false) {
        println!("    {} 검증 실패: {}", "❌".red(), e);
        println!("\n    검증 오류를 수정한 후 다시 시도하세요.");
        return Ok(());
    }
    println!("    {} 검증 통과", "✅".green());

    // Step 2: 누락 섹션 확인 및 알림
    println!("\n  {} Step 2: 누락 섹션 확인", "→".cyan());
    let missing_sections = check_missing_sections(&chobo_dir);
    if !missing_sections.is_empty() {
        println!("    {} 다음 섹션이 보강됩니다 (빈 상태):", "ℹ".blue());
        for section in &missing_sections {
            println!("      {} {}", "·".dimmed(), section);
        }
    } else {
        println!("    {} 모든 섹션 존재", "✅".green());
    }

    // Step 3: 복사
    println!("\n  {} Step 3: 정식 스펙으로 복사", "→".cyan());
    copy_dir_recursive(&chobo_dir, &specs_dir)?;
    println!("    {} → {}", chobo_dir.display().to_string().dimmed(), specs_dir.display().to_string().cyan());

    // Step 4: 원본 아카이브
    println!("\n  {} Step 4: 원본 아카이브", "→".cyan());
    fs::create_dir_all(&archive_dir)
        .map_err(|e| format!("아카이브 디렉토리 생성 실패: {}", e))?;

    let archive_dest = archive_dir.join(format!("{}-converted", name));
    fs::rename(&chobo_dir, &archive_dest)
        .map_err(|e| format!("아카이브 이동 실패: {}", e))?;
    println!("    {} 원본 보관: {}", "📦".cyan(), archive_dest.display());

    println!("\n  {} 승격 완료!", "🎉".green());
    println!("\n  {} 정식 스펙 위치: {}", "📂".cyan(), specs_dir.display());
    println!("    이제 {} 명령어로 관리할 수 있습니다.", "gido spec".cyan());

    Ok(())
}

fn check_missing_sections(path: &PathBuf) -> Vec<String> {
    let mut missing = Vec::new();

    // requirements.md 필수 섹션 체크
    let req_path = path.join("requirements.md");
    if req_path.exists() {
        if let Ok(content) = fs::read_to_string(&req_path) {
            let required = ["## 1. 개요", "## 2. 주요 기능", "## 5. 성공 기준"];
            for section in &required {
                if !content.contains(section) {
                    missing.push(format!("requirements.md: {}", section));
                }
            }
        }
    }

    missing
}

fn copy_dir_recursive(src: &PathBuf, dst: &PathBuf) -> Result<(), String> {
    fs::create_dir_all(dst)
        .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    for entry in fs::read_dir(src).map_err(|e| format!("읽기 실패: {}", e))?.flatten() {
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)
                .map_err(|e| format!("복사 실패: {}", e))?;
        }
    }

    Ok(())
}
```

**Step 2: Commit**

```bash
git add src/commands/chobo/convert.rs
git commit -m "feat(chobo): implement chobo convert command for spec promotion"
```

---

## Phase 4: 템플릿 폴더 생성

### Task 4.1: chobo 템플릿 디렉토리 생성

**Files:**
- Create: `.gido/templates/chobo/` directory (빈 디렉토리, 템플릿은 new.rs에서 동적 생성)

**Step 1: 디렉토리 및 README 생성**

```bash
mkdir -p .gido/templates/chobo
```

```markdown
# Chobo 템플릿

이 디렉토리는 Chobo PDCA 워크플로우용 템플릿입니다.

템플릿은 `gido chobo new` 명령어 실행 시 동적으로 생성됩니다.

## 파일 구조

```
.gido/specs/chobo/{name}/
├── requirements.md    # Plan (기획)
├── design.md          # Design (설계)
├── tasks.md           # Tasks (작업)
├── acceptance.md      # Check (검증)
└── report.md          # Report (완료)
```

## 사용법

```bash
gido chobo new my-project
gido chobo next my-project
gido chobo guide
```
```

**Step 2: Commit**

```bash
git add .gido/templates/chobo/
git commit -m "feat(chobo): add chobo templates directory with README"
```

---

## Phase 5: 통합 테스트

### Task 5.1: spec new에 --chobo 플래그 추가

**Files:**
- Modify: `src/commands/spec/mod.rs`

**Step 1: SpecAction::New에 chobo 플래그 추가**

```rust
    /// 새 스펙 생성
    New {
        /// 기능명 (예: user-auth, post-editor)
        name: String,
        /// 템플릿 사용 (api, ui, batch)
        #[arg(short, long)]
        template: Option<String>,
        /// Chobo 템플릿 사용 (초보자용 간소화)
        #[arg(long)]
        chobo: bool,
        /// (Deprecated) 대화형 요구사항 도출 - --chobo 권장
        #[arg(long, hide = true)]
        questions: bool,
        /// 프로젝트 스캔으로 작업 크기 자동 분류
        #[arg(long)]
        auto_classify: bool,
        /// 자동 분류 대상 경로 (기본: src/)
        #[arg(long, default_value = "src")]
        scan_path: String,
    },
```

**Step 2: handle_spec에서 chobo 분기 추가**

```rust
SpecAction::New { name, template, chobo, questions, auto_classify, scan_path } => {
    if chobo {
        // chobo new로 위임
        crate::commands::chobo::new::handle_new(&name)
    } else {
        new::handle_new(&name, template, questions, auto_classify, &scan_path)
    }
},
```

**Step 3: Commit**

```bash
git add src/commands/spec/mod.rs
git commit -m "feat(spec): add --chobo flag to spec new command"
```

---

### Task 5.2: 빌드 및 테스트

**Step 1: 빌드 확인**

```bash
cargo build
```

Expected: 빌드 성공

**Step 2: CLI 도움말 확인**

```bash
./target/debug/gido chobo --help
```

Expected: chobo 서브커맨드 목록 출력

**Step 3: 기능 테스트**

```bash
# 새 프로젝트 생성
./target/debug/gido chobo new test-project

# 상태 확인
./target/debug/gido chobo status test-project

# 목록 확인
./target/debug/gido chobo list

# 다음 단계
./target/debug/gido chobo next test-project

# 가이드
./target/debug/gido chobo guide

# 검증
./target/debug/gido chobo validate test-project

# 정리
rm -rf .gido/specs/chobo/test-project
```

**Step 4: Commit**

```bash
git add -A
git commit -m "test(chobo): verify chobo commands work correctly"
```

---

## 완료 체크리스트

- [ ] Phase 1: 기반 구조 (mod.rs, commands/mod.rs, main.rs)
- [ ] Phase 2: 미러링 명령어 (new, list, status, validate, export, scan)
- [ ] Phase 3: 전용 명령어 (next, guide, archive, convert)
- [ ] Phase 4: 템플릿 폴더
- [ ] Phase 5: 통합 (--chobo 플래그, 테스트)

---

## 변경 이력

| 버전 | 날짜 | 내용 |
|------|------|------|
| 1.0 | 2026-01-31 | 초기 계획 작성 |

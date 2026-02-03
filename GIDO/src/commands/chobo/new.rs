//! chobo new - 새 chobo 스펙 생성

use colored::Colorize;
use std::fs;
use std::path::PathBuf;
use chrono::Local;

use super::CHOBO_BASE_DIR;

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

    // K-SPEC-004: 헌법 준수 요구사항 포함
    fs::write(spec_dir.join("constitution.md"), generate_constitution_template(name, &date))
        .map_err(|e| format!("constitution.md 생성 실패: {}", e))?;

    println!("\n  {} 프로젝트 생성 완료: {}", "✓".green(), spec_dir.display());
    println!("\n  {}", "📂 생성된 파일:".yellow());
    println!("    {} requirements.md  (Plan - 기획)", "📋".cyan());
    println!("    {} design.md        (Design - 설계)", "🎨".cyan());
    println!("    {} tasks.md         (작업 목록)", "📝".cyan());
    println!("    {} acceptance.md    (Check - 검증)", "✅".cyan());
    println!("    {} report.md        (Report - 완료 보고)", "📊".cyan());
    println!("    {} constitution.md  (헌법 준수)", "⚖️".cyan());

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

fn generate_constitution_template(name: &str, date: &str) -> String {
    format!(r#"---
id: "{name}-constitution"
title: "{name} 헌법 준수"
version: "1.0.0"
type: constitution
workflow: chobo
status: draft
created: "{date}"
updated: "{date}"
spec_id: "{name}"
depends: ["{name}"]

# ═══════════════════════════════════════════════════════════════════════════════
# AI Agent Context Files (토큰 절약을 위한 참조 방식)
# 코드 작성 전 반드시 읽어야 하는 파일들
# ═══════════════════════════════════════════════════════════════════════════════
context_files:
  required:                              # 코드 작성 전 필수 읽기
    - path: "./CLAUDE.md"
      when: "always"                     # 항상
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./AGENTS.md"
      when: "if_exists"                  # 존재할 경우
      purpose: "에이전트별 역할과 협업 규칙"
  recommended:                           # 권장 읽기
    - path: "./.gido/chobo/{name}/requirements.md"
      when: "before_implementation"      # 구현 전
      purpose: "요구사항 확인"

# AI 에이전트 지시사항
ai_instructions: |
  1. 코드 작성 전: CLAUDE.md를 읽고 프로젝트 규칙 숙지
  2. 협업 시: AGENTS.md를 읽고 역할 분담 확인
  3. 구현 시: requirements.md의 해당 요구사항 ID 확인
  4. 커밋 전: 헌법 위반 여부 자체 점검

tags: [constitution, compliance, chobo, "{name}"]
---

# {name} 헌법 준수

> 비개발자(PM, 기획자)를 위한 간소화된 헌법 준수 문서

---

## 🔴 AI 에이전트 필수 읽기

> 코드를 작성하기 전에 아래 파일들을 반드시 읽으세요.

| 파일 | 목적 | 언제 읽나요? |
|------|------|-------------|
| `./CLAUDE.md` | 프로젝트 규칙 | **항상** |
| `./AGENTS.md` | 협업 규칙 | 있으면 |

### 체크리스트

- [ ] `CLAUDE.md` 읽음
- [ ] `AGENTS.md` 읽음 (있는 경우)
- [ ] `requirements.md` 확인함

---

## 핵심 규칙 (5가지만 기억하세요)

### 1. 스펙 준수

> 기획서(requirements.md)에 없는 기능은 만들지 않습니다.

### 2. 개인정보 금지

> 주민번호, 계좌번호, 비밀번호 등 민감정보를 AI에 입력하지 않습니다.

### 3. AI 표시

> AI가 생성한 내용에는 "AI 생성"을 표시합니다.

### 4. 테스트

> 코드를 만들기 전에 테스트를 먼저 작성합니다.

### 5. 보안

> 비밀번호나 API 키를 코드에 직접 적지 않습니다.

---

## 검증 방법

```bash
gido sync --constitution    # 헌법 준수 확인
gido compliance pii <파일>   # 개인정보 검사
```

---

## 변경 기록

| 날짜 | 변경 내용 | 작성자 |
|------|----------|--------|
| {date} | 초기 생성 | GIDO CLI |
"#, name = name, date = date)
}

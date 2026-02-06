# GIDO 초보자(chobo) PDCA 방법론 통합 계획

> **버전**: 1.0
> **작성일**: 2026-01-31
> **상태**: 계획됨
> **우선순위**: HIGH

---

## 📊 개요

| 항목 | 내용 |
|------|------|
| **명령어** | `/gido:chobo` |
| **대상** | 비개발자, PM, 기획자 |
| **방법론** | 간소화 PDCA (Plan → Design → Check → Act) |
| **템플릿** | `chobo-*` 시리즈 |
| **구현 언어** | Rust (100%) |

---

## 🎯 목표

1. **비개발자 친화적**: 기술 지식 없이도 프로젝트 기획 가능
2. **간단한 PDCA**: 4단계 워크플로우로 체계적 기획
3. **Rust 네이티브**: JavaScript 의존 제거, 순수 Rust 구현
4. **GIDO 통합**: 기존 스펙 시스템과 연동

---

## 🗂️ 파일 구조

```
GIDO/
├── src/
│   └── commands/
│       └── chobo.rs                    # [NEW] chobo 명령어 모듈
├── .gido/
│   ├── templates/
│   │   ├── chobo-plan.template.md      # [NEW] 기획 템플릿
│   │   ├── chobo-design.template.md    # [NEW] 설계 템플릿
│   │   ├── chobo-check.template.md     # [NEW] 검증 템플릿
│   │   └── chobo-report.template.md    # [NEW] 완료 리포트
│   ├── config/
│   │   └── chobo.toml                  # [NEW] chobo 설정
│   └── chobo/                          # [NEW] 프로젝트 저장소
│       ├── {project-name}/
│       │   ├── plan.md
│       │   ├── design.md
│       │   ├── check.md
│       │   └── report.md
│       └── archive/                    # 완료 프로젝트 보관소
└── .gido/modules/main/gido/commands/
    └── chobo.md                        # [NEW] 명령어 가이드
```

---

## 📝 템플릿 설계

### 1. chobo-plan.template.md (기획)

```markdown
# {프로젝트_이름} 기획서

> **작성일**: {날짜}
> **작성자**: {작성자}
> **상태**: 기획 중

---

## 1. 프로젝트 개요

### 1.1 한 줄 소개
(이 프로젝트로 무엇을 해결하고자 하는지 한 줄로 설명하세요)

### 1.2 대상 사용자
- 주요 사용자: (누가 주로 사용할 것인가?)
- 사용 환경: (언제, 어디서 사용하는가?)

### 1.3 핵심 가치
- 해결하는 문제:
- 제공하는 가치:

---

## 2. 주요 기능

| 우선순위 | 기능명 | 설명 | 필수여부 |
|---------|--------|------|---------|
| P0 | | 반드시 구현 | ✅ |
| P0 | | 반드시 구현 | ✅ |
| P1 | | 중요 | ⭕ |
| P1 | | 중요 | ⭕ |
| P2 | | 있으면 좋음 | ○ |

---

## 3. 성공 기준

프로젝트가 성공적으로 완료되었는지 어떻게 알 수 있나요?

- [ ] (구체적이고 측정 가능한 목표 1)
- [ ] (구체적이고 측정 가능한 목표 2)
- [ ] (구체적이고 측정 가능한 목표 3)

---

## 4. 제약 사항

### 4.1 예산
- 총예산:
- 팀 구성:

### 4.2 일정
- 시작일:
- 목표 완료일:
- 주요 마일스톤:

### 4.3 기술적 제약
- 사용 가능한 기술:
- 사용할 수 없는 기술:

---

## 5. 참고 자료

- 경쟁 서비스:
- 참고 사이트:
- 관련 자료:

---

## 6. 다음 단계

1. [ ] `/gido:chobo design {프로젝트_이름}` 실행하여 설계서 작성
2. [ ] 팀원 리뷰 및 피드백 수렴
3. [ ] 기획서 확정

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 0.1 | {날짜} | 초기 초안 | {작성자} |
```

---

### 2. chobo-design.template.md (설계)

```markdown
# {프로젝트_이름} 설계서

> **작성일**: {날짜}
> **작성자**: {작성자}
> **기획서**: [{프로젝트_이름} 기획서](./plan.md)

---

## 1. 화면 구성

### 1.1 화면 목록

```
┌─────────────────────────────────────────┐
│  [화면 이름]           [기능]            │
├─────────────────────────────────────────┤
│  로그인               사용자 인증        │
│  대시보드             요약 정보 표시    │
│  설정                환경 설정          │
└─────────────────────────────────────────┘
```

### 1.2 주요 화면 상세

#### 화면명: (예: 대시보드)
- **목적**: (이 화면으로 무엇을 하는가?)
- **주요 요소**:
  - (요소 1)
  - (요소 2)
  - (요소 3)

---

## 2. 데이터 설계

### 2.1 데이터 항목

| 항목명 | 타입 | 필수 | 설명 | 예시 |
|--------|------|:----:|------|------|
| id | 문자열 | ✅ | 고유 식별자 | user-001 |
| name | 문자열 | ✅ | 이름 | 홍길동 |
| email | 이메일 | ✅ | 이메일 | user@example.com |
| created_at | 날짜 | ✅ | 생성일시 | 2026-01-31 |

### 2.2 데이터 관계

```
[사용자] 1 ──── N [게시글]
   │
   └── 1 ──── N [댓글]
```

---

## 3. 사용자 흐름

### 3.1 주요 시나리오

```
시작
  ↓
회원가입
  ↓
로그인
  ↓
대시보드 확인
  ↓
기능 사용
  ↓
로그아웃
  ↓
종료
```

### 3.2 예외 흐름

| 상황 | 처리 방법 |
|------|----------|
| 로그인 실패 | 에러 메시지 표시 후 재시도 유도 |
| 네트워크 오류 | 오프라인 모드 안내 |

---

## 4. 기술 스택

### 4.1 프론트엔드
- **프레임워크**: (예: React, Vue, Svelte)
- **UI 라이브러리**: (예: Tailwind CSS, Material-UI)
- **상태 관리**: (예: Redux, Zustand)

### 4.2 백엔드
- **언어/프레임워크**: (예: Node.js, Python, Rust)
- **API 방식**: REST / GraphQL

### 4.3 데이터베이스
- **종류**: (예: MySQL, PostgreSQL, MongoDB)
- **호스팅**: (예: AWS RDS, Firebase)

### 4.4 인프라
- **호스팅**: (예: AWS, Vercel, Netlify)
- **CI/CD**: (예: GitHub Actions)

---

## 5. API 명세 (필요시)

| 메서드 | 경로 | 설명 |
|--------|------|------|
| GET | /api/items | 목록 조회 |
| POST | /api/items | 생성 |
| GET | /api/items/:id | 상세 조회 |
| PUT | /api/items/:id | 수정 |
| DELETE | /api/items/:id | 삭제 |

---

## 6. 다음 단계

1. [ ] 개발 환경 설정
2. [ ] UI 프로토타입 제작
3. [ ] 개발 시작
4. [ ] `/gido:chobo check {프로젝트_이름}` 실행하여 검증

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 0.1 | {날짜} | 초기 초안 | {작성자} |
```

---

### 3. chobo-check.template.md (검증)

```markdown
# {프로젝트_이름} 검증서

> **검증일**: {날짜}
> **검증자**: {작성자}
> **기획서**: [{프로젝트_이름} 기획서](./plan.md)
> **설계서**: [{프로젝트_이름} 설계서](./design.md)

---

## 1. 기능 검토

### 1.1 구현 현황

| 기능 | 우선순위 | 계획 | 구현 | 상태 | 비고 |
|------|---------|:----:|:----:|:----:|------|
| 로그인 | P0 | ✅ | ✅ | ✅ | 완료 |
| 대시버드 | P0 | ✅ | ✅ | ✅ | 완료 |
| 사용자 관리 | P0 | ✅ | ⭕ | ⚠️ | 부분 구현 |
| 알림 | P1 | ✅ | ❌ | ❌ | 미구현 |

**범례**: ✅ 완료 | ⭕ 진행 중 | ❌ 미구현

### 1.2 완료율

```
전체: ████████████████░░░░ 80%
P0:   ████████████████████ 100%
P1:   ██████████░░░░░░░░░░ 50%
P2:   ░░░░░░░░░░░░░░░░░░░░   0%
```

---

## 2. 문제점

### 2.1 발견된 문제

| 항목 | 문제 | 심각도 | 상태 |
|------|------|--------|------|
| UI-001 | 모바일에서 레이아웃 깨짐 | 🟡 중간 | 해결 중 |
| API-002 | 로딩 시간이 느림 | 🔴 높음 | 대기 중 |
| UX-003 | 버튼 위치가 헷갈림 | 🟢 낮음 | 해결 완료 |

**심각도**: 🔴 높음 | 🟡 중간 | 🟢 낮음

### 2.2 해결 방안

| 문제 | 해결 방안 | 담당자 | 목표일 |
|------|----------|--------|--------|
| UI-001 | 반응형 디자인 적용 | | |
| API-002 | 캐싱 추가 | | |
| UX-003 | 버튼 위치 변경 | | 완료 |

---

## 3. 사용자 테스트

### 3.1 테스트 결과

| 테스터 | 날짜 | 피드백 | 만족도 |
|--------|------|--------|--------|
| (이름) | (날짜) | (피드백 내용) | ⭐⭐⭐⭐☆ |

### 3.2 주요 피드백

- (긍정적 피드백)
- (개선 요청 사항)

---

## 4. 개선 사항

### 4.1 추가 기능 요청

| 기능 | 필요성 | 우선순위 |
|------|--------|----------|
| (기능명) | (왜 필요한지) | P0/P1/P2 |

### 4.2 수정 제안

| 항목 | 현재 | 제안 | 이유 |
|------|------|------|------|
| (항목) | (현재 방식) | (제안 방식) | (이유) |

---

## 5. 다음 단계

1. [ ] 🔴 높음 심각도 문제 해결
2. [ ] 사용자 피드백 반영
3. [ ] 추가 기능 구현 (선택)
4. [ ] `/gido:chobo report {프로젝트_이름}` 실행하여 완료 보고

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 0.1 | {날짜} | 초기 검증 | {작성자} |
```

---

### 4. chobo-report.template.md (완료 리포트)

```markdown
# {프로젝트_이름} 완료 보고

> **완료일**: {날짜}
> **작성자**: {작성자}
> **기간**: {시작일} ~ {종료일}

---

## 1. 프로젝트 요약

### 1.1 개요

| 항목 | 내용 |
|------|------|
| **프로젝트명** | {프로젝트_이름} |
| **목표** | (한 줄 목표) |
| **시작일** | {시작일} |
| **완료일** | {완료일} |
| **참여자** | (팀원 목록) |

### 1.2 성명서

(프로젝트가 성공적으로 완료되었음을 선언하는 문단)

---

## 2. 달성 현황

### 2.1 목표 vs 실적

| 항목 | 계획 | 실제 | 달성률 |
|------|------|------|--------|
| 기능 수 | 10개 | 9개 | 90% |
| 개발 기간 | 4주 | 5주 | 80% |
| 예산 | 100만원 | 110만원 | 90% |

### 2.2 P0 기능 완료

| P0 기능 | 상태 |
|---------|------|
| 기능 1 | ✅ 완료 |
| 기능 2 | ✅ 완료 |
| 기능 3 | ✅ 완료 |

---

## 3. 주요 성과

### 3.1 성과 목록

- (성과 1: 구체적인 결과)
- (성과 2: 정량적 지표)
- (성과 3: 사용자 피드백)

### 3.2 통계

```
사용자 수:     ██░░░░░░░░░ 20명/100목표
만족도:       ████████░░░ 4.2/5.0
버그 해결:    ███████████░ 15건
```

---

## 4. 배운 점

### 4.1 잘한 점

- (잘했던 점 1)
- (잘했던 점 2)
- (재사용 가능한 패턴)

### 4.2 개선할 점

| 항목 | 문제 | 다음에는 |
|------|------|----------|
| 일정 | 예상보다 지연 | 여유를 두고 계획 |
| 커뮤니케이션 | | |
| 기술 선택 | | |

---

## 5. 미래 계획

### 5.1 추가 기능 (Backlog)

| 우선순위 | 기능 | 예상 일정 |
|----------|------|----------|
| P1 | (기능) | (Q2 2026) |
| P2 | (기능) | (Q3 2026) |

### 5.2 운영 계획

- 모니터링: (어떻게 모니터링할지)
| 유지보수: (어떻게 유지보수할지)
| 개선: (지속적 개선 계획)

---

## 6. 감사의 말

(프로젝트에 참여한 모든 분들께 감사의 말씀)

---

## 7. 문서 링크

- [기획서](./plan.md)
- [설계서](./design.md)
- [검증서](./check.md)

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0 | {날짜} | 완료 보고 | {작성자} |
```

---

## 🔧 Rust 구현 상세

### `src/commands/chobo.rs`

```rust
//! Chobo - 초보자를 위한 간소화 PDCA 방법론
//!
//! ## 명령어
//!
//! - `/gido:chobo plan {name}`    - 기획서 생성
//! - `/gido:chobo design {name}`  - 설계서 생성
//! - `/gido:chobo check {name}`   - 검증서 생성
//! - `/gido:chobo report {name}`  - 완료 보고서 생성
//! - `/gido:chobo list`          - 진행 현황
//! - `/gido:chobo archive {name}` - 완료 프로젝트 보관

use std::fs;
use std::path::{Path, PathBuf};
use chrono::Local;
use crate::config::ChoboConfig;

const CHOBO_DIR: &str = ".gido/chobo";
const TEMPLATES_DIR: &str = ".gido/templates";
const ARCHIVE_DIR: &str = ".gido/chobo/archive";

/// 프로젝트 상태
#[derive(Debug, Clone, PartialEq)]
pub enum ChoboStatus {
    Planning,   // 기획 중
    Designing,  // 설계 중
    Checking,   // 검증 중
    Completed,  // 완료
}

/// 프로젝트 정보
#[derive(Debug, Clone)]
pub struct ChoboProject {
    pub name: String,
    pub status: ChoboStatus,
    pub created_at: String,
    pub updated_at: String,
}

/// 에디터 열기
fn open_editor(path: &Path) -> Result<(), String> {
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| {
        #[cfg(target_os = "macos")]
        return "code".to_string();
        #[cfg(target_os = "windows")]
        return "code".to_string();
        #[cfg(target_os = "linux")]
        return "nano".to_string();
    });

    std::process::Command::new(&editor)
        .arg(path)
        .spawn()
        .map_err(|e| format!("에디터를 열 수 없습니다: {}", e))?;

    Ok(())
}

/// 템플릿 로드
fn load_template(template_name: &str) -> Result<String, String> {
    let template_path = PathBuf::from(TEMPLATES_DIR).join(template_name);
    fs::read_to_string(&template_path)
        .map_err(|e| format!("템플릿을 읽을 수 없습니다: {}", e))
}

/// 변수 치환
fn replace_variables(template: &str, name: &str) -> String {
    let date = Local::now().format("%Y-%m-%d").to_string();
    let author = whoami::username();

    template
        .replace("{프로젝트_이름}", name)
        .replace("{프로젝트 이름}", name)
        .replace("{날짜}", &date)
        .replace("{작성자}", &author)
        .replace("{시작일}", &date)
        .replace("{종료일}", &date)
        .replace("{완료일}", &date)
}

/// 프로젝트 경로 가져오기
fn get_project_path(name: &str) -> PathBuf {
    PathBuf::from(CHOBO_DIR).join(name)
}

/// 프로젝트 상태 확인
fn get_project_status(path: &Path) -> ChoboStatus {
    if path.join("report.md").exists() {
        ChoboStatus::Completed
    } else if path.join("check.md").exists() {
        ChoboStatus::Checking
    } else if path.join("design.md").exists() {
        ChoboStatus::Designing
    } else if path.join("plan.md").exists() {
        ChoboStatus::Planning
    } else {
        ChoboStatus::Planning
    }
}

/// Plan 단계: 기획서 생성
pub fn run_plan(name: &str) -> Result<(), String> {
    let project_path = get_project_path(name);

    // 디렉토리 생성
    fs::create_dir_all(&project_path)
        .map_err(|e| format!("디렉토리를 생성할 수 없습니다: {}", e))?;

    // 템플릿 로드 및 변수 치환
    let template = load_template("chobo-plan.template.md")?;
    let content = replace_variables(&template, name);

    // 기획서 작성
    let plan_path = project_path.join("plan.md");
    fs::write(&plan_path, content)
        .map_err(|e| format!("기획서를 작성할 수 없습니다: {}", e))?;

    println!("✅ 기획서를 생성했습니다: {}", plan_path.display());

    // 에디터로 열기
    open_editor(&plan_path)?;

    Ok(())
}

/// Design 단계: 설계서 생성
pub fn run_design(name: &str) -> Result<(), String> {
    let project_path = get_project_path(name);

    // 기획서 확인
    let plan_path = project_path.join("plan.md");
    if !plan_path.exists() {
        return Err("기획서가 없습니다. 먼저 `/gido:chobo plan {name}`을 실행하세요.".to_string());
    }

    // 템플릿 로드 및 변수 치환
    let template = load_template("chobo-design.template.md")?;
    let content = replace_variables(&template, name);

    // 설계서 작성
    let design_path = project_path.join("design.md");
    fs::write(&design_path, content)
        .map_err(|e| format!("설계서를 작성할 수 없습니다: {}", e))?;

    println!("✅ 설계서를 생성했습니다: {}", design_path.display());

    // 에디터로 열기
    open_editor(&design_path)?;

    Ok(())
}

/// Check 단계: 검증서 생성
pub fn run_check(name: &str) -> Result<(), String> {
    let project_path = get_project_path(name);

    // 설계서 확인
    let design_path = project_path.join("design.md");
    if !design_path.exists() {
        return Err("설계서가 없습니다. 먼저 `/gido:chobo design {name}`을 실행하세요.".to_string());
    }

    // 템플릿 로드 및 변수 치환
    let template = load_template("chobo-check.template.md")?;
    let content = replace_variables(&template, name);

    // 검증서 작성
    let check_path = project_path.join("check.md");
    fs::write(&check_path, content)
        .map_err(|e| format!("검증서를 작성할 수 없습니다: {}", e))?;

    println!("✅ 검증서를 생성했습니다: {}", check_path.display());

    // 에디터로 열기
    open_editor(&check_path)?;

    Ok(())
}

/// Act 단계: 완료 보고서 생성
pub fn run_report(name: &str) -> Result<(), String> {
    let project_path = get_project_path(name);

    // 검증서 확인
    let check_path = project_path.join("check.md");
    if !check_path.exists() {
        return Err("검증서가 없습니다. 먼저 `/gido:chobo check {name}`을 실행하세요.".to_string());
    }

    // 템플릿 로드 및 변수 치환
    let template = load_template("chobo-report.template.md")?;
    let content = replace_variables(&template, name);

    // 완료 보고서 작성
    let report_path = project_path.join("report.md");
    fs::write(&report_path, content)
        .map_err(|e| format!("완료 보고서를 작성할 수 없습니다: {}", e))?;

    println!("✅ 완료 보고서를 생성했습니다: {}", report_path.display());

    // 에디터로 열기
    open_editor(&report_path)?;

    Ok(())
}

/// 진행 현황 목록
pub fn run_list() -> Result<(), String> {
    let chobo_dir = PathBuf::from(CHOBO_DIR);

    if !chobo_dir.exists() {
        println!("진행 중인 프로젝트가 없습니다.");
        println!("새 프로젝트를 시작하려면 `/gido:chobo plan {name}`을 실행하세요.");
        return Ok(());
    }

    let entries = fs::read_dir(&chobo_dir)
        .map_err(|e| format!("프로젝트 목록을 읽을 수 없습니다: {}", e))?;

    let mut projects: Vec<ChoboProject> = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Unknown")
                .to_string();

            let status = get_project_status(&path);

            // 메타데이터에서 날짜 읽기 (파일 수정 시간 사용)
            let created_at = fs::metadata(&path)
                .and_then(|m| m.modified())
                .map(|t| {
                    let datetime: chrono::DateTime<chrono::Local> = t.into();
                    datetime.format("%Y-%m-%d").to_string()
                })
                .unwrap_or_else(|_| "Unknown".to_string());

            projects.push(ChoboProject {
                name,
                status,
                created_at,
                updated_at: created_at.clone(),
            });
        }
    }

    if projects.is_empty() {
        println!("진행 중인 프로젝트가 없습니다.");
        return Ok(());
    }

    // 상태별 정렬
    projects.sort_by(|a, b| {
        match (&a.status, &b.status) {
            (ChoboStatus::Planning, _) => std::cmp::Ordering::Less,
            (_, ChoboStatus::Planning) => std::cmp::Ordering::Greater,
            (ChoboStatus::Designing, _) => std::cmp::Ordering::Less,
            (_, ChoboStatus::Designing) => std::cmp::Ordering::Greater,
            (ChoboStatus::Checking, _) => std::cmp::Ordering::Less,
            (_, ChoboStatus::Checking) => std::cmp::Ordering::Greater,
            _ => std::cmp::Ordering::Equal,
        }
    });

    println!("\n📋 진행 중인 프로젝트\n");

    for project in &projects {
        let status_icon = match project.status {
            ChoboStatus::Planning => "📝",
            ChoboStatus::Designing => "🎨",
            ChoboStatus::Checking => "🔍",
            ChoboStatus::Completed => "✅",
        };

        let status_text = match project.status {
            ChoboStatus::Planning => "기획 중",
            ChoboStatus::Designing => "설계 중",
            ChoboStatus::Checking => "검증 중",
            ChoboStatus::Completed => "완료",
        };

        println!("{} {} - {} (생성: {})",
            status_icon,
            project.name,
            status_text,
            project.created_at
        );
    }

    println!("\n총 {}개 프로젝트", projects.len());

    Ok(())
}

/// 프로젝트 보관
pub fn run_archive(name: &str) -> Result<(), String> {
    let project_path = get_project_path(name);
    let archive_path = PathBuf::from(ARCHIVE_DIR);

    // 프로젝트 확인
    if !project_path.exists() {
        return Err(format!("프로젝트 '{}'을(를) 찾을 수 없습니다.", name));
    }

    // 보관 디렉토리 생성
    fs::create_dir_all(&archive_path)
        .map_err(|e| format!("보관 디렉토리를 생성할 수 없습니다: {}", e))?;

    // 완료 상태 확인
    let status = get_project_status(&project_path);
    if status != ChoboStatus::Completed {
        println!("⚠️  아직 완료되지 않은 프로젝트입니다.");
        print!("정말 보관하시겠습니까? (y/N): ");
        use std::io::Write;
        std::io::stdout().flush().unwrap();

        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        if !input.trim().to_lowercase().starts_with('y') {
            println!("취소되었습니다.");
            return Ok(());
        }
    }

    // 보관 (이동)
    let dest = archive_path.join(&name);
    fs::rename(&project_path, &dest)
        .map_err(|e| format!("보관할 수 없습니다: {}", e))?;

    println!("✅ 프로젝트를 보관했습니다: {}", dest.display());

    Ok(())
}

/// CLI 진입점
pub fn run_chobo_command(args: &[String]) -> Result<(), String> {
    if args.is_empty() {
        run_list()?;
        return Ok(());
    }

    match args[0].as_str() {
        "plan" => {
            if args.len() < 2 {
                return Err("사용법: /gido:chobo plan {프로젝트명}".to_string());
            }
            run_plan(&args[1])
        }
        "design" => {
            if args.len() < 2 {
                return Err("사용법: /gido:chobo design {프로젝트명}".to_string());
            }
            run_design(&args[1])
        }
        "check" => {
            if args.len() < 2 {
                return Err("사용법: /gido:chobo check {프로젝트명}".to_string());
            }
            run_check(&args[1])
        }
        "report" => {
            if args.len() < 2 {
                return Err("사용법: /gido:chobo report {프로젝트명}".to_string());
            }
            run_report(&args[1])
        }
        "list" => run_list(),
        "archive" => {
            if args.len() < 2 {
                return Err("사용법: /gido:chobo archive {프로젝트명}".to_string());
            }
            run_archive(&args[1])
        }
        _ => {
            Err(format!("알 수 없는 명령어: {}\n사용 가능한 명령어: plan, design, check, report, list, archive", args[0]))
        }
    }
}
```

---

## ⚙️ 설정 파일

### `.gido/config/chobo.toml`

```toml
[chobo]
# 프로젝트 저장 디렉토리
projects_dir = ".gido/chobo"

# 템플릿 디렉토리
templates_dir = ".gido/templates"

# 보관 디렉토리
archive_dir = ".gido/chobo/archive"

# 에디터 (비어있으면 시스템 기본값 사용)
# Linux: nano, vim
# macOS: code, vim
# Windows: code, notepad
editor = null

# 기본 언어 (ko, en, ja, zh)
language = "ko"

# 날짜 형식 (strftime 형식)
date_format = "%Y-%m-%d"

# 프로젝트명 규칙
[chobo.naming]
# 최소 길이
min_length = 2
# 최대 길이
max_length = 50
# 허용되는 문자 (정규식)
allowed_chars = "^[a-zA-Z0-9가-힣-_]+$"

# 템플릿 변수
[chobo.variables]
# 기본 작성자 (비어있으면 시스템 사용자명 사용)
default_author = null
# 타임존
timezone = "Local"
```

---

## 📖 명령어 가이드

### `.gido/modules/main/gido/commands/chobo.md`

```markdown
---
name: chobo
description: 초보자용 간소화 PDCA 방법론
tags: [pdca, planning, beginner]
---

# 초보자용 기획 (chobo)

비개발자, PM, 기획자를 위한 간단한 프로젝트 기획 도구입니다.

## 🎯 특징

- **간단한 4단계 PDCA**: Plan → Design → Check → Act
- **비개발자 친화적**: 기술 지식 없이 사용 가능
- **마크다운 기반**: 모든 문서가 읽기 쉬운 마크다운
- **체계적 가이드**: 템플릿이 단계별로 안내

## 📝 PDCA 단계

| 단계 | 명령어 | 출력물 | 설명 |
|------|--------|--------|------|
| **Plan** | `plan {name}` | `plan.md` | 프로젝트 기획서 작성 |
| **Design** | `design {name}` | `design.md` | 화면/데이터/기술 설계 |
| **Check** | `check {name}` | `check.md` | 구현 검증 및 문제점 파악 |
| **Act** | `report {name}` | `report.md` | 완료 보고 및 배운 점 정리 |

## 사용법

### 1. 기획 시작

```bash
/gido:chobo plan 내-프로젝트
```

프로젝트 기획서가 생성되고 에디터가 열립니다.

### 2. 설계 작성

```bash
/gido:chobo design 내-프로젝트
```

기획서를 바탕으로 설계서를 작성합니다.

### 3. 검증

```bash
/gido:chobo check 내-프로젝트
```

구현 현황을 검증하고 문제점을 정리합니다.

### 4. 완료 보고

```bash
/gido:chobo report 내-프로젝트
```

프로젝트 완료 보고서를 작성합니다.

### 5. 진행 현황

```bash
/gido:chobo list
```

모든 프로젝트의 진행 상태를 확인합니다.

### 6. 보관

```bash
/gido:chobo archive 내-프로젝트
```

완료된 프로젝트를 보관함으로 이동합니다.

## 예시

```bash
# 새 프로젝트 시작
/gido:chobo plan 쇼핑몰-사이트

# 기획 완료 후 설계
/gido:chobo design 쇼핑몰-사이트

# 개발 완료 후 검증
/gido:chobo check 쇼핑몰-사이트

# 최종 보고
/gido:chobo report 쇼핑몰-사이트

# 현황 확인
/gido:chobo list

# 완료 후 보관
/gido:chobo archive 쇼핑몰-사이트
```

## 파일 구조

```
.gido/chobo/
├── 쇼핑몰-사이트/
│   ├── plan.md      # 기획서
│   ├── design.md    # 설계서
│   ├── check.md     # 검증서
│   └── report.md    # 완료 보고
└── archive/         # 보관된 프로젝트
```

## 팁

1. **단계 순서대로 진행**: Plan → Design → Check → Act 순서를 따르세요
2. **바로 수정**: 각 문서는 언제든 수정 가능합니다
3. **프로젝트명**: 영어, 한글, 숫자, 하이픈 조합을 추천합니다
4. **버전 관리**: `.gido/chobo/` 디렉토리를 Git으로 관리하면 좋습니다
```

---

## 📦 구현 작업 순서

| 단계 | 작업 | 파일 | 상태 |
|------|------|------|:----:|
| 1 | 명령어 모듈 생성 | `src/commands/chobo.rs` | ⬜ |
| 2 | 의존성 추가 | `Cargo.toml` (chrono, whoami) | ⬜ |
| 3 | 메인에 등록 | `src/main.rs` | ⬜ |
| 4 | 모듈 연결 | `src/commands/mod.rs` | ⬜ |
| 5 | 기획 템플릿 | `.gido/templates/chobo-plan.template.md` | ⬜ |
| 6 | 설계 템플릿 | `.gido/templates/chobo-design.template.md` | ⬜ |
| 7 | 검증 템플릿 | `.gido/templates/chobo-check.template.md` | ⬜ |
| 8 | 리포트 템플릿 | `.gido/templates/chobo-report.template.md` | ⬜ |
| 9 | 설정 파일 | `.gido/config/chobo.toml` | ⬜ |
| 10 | 명령어 가이드 | `.gido/modules/main/gido/commands/chobo.md` | ⬜ |
| 11 | 테스트 | `tests/commands/test_chobo.rs` | ⬜ |
| 12 | 통합 테스트 | 전체 워크플로우 | ⬜ |

---

## 🔗 관련 링크

- [bkit 백업](/mnt/d/DEV/KLIC-SpecDriven/backup/.bkit-claude-code/)
- [PDCA 방법론](https://en.wikipedia.org/wiki/PDCA)
- [GIDO 헌법](.gido/config/constitution.toml)

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0 | 2026-01-31 | 초기 계획 | Claude |

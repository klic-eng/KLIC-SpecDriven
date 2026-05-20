//! 커맨드 모듈
//! init, browser, tools, update, deps, compliance, spec, status, start, hooks, gap, reverse,
//! impact, watch, ci, lsp, amen, skill, plan, validate, progress, dev, fix, idea, quality, phase,
//! sync, diff, search, list, export, domain, change 등 CLI 명령어 처리

pub mod amen;
pub mod browser;
pub mod ci;
pub mod compliance;
pub mod deps;
pub mod gap;
pub mod hooks;
pub mod impact;
pub mod init;
pub mod lex;
pub mod lsp;
pub mod markdown;
pub mod reverse;
pub mod skill;
pub mod spec;
pub mod start;
pub mod status;
pub mod tools;
pub mod update;
pub mod watch;

// Domain & Change 관리
pub mod change;
pub mod domain;

// Phase 2: Plugin → CLI 동기화 모듈
pub mod dev; // 개발 도구 (tdd, review, verify, worktree)
pub mod fix; // 문제 해결 (build, debug, auto)
pub mod idea; // 아이디어 (brainstorm, hada, tasks)
pub mod phase;
pub mod plan; // 티어 기반 구현 계획
pub mod progress; // 기도북 (스펙 대시보드)
pub mod quality; // 품질 관리 (trust, ddd, security)
pub mod validate; // 스펙 검증 (EARS + RFC 2119) // 9단계 파이프라인

// Phase 3: sdd-tool 유틸리티 모듈 (CLI 독자 수행)
pub mod diff; // 스펙 변경 시각화 (Git)
pub mod export; // 스펙 내보내기 (HTML, JSON, CSV)
pub mod list; // 스펙 목록
pub mod search; // 스펙 검색
pub mod sync; // 스펙-코드 동기화 검증
pub mod template; // 템플릿 동기화

// Phase Web: 웹 대시보드
pub mod web; // 웹 대시보드 서버

// Auto-Fix: 자동 수정
pub mod autofix;

// Mapping: 스펙-코드 매핑 관리
pub mod mapping;

// Quality Gates: CI/CD 품질 게이트
pub mod quality_gates;

// Hada: 인지적 사고 에이전트
pub mod hada;

// MUSE: 자기강화 학습 시스템
pub mod muse;

// Claude: Claude Code 스킬 연동
pub mod claude;

// Auth: OAuth 인증 관리
pub mod auth;

// Sponte: 자율 실험 루프 엔진
pub mod sponte;

// Copula: 지식 그래프 엔진
pub mod copula;

// Harness: scalar-loop invariant enforcement
pub mod harness;

// Phase 2: New Hierarchical Command Handlers
pub mod analyze;
pub mod check;
pub mod code;
pub mod project;
pub mod util;
pub mod workflow;

pub use init::*;

// Domain & Change 관리
pub use change::*;
pub use domain::*;

// Phase 2: Plugin → CLI 동기화

// Phase 3: sdd-tool 유틸리티

// Phase Web: 웹 대시보드

// Auto-Fix: 자동 수정

// Mapping: 스펙-코드 매핑 관리

// Hada: 인지적 사고 에이전트
pub use hada::*;

// Phase 2: New Hierarchical Commands (new handlers)
pub use workflow::*;

#[cfg(test)]
mod requirement_consistency_tests {
    use std::collections::BTreeSet;

    fn fixture_content(name: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("specs")
            .join(name);
        std::fs::read_to_string(path).unwrap()
    }

    fn to_set(items: Vec<String>) -> BTreeSet<String> {
        items.into_iter().collect()
    }

    #[test]
    fn requirement_id_sets_match_between_parsers() {
        for fixture in ["template-mvp.md", "template-core.md", "template-mixed.md"] {
            let content = fixture_content(fixture);

            let expected = to_set(crate::requirement_ids::extract_requirement_ids_from_spec(
                &content,
            ));
            let spec_parse = to_set(
                crate::commands::spec::parse::parse_requirements(&content)
                    .into_iter()
                    .map(|req| req.id)
                    .collect(),
            );
            let gap = to_set(crate::commands::gap::extract_requirement_ids_for_test(
                &content,
            ));
            let web_sync = to_set(
                crate::commands::web::handlers::analysis::extract_spec_requirement_ids_for_test(
                    &content,
                ),
            );

            assert_eq!(
                expected, spec_parse,
                "spec parse mismatch on fixture: {}",
                fixture
            );
            assert_eq!(expected, gap, "gap parser mismatch on fixture: {}", fixture);
            assert_eq!(
                expected, web_sync,
                "web sync parser mismatch on fixture: {}",
                fixture
            );
        }
    }
}

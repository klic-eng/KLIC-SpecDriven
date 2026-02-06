//! 커맨드 모듈
//! init, browser, tools, update, deps, compliance, spec, status, start, hook, gap, reverse,
//! impact, watch, ci, lsp, amen, skill, plan, validate, progress, dev, fix, idea, quality, phase,
//! sync, diff, search, list, export, domain, change 등 CLI 명령어 처리

pub mod init;
pub mod browser;
pub mod tool;
pub mod tools;
pub mod update;
pub mod deps;
pub mod compliance;
pub mod spec;
pub mod status;
pub mod start;
pub mod hook;
pub mod gap;
pub mod reverse;
pub mod impact;
pub mod watch;
pub mod ci;
pub mod lsp;
pub mod amen;
pub mod skill;

// Domain & Change 관리
pub mod domain;
pub mod change;

// Phase 2: Plugin → CLI 동기화 모듈
pub mod plan;       // 티어 기반 구현 계획
pub mod validate;   // 스펙 검증 (EARS + RFC 2119)
pub mod progress;   // 기도북 (스펙 대시보드)
pub mod dev;        // 개발 도구 (tdd, review, verify, worktree)
pub mod fix;        // 문제 해결 (build, debug, auto)
pub mod idea;       // 아이디어 (brainstorm, hada, tasks)
pub mod quality;    // 품질 관리 (trust, ddd, security)
pub mod phase;      // 9단계 파이프라인

// Phase 3: sdd-tool 유틸리티 모듈 (CLI 독자 수행)
pub mod sync;       // 스펙-코드 동기화 검증
pub mod diff;       // 스펙 변경 시각화 (Git)
pub mod search;     // 스펙 검색
pub mod list;       // 스펙 목록
pub mod export;     // 스펙 내보내기 (HTML, JSON, CSV)
pub mod template;   // 템플릿 동기화

// Phase Chobo: 초보자용 PDCA
pub mod chobo;

// Phase Web: 웹 대시보드
pub mod web;        // 웹 대시보드 서버

// Auto-Fix: 자동 수정
pub mod autofix;

// Flow: 병렬 에이전트 오케스트레이션
pub mod flow;

// Mapping: 스펙-코드 매핑 관리
pub mod mapping;

// Phase 2: New Hierarchical Command Handlers
pub mod code;
pub mod check;
pub mod analyze;
pub mod workflow;
pub mod project;
pub mod util;

pub use init::*;
pub use browser::*;
pub use tool::*;
pub use tools::*;
pub use update::*;
pub use deps::*;
pub use compliance::*;
pub use spec::*;
pub use status::*;
pub use start::*;
pub use hook::*;
pub use gap::*;
pub use reverse::*;
pub use impact::*;
pub use watch::*;
pub use ci::*;
pub use lsp::*;
pub use amen::*;
pub use skill::*;

// Domain & Change 관리
pub use domain::*;
pub use change::*;

// Phase 2: Plugin → CLI 동기화
pub use plan::*;
pub use validate::*;
pub use progress::*;
pub use dev::*;
pub use fix::*;
pub use idea::*;
pub use quality::*;
pub use phase::*;

// Phase 3: sdd-tool 유틸리티
pub use sync::*;
pub use diff::*;
pub use search::*;
pub use list::*;
pub use export::*;
pub use template::*;

// Phase Chobo: 초보자용 PDCA
pub use chobo::*;

// Phase Web: 웹 대시보드
pub use web::*;

// Auto-Fix: 자동 수정
pub use autofix::*;

// Flow: 병렬 에이전트 오케스트레이션
pub use flow::*;

// Mapping: 스펙-코드 매핑 관리
pub use mapping::*;

// Phase 2: New Hierarchical Commands (new handlers)
pub use code::*;
pub use check::*;
pub use analyze::*;
pub use workflow::*;
pub use project::*;
pub use util::*;

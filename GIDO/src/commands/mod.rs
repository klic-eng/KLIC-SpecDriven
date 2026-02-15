//! 커맨드 모듈
//! init, browser, tools, update, deps, compliance, spec, status, start, hooks, gap, reverse,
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
pub mod hooks;
pub mod markdown;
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

// Phase 2: New Hierarchical Command Handlers
pub mod code;
pub mod check;
pub mod analyze;
pub mod workflow;
pub mod project;
pub mod util;

pub use init::*;

// Domain & Change 관리
pub use domain::*;
pub use change::*;

// Phase 2: Plugin → CLI 동기화

// Phase 3: sdd-tool 유틸리티

// Phase Chobo: 초보자용 PDCA

// Phase Web: 웹 대시보드

// Auto-Fix: 자동 수정

// Mapping: 스펙-코드 매핑 관리

// Hada: 인지적 사고 에이전트
pub use hada::*;

// Phase 2: New Hierarchical Commands (new handlers)
pub use workflow::*;

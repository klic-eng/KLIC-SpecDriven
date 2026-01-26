//! Impact 타입 정의

use clap::Subcommand;
use std::collections::HashMap;

/// Impact 액션
#[derive(Subcommand, Clone)]
pub enum ImpactAction {
    /// 스펙 변경 영향 분석
    Spec {
        /// 분석할 스펙 이름
        name: String,

        /// 시뮬레이션 모드 (실제 파일 수정 없이 분석만)
        #[arg(long)]
        simulate: bool,

        /// Git 비교 대상 (기본: HEAD, 예: HEAD~1, main, commit-hash)
        #[arg(long, default_value = "HEAD")]
        compare: String,

        /// 현재 상태만 분석 (Git 비교 없이)
        #[arg(long)]
        no_diff: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 파일 변경 영향 분석
    File {
        /// 분석할 파일 경로
        path: String,

        /// 역방향 분석 (이 파일을 사용하는 곳)
        #[arg(long)]
        reverse: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 함수/심볼 변경 영향 분석
    Symbol {
        /// 분석할 심볼 이름 (함수, 클래스, 변수 등)
        name: String,

        /// 검색 경로 (기본: src/)
        #[arg(short, long, default_value = "src")]
        path: String,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 의존성 그래프 생성
    Graph {
        /// 분석 경로 (기본: src/)
        #[arg(default_value = "src")]
        path: String,

        /// 출력 형식 (mermaid, dot)
        #[arg(long, default_value = "mermaid")]
        format: String,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,
    },
}

/// Impact 분석 결과
#[derive(Debug, Clone, Default)]
pub struct ImpactAnalysis {
    /// 분석 대상
    pub target: String,
    /// 직접 영향받는 파일
    pub direct_files: Vec<String>,
    /// 간접 영향받는 파일 (2차 의존성)
    pub indirect_files: Vec<String>,
    /// 영향받는 함수
    pub affected_functions: Vec<String>,
    /// 영향받는 테스트
    pub affected_tests: Vec<String>,
    /// 위험도 점수 (0-100)
    pub risk_score: u32,
    /// 권장 조치
    pub recommendations: Vec<String>,
}

/// 파일 의존성 정보
#[derive(Debug, Clone, Default)]
pub struct FileDependency {
    pub path: String,
    pub imports: Vec<String>,       // 이 파일이 import하는 것
    pub imported_by: Vec<String>,   // 이 파일을 import하는 것
    pub functions: Vec<String>,     // 정의된 함수
    pub calls: Vec<String>,         // 호출하는 함수
}

/// 의존성 그래프
#[derive(Debug, Clone, Default)]
pub struct DependencyGraph {
    pub files: HashMap<String, FileDependency>,
    pub edges: Vec<(String, String)>,  // (from, to)
}

/// 스펙 변경 내역
#[derive(Debug, Clone, Default)]
pub struct SpecChange {
    /// 추가된 요구사항
    pub added: Vec<String>,
    /// 수정된 요구사항 (old, new)
    pub modified: Vec<(String, String)>,
    /// 삭제된 요구사항
    pub removed: Vec<String>,
    /// 변경에서 추출된 키워드
    pub change_keywords: Vec<String>,
}

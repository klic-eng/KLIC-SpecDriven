//! Reverse 타입 정의

use clap::Subcommand;

/// Reverse 액션
#[derive(Subcommand, Clone)]
pub enum ReverseAction {
    /// 코드 스캔 및 스펙 생성
    Scan {
        /// 스캔할 경로 (기본: src/)
        #[arg(default_value = "src")]
        path: String,

        /// 생성할 스펙 이름
        #[arg(short, long)]
        name: Option<String>,

        /// 출력 디렉토리 (기본: .gido/specs/legacy/)
        #[arg(short, long)]
        output: Option<String>,

        /// 최소 신뢰도 (0.0-1.0, 기본: 0.5)
        #[arg(long, default_value = "0.5")]
        min_confidence: f64,

        /// 영문 출력 (한글 문제시 사용)
        #[arg(long)]
        english: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,

        // === Phase 6: SDD-tool 개선 포인트 ===

        /// 심볼만 추출 (스펙 생성 없이 JSON 출력)
        #[arg(long)]
        extract_only: bool,

        /// 기존 스펙과 병합 (새 요소만 추가)
        #[arg(long)]
        merge: bool,

        /// 도메인별 분류 표시
        #[arg(long)]
        show_domains: bool,

        /// 상세 신뢰도 표시 (구조/문서/테스트/네이밍)
        #[arg(long)]
        detailed_confidence: bool,
    },
    /// 바이너리 분석 (ELF/PE/Mach-O)
    Binary {
        /// 분석할 바이너리 파일
        file: String,

        /// 생성할 스펙 이름
        #[arg(short, long)]
        name: Option<String>,

        /// 출력 디렉토리 (기본: .gido/specs/legacy/)
        #[arg(short, long)]
        output: Option<String>,

        /// 문자열 추출
        #[arg(long)]
        strings: bool,

        /// 임포트 함수 표시
        #[arg(long)]
        imports: bool,

        /// 익스포트 함수 표시
        #[arg(long)]
        exports: bool,

        /// 섹션 정보 표시
        #[arg(long)]
        sections: bool,

        /// 전체 정보 표시 (--strings --imports --exports --sections)
        #[arg(short, long)]
        all: bool,

        /// Mermaid 그래프 리포트 생성 (.md)
        #[arg(long)]
        graph: bool,

        /// PDF 리포트 생성 (mmdc/graphviz 필요)
        #[arg(long)]
        pdf: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,

        // === Phase 5.5 새 옵션 ===

        /// Rizin 사용 (고급 분석) - rizin 설치 필요
        #[arg(long)]
        rizin: bool,

        /// Rizin 미사용 강제 (goblin+capstone만)
        #[arg(long)]
        no_rizin: bool,

        /// 특정 함수 CFG 생성 (주소 또는 함수명)
        #[arg(long)]
        cfg: Option<String>,

        /// 디스어셈블리 (주소, 예: 0x1000)
        #[arg(long)]
        disasm: Option<String>,

        /// 헥스 덤프 (주소:길이, 예: 0x1000:64)
        #[arg(long)]
        hexdump: Option<String>,

        /// 크로스 레퍼런스 조회 (주소)
        #[arg(long)]
        xrefs: Option<String>,

        /// 출력 형식 (dot, mermaid, json)
        #[arg(long, default_value = "mermaid")]
        format: String,
    },
    /// 생성된 스펙 리뷰
    Review {
        /// 리뷰할 스펙 이름 (없으면 전체)
        name: Option<String>,
    },
    /// 스펙 승인
    Approve {
        /// 승인할 스펙 이름
        name: String,
    },
    /// Draft 스펙 최종 확정
    Finalize {
        /// 확정할 스펙 이름 (없으면 승인된 전체)
        name: Option<String>,
    },
    /// 지원 언어 목록
    Languages,
}

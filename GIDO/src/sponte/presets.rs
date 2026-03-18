use super::metric::GuardDef;

#[derive(Debug, Clone)]
pub struct Preset {
    pub name: &'static str,
    pub description: &'static str,
    pub metric_command: &'static str,
    pub extract_pattern: &'static str,
    pub direction: &'static str,
    pub time_budget_seconds: u64,
    pub constraints: Vec<String>,
    pub suggested_targets: &'static str,
    pub guards: Vec<GuardDef>,
}

pub fn list_presets() -> Vec<Preset> {
    vec![
        Preset {
            name: "frontend",
            description: "프론트엔드 UI 자율 개선 (agent-browser 기반)",
            metric_command: "node eval/collect_metrics.js",
            extract_pattern: r"ui_score:\s*(\d+\.?\d*)",
            direction: "higher_is_better",
            time_budget_seconds: 60,
            constraints: vec![
                "API 호출 구조 변경 금지".to_string(),
                "Tailwind 클래스만 사용".to_string(),
            ],
            suggested_targets: "src/components/*.tsx",
            guards: vec![],
        },
        Preset {
            name: "sql",
            description: "SQL 쿼리 최적화",
            metric_command: "python eval/run_benchmark.py",
            extract_pattern: r"execution_time_ms:\s*(\d+\.?\d*)",
            direction: "lower_is_better",
            time_budget_seconds: 10,
            constraints: vec![
                "결과 정확도 유지".to_string(),
                "인덱스 변경 금지".to_string(),
            ],
            suggested_targets: "queries/*.sql",
            guards: vec![],
        },
        Preset {
            name: "skill",
            description: "SKILL.md 자율 개선 (테스트 통과율 기반)",
            metric_command: "python eval/skill_eval_runner.py",
            extract_pattern: r"pass_rate:\s*(\d+\.?\d*)",
            direction: "higher_is_better",
            time_budget_seconds: 120,
            constraints: vec![
                "SKILL.md만 수정".to_string(),
                "frontmatter 변경 금지".to_string(),
                "500줄 이하 유지".to_string(),
            ],
            suggested_targets: "SKILL.md",
            guards: vec![],
        },
        Preset {
            name: "prompt",
            description: "프롬프트 튜닝 (LLM 출력 품질 점수)",
            metric_command: "python eval/prompt_eval.py",
            extract_pattern: r"quality_score:\s*(\d+\.?\d*)",
            direction: "higher_is_better",
            time_budget_seconds: 60,
            constraints: vec![],
            suggested_targets: "prompts/*.md",
            guards: vec![],
        },
        Preset {
            name: "build",
            description: "빌드 최적화 (빌드 시간 + 번들 크기)",
            metric_command: "bash eval/build_benchmark.sh",
            extract_pattern: r"build_time_ms:\s*(\d+\.?\d*)",
            direction: "lower_is_better",
            time_budget_seconds: 180,
            constraints: vec!["기능 손실 금지".to_string()],
            suggested_targets: "webpack.config.js, vite.config.ts",
            guards: vec![GuardDef {
                name: "test_pass".to_string(),
                command: "cargo test 2>&1 | tail -1".to_string(),
                extract_pattern: r"(\d+) passed".to_string(),
                minimum: Some(1.0),
                maximum: None,
            }],
        },
        Preset {
            name: "api",
            description: "API 성능 최적화 (응답 시간)",
            metric_command: "python eval/api_benchmark.py",
            extract_pattern: r"avg_response_ms:\s*(\d+\.?\d*)",
            direction: "lower_is_better",
            time_budget_seconds: 30,
            constraints: vec!["API 인터페이스 변경 금지".to_string()],
            suggested_targets: "src/handlers/*.rs",
            guards: vec![],
        },
        Preset {
            name: "test-coverage",
            description: "테스트 커버리지 최적화",
            metric_command: "cargo test -- --nocapture 2>&1 | tee run.log && cargo llvm-cov --json",
            extract_pattern: r#""line_percent":\s*(\d+\.?\d*)"#,
            direction: "higher_is_better",
            time_budget_seconds: 120,
            constraints: vec!["기존 테스트 삭제 금지".to_string()],
            suggested_targets: "tests/*.rs",
            guards: vec![],
        },
        Preset {
            name: "fix",
            description: "빌드 에러 반복 수정 (에러 0 도달까지)",
            metric_command: "cargo build 2>&1 | grep -c '^error\\[' || echo 0",
            extract_pattern: r"(\d+)",
            direction: "lower_is_better",
            time_budget_seconds: 120,
            constraints: vec![
                "기존 테스트 삭제 금지".to_string(),
                "한 번에 하나의 에러만 수정".to_string(),
            ],
            suggested_targets: "src/**/*.rs",
            guards: vec![],
        },
        Preset {
            name: "debug",
            description: "특정 테스트 통과까지 가설 기반 디버깅",
            metric_command: "cargo test {{TEST_TARGET}} 2>&1 | grep -c 'test result: ok' || echo 0",
            extract_pattern: r"(\d+)",
            direction: "higher_is_better",
            time_budget_seconds: 120,
            constraints: vec![
                "관련 없는 코드 변경 금지".to_string(),
                "테스트 자체를 수정하지 않음".to_string(),
            ],
            suggested_targets: "src/**/*.rs",
            guards: vec![],
        },
    ]
}

pub fn get_preset(name: &str) -> Option<Preset> {
    list_presets().into_iter().find(|p| p.name == name)
}

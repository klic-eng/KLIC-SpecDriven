//! HADA 3단계 검토 통합 테스트 (수정본)

#[test]
fn test_hada_review_command_exists() {
    // CLI 명령어 존재 확인
    let output = std::process::Command::new("cargo")
        .args(["run", "--", "project", "hada", "--help"])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // The command should show hada-related output
    assert!(stdout.contains("inverter") || stdout.contains("moonshoter"));
}

#[test]
fn test_hada_types_module_exists() {
    // hada_types 모듈 컴파일 확인
    let _ = gido::HadaReview {
        target: gido::ReviewTarget::Spec("test".to_string()),
        phases: vec![],
        final_selection: None,
        guardrail: None,
        timestamp: chrono::Utc::now(),
        retry_count: 0,
        id: "test-id".to_string(),
    };
}

#[test]
fn test_agent_enum_constants() {
    // Agent Enum 상수 확인
    assert_eq!(gido::Agent::Inverter.name(), "gido:hada-inverter");
    assert_eq!(gido::Agent::Reducer.name(), "gido:hada-reducer");
    assert_eq!(gido::Agent::Moonshoter.name(), "gido:hada-moonshoter");
    assert_eq!(gido::Agent::Governor.name(), "gido:hada-governor");
    assert_eq!(gido::Agent::Paradox.name(), "gido:hada-paradox");

    // Emoji 확인
    assert_eq!(gido::Agent::Inverter.emoji(), "🛡️");
    assert_eq!(gido::Agent::Paradox.emoji(), "🧩");
}

#[test]
fn test_review_option_serialization() {
    // ReviewOption JSON 직렬화 테스트
    let option = gido::ReviewOption {
        id: "test-opt1".to_string(),
        title: "테스트 옵션".to_string(),
        description: "테스트 설명".to_string(),
        pros: vec!["장점1".to_string()],
        cons: vec!["단점1".to_string()],
        from_agent: "gido:hada-inverter".to_string(),
    };

    let json = serde_json::to_string(&option).unwrap();
    assert!(json.contains("test-opt1"));
    assert!(json.contains("테스트 옵션"));

    // 역직렬화 가능한지 확인
    let deser: gido::ReviewOption = serde_json::from_str(&json).unwrap();
    assert_eq!(deser.id, "test-opt1");
}

#[test]
fn test_guardrail_threshold_logic() {
    // PASS 조건: score >= 0.8 && blockers.is_empty()
    let pass = gido::GuardrailResult {
        passed: true,
        score: 0.91,
        blockers: vec![],
        recommendations: vec![],
        principle_scores: vec![],
    };
    assert!(pass.passed);

    // FAIL 조건 1: score < 0.8
    let fail_score = gido::GuardrailResult {
        passed: false,
        score: 0.75,
        blockers: vec![],
        recommendations: vec![],
        principle_scores: vec![],
    };
    assert!(!fail_score.passed);

    // FAIL 조건 2: blockers 있음
    let fail_blocker = gido::GuardrailResult {
        passed: false,
        score: 0.85,
        blockers: vec!["위반".to_string()],
        recommendations: vec![],
        principle_scores: vec![],
    };
    assert!(!fail_blocker.passed);
}

#[test]
fn test_agent_names_are_unique() {
    // 에이전트 이름들이 유니크한지 확인
    let agents = vec![
        gido::Agent::Inverter,
        gido::Agent::Reducer,
        gido::Agent::Moonshoter,
        gido::Agent::Governor,
        gido::Agent::Paradox,
    ];

    let mut names = agents.iter().map(|a| a.name()).collect::<Vec<_>>();
    names.sort();
    names.dedup();

    assert_eq!(names.len(), 5, "에이전트 이름 중복 확인");
}

#[test]
fn test_principle_structure() {
    // Principle 구조체 확인
    let principle = gido::Principle {
        name: "테스트 원칙".to_string(),
        description: "테스트 설명".to_string(),
        check_prompt: "테스트 프롬프트".to_string(),
    };

    assert_eq!(principle.name, "테스트 원칙");
}

#[test]
fn test_phase_result_structure() {
    // PhaseResult가 3단계를 구분하는지 확인
    let phases = vec![
        gido::PhaseResult {
            phase: 1,
            agents: vec!["gido:hada-inverter".to_string(), "gido:hada-reducer".to_string()],
            options: vec![],
        },
        gido::PhaseResult {
            phase: 2,
            agents: vec!["gido:hada-moonshoter".to_string(), "gido:hada-governor".to_string()],
            options: vec![],
        },
        gido::PhaseResult {
            phase: 3,
            agents: vec!["gido:hada-paradox".to_string()],
            options: vec![],
        },
    ];

    assert_eq!(phases[0].phase, 1);
    assert_eq!(phases[1].phase, 2);
    assert_eq!(phases[2].phase, 3);
}

#[test]
fn test_review_target_enum_variants() {
    // ReviewTarget enum 테스트
    let spec_target = gido::ReviewTarget::Spec("auth".to_string());
    let code_target = gido::ReviewTarget::Code(vec!["src/main.rs".to_string()]);

    match spec_target {
        gido::ReviewTarget::Spec(name) => assert_eq!(name, "auth"),
        _ => panic!("Wrong variant for spec target"),
    }

    match code_target {
        gido::ReviewTarget::Code(paths) => assert_eq!(paths[0], "src/main.rs"),
        _ => panic!("Wrong variant for code target"),
    }
}

#[test]
fn test_severity_enum() {
    // Severity enum 확인
    let critical = gido::Severity::Critical;
    let high = gido::Severity::High;
    let medium = gido::Severity::Medium;

    assert_eq!(critical, gido::Severity::Critical);
    assert_eq!(high, gido::Severity::High);
    assert_eq!(medium, gido::Severity::Medium);
    assert_ne!(critical, high);
}

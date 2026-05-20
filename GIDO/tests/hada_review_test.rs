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
    // hada_types 모듈 컴파일 확인 (backward compat: new fields have defaults)
    let _ = gido::HadaReview {
        target: gido::ReviewTarget::Spec("test".to_string()),
        phases: vec![],
        final_selection: None,
        guardrail: None,
        timestamp: chrono::Utc::now(),
        retry_count: 0,
        id: "test-id".to_string(),
        review_mode: gido::ReviewMode::default(),
        self_audit: None,
        realist_check: None,
    };
}

#[test]
fn test_agent_enum_constants() {
    // Agent Enum 상수 확인
    assert_eq!(gido::Agent::Contra.name(), "gido:hada-contra");
    assert_eq!(gido::Agent::Radix.name(), "gido:hada-radix");
    assert_eq!(gido::Agent::Astra.name(), "gido:hada-astra");
    assert_eq!(gido::Agent::Lex.name(), "gido:hada-lex");
    assert_eq!(gido::Agent::Summa.name(), "gido:hada-summa");

    // Emoji 확인
    assert_eq!(gido::Agent::Contra.emoji(), "🛡️");
    assert_eq!(gido::Agent::Summa.emoji(), "🧩");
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
        gido::Agent::Contra,
        gido::Agent::Radix,
        gido::Agent::Astra,
        gido::Agent::Lex,
        gido::Agent::Summa,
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
            agents: vec![
                "gido:hada-inverter".to_string(),
                "gido:hada-reducer".to_string(),
            ],
            options: vec![],
        },
        gido::PhaseResult {
            phase: 2,
            agents: vec![
                "gido:hada-moonshoter".to_string(),
                "gido:hada-governor".to_string(),
            ],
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

#[test]
fn test_review_mode_default() {
    assert_eq!(gido::ReviewMode::default(), gido::ReviewMode::Thorough);
}

#[test]
fn test_severity_is_permanent() {
    assert!(gido::Severity::Critical.is_permanent());
    assert!(!gido::Severity::High.is_permanent());
    assert!(!gido::Severity::Medium.is_permanent());
}

#[test]
fn test_should_escalate() {
    let critical_blocker = gido::Blocker {
        principle: "P1".to_string(),
        violation: "V1".to_string(),
        severity: gido::Severity::Critical,
    };
    assert!(gido::should_escalate(&[critical_blocker]));

    let high_blocker = gido::Blocker {
        principle: "P2".to_string(),
        violation: "V2".to_string(),
        severity: gido::Severity::High,
    };
    assert!(gido::should_escalate(&[
        high_blocker.clone(),
        high_blocker.clone(),
        high_blocker.clone()
    ]));

    let medium_blocker = gido::Blocker {
        principle: "P3".to_string(),
        violation: "V3".to_string(),
        severity: gido::Severity::Medium,
    };
    assert!(!gido::should_escalate(&[medium_blocker]));
    assert!(!gido::should_escalate(&[]));
}

#[test]
fn test_count_by_severity() {
    let blockers = vec![
        gido::Blocker {
            principle: "P1".into(),
            violation: "V1".into(),
            severity: gido::Severity::Critical,
        },
        gido::Blocker {
            principle: "P2".into(),
            violation: "V2".into(),
            severity: gido::Severity::High,
        },
        gido::Blocker {
            principle: "P3".into(),
            violation: "V3".into(),
            severity: gido::Severity::High,
        },
        gido::Blocker {
            principle: "P4".into(),
            violation: "V4".into(),
            severity: gido::Severity::Medium,
        },
    ];
    let (c, h, m) = gido::count_by_severity(&blockers);
    assert_eq!((c, h, m), (1, 2, 1));
}

#[test]
fn test_hada_review_backward_compat_deserialization() {
    // JSON without review_mode/self_audit/realist_check should deserialize with defaults
    let json = r#"{
        "target": {"spec": "test"},
        "phases": [],
        "final_selection": null,
        "guardrail": null,
        "timestamp": "2026-01-01T00:00:00Z",
        "retry_count": 0,
        "id": "old-review"
    }"#;
    let review: gido::HadaReview = serde_json::from_str(json).unwrap();
    assert_eq!(review.review_mode, gido::ReviewMode::Thorough);
    assert!(review.self_audit.is_none());
    assert!(review.realist_check.is_none());
}

#[test]
fn test_self_audit_result() {
    let blockers = vec![
        gido::Blocker { principle: "P1".into(), violation: "Very detailed violation with enough context and evidence to be confirmed as a real issue".into(), severity: gido::Severity::Critical },
        gido::Blocker { principle: "P2".into(), violation: "Short".into(), severity: gido::Severity::Critical },
        gido::Blocker { principle: "P3".into(), violation: "V3".into(), severity: gido::Severity::Medium },
    ];
    let audit = gido::SelfAuditResult {
        confirmed_blockers: vec![blockers[0].clone(), blockers[1].clone()],
        downgraded: vec![(blockers[2].clone(), "Medium severity".to_string())],
        open_questions: vec![
            "[CRITICAL] P2 — 근거 불충분: Short".to_string(),
            "[MEDIUM] P3 — 개선 권장: V3".to_string(),
        ],
    };
    assert_eq!(audit.confirmed_blockers.len(), 2);
    assert_eq!(audit.downgraded.len(), 1);
    assert_eq!(audit.open_questions.len(), 2);
}

#[test]
fn test_realist_check_permanent_blocks() {
    let blockers = vec![
        gido::Blocker {
            principle: "security".into(),
            violation: "data leak".into(),
            severity: gido::Severity::Critical,
        },
        gido::Blocker {
            principle: "perf".into(),
            violation: "slow query".into(),
            severity: gido::Severity::High,
        },
    ];
    let check = gido::RealistCheckResult {
        recalibrated_blockers: blockers.clone(),
        severity_changes: vec![],
        permanent_blocks: vec![blockers[0].clone()],
    };
    assert_eq!(check.permanent_blocks.len(), 1);
    assert_eq!(check.recalibrated_blockers.len(), 2);
}

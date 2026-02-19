# Self-Correction System Design (RESEEK-inspired)

## Overview

GIDO/MUSE 시스템에 RESEEK 스타일 Self-Correction 기능을 추가하여:
1. 제안 품질 향상 (나쁜 제안 자동 필터링)
2. 사용자 경험 개선 (실패 시 "왜 + 어떻게" 가이드)
3. 학습 강화 (거부된 제안에서 학습)

## Goals

- **즉시 적용**: Quality Gate 피드백 개선 (구체적 교정 지시)
- **단기**: `muse suggest --self-correct` 구현
- **중기**: feedback.jsonl 수집 → 다음 suggest에 반영

## Architecture

```
┌─────────────────────────────────────────────┐
│            SelfCorrectionEngine              │
│  ├── ValidationRule[] (검증 규칙들)          │
│  ├── FeedbackTemplate[] (피드백 템플릿)      │
│  │                                          │
│  ├── validate(suggestion) → ValidationResult│
│  │       ├── Pass → 제안 저장                │
│  │       ├── Fail → InstructiveFeedback 생성│
│  │       └── NeedsCorrection → 자동 교정    │
│  │                                          │
│  └── generate_feedback(failure) → Feedback  │
└─────────────────────────────────────────────┘
```

## Components

### 1. InstructiveFeedback

```rust
pub struct InstructiveFeedback {
    /// 무엇이 문제인지
    pub issue: String,
    /// 왜 문제인지 (규칙 ID 등)
    pub reason: String,
    /// 어떻게 고쳐야 하는지 (단계별)
    pub corrections: Vec<CorrectionStep>,
    /// 예시 (선택)
    pub example: Option<String>,
    /// 관련 문서/링크 (선택)
    pub references: Vec<String>,
}

pub struct CorrectionStep {
    pub step: String,        // "1. 테스트 작성"
    pub description: String, // "테스트할 기능을 단일 함수로..."
    pub command: Option<String>, // "cargo test --lib <test_name>"
}
```

### 2. ValidationRule

```rust
pub struct ValidationRule {
    pub id: String,
    pub name: String,
    pub severity: Severity, // Critical, High, Medium, Low
    pub check: fn(&Suggestion, &ValidationContext) -> ValidationResult,
}

pub enum ValidationResult {
    Pass,
    Fail(InstructiveFeedback),
    NeedsCorrection { feedback: InstructiveFeedback, auto_fix: bool },
}
```

### 3. FeedbackTemplate

```rust
pub struct FeedbackTemplate {
    pub rule_id: String,
    pub issue: String,
    pub reason: String,
    pub corrections: Vec<CorrectionStep>,
    pub example: Option<String>,
}

// 사전 정의된 템플릿들
const FEEDBACK_TEMPLATES: &[FeedbackTemplate] = &[
    FeedbackTemplate {
        rule_id: "K-TDD-001",
        issue: "테스트가 먼저 작성되지 않음",
        reason: "Constitution K-TDD-001 위반 - 프로덕션 코드 전 테스트 필수",
        corrections: vec![
            CorrectionStep {
                step: "1. 실패하는 테스트 작성",
                description: "테스트할 기능에 대한 단일 테스트 함수 작성",
                command: None,
            },
            CorrectionStep {
                step: "2. 테스트 실행 확인",
                description: "테스트가 실패하는지 확인 (RED 단계)",
                command: Some("cargo test --lib <test_name>"),
            },
            CorrectionStep {
                step: "3. 최소 구현",
                description: "테스트를 통과하는 최소 코드 작성 (GREEN 단계)",
                command: None,
            },
        ],
        example: Some(r#"// tests/auth_test.rs
#[test]
fn test_login_success() {
    let result = auth::login("user", "pass");
    assert!(result.is_ok());
}"#),
    },
    // ... more templates
];
```

## Data Flow

### 1. Quality Gate Check

```
User: gido gate check
       │
       ↓
QualityGate.evaluate()
       │
       ├── Pass → ✓ Success
       │
       └── Fail → SelfCorrectionEngine.generate_feedback()
                        │
                        ↓
                  InstructiveFeedback 출력
                        │
                        ↓
                  대화형 옵션 (무시/수정/중단)
```

### 2. MUSE Suggest with Self-Correction

```
User: gido muse suggest --self-correct
       │
       ↓
AnalysisEngine.analyze_all() → patterns
       │
       ↓
GeneratorEngine.generate_all() → suggestions
       │
       ↓
SelfCorrectionEngine.validate_all(suggestions)
       │
       ├── Valid → suggestions 저장
       │
       ├── Correctable → 자동 교정 후 저장
       │
       └── Invalid → InstructiveFeedback + 제외
       │
       ↓
최종 suggestions + feedback.jsonl 기록
```

## File Structure

```
GIDO/src/muse/
├── self_correction/
│   ├── mod.rs           # 모듈 진입점 + SelfCorrectionEngine
│   ├── rules.rs         # ValidationRule 정의
│   ├── templates.rs     # FeedbackTemplate 상수
│   └── validator.rs     # 검증 로직
│
├── feedback.rs          # 기존 피드백 시스템 (확장)
│
└── generators/
    └── engine.rs        # GeneratorEngine (self-correct 통합)

.gido/muse/
├── feedback.jsonl       # 피드백 기록 (기존)
└── corrections.jsonl    # 교정 기록 (신규)
```

## Implementation Phases

### Phase 1: Quality Gate Feedback (즉시)
- [ ] `InstructiveFeedback` 구조체 정의
- [ ] `FeedbackTemplate` 템플릿 10개 작성
- [ ] `quality_gates.rs`에 피드백 통합

### Phase 2: MUSE Self-Correction (단기)
- [ ] `SelfCorrectionEngine` 구현
- [ ] `muse suggest --self-correct` CLI 추가
- [ ] 검증 규칙 5개 구현

### Phase 3: Feedback Learning (중기)
- [ ] `corrections.jsonl` 저장 로직
- [ ] 과거 피드백 기반 템플릿 추천
- [ ] 신뢰도 자동 조정

## Template Examples

### K-TDD-001: Test First

```
⚠️ K-TDD-001 위반: 테스트가 먼저 작성되지 않음

원인: Constitution 규칙 K-TDD-001 - 프로덕션 코드 전 테스트 필수

해결 방법:
1. 실패하는 테스트 작성
   - 테스트할 기능에 대한 단일 테스트 함수 작성
2. 테스트 실행 확인
   $ cargo test --lib <test_name>
3. 최소 구현
   - 테스트를 통과하는 최소 코드 작성

예시:
```rust
#[test]
fn test_feature() {
    let result = module::function(input);
    assert!(result.is_ok());
}
```
```

### K-SEC-001: No Hardcoded Secrets

```
⚠️ K-SEC-001 위반: 시크릿 하드코딩 감지

원인: Constitution 규칙 K-SEC-001 - 시크릿 코드 금지

해결 방법:
1. 시크릿을 환경 변수로 이동
   $ echo "API_KEY=xxx" >> .env
2. 코드에서 환경 변수 사용
   let api_key = std::env::var("API_KEY")?;
3. .gitignore에 .env 추가
   $ echo ".env" >> .gitignore

예시:
```rust
// ❌ 잘못됨
let api_key = "sk-proj-xxxxx";

// ✅ 올바름
let api_key = std::env::var("API_KEY")
    .expect("API_KEY not set");
```
```

## Success Criteria

1. Quality Gate 실패 시 90% 이상의 케이스에서 구체적 피드백 제공
2. `muse suggest --self-correct` 실행 시 잘못된 제안 50% 감소
3. 사용자 피드백 기반 신뢰도 자동 조정 구현

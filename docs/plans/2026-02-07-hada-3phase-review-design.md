# HADA 3단계 검토 워크플로우 설계 (수정본)

> 스펙/코드 작성 후 HADA 인지적 사고 3단계 검토를 통해 반복개선을 수행하는 워크플로우

**변경 이력:**
- v1: 초기 설계
- v2: 논리적 검토 후 수정 (3단계 구조 재정의, Guardrail 실제 구현)

## 목차
1. [개요](#개요)
2. [워크플로우 구조](#워크플로우-구조)
3. [에이전트 역할](#에이전트-역할)
4. [구현 상세](#구현-상세)
5. [데이터 구조](#데이터-구조)
6. [CLI 인터페이스](#cli-인터페이스)
7. [파일 구조](#파일-구조)

---

## 개요

### 목적
- **품질 보증 강화**: 스펙/코드의 결함, 리스크, 누락을 체계적으로 발견
- **의사결정 지원**: 다각적 관점에서 최적 방안 선택
- **창의적 개선**: 기존 접근 방식 비판 및 더 나은 대안 발견
- **반복개선**: Gate 통과 시 충분한 품질 달성까지 순환

### 실행 시점
- 스펙 작성 직후 (`gido spec new` 완료 시)
- 코드 작성 직후 (`git commit` 전, PR 전)

### 실행 방법 3가지
1. **자동**: 명령어 완료 후 자동 시작
2. **수동**: `gido project hada review <target>`
3. **Hook**: git pre-commit에서 자동 실행 (`HADA_SKIP=1`로 건너뛰기)

---

## 워크플로우 구조

### 전체 흐름도 (수정본)

```
┌─────────────────────────────────────────────────────────────┐
│                    스펙/코드 작성 완료                        │
└──────────────────────┬──────────────────────────────────────┘
                       │
         ┌─────────────┴─────────────┐
         │                             │
         ▼                             ▼
    ┌─────────────┐           ┌─────────────┐
    │  Phase 1    │           │  Phase 2    │
    │ Inverter→   │           │ Moonshoter  │
    │ Reducer     │           │    ‖       │
    │  (순차)     │           │ Governor    │
    └──────┬──────┘           └──────┬──────┘
           │                        │
    선택지 2개                선택지 2개
           │                        │
           └────────────┬───────────┘
                       │
                       ▼
              ┌─────────────────┐
              │   Phase 3      │
              │   Paradox만    │
              │ (종합 조율)    │
              └────────┬────────┘
                       │
                선택지 1개
                       │
                       ▼
         ┌─────────────────────────┐
         │      선택지 5개 취합      │
         │  • 1단계: 2개             │
         │  • 2단계: 2개             │
         │  • 3단계: 1개             │
         └────────────┬────────────┘
                       │
                       ▼
         ┌─────────────────────────┐
         │    사용자가 1개 선택      │
         └────────────┬────────────┘
                       │
                       ▼
         ┌─────────────────────────┐
         │  Paradox Guardrail       │
         │  - 원칙별 LLM 검증        │
         │  - blockers 식별         │
         │  - PASS / NEEDS_REVIEW   │
         └────────────┬────────────┘
                       │
       ┌──────────────┴──────────────┐
       │                             │
    PASS                       NEEDS_REVIEW
       │                             │
       ▼                             ▼
  [완료/커밋]                  보완 지침 제시
                                    ↓
                              1단계부터 재시작
```

### 핵심 수정사항

| 수정 전 | 수정 후 | 이유 |
|---------|---------|------|
| 1,2,3단계 동시 병렬 | 1,2단계 병렬 → 3단계 순차 | Paradox가 1,2단계 결과 필요 |
| 3단계: Inverter → Governor → Paradox | 3단계: Paradox만 | 중복 제거, 논리적 타당성 |
| 에이전트 이름 기반 점수 | 원칙별 LLM 검사 | 실제 원칙 준수 여부 판정 |

### 각 단계별 상세 (수정본)

| 단계 | 실행 방식 | 에이전트 | 선택지 수 | 목적 |
|------|----------|----------|-----------|------|
| 1단계 | 순차 | Inverter → Reducer | 2개 | 리스크 식별 → 보수적 대안 |
| 2단계 | 병렬 | Moonshoter ‖ Governor | 2개 | 혁신 대안 + 점진적 대안 |
| 3단계 | 순차 | Paradox만 | 1개 | 충돌 조율 → 균형적 대안 |

---

## 에이전트 역할

### 에이전트별 정의

| 에이전트 | 역할 | 입력 | 출력 | 선택지 생성 |
|----------|------|------|------|-------------|
| **Inverter** | 리스크 식별자 | 과제 | 위험 목록 | ❌ 선택지 안 만듦 |
| **Reducer** | 해결책 생성자 | Inverter의 위험 목록 | 보수적 대안 | ✅ 1개 선택지 |
| **Moonshoter** | 혁신 대안 생성자 | 과제, 제약조건 | 혁신적 대안 | ✅ 1개 선택지 |
| **Governor** | 원칙 검토자 | 과제, 팀 원칙 | 점진적 대안 | ✅ 1개 선택지 |
| **Paradox** | 종합 조율자 | 1,2단계 선택지 4개 | Conflict Map, 균형적 대안 | ✅ 1개 선택지 |

### 역할 분리 논리

**1단계 (Inverter → Reducer):**
```
Inverter: "이 계획이 망할 수 있는 독이 든 사과는?"
  → 출력: [기술 부채, 시장 타이밍 부적, 리소스 고갈]

Reducer: "식별된 리스크를 회피하는 보수적 접근은?"
  → 출력: [MVP 범위 축소 후 검증] (선택지 1)
```

**2단계 (Moonshoter ‖ Governor):**
```
Moonshoter: "기존 방식 사용 금지, 10X 달성 방법은?"
  → 출력: [음성 인식 + AI 자동완성] (선택지 3)

Governor: "팀 원칙과 일치하는 점진적 접근은?"
  → 출력: [기존 UI 개선, 점진적 기능 추가] (선택지 4)
```

**3단계 (Paradox만):**
```
Paradox: "충돌하는 4개 선택지의 균형적 조합은?"
  입력: [1] 보수적, [2] 실증적, [3] 혁신적, [4] 점진적
  → Conflict Map: "속도 vs 안정성"
  → Tri-Strategy: [안전 우선], [균형 최적], [극단적 도약]
  → Guardrail: 원칙별 검증
  → 출력: [MVP + 핵심 혁신 조합] (선택지 5)
```

---

## 구현 상세

### 명령어 구조

```bash
# 수동 실행
gido project hada review <target>         # 스펙 또는 파일 검토
gido project hada review --spec <name>   # 스펙 검토
gido project hada review --code <path>   # 코드 검토

# JSON 모드 (CI/CD용)
gido project hada review --spec <name> --json

# 자동 실행 (스펙 작성 후)
gido spec new <name> --hada-review       # 자동으로 HADA 검토

# Hook 건너뛰기
HADA_SKIP=1 git commit                   # 검토 건너뛰고 커밋
```

### 병렬 실행 로직

```rust
// 1,2단계 병렬 실행
let (phase1_result, phase2_result) = tokio::join!(
    execute_phase1(task),  // Inverter → Reducer (순차)
    execute_phase2(task),   // Moonshoter ‖ Governor (병렬)
);

// 3단계는 1,2단계 결과를 입력으로 받아 순차 실행
let phase3_result = execute_phase3(task, &phase1?, &phase2?).await?;
```

### Paradox Guardrail 실제 구현

```rust
struct GuardrailResult {
    passed: bool,
    score: f64,
    blockers: Vec<Blocker>,        // 구체적 위반 내용
    recommendations: Vec<String>,
    principle_scores: Vec<(String, f64)>,
}

struct Blocker {
    principle: String,             // "사용자 가치 최우선"
    violation: String,            // "선택지가 사용자 경험을 저해함"
    severity: Severity,            // Critical | High | Medium
}

// 원칙별 LLM 검사
async fn run_guardrail(
    selection: &ReviewOption,
    principles: &[Principle],
    context: &str,
) -> GuardrailResult {
    let mut scores = Vec::new();
    let mut blockers = Vec::new();

    for principle in principles {
        // LLM 호출로 원칙 준수 여부 검사
        let check = check_principle_compliance(selection, principle, context).await?;

        if check.violation.is_some() {
            blockers.push(Blocker {
                principle: principle.name.clone(),
                violation: check.violation.unwrap(),
                severity: check.severity,
            });
        }

        scores.push((principle.name.clone(), check.score));
    }

    let avg_score = scores.iter().map(|(_, s)| s).sum::<f64>() / scores.len() as f64;
    let passed = avg_score >= 0.8 && blockers.is_empty();

    GuardrailResult {
        passed,
        score: avg_score,
        blockers: blockers.iter().map(|b| format!("{}: {}", b.principle, b.violation)).collect(),
        recommendations: generate_improvements(&blockers, &scores),
        principle_scores: scores,
    }
}
```

### LLM 캐싱 전략

```rust
use lru::LruCache;
use std::sync::Mutex;

lazy_static! {
    static ref AGENT_CACHE: Mutex<LruCache<String, AgentResponse>> =
        Mutex::new(LruCache::new(100)); // 100개 캐시
}

pub async fn execute_agent(request: &AgentRequest) -> Result<AgentResponse, String> {
    let cache_key = format!("{}:{}",
        request.agent,
        md5(&request.context + &request.task)
    );

    // 캐시 확인
    {
        let mut cache = AGENT_CACHE.lock().unwrap();
        if let Some(cached) = cache.get(&cache_key) {
            return Ok(cached.clone());
        }
    }

    // API 호출
    let response = call_llm_api(request).await?;

    // 캐시 저장
    {
        let mut cache = AGENT_CACHE.lock().unwrap();
        cache.put(cache_key, response.clone());
    }

    Ok(response)
}
```

### 반복개선 흐름

```rust
let max_retries = 3;

for retry_count in 0..max_retries {
    // 1,2단계 병렬 실행
    let (phase1, phase2) = tokio::join!(
        execute_phase1(task),
        execute_phase2(task),
    );

    // 3단계 실행 (1,2단계 결과 입력)
    let phase3 = execute_phase3(task, &phase1?, &phase2?).await?;

    // 선택지 수집
    let all_options = collect_options(&[phase1, phase2, phase3]);

    // 사용자 선택
    let selected = prompt_user_selection(&all_options)?;

    // Guardrail 판정 (원칙별 LLM 검사)
    let result = run_guardrail(&selected, &principles, context).await?;

    if result.passed {
        save_review(&result);
        break; // 완료
    } else {
        // 보완 지침 제시
        show_improvements(&result.recommendations);

        if retry_count + 1 >= max_retries {
            return Err("최대 재시도 초과".to_string());
        }

        // 대기 후 재시작
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}
```

---

## 데이터 구조

### HadaReview

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HadaReview {
    pub target: ReviewTarget,
    pub phases: Vec<PhaseResult>,
    pub final_selection: Option<Selection>,
    pub guardrail: Option<GuardrailResult>,
    pub timestamp: DateTime<Utc>,
    pub retry_count: u32,
    pub id: String,  // UUID 추가 (파일명 충돌 방지)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReviewTarget {
    #[serde(rename = "spec")]
    Spec(String),
    #[serde(rename = "code")]
    Code(Vec<String>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseResult {
    #[serde(rename = "phase")]
    pub phase: u8,
    #[serde(rename = "agents")]
    pub agents: Vec<String>,
    #[serde(rename = "options")]
    pub options: Vec<ReviewOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewOption {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "title")]
    pub title: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "pros")]
    pub pros: Vec<String>,
    #[serde(rename = "cons")]
    pub cons: Vec<String>,
    #[serde(rename = "from_agent")]
    pub from_agent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Selection {
    #[serde(rename = "option_id")]
    pub option_id: String,
    #[serde(rename = "reason")]
    pub reason: String,
    #[serde(rename = "confidence")]
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardrailResult {
    #[serde(rename = "passed")]
    pub passed: bool,
    #[serde(rename = "score")]
    pub score: f64,
    #[serde(rename = "blockers")]
    pub blockers: Vec<String>,
    #[serde(rename = "recommendations")]
    pub recommendations: Vec<String>,
    #[serde(rename = "principle_scores")]
    pub principle_scores: Vec<(String, f64)>,
}

// 원칙 정의
#[derive(Debug, Clone)]
pub struct Principle {
    pub name: String,
    pub description: String,
    pub check_prompt: String,
}

// 에이전트 이름 Enum (타입 안전성)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Agent {
    Inverter,
    Reducer,
    Moonshoter,
    Governor,
    Paradox,
}

impl Agent {
    pub fn name(&self) -> &'static str {
        match self {
            Agent::Inverter => "gido:hada-inverter",
            Agent::Reducer => "gido:hada-reducer",
            Agent::Moonshoter => "gido:hada-moonshoter",
            Agent::Governor => "gido:hada-governor",
            Agent::Paradox => "gido:hada-paradox",
        }
    }
}
```

---

## CLI 인터페이스

### 출력 예시 (수정본)

```bash
$ gido project hada review --spec auth

═══════════════════════════════════════════════════════════
HADA 3단계 검토 - auth
═══════════════════════════════════════════════════════════

🔄 1,2단계 병렬 실행 중...

═══ Phase 1: Inverter → Reducer ═══
🛡️  Phase 1.1: The Inverter
   질문: 이 계획이 망할 수 있는 독이 든 사과는?
   분석 결과: [기술 부채, 시장 타이밍 부적, 리소스 고갈]

🔬  Phase 1.2: The Reducer
   질문: 식별된 리스크를 회피하는 보수적 접근은?
   대안: [MVP 범위 축소 후 검증]

═══ Phase 2: Moonshoter ║ Governor ═══
🚀  Phase 2.1: The Moonshoter (병렬)
   질문: 기존 방식 사용 금지, 10X 달성 방법은?
   대안: [음성 인식 + AI 자동완성]

 ║
📜  Phase 2.2: The Governor (병렬)
   질문: 팀 원칙과 일치하는 점진적 접근은?
   대안: [기존 UI 개선, 점진적 기능 추가]

═══ Phase 3: Paradox 종합 ═══
🧩  The Paradox Orchestrator
   입력: [1] 보수적, [2] 실증적, [3] 혁신적, [4] 점진적

   Conflict Map: "속도 vs 안정성"
   • [1][2][4]: 안정성 우선
   • [3][5]: 속도 + 균형

   Tri-Strategy Options:
   • 안전 우선 - 리스크 0% 지향
   • 균형 최적 - 사실 기반 효율
   • 극단적 도약 - 10X 성장 전략

   최종: [MVP + 핵심 혁신 조합]

═══════════════════════════════════════════════════════════
Paradox 종합
═══════════════════════════════════════════════════════════

📋 최종 5개 선택지:
  [1] 보수적 접근 (1단계)
  [2] 실증적 접근 (1단계)
  [3] 혁신적 접근 (2단계)
  [4] 점진적 접근 (2단계)
  [5] 균형적 접근 (3단계) ⭐ Paradox 추천

? 선택하세요 (1-5): 5

✅ 선택: 균형적 접근

📜 Guardrail 검증 (원칙별 LLM 검사 중...):
  ✓ 사용자 가치 최우선 (0.95)
  ✓ 기술적 탁월성 추구 (0.87)
  ✓ 투명한 의사결정 (0.92)

🎉 PASS! (score: 0.91)

Review 결과 저장: .gido/data/hada/reviews/auth-a3f2c8d9-20260207-143052.json
```

---

## 파일 구조

```
.gido/
├── data/
│   └── hada/
│       ├── reviews/
│       │   ├── auth-a3f2c8d9-20260207-143052.json  # UUID 추가
│       │   └── payment-b1e4f7a2-20260207-150231.json
│       ├── cache/
│       │   └── agent_responses.lru              # LLM 캐시
│       └── config.toml                         # HADA 설정
```

### 설정 (`.gido/data/hada/config.toml`)

```toml
[hada]
# 자동 실행 여부
auto_run_after_spec = true
auto_run_before_commit = true

# Gate 판정 기준
pass_threshold = 0.8
max_retries = 3

# 원칙 정의
[[hada.principles]]
name = "사용자 가치 최우선"
description = "모든 결정은 사용자 가치를 최우선으로 고려"
check_prompt = "이 선택지가 사용자 경험을 저해하지 않는가?"

[[hada.principles]]
name = "기술적 탁월성 추구"
description = "기술적 부채를 피하고 탁월성을 유지"
check_prompt = "이 선택지가 기술적 부채를 초래하지 않는가?"

[[hada.principles]]
name = "투명한 의사결정"
description = "의사결정 과정과 근거가 투명해야 함"
check_prompt = "이 선택지의 근거가 명확하게 설명되는가?"

# 캐시 설정
[hada.cache]
enabled = true
max_size = 100
ttl_seconds = 3600
```

---

## 구현 우선순위

### Phase 1: 기본 구조
1. `HadaReview` 액션 추가 (`review` 서브커맨드)
2. 데이터 구조 정의 (Agent Enum 추가)
3. 기본 CLI 틀 구현

### Phase 2: 1,2단계 병렬 실행
1. 1단계: Inverter → Reducer 순차 실행 (리스크 식별 → 보수적 대안)
2. 2단계: Moonshoter ‖ Governor 병렬 실행 (혁신 + 점진적)
3. 선택지 수집 및 표시

### Phase 3: 3단계 Paradox 실행
1. Paradox만 단독 실행 (1,2단계 결과 입력)
2. Conflict Map + Tri-Strategy 분석
3. 균형적 대안 1개 생성

### Phase 4: Paradox Guardrail 실제 구현
1. 원칙별 LLM 검사 로직
2. blockers 구체적 식별
3. 개선 권장사항 생성

### Phase 5: 반복개선 루프
1. 보완 지침 구체적 생성
2. 자동 재시작 루프
3. max_retries 제한

### Phase 6: 성능 최적화
1. LLM 캐싱 전략 (lru crate)
2. 파일명 UUID 추가
3. dialoguer + tokio 호환 (spawn_blocking)

### Phase 7: 자동 실행 통합
1. `gido spec new` 후 자동 실행
2. git pre-commit hook 연동
3. `HADA_SKIP` 환경변수 지원

---

## 기술적 난이도

| 구성요소 | 난이도 | 이유 |
|----------|--------|------|
| 병렬 실행 (1,2단계) | Medium | tokio::join! 사용 |
| Paradox 종합 (3단계) | Medium | 1,2단계 결과 의존 |
| Guardrail LLM 검사 | High | 비동기 호출, 에러 처리 |
| dialoguer + tokio 호환 | Medium | spawn_blocking 사용 |
| LLM 캐싱 | Medium | lru crate + lazy_static |

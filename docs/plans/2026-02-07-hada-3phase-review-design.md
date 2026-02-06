# HADA 3단계 검토 워크플로우 설계

> 스펙/코드 작성 후 HADA 인지적 사고 3단계 검토를 통해 반복개선을 수행하는 워크플로우

## 목차
1. [개요](#개요)
2. [워크플로우 구조](#워크플로우-구조)
3. [구현 상세](#구현-상세)
4. [데이터 구조](#데이터-구조)
5. [CLI 인터페이스](#cli-인터페이스)
6. [파일 구조](#파일-구조)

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

### 전체 흐름도

```
┌─────────────────────────────────────────────────────────────┐
│                    스펙/코드 작성 완료                        │
└──────────────────────┬──────────────────────────────────────┘
                       │
         ┌─────────────┼─────────────┐
         │             │             │
         ▼             ▼             ▼
    ┌─────────────────────────────────────────┐
    │         1단계 ║ 2단계 ║ 3단계            │
    │           (동시 병렬 실행)               │
    └─────────────────────────────────────────┘
         │             │             │
    ┌────┴────┐   ┌───┴────┐   ┌───┴────┐
    ▼         ▼   ▼        ▼   ▼        ▼
┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐
│Inverter→│→│Reducer │ │Moonshot│→│Governor│
│Reducer  │ │        │ │   ‖   │ │   →    │
│선택지2  │ │        │ │Governor│ │Paradox │
└────────┘ └────────┘ └────────┘ │선택지1 │
                              └────────┘
         │             │             │
         └─────────────┼─────────────┘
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
         │    사용자가 1개 선택      │  ← 또는 Paradox 추천
         └────────────┬────────────┘
                       │
                       ▼
         ┌─────────────────────────┐
         │  Paradox Guardrail       │
         │  - 원칙 검증              │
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

### 각 단계별 상세

| 단계 | 실행 방식 | 에이전트 | 선택지 수 | 목적 |
|------|----------|----------|-----------|------|
| 1단계 | 순차 | Inverter → Reducer | 2개 | 리스크 + 사실검증 |
| 2단계 | 병렬 | Moonshoter ‖ Governor | 2개 | 혁신 + 원칙 |
| 3단계 | 순차 | Inverter → Governor → Paradox | 1개 | 심화 조율 + 최종 결정 |

---

## 구현 상세

### 명령어 구조

```bash
# 수동 실행
gido project hada review <target>         # 스펙 또는 파일 검토
gido project hada review --spec <name>   # 스펙 검토
gido project hada review --code <path>   # 코드 검토

# 자동 실행 (스펙 작성 후)
gido spec new <name> --hada-review       # 자동으로 HADA 검토

# Hook 건너뛰기
HADA_SKIP=1 git commit                   # 검토 건너뛰고 커밋
```

### 에이전트별 선택지 생성 로직

**1단계 (선택지 2개):**
```
Inverter → Reducer 순차 실행
- Inverter: "이 계획이 망할 수 있는 독이 든 사과는?"
- Reducer: "이것이 사실인가, 가정인가? 5번 왜? 체인"
→ 2개 대안: [보수적 접근, 실증적 접근]
```

**2단계 (선택지 2개):**
```
Moonshoter ‖ Governor 병렬 실행
- Moonshoter: "기존 방식 사용 금지, 10X 달성 방법"
- Governor: "기존 원칙과 일관성 있는가?"
→ 2개 대안: [혁신적 접근, 점진적 접근]
```

**3단계 (선택지 1개):**
```
Inverter → Governor → Paradox 순차 실행
- Inverter: "이 선택의 되돌릴 수 없는 결정은?"
- Governor: "팀 핵심 원칙과 부합하는가?"
- Paradox: "Conflict Map + Tri-Strategy 종합"
→ 1개 대안: [균형적 접근]
```

### Paradox Guardrail (Gate 판정)

```rust
struct GuardrailResult {
    passed: bool,
    score: f64,           // 0.0 ~ 1.0
    blockers: Vec<String>, // 통과 못한 이유
    recommendations: Vec<String>,
}

// 판정 기준
if score >= 0.8 && blockers.is_empty() {
    PASS → 완료/커밋
} else {
    NEEDS_REVIEW → 보완 지침 + 1단계 재시작
}
```

### 반복개선 흐름

```rust
loop {
    // 1,2,3단계 동시 실행
    let options = execute_parallel_phases();

    // 5개 중 1개 선택
    let selected = user_select_or_paradox_recommend(options);

    // Gate 판정
    let result = paradox_guardrail(selected);

    if result.passed {
        break; // 완료
    } else {
        // 보완 지침 제시
        show_improvements(&result.recommendations);
        // 자동 재시작
        continue;
    }
}
```

---

## 데이터 구조

### HadaReview

```rust
#[derive(Debug, Clone, Serialize)]
pub struct HadaReview {
    pub target: ReviewTarget,
    pub phases: Vec<PhaseResult>,
    pub final_selection: Option<Selection>,
    pub guardrail: GuardrailResult,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub enum ReviewTarget {
    Spec(String),              // 스펙 이름
    Code(Vec<String>),         // 파일 경로들
}

#[derive(Debug, Clone, Serialize)]
pub struct PhaseResult {
    pub phase: u8,                    // 1, 2, 3
    pub agents: Vec<String>,          // ["gido:hada-inverter", ...]
    pub options: Vec<ReviewOption>,   // 선택지들
}

#[derive(Debug, Clone, Serialize)]
pub struct ReviewOption {
    pub id: String,                   // "phase1-opt1"
    pub title: String,
    pub description: String,
    pub pros: Vec<String>,
    pub cons: Vec<String>,
    pub from_agent: String,           // "gido:hada-inverter"
}

#[derive(Debug, Clone, Serialize)]
pub struct Selection {
    pub option_id: String,
    pub reason: String,
    pub confidence: f64,              // 0.0 ~ 1.0
}

#[derive(Debug, Clone, Serialize)]
pub struct GuardrailResult {
    pub passed: bool,
    pub score: f64,
    pub blockers: Vec<String>,
    pub recommendations: Vec<String>,
    pub principle_scores: Vec<(String, f64)>, // [(원칙명, 점수)]
}
```

---

## CLI 인터페이스

### 출력 예시

```bash
$ gido project hada review --spec auth

═══════════════════════════════════════════════════════════
HADA 3단계 검토 - auth
═══════════════════════════════════════════════════════════

🔄 1,2,3단계 동시 실행 중...

═══ 1단계: Inverter → Reducer ═══
📊 선택지 2개:
  [1] 보수적 접근
      • MVP 범위 축소 후 검증
      • 기술 부채 최소화
      • 단점: 시간 소요

  [2] 실증적 접근
      • 데이터 기반 단계적 개선
      • A/B 테스트 병행
      • 단점: 초기 리소스 필요

═══ 2단계: Moonshoter ║ Governor ═══
📊 선택지 2개:
  [3] 혁신적 접근
      • 음성 인식 + AI 자동완성
      • 10배 빠른 입력
      • 단점: 기술적 리스크

  [4] 점진적 접근
      • 기존 UI 개선
      • 점진적 기능 추가
      • 단점: 경쟁사 대비 열위

═══ 3단계: Inverter → Governor → Paradox ═══
📊 선택지 1개:
  [5] 균형적 접근
      • MVP + 핵심 혁신 조합
      • 리스크 관리 + 성장 동시 달성

═══════════════════════════════════════════════════════════
Paradox 종합
═══════════════════════════════════════════════════════════

🎯 Conflict Map: "속도 vs 안정성"
   • [1][2][4]: 안정성 우선
   • [3][5]: 속도 + 균형

📋 최종 5개 선택지:
  [1] 보수적 접근 (1단계)
  [2] 실증적 접근 (1단계)
  [3] 혁신적 접근 (2단계)
  [4] 점진적 접근 (2단계)
  [5] 균형적 접근 (3단계) ⭐ Paradox 추천

? 선택하세요 (1-5): 5

✅ 선택: 균형적 접근

📜 Guardrail 검증:
  ✓ 사용자 가치 최우선 (0.95)
  ✓ 기술적 탁월성 추구 (0.87)
  ✓ 투명한 의사결정 (0.92)

🎉 PASS! (score: 0.91)

Review 결과 저장: .gido/hada/reviews/auth-20260207-143052.json
```

---

## 파일 구조

```
.gido/
├── hada/
│   ├── reviews/
│   │   ├── auth-20260207-143052.json
│   │   └── payment-20260207-150231.json
│   ├── config.toml           # HADA 설정
│   └── templates/
│       ├── spec-review.md
│       └── code-review.md
```

### 설정 (`.gido/hada/config.toml`)

```toml
[hada]
# 자동 실행 여부
auto_run_after_spec = true
auto_run_before_commit = true

# Gate 판정 기준
pass_threshold = 0.8
max_retries = 3

# 에이전트 설정
[agents]
inverter = "gido:hada-inverter"
reducer = "gido:hada-reducer"
moonshoter = "gido:hada-moonshoter"
governor = "gido:hada-governor"
paradox = "gido:hada-paradox"
```

---

## 구현 우선순위

### Phase 1: 기본 구조
1. `HadaReview` 액션 추가 (`review` 서브커맨드)
2. 데이터 구조 정의
3. 기본 CLI 틀 구현

### Phase 2: 3단계 병렬 실행
1. 1단계: Inverter → Reducer 순차 실행
2. 2단계: Moonshoter ‖ Governor 병렬 실행
3. 3단계: Inverter → Governor → Paradox 순차 실행
4. 선택지 수집 및 표시

### Phase 3: Paradox 종합 및 Gate
1. 선택지 5개 취합
2. 사용자 선택 인터페이스
3. Paradox Guardrail 판정 로직
4. PASS/FAIL 분기 처리

### Phase 4: 반복개선
1. 보완 지침 생성
2. 자동 재시작 루프
3. max_retries 제한

### Phase 5: 자동 실행 통합
1. `gido spec new` 후 자동 실행
2. git pre-commit hook 연동
3. `HADA_SKIP` 환경변수 지원

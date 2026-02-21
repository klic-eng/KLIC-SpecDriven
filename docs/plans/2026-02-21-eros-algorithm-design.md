# 에로스 알고리즘 설계: 결핍 기반 순환 탐색

> 날짜: 2026-02-21
> 상태: 승인됨 (v2 - 검토 반영)
> 영향 범위: gap analyze, MUSE, 스킬 진화

## 개요

플라톤 향연의 에로스 알고리즘을 GIDO에 적용한다.
핵심: **결핍을 인식 → 해소 → 새로운 결핍 발견 → 순환**

적용 영역 2개:
1. **스펙 결핍**: `gido analyze gap`에 디오티마 사다리 + 순환 추적 내장
2. **스킬 결핍**: MUSE 스킬 성숙도에 동일한 사다리 + 순환 적용

## 설계 원칙

- **옵션 아님, 기본 동작**: `--ladder`, `--history` 같은 플래그 없음. `gido analyze gap`이 항상 사다리+이력+정책 포함
- **레거시 호환**: `--flat` 플래그로 기존 평면 분석 가능, `--json` 플래그로 CI 파이프라인 대응
- **자동 결정**: 종료 정책은 티어에서 자동 결정, 별도 설정 불필요
- **백그라운드 학습**: MUSE 결핍 패턴 학습은 gap analyze 실행 시 자동
- **Web API 하위호환**: 기존 응답 필드 유지, 새 필드 추가 방식 (additive)

---

## 섹션 1: 디오티마 사다리 - Gap Analyze 확장

### 레이어 구조

```
Layer 5: 준수 (Compliance)          G-COR-CONST, G-STR
  "헌법/법률/표준을 따르는가?"
  ▲ Layer 4 통과 시 unlock

Layer 4: 테스트 (Verification)      G-TER
  "검증 계획이 있는가?"
  ▲ Layer 3 통과 시 unlock

Layer 3: 보안/제약 (Security)       G-SER, G-COR (G-COR-CONST 제외), G-ECR, G-SNR-SEC
  "보안과 제약조건을 다루는가?"
  ▲ Layer 2 통과 시 unlock

Layer 2: 비기능 (Non-Functional)    G-PER, G-QUR, G-SNR-PERF, G-SNR-REL
  "성능/품질 요구사항이 있는가?"
  ▲ Layer 1 통과 시 unlock

Layer 1: 데이터/인터페이스 (Data)   G-DAR, G-SIR, G-UIR, G-BIR-API
  "데이터 모델과 인터페이스가 정의되었는가?"
  ▲ Layer 0 통과 시 unlock

Layer 0: 기능 (Functional)          G-SFR
  "기본 기능이 스펙에 있고 구현되었는가?"
```

### 전체 접두사 매핑 테이블

| 접두사 | 레이어 | 비고 |
|--------|--------|------|
| G-SFR | Layer 0 (기능) | |
| G-DAR | Layer 1 (데이터) | |
| G-SIR | Layer 1 (데이터) | |
| G-UIR | Layer 1 (데이터) | UI도 인터페이스 |
| G-BIR-API | Layer 1 (데이터) | API 인터페이스 |
| G-PER | Layer 2 (비기능) | |
| G-QUR | Layer 2 (비기능) | |
| G-SNR-PERF | Layer 2 (비기능) | |
| G-SNR-REL | Layer 2 (비기능) | |
| G-SER | Layer 3 (보안) | |
| G-COR | Layer 3 (보안) | G-COR-CONST 제외 |
| G-ECR | Layer 3 (보안) | 시스템/배포 제약 |
| G-SNR-SEC | Layer 3 (보안) | |
| G-TER | Layer 4 (테스트) | |
| G-COR-CONST | Layer 5 (준수) | 헌법 준수 |
| G-STR | Layer 5 (준수) | 표준 준수 |
| G-PMR | 사다리 제외 | 관리(비기술) |
| G-PSR | 사다리 제외 | 지원(비기술) |

### 접두사 분류 규칙 (C1 해결)

**긴 접두사 우선 매칭**: 분류 시 접두사 길이 내림차순으로 매칭한다.

```rust
/// 접두사→레이어 매핑 (긴 접두사 먼저 검사)
const PREFIX_MAP: &[(&str, DiotimaLayer)] = &[
    // 긴 접두사 먼저 (G-COR-CONST before G-COR)
    ("G-COR-CONST", DiotimaLayer::Compliance),
    ("G-BIR-API",   DiotimaLayer::Data),
    ("G-SNR-PERF",  DiotimaLayer::NonFunctional),
    ("G-SNR-REL",   DiotimaLayer::NonFunctional),
    ("G-SNR-SEC",   DiotimaLayer::Security),
    // 짧은 접두사
    ("G-SFR",       DiotimaLayer::Functional),
    ("G-DAR",       DiotimaLayer::Data),
    ("G-SIR",       DiotimaLayer::Data),
    ("G-UIR",       DiotimaLayer::Data),
    ("G-PER",       DiotimaLayer::NonFunctional),
    ("G-QUR",       DiotimaLayer::NonFunctional),
    ("G-SER",       DiotimaLayer::Security),
    ("G-COR",       DiotimaLayer::Security),
    ("G-ECR",       DiotimaLayer::Security),
    ("G-TER",       DiotimaLayer::Verification),
    ("G-STR",       DiotimaLayer::Compliance),
];

/// 사다리 제외 접두사 (관리/지원 - 비기술)
const EXCLUDED_PREFIXES: &[&str] = &["G-PMR", "G-PSR"];
```

### 레이어 unlock 규칙

- 하위 레이어 match_rate >= 70% → 다음 레이어 unlock
- **빈 레이어 자동 통과 (H1 해결)**: 해당 레이어에 요구사항이 0개면 match_rate = 100%로 처리하고 자동 unlock
- 각 레이어는 해당 접두사의 요구사항 존재 여부 + 구현 여부 검사
- 레이어별 결핍 리포트 생성

### 데이터 구조

```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum DiotimaLayer {
    Functional,      // Layer 0: G-SFR
    Data,            // Layer 1: G-DAR, G-SIR, G-UIR, G-BIR-API
    NonFunctional,   // Layer 2: G-PER, G-QUR, G-SNR-PERF, G-SNR-REL
    Security,        // Layer 3: G-SER, G-COR, G-ECR, G-SNR-SEC
    Verification,    // Layer 4: G-TER
    Compliance,      // Layer 5: G-COR-CONST, G-STR
}

pub struct DiotimaAnalysis {
    pub spec_name: String,
    pub current_layer: u8,              // 0-5
    pub layers: Vec<LayerResult>,
    pub deficiencies: Vec<Deficiency>,
    pub timestamp: DateTime<Utc>,
    pub excluded_requirements: Vec<String>, // G-PMR, G-PSR 등 사다리 제외 항목
}

pub struct LayerResult {
    pub layer: DiotimaLayer,
    pub match_rate: f64,                // 요구사항 0개면 100.0
    pub unlocked: bool,
    pub requirement_ids: Vec<String>,
    pub missing_count: usize,
    pub matched_count: usize,
    pub is_empty: bool,                 // 요구사항 0개 여부
}

pub struct Deficiency {
    pub id: String,
    pub layer: DiotimaLayer,
    pub category: String,               // 접두사 (G-SFR, G-DAR 등)
    pub description: String,
    pub severity: DeficiencySeverity,    // MUST/SHOULD/MAY
    pub status: DeficiencyStatus,
    pub discovered_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DeficiencySeverity {
    Must,       // MUST/SHALL - 필수
    Should,     // SHOULD - 권장
    May,        // MAY - 선택
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DeficiencyStatus {
    Open,              // 발견됨, 미해소
    Resolved,          // 해소됨
    NewlyDiscovered,   // 이번 실행에서 새로 발견
    Backlogged,        // 범위 잠금 시 백로그 (ScopeLocked 네이밍 충돌 회피)
}
```

---

## 섹션 2: 순환 추적 시스템

### 저장 구조

```
.gido/data/deficiency/
├── history.jsonl          # 결핍 이벤트 로그 (append-only, 출처 - Source of Truth)
├── current.json           # 현재 열린 결핍 스냅샷 (파생 캐시, history에서 재구축 가능)
└── cycles/
    └── {spec_name}.json   # 스펙별 순환 이력 요약 (파생 캐시)
```

**정합성 규칙 (M1 해결)**: `history.jsonl`이 유일한 출처(Source of Truth). `current.json`과 `cycles/`는 `history.jsonl`에서 파생되는 캐시. 불일치 시 `history.jsonl`에서 재구축:

```rust
/// current.json 재구축
pub fn rebuild_current_from_history(history_path: &Path) -> Vec<Deficiency> {
    // history.jsonl을 순차 읽어서 Discovered → Open, Resolved → 제거
    // 최종 남은 Open 상태가 current.json
}
```

### 첫 실행 마이그레이션

gap analyze 첫 실행 시 `.gido/data/deficiency/` 디렉토리 자동 생성. 별도 init 명령 불필요:

```rust
fn ensure_deficiency_dir() -> Result<PathBuf> {
    let dir = gido_paths::data_dir().join("deficiency");
    fs::create_dir_all(&dir)?;
    fs::create_dir_all(dir.join("cycles"))?;
    Ok(dir)
}
```

### 이벤트 모델

```rust
#[derive(Serialize, Deserialize)]
pub struct DeficiencyEvent {
    pub event_id: String,
    pub spec_name: String,
    pub event_type: DeficiencyEventType,
    pub deficiency: Deficiency,
    pub layer: DiotimaLayer,
    pub timestamp: DateTime<Utc>,
    pub cycle: u32,
}

#[derive(Serialize, Deserialize)]
pub enum DeficiencyEventType {
    Discovered,    // 결핍 발견
    Resolved,      // 결핍 해소
    Escalated,     // 상위 레이어로 새 결핍 발생
}

pub struct ErosCycle {
    pub spec_name: String,
    pub cycle_number: u32,
    pub started_at: DateTime<Utc>,
    pub current_layer: DiotimaLayer,
    pub resolved_count: usize,
    pub escalated_count: usize,
    pub total_deficiencies: usize,
}
```

### 순환 동작

1. gap analyze 실행 → Layer 0부터 분석
2. 결핍 발견 시 `Discovered` 이벤트 저장
3. 다음 실행에서 이전 결핍과 비교:
   - 해소됨 → `Resolved` 이벤트
   - 레이어 통과 → 상위 레이어 분석 → `Escalated` 이벤트
4. Layer 5 도달 시 cycle 완료, cycle+1 시작 (전체 재스캔)

### 순환 기아 방지 (M3 해결)

- **최대 순환 횟수**: 기본 5회. 5회 순환 후에도 Sufficient 미달 시 자동으로 Maintenance 모드 전환
- **수확 체감 감지**: 연속 3회 순환에서 해소 건수가 이전 대비 줄어들면 Maintenance 전환 제안

```rust
const MAX_CYCLES: u32 = 5;
const DIMINISHING_RETURNS_WINDOW: u32 = 3;

fn should_suggest_maintenance(cycles: &[ErosCycle]) -> bool {
    if cycles.len() < DIMINISHING_RETURNS_WINDOW as usize { return false; }
    let recent: Vec<_> = cycles.iter().rev().take(3).collect();
    // 최근 3회 순환에서 해소 건수가 계속 감소하면 true
    recent[0].resolved_count <= recent[1].resolved_count
        && recent[1].resolved_count <= recent[2].resolved_count
}
```

---

## 섹션 3: 에로스 순환 종료 메커니즘

### 종료 모드

```rust
pub struct ErosCyclePolicy {
    pub mode: CycleMode,
    pub threshold: CycleThreshold,
    pub contract: Option<CompletionContract>,
}

pub enum CycleMode {
    Active,         // 탐색 중
    Sufficient,     // 충분 - 임계값 도달
    Backlogged,     // 범위 잠금 - 기록만 (네이밍 통일)
    Maintenance,    // 유지 모드 - 안정화 목표
}

pub struct CycleThreshold {
    pub min_layer: DiotimaLayer,
    pub min_match_rate: f64,
    pub max_open_non_must: usize,       // SHOULD/MAY만 카운트 (C2 해결)
    pub must_requirements_rate: f64,    // 항상 100% (MUST는 예외 없음)
}

pub struct CompletionContract {
    pub scope: Vec<String>,             // 요구사항 접두사 목록 (예: ["G-SFR", "G-SER"])
    pub target_layer: DiotimaLayer,
    pub exclude_layers: Vec<DiotimaLayer>,
    pub deadline: Option<NaiveDate>,    // 타입 강화 (M4 해결)
}
```

### 티어별 자동 종료 정책 (C2 해결)

| 티어 | 목표 레이어 | min match_rate | max 미해소 (SHOULD/MAY만) | MUST 충족률 |
|------|------------|----------------|--------------------------|------------|
| MVP (🟢) | Layer 1 | 70% | 5 | 100% |
| Core (🔵) | Layer 3 | 80% | 3 | 100% |
| Product (🟡) | Layer 4 | 85% | 2 | 100% |
| RFP (🔴) | Layer 5 | 90% | 0 | 100% |

**규칙**: `max_open_non_must`는 SHOULD/MAY 요구사항만 카운트. 모든 MUST 요구사항은 반드시 해소 (0 허용). MUST 미해소가 있으면 Sufficient 전환 불가.

```rust
impl CycleThreshold {
    pub fn from_tier(tier: &str) -> Self {
        match tier {
            "mvp" => Self {
                min_layer: DiotimaLayer::Data,
                min_match_rate: 70.0,
                max_open_non_must: 5,
                must_requirements_rate: 100.0,
            },
            "core" => Self {
                min_layer: DiotimaLayer::Security,
                min_match_rate: 80.0,
                max_open_non_must: 3,
                must_requirements_rate: 100.0,
            },
            "product" => Self {
                min_layer: DiotimaLayer::Verification,
                min_match_rate: 85.0,
                max_open_non_must: 2,
                must_requirements_rate: 100.0,
            },
            "rfp" => Self {
                min_layer: DiotimaLayer::Compliance,
                min_match_rate: 90.0,
                max_open_non_must: 0,
                must_requirements_rate: 100.0,
            },
            _ => Self::default(),
        }
    }
}
```

---

## 섹션 4: MUSE 통합

### 4-1. 결핍 패턴 학습 (DeficiencyLearner)

**이름 변경 (M2 해결)**: 기존 MUSE Analyzer trait과 다른 파이프라인이므로 `DeficiencyLearner`로 명명. 기존 `Analyzer` trait을 구현하지 않고, 별도 파이프라인으로 instinct store에 직접 저장.

```rust
/// 기존 Analyzer trait과 별도 파이프라인
/// history.jsonl → 결핍 패턴 분석 → Instinct 생성
pub struct DeficiencyLearner {
    instinct_store: InstinctStore,
}

impl DeficiencyLearner {
    /// history.jsonl에서 반복 패턴 추출
    pub fn learn_from_history(&self, events: &[DeficiencyEvent]) -> Vec<Instinct> {
        // 1. 레이어별 결핍 빈도 집계
        // 2. 프로젝트별 "자주 빠지는 레이어" 패턴 추출
        // 3. 결핍 해소 소요 시간 패턴 추출
        // 4. 신뢰도 기반 instinct 생성
    }
}

// 생성되는 instinct 예시:
// {
//   "id": "instinct_deficiency_001",
//   "domain": "SpecDeficiency",
//   "trigger": "새 스펙 생성 시",
//   "action": "보안 요구사항(G-SER) 추가 권고",
//   "confidence": 0.87,
//   "evidence": "최근 5개 스펙 중 4개에서 Layer 3 결핍"
// }
```

### 4-2. 결핍 해소 제안 생성

`DeficiencySuggestionGenerator`가 gap analyze 결과에 포함:

```rust
pub struct DeficiencySuggestion {
    pub deficiency_id: String,
    pub layer: DiotimaLayer,
    pub suggestion_type: DeficiencySuggestionType,
    pub content: String,
    pub requirement_id: String,
    pub confidence: f64,
    pub based_on: Vec<String>,
}

pub enum DeficiencySuggestionType {
    AddRequirement,
    AddTestPlan,
    AddConstraint,
}
```

### 4-3. 새 도메인 추가 (H2 해결)

```rust
pub enum Domain {
    Testing,
    CodeStyle,
    Debugging,
    Git,
    Build,
    Documentation,
    Security,
    Performance,
    SpecDeficiency,    // 새 도메인
    Other,
}
```

**필수 업데이트 파일 목록** (exhaustive match 깨짐 방지):
- `muse/domains.rs`: `from_keyword()` 분기 추가, `Display`/`as_str()` 구현
- `muse/evolve.rs`: `EvolutionProposal::new()` match arm 추가
- `muse/generators/engine.rs`: GeneratorEngine에서 SpecDeficiency 도메인 처리

---

## 섹션 5: 스킬 진화에 에로스 순환 적용

### 스킬의 디오티마 사다리

```
Phase 1 (구현):
  Layer 0: 트리거 (Trigger)     - 발동 조건 정확성
    측정: trigger 매칭 정확도 = 정탐 / (정탐 + 오탐)
  Layer 1: 정확도 (Accuracy)    - 결과 정확도 (오탐/미탐)
    측정: 사용자 수락률 = 수락 / (수락 + 거절)
  Layer 2: 범위 (Coverage)      - 엣지케이스 대응
    측정: 커버된 도메인 수 / 전체 관련 도메인 수
  Layer 3: 효율 (Efficiency)    - 실행 성능
    측정: 평균 응답 시간, 리소스 사용량

Phase 2 (향후, 프록시 메트릭으로 준비):
  Layer 4: 통합 (Integration)   - 다른 스킬과 연동
    프록시: "이 스킬의 trigger가 다른 스킬 N개에서 참조됨"
  Layer 5: 진화 (Evolution)     - 자기 갱신 능력
    프록시: "스킬이 M회 재생성되었고 정확도가 증가 추세"
```

### 데이터 구조

```rust
pub struct SkillMaturity {
    pub skill_name: String,
    pub current_layer: u8,              // Phase 1: 0-3, Phase 2: 0-5
    pub layers: Vec<SkillLayerResult>,
    pub deficiencies: Vec<SkillDeficiency>,
    pub cycle_mode: CycleMode,
}

pub struct SkillLayerResult {
    pub layer: SkillLayer,
    pub score: f64,
    pub unlocked: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum SkillLayer {
    Trigger,        // Phase 1
    Accuracy,       // Phase 1
    Coverage,       // Phase 1
    Efficiency,     // Phase 1
    Integration,    // Phase 2 (프록시 메트릭)
    Evolution,      // Phase 2 (프록시 메트릭)
}

pub struct SkillDeficiency {
    pub skill_name: String,
    pub layer: SkillLayer,
    pub description: String,
    pub evidence: Vec<String>,
    pub status: DeficiencyStatus,
}
```

### 성숙도별 종료 정책

| 성숙도 | 목표 레이어 | min score | 비고 |
|--------|------------|-----------|------|
| emerging | Layer 1 | 60% | Phase 1 범위 |
| stable | Layer 3 | 80% | Phase 1 범위 |
| mature | Layer 5 | 90% | Phase 2 필요 |

---

## 섹션 6: 기본 동작 통합 (옵션 아님)

### gap analyze 기본 출력

`gido analyze gap <spec>` 실행 시 항상:
1. 디오티마 사다리 분석 (레이어별 결과)
2. 순환 이력 요약 (cycle #, 해소율)
3. 종료 정책 상태 (티어 기반 자동)
4. MUSE 결핍 제안 (있을 경우)

레거시 호환: `gido analyze gap <spec> --flat`
CI 대응: `gido analyze gap <spec> --json`

### Web API 하위호환 (C3 해결)

기존 `/api/specs/{id}/gap` 엔드포인트는 응답을 **확장** (additive). 기존 필드 유지, 새 필드 추가:

```rust
pub struct GapAnalysisResponse {
    // 기존 필드 (유지)
    pub overall_rate: f64,
    pub status: GapStatus,
    pub specs: Vec<SpecGap>,

    // 새 필드 (추가 - 기존 소비자에 영향 없음)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diotima: Option<DiotimaAnalysis>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cycle: Option<ErosCycle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<ErosCyclePolicy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestions: Option<Vec<DeficiencySuggestion>>,
}
```

### muse suggest 기본 출력

`gido muse suggest` 실행 시 항상:
1. 기존 스킬/규칙/훅 제안
2. 스펙 결핍 패턴 (있을 경우)
3. 스킬 성숙도 (있을 경우)

---

## 전체 데이터 흐름

```
┌─────────────────────────────────────────────────────────────┐
│                    에로스 알고리즘 전체 구조                    │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  스펙 영역:                                                  │
│  gap analyze → DiotimaAnalysis → deficiency/ → MUSE → 제안  │
│       ↑                                            │         │
│       └──────────── 순환 (충족 → 새 결핍) ─────────┘         │
│                                                              │
│  스킬 영역:                                                  │
│  muse observe → SkillMaturity → 스킬 결핍 → 스킬 개선        │
│       ↑                                        │             │
│       └──────────── 순환 (충족 → 새 결핍) ─────┘             │
│                                                              │
│  공통:                                                       │
│  ErosCyclePolicy                                            │
│  • Threshold → 티어/성숙도에서 자동 설정                     │
│  • Contract → 사용자 범위 지정 (선택)                        │
│  • Mode: Active/Sufficient/Backlogged/Maintenance           │
│  • 기아 방지: MAX_CYCLES=5, 수확 체감 감지                   │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

---

## 검토 이슈 해결 추적

| ID | 심각도 | 이슈 | 해결 |
|----|--------|------|------|
| C1 | CRITICAL | G-COR 접두사 충돌 | 긴 접두사 우선 매칭 + PREFIX_MAP 상수 |
| C2 | CRITICAL | MUST 100% vs max_open 모순 | max_open_non_must로 변경 (SHOULD/MAY만) |
| C3 | CRITICAL | Web API 호환성 | 기존 응답 확장 (additive), skip_serializing_if |
| H1 | HIGH | 빈 레이어 차단 | is_empty=true면 match_rate=100%, 자동 unlock |
| H2 | HIGH | Domain enum 누락 | 필수 업데이트 파일 목록 명시 |
| H3 | HIGH | 스킬 Layer 4-5 측정 불가 | Phase 1(0-3)/Phase 2(4-5) 분리, 프록시 메트릭 정의 |
| H4 | HIGH | 7개 접두사 미매핑 | 전체 접두사 매핑 테이블 추가, G-PMR/G-PSR 제외 명시 |
| M1 | MEDIUM | history/current 정합성 | history.jsonl이 Source of Truth, current.json은 파생 캐시 |
| M2 | MEDIUM | DeficiencyAnalyzer 이름 | DeficiencyLearner로 변경, 별도 파이프라인 명시 |
| M3 | MEDIUM | 무한 순환 | MAX_CYCLES=5, 수확 체감 감지 로직 |
| M4 | MEDIUM | CompletionContract 타입 | deadline → NaiveDate, scope → 접두사 목록 |
| L1 | LOW | derive 누락 | DiotimaLayer에 Clone,Copy,Eq,Hash,Serialize 추가 |
| L2 | LOW | K-LAW 접두사 혼동 | Layer 5에서 K-LAW 제거, G-COR-CONST와 G-STR만 |
| L3 | LOW | --json 미지원 | --json 플래그 추가 |
| L4 | LOW | ScopeLocked 네이밍 | DeficiencyStatus::Backlogged, CycleMode::Backlogged |

# Sponte - Autonomous Experiment Loop Engine

Karpathy의 autoresearch 원칙 + AgentIR의 Retrieval Reasoning을 결합한 자율 실험 루프 엔진.
목적 함수가 있는 모든 프로세스(스펙 최적화, 코드 메트릭 최적화)에 가설 기반 자동 개선을 적용한다.

## Academic References

Sponte의 설계와 구현에 영향을 준 논문 및 연구:

### Core Architecture

| 논문 | 출처 | Sponte 적용 |
|------|------|-------------|
| **Darwin Godel Machine (DGM)** | Sakana AI + UBC, arXiv:2505.22954 (2025.05), ICLR 2026 Oral | KEEP/DISCARD 판정 루프, 경험적 검증 기반 자기 개선 |
| **Hyperagents (DGM-H)** | 같은 팀, arXiv:2603.19461 (2026.03.19) | Radix의 Meta Agent 권한 확장 — Task Agent(Corpus) + Meta Agent(Radix)가 metric_definition.toml까지 수정 가능 |
| **GVU Operator & Variance Inequality** | arXiv:2512.02731 | Frozen Metric 3계층 (Level 0 meta_eval 불변 / Level 1.5 eval 고정 / Level 2 수정 가능), "정체 시 검증기를 강화하라" 원칙 |

### Self-Improvement Patterns

| 논문 | 출처 | Sponte 적용 |
|------|------|-------------|
| **SAGE (Skill Augmented GRPO)** | arXiv:2512.17102 (2025.12, v2 2026.03) | Strategy Skills — mem.md에 검증된 전략 패턴을 축적하고 Ratio가 우선 재활용 |
| **HyEvo** | Self-Evolving Hybrid Agentic Workflows | 워크플로우 자체의 진화 가능성 — 포화 시 Ratio→Corpus→Veritas 순서 변형 (향후) |
| **Latent-Y** | Latent Labs (2026.03.23) | Tool Creation Mode — Corpus가 기존 도구로 불가 시 새 도구 자율 생성 (향후) |

### Theoretical Foundations

| 개념 | 출처 | Sponte 적용 |
|------|------|-------------|
| **Godel Machine** | Schmidhuber (2003) | 자기 개선의 이론적 기반 — 증명 대신 경험적 검증으로 실용화 (DGM 경유) |
| **Karpathy autoresearch** | Andrej Karpathy | 고정 인프라 + 수정 대상 + 자동 메트릭 + keep/discard 루프 = Sponte의 핵심 구조 |
| **AgentIR Retrieval Reasoning** | - | Ratio 에이전트의 mem.md 기반 Retrieval Reasoning — Bad Patterns 우선 참조 후 가설 생성 |

### Design Principles Mapping

```
학술 개념                    → Sponte 대응
────────────────────────────────────────────────
DGM 아카이브                → KEEP/DISCARD/CRASH 판정 (git reset --hard)
DGM 오픈엔디드 탐색          → 다양성 유지 (Archive verdict, 향후)
Hyperagents Task Agent      → Corpus (코드/스펙 수정)
Hyperagents Meta Agent      → Radix (전략 + 메트릭 재정의)
GVU 검증기                  → Level 0 meta_eval (Frozen, 절대 불변)
GVU "검증기 강화"            → Radix Option D (metric_definition.toml 수정)
SAGE 스킬 라이브러리          → Strategy Skills (mem.md 섹션)
Latent-Y 자기 확장           → Tool Creation Mode (향후)
HyEvo 워크플로우 진화         → 포화 시 워크플로우 변형 (향후)
메타 개선의 도메인 전이        → cross_track_insights.jsonl (spec↔code)
```

## Module Structure

```
sponte/
├── orchestrator.rs    # 실험 루프 오케스트레이션
├── dispatch.rs        # LLM 에이전트 프롬프트 빌드 + 호출
├── mem.rs             # Memory 구조체 + 파싱 + 상태 머신
├── veritas_code.rs    # Code track 판정 (metric 추출, crash 감지)
├── veritas_spec.rs    # Spec track 판정 (TRUST+ 점수)
├── veritas.rs         # 공통 판정 로직
├── metric.rs          # MetricConfig 파싱 + Guard 정의
├── track.rs           # Track enum + 경로 관리
├── session.rs         # Session 기록 + 라운드 기록
├── results.rs         # experiment_results.jsonl JSONL 포맷
├── resilience.rs      # 진동 감지 + Contra 조기 호출
├── efficiency.rs      # 효율 지표 (reasoning_quality, wasted_attempts)
├── scaffold.rs        # 초기화 (setup)
├── changes.rs         # git diff 추적
├── cross_track.rs     # 양 트랙 학습 전이
├── presets.rs         # 7개 도메인 프리셋
├── report.rs          # 보고서 생성
└── mod.rs             # 공개 인터페이스
```

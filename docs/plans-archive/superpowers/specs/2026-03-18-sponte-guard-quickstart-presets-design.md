# Sponte: Guard Metric + Quick Start + Fix/Debug Presets

> AutoResearch 패턴에서 영감받은 3가지 기능을 gido sponte에 추가

## 1. Guard Metric (보조 메트릭 퇴행 방지)

### 문제
현재 Sponte는 단일 메트릭만 최적화한다. 번들 크기를 줄이다가 테스트가 깨져도 KEEP 판정이 나온다.

### 해결
`metric_definition.toml`에 `[[guards]]` 섹션을 추가. 주 메트릭이 KEEP이어도 guard 위반 시 DISCARD.

### TOML 포맷
```toml
[[guards]]
name = "test_pass_rate"
command = "cargo test 2>&1 | grep 'test result'"
extract_pattern = '(\d+) passed'
minimum = 95.0      # 이 값 미만이면 DISCARD

[[guards]]
name = "lint_errors"
command = "cargo clippy 2>&1 | grep error | wc -l"
extract_pattern = '(\d+)'
maximum = 0.0       # 이 값 초과하면 DISCARD
```

### 판정 흐름
```
주 메트릭 측정 → judge() → KEEP?
  ├─ NO → DISCARD (기존 로직)
  └─ YES → guard 체크 루프
       ├─ guard 통과 → 최종 KEEP
       └─ guard 위반 → DISCARD (사유: "guard 'test_pass_rate' 위반: 90.0 < 95.0")
```

### 수정 파일
| 파일 | 변경 내용 |
|------|-----------|
| `sponte/metric.rs` | `GuardDef` 구조체, `MetricConfig.guards` 필드 (`#[serde(default)]`) |
| `sponte/veritas_code.rs` | `check_guards()` — guard 커맨드 실행 + 임계값 비교 |
| `sponte/orchestrator.rs` | KEEP 판정 후 guard 체크, 위반 시 DISCARD + git reset |
| `sponte/scaffold.rs` | guard 템플릿 (optional) |
| `commands/sponte/setup.rs` | guard 인터뷰 질문 (optional) |
| `sponte/presets.rs` | 관련 프리셋에 guard 기본값 추가 |

## 2. Quick Start (setup 없이 바로 실행)

### 문제
`gido sponte setup --track code` → `gido sponte run --track code` 2단계 필요. 간단한 실험은 한 줄로 시작하고 싶다.

### 해결
`run`에 인라인 플래그 추가. setup 파일 없으면 자동 생성 후 루프 진입.

```bash
gido sponte run --track code \
  --goal "테스트 커버리지 80%" \
  --command "cargo test" \
  --pattern '(\d+)%' \
  --direction higher_is_better
```

### 로직
```
run 호출 → metric_definition.toml 존재?
  ├─ YES → 기존 로직 (인라인 플래그 무시)
  └─ NO → --command 있는가?
       ├─ YES → quick scaffold 생성 → 루프 진입
       └─ NO → 에러: "setup을 먼저 실행하거나 --command 플래그 지정"
```

### 수정 파일
| 파일 | 변경 내용 |
|------|-----------|
| `commands/sponte/mod.rs` | `Run`에 `goal`, `command`, `pattern`, `direction` Option 추가 |
| `commands/sponte/run.rs` | setup 미존재 감지 + quick scaffold 호출 |

## 3. Fix/Debug 프리셋

### 문제
"에러 0개까지 반복 수정", "이 버그 잡을 때까지 탐색" 같은 흔한 패턴에 전용 프리셋이 없다.

### 해결
`presets.rs`에 `fix`와 `debug` 프리셋 추가.

| 프리셋 | 메트릭 커맨드 | 방향 | 설명 |
|--------|---------------|------|------|
| `fix` | `cargo build 2>&1 \| grep -c '^error'` | lower_is_better | 에러 0 도달까지 반복 |
| `debug` | `cargo test <target> 2>&1 \| grep 'test result'` | higher_is_better | 특정 테스트 통과까지 |

### 수정 파일
| 파일 | 변경 내용 |
|------|-----------|
| `sponte/presets.rs` | `fix`, `debug` 프리셋 추가 |

## Backward Compatibility

- `guards`: `#[serde(default)]` → 기존 TOML 파싱 영향 없음
- Quick Start 플래그: 전부 `Option<String>` → 기존 CLI 동작 불변
- 프리셋: 배열에 추가만 → 기존 인덱스 불변 (커스텀이 항상 0번)

## 구현 순서

1. Guard Metric (veritas 확장)
2. Fix/Debug 프리셋 (단순 추가)
3. Quick Start (scaffold + run 연결)
4. 빌드 검증 (`cargo build && cargo test`)

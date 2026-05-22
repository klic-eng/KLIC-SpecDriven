# harness-loom 아키텍처 분석 및 참고 인사이트

> 2026-04-21
> 범위: KingGyuSuh/harness-loom v0.2.1 아키텍처 분석 → GIDO harness 에이전트 서브시스템에 참고할 수 있는 엔지니어링 패턴 정리
> 대조 문서: `2026-04-21-revfactory-harness-comparison-and-adoption.md` (revfactory/harness 분석)

## 0. 전제

**GIDO는 스펙 주도 개발 CLI다.** Rust 기반으로 EARS + RFC 2119 표기법을 사용하여 요구사항 기반 개발을 지원한다. harness 에이전트(supervisor/intake/decision/delivery/ux/assurance/review)는 GIDO의 수많은 서브시스템 중 하나일 뿐이다.

**harness-loom은 CLI 플러그인 전용 하네스 팩토리다.** 타겟 저장소에 런타임 하네스를 설치하고 프로듀서-리뷰어 페어를 관리하는 단일 목적 도구.

정체성이 다르다. 이 문서는 harness-loom에서 **엔지니어링 패턴만** 건져오는 것이 목적이지, GIDO를 하네스 도구로 만들자는 게 아니다.

---

## 1. harness-loom 개요

- 버전: v0.2.1 (2026-04-20), Apache 2.0
- 지원 플랫폼: Claude Code, Codex CLI, Gemini CLI
- 철학: "모델 파인튜닝이 아닌 하네스 엔지니어링" — 리뷰 기준, 태스크 형태, 완료 정의를 버전 관리된 인프라로 인코딩

---

## 2. 핵심 아키텍처

### 2.1 3-네임스페이스 분리

```
.harness/
├── loom/      ← 정식 스테이징 (install + sync 소유)
├── cycle/     ← 런타임 상태 (오케스트레이터 소유)
└── _archive/  ← 과거 사이클 (goal-different reset 시 이동)
```

권한 모델: 각 네임스페이스는 단일 소유자만 쓰기 가능.

### 2.2 Producer-Reviewer 페어 시스템

| 토폴로지 | 구성 | 용도 |
|----------|------|------|
| 1:1 | 프로듀서 + 리뷰어 | 기본 |
| 1:M | 프로듀서 + N 리뷰어 | 독립 축별 평가 (품질/보안/스펙 등) |
| 리뷰어 없음 | 프로듀서만 | 결정론적 작업. `--reviewer none` 명시적 옵트인 |

모든 페어가 단일 SKILL.md를 공유. 역할만 다름.

### 2.3 오케스트레이터 주기 (11-step)

1. `state.md`에서 Next 블록 읽기
2. 현재 phase / loop 플래그 확인
3. 완료 조건 충족 시 phase advance 판정
4. 프로듀서 1개 디스패치 (`fork_context=false`)
5. 리뷰어 세트 병렬 디스패치 (0, 1, M)
6. 평결 집계
7. 구조적 이슈 탐지 시 structural protocol 진입
8. Next 블록 합성
9. `loop: true`면 Hook 재진입 트리그
10. 모든 EPIC 종료 시 doc-keeper 디스패치
11. `loop: false`면 정지

### 2.4 디스패치 봉투 (Envelope Pattern)

서브에이전트는 `state.md`를 직접 읽지 않음. 오케스트레이터가 최소 필요 컨텍스트만 봉투로 전달.

### 2.5 Canonical Once, Derive Outward

`.harness/loom/`이 단일 소스. `sync.ts`가 `.claude/`, `.codex/`, `.gemini/`를 단방향 파생.

### 2.6 Hook-Driven 자동 재진입

`hook.sh`가 `state.md`의 `loop: true`를 확인하여 오케스트레이터 재호출. 완전 자율 사이클.

### 2.7 Phase Advance 규칙

| 상황 | 액션 |
|------|------|
| PASS | Forward advance |
| Rework 필요 | 동일 페어 재시도 |
| 구조적 이슈 | 이전 단계로 후퇴 |
| 모든 EPIC 종료 | Halt + doc-keeper 실행 |

### 2.8 Zero-Build 아키텍처

package.json, tsconfig 없음. Node.js >= 22.6 네이티브 TS stripping으로 직접 실행.

### 2.9 Zero-Emit Safety

플래너가 실행 가능한 EPIC을 0개 생성 → `planner-continuation` 강제 해제. 무한 루프 방지.

### 2.10 Defer-to-End Planner Continuation

플래너 재호출은 모든 EPIC 완료 후. 실행 증거(events.md) 기반으로 재계획.

---

## 3. 핵심 인사이트: 두 개의 설계 원칙

### 3.A 도메인 분리: 쓰기 소유권 = 도메인 경계

harness-loom의 3-네임스페이스는 디렉토리 정리가 아니다. **쓰기 소유권으로 도메인 경계를 강제하는 설계 계약**이다.

```
loom/   → install + sync만 쓴다. 오케스트레이터는 읽기만.
cycle/  → 오케스트레이터만 쓴다. install은 건드리지 않는다.
_archive/ → 누구도 쓰지 않는다. 과거 참조만.
```

이 구조가 주는 이점:

1. **우발적 결합 차단**: 오케스트레이터가 페어 구성을 바꿀 수 없다. 구성은 loom/ 영역이고, 실행은 cycle/ 영역이다. 런타임이 자기 구성을 자의적으로 변경하는 일이 원천 불가.
2. **디버깅 단순화**: cycle/에 이상이 있으면 오케스트레이터만 보면 된다. loom/에 이상이 있으면 install/sync만 보면 된다. 탐색 범위가 명확.
3. **순서 독립성**: install은 cycle/ 상태와 무관하게 실행된다. cycle/는 loom/의 내용과 무관하게 실행된다. 서로의 상태를 기다리거나 가정하지 않는다.

GIDO harness 에이전트의 현황:

- 에이전트 간 쓰기 경계가 없다. supervisor, intake, delivery 모두 동일한 대화 컨텍스트와 파일 시스템에 접근한다.
- 어떤 에이전트가 어떤 파일/상태를 "소유"하는지에 대한 계약이 없다.
- 결과적으로: 에이전트 A가 쓴 상태를 에이전트 B가 덮어쓰거나, 서로 다른 에이전트가 같은 파일에 충돌하는 암묵적 의존이 발생할 수 있다.

참고 포인트:

- harness 에이전트 간에 **소유권 계약**을 명시하면, 우발적 결합을 줄이고 디버깅 범위를 좁힐 수 있다.
- 예: intake는 요구사항 정규화 결과만 소유, delivery는 코드 변경만 소유, assurance는 판정 결과만 소유. supervisor는 조율만 하고 산출물을 직접 생성하지 않음.

### 3.B 능동적 조율: 오케스트레이터는 라우터가 아니다

harness-loom의 오케스트레이터는 메시지를 전달하지 않는다. **사이클 전체를 조망하고 다음 단계를 설계한다.**

구체적으로 무엇이 다른가:

| 행위 | 수동 라우터 | harness-loom 오케스트레이터 |
|------|-----------|---------------------------|
| 상태 읽기 | 현재 태스크만 | 전체 사이클 상태 (phase + 모든 EPIC) |
| 다음 단계 결정 | 고정 순서의 다음 | 평결 집계 → phase advance 판정 (Forward/Rework/Retreat) |
| 예외 대응 | 에러 보고 | structural issue 감지 → 이전 단계로 후퇴 |
| 사이클 종료 | 정지 | doc-keeper 실행 → 다음 사이클을 위한 정리 |
| 안전 장치 | 없음 | zero-emit detection → continuation 강제 해제 |
| 다음 사이클 설계 | 안 함 | Next 블록 합성 (어떤 EPIC, 어떤 phase, 어떤 scope) |

핵심 차이: 오케스트레이터가 **사이클의 전체 생애주기를 관리**한다. 각 스텝의 결과를 모아서 다음 스텝을 "설계"한다. 그냥 "통과했으니 다음으로"가 아니라, "통과했는데 이 이슈가 발견됐으니 리뷰어를 하나 더 붙여야겠다" 같은 판단을 오케스트레이터가 한다.

GIDO harness supervisor의 현황:

- supervisor는 현재 트랙 결과를 보고 다음 트랙으로 라우팅한다. 고정 순서(intake→decision→delivery→... ) 기반.
- 사이클 전체를 조망해서 "이번 assurance에서 보안 이슈가 반복적으로 나오니 decision을 다시 돌리자" 같은 판단을 하지 않는다.
- 후퇴(retreat) 메커니즘이 없다. delivery에서 assurance로 갔으면, assurance가 FAIL이어도 다시 decision으로 돌아가지 못한다. 그냥 delivery를 다시 시킨다.
- 사이클 종료 후 정리가 없다. 다음 harness 실행이 이전 실행의 교훈을 활용하지 못한다.

참고 포인트:

- supervisor가 **고정 순서 라우터**에서 **사이클 생애주기 관리자**로 발전하면, harness 에이전트의 효율이 크게 올라간다.
- 특히: 후퇴(retreat) 가능, 반복 이슈 기반 재계획, 사이클 종료 후 정리(doc-keeper).

---

## 4. 하위 패턴: 두 원칙을 구현하는 기법들

3.A와 3.B를 구현하는 구체적인 기법. 각각 어느 원칙에 기여하는지 표시.

### 4.1 상태 영속성: state.md SSOT [→ 3.A 도메인 분리 + 3.B 능동적 조율]

**harness-loom**: `state.md`가 사이클의 유일한 상태 SSOT. Phase, loop, continuation 플래그가 명확한 상태 머신.

**GIDO 현황**: harness 에이전트 상태가 세션 내 TaskList에만 존재. 세션 종료 시 상태 손실.

**기여**: 도메인 분리 관점에서 cycle/의 state.md는 오케스트레이터만 소유. 능동적 조율 관점에서 오케스트레이터가 전체 사이클 상태를 한 파일에서 조망.

### 4.2 Hook 기반 자동 재진입 [→ 3.B 능동적 조율]

**harness-loom**: `hook.sh`가 `loop: true`를 확인 → 오케스트레이터 자동 재호출.

**GIDO 현황**: supervisor가 TaskUpdate 기반 라우팅. 세션 경계를 넘는 자동 재진입 없음.

**기여**: 능동적 조율의 물리적 구현. 오케스트레이터가 "아직 끝나지 않았다"고 판정하면, 사용자 개입 없이 다음 턴을 스스로 시작.

### 4.3 검증 병렬화: 1:N 팬아웃 [→ 3.B 능동적 조율]

**harness-loom**: 단일 프로듀서 결과를 여러 리뷰어가 독립 축으로 병렬 평가.

**GIDO 현황**: assurance가 quality/security/spec/verify를 순차 검사.

**기여**: 오케스트레이터가 "이 결과를 여러 각도에서 동시에 검증해야겠다"고 판단하고 리뷰어를 병렬 디스패치. 능동적 조율의 구체적인 실행 형태.

### 4.4 컨텍스트 격리: Envelope Pattern [→ 3.A 도메인 분리]

**harness-loom**: 서브에이전트가 부모 컨텍스트를 상속하지 않음 (`fork_context=false`). 최소 필요 정보만 봉투로 전달.

**GIDO 현황**: harness 에이전트가 전체 대화 컨텍스트에 접근.

**기여**: 도메인 분리의 극단적 형태. 서브에이전트는 자기에게 주어진 봉투 밖을 모른다. 오케스트레이터가 정보 경계를 정의.

### 4.5 무한 루프 방지: Zero-Emit Safety [→ 3.B 능동적 조율]

**harness-loom**: 플래너가 0개 EPIC 생성 → continuation 강제 해제.

**GIDO 현황**: harness supervisor에 최대 턴 수 제한이 없음.

**기여**: 능동적 조율의 안전망. 오케스트레이터가 스스로 "더 이상 진전이 불가능하다"고 판정하고 사이클을 종료.

### 4.6 사이클 종료 시 자동 정리: Doc-Keeper [→ 3.B 능동적 조율]

**harness-loom**: 사이클 종료 시 `harness-doc-keeper`가 자동 실행.

**GIDO 현황**: harness 완료 후 MUSE 메모리나 스펙 상태 업데이트가 수동.

**기여**: 능동적 조율의 마지막 단계. 오케스트레이터가 "사이클이 끝났으니 다음 사이클을 위해 정리하자"고 능동적으로 doc-keeper를 호출.

### 4.7 리뷰 없는 에이전트 명시화 [→ 3.A 도메인 분리]

**harness-loom**: `--reviewer none`은 결정론적 작업에만 허용.

**GIDO 현황**: intake, supervisor가 사실상 리뷰 없이 실행.

**기여**: 도메인 분리의 명시화. "이 에이전트는 판단을 내리지 않는다(= 리뷰가 필요 없다)"를 문서화하면, 각 에이전트의 책임 범위가 명확해짐.

### 4.8 실행 후 재계획: Defer-to-End [→ 3.B 능동적 조율]

**harness-loom**: 플래너 재호출은 모든 EPIC 완료 후. 실행 증거 기반.

**GIDO 현황**: supervisor가 전체 흐름 제어하지만, "delivery 완료 후 발견된 이슈로 재계획" 메커니즘 부재.

**기여**: 능동적 조율의 최고 형태. 실행 결과를 보고 "원래 계획을 수정해야겠다"고 판단.

---

## 5. 참고 가치가 없는 것들

| harness-loom 특성 | GIDO 현황 | 참고 불필요 이유 |
|-------------------|----------|-----------------|
| 3-네임스페이스 디렉토리 구조 | .gido/ 구조가 이미 확립 | GIDO는 자체 디렉토리 구조 있음. 도메인 분리 원칙은 참고하되, 물리적 구조는 그대로 |
| sync.ts 단방향 동기화 | check-plugin-drift.sh로 검증 | GIDO의 3단계 전파 체계가 이미 있음 |
| Roster 순서 = 워크플로우 순서 | harness 에이전트 순서 하드코딩 | 7개 에이전트 고정, 변경 필요성 낮음 |
| Zero-Build (TS stripping) | Rust 네이티브 | 언어 체계 자체가 다름 |
| 멀티 플랫폼 (Claude/Codex/Gemini) | Claude Code 전용 | GIDO는 독립 CLI |
| Producer-Reviewer 페어가 SKILL.md 공유 | GIDO 에이전트는 각자 독립 문서 | 에이전트 설계 철학 차이 |

---

## 6. 실천 관점: GIDO harness 에이전트에 당장 적용 가능한 것

### 즉시 (문서 수정만)

1. **에이전트별 쓰기 소유권 계약 추가** [→ 3.A]
   - `harness-intake.md`: "이 에이전트는 정규화된 작업 요청만 소유"
   - `harness-delivery.md`: "이 에이전트는 코드 변경만 소유"
   - `harness-assurance.md`: "이 에이전트는 판정 결과만 소유"
   - `harness-supervisor.md`: "이 에이전트는 산출물을 직접 생성하지 않음 (조율만)"

2. **supervisor에 후퇴(retreat) 메커니즘 추가** [→ 3.B]
   - assurance FAIL 시 delivery 재시도만 하는 게 아니라, 반복 FAIL이면 decision으로 후퇴 가능하게
   - "연속 3회 같은 이유로 FAIL → 상위 트랙으로 후퇴"

3. **최대 턴 수 명시** [→ 3.B]
   - `harness-supervisor.md`에 "최대 20턴, 연속 3회 진전 없으면 halt"

### 단기 (파일 추가)

4. **`.gido/harness/state.md` 도입** [→ 3.A + 3.B]
   - harness 실행 상태를 파일에 기록
   - supervisor가 읽어서 세션 재개 + 전체 사이클 조망

5. **Hook 기반 재진입** [→ 3.B]
   - `.gido/hooks/`에 harness 단계 완료 후 다음 단계 자동 트리거 훅 추가

### 중기 (에이전트 동작 변경)

6. **assurance 병렬 팬아웃** [→ 3.B]
   - supervisor가 delivery 완료 후 quality/security/spec 검증을 병렬 디스패치

7. **doc-keeper** [→ 3.B]
   - harness 사이클 종료 시 MUSE memory.md 자동 업데이트

8. **defer-to-end 재계획** [→ 3.B]
   - delivery+assurance 완료 후 review에서 발견한 이슈 기반으로 decision 재실행

---

## 7. 결론

harness-loom에서 건져올 것은 기법이 아니라 **두 개의 설계 원칙**이다.

**도메인 분리** — 누가 무엇을 소유하는지 명시하면, 우발적 결합이 차단되고 디버깅 범위가 좁아진다. harness-loom은 쓰기 소유권으로 이걸 강제한다. GIDO harness 에이전트도 소유권 계약을 명시하면 같은 이점을 얻는다.

**능동적 조율** — 오케스트레이터가 고정 순서 라우터가 아니라 사이클 생애주기 관리자여야 한다. 후퇴, 재계획, 자동 정리, 안전망 — 이게 다 "지금 상황을 보고 다음을 설계하는" 능동적 판단이다. GIDO supervisor가 이 역할을 하면, harness 에이전트의 효율이 근본적으로 달라진다.

기법(state.md, hook, fanout, envelope)은 이 두 원칙을 구현하는 수단이다. 원칙 없이 기법만 베껴오면 복잡도만 늘어난다.

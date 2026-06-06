# HARNESS 오케스트레이션 재설계 계획

- **작성일**: 2026-06-03
- **상태**: 설계 제안 (승인 대기)
- **범위**: `gido:harness` 에이전트 오케스트레이션 파이프라인 (`/gido:harness` 및 `/gido:harness:*`)
- **비범위**: Rust CLI 하네스(`gido harness check/seal/verify/results`), `overnight-ab` 러너

> ⚠️ AI 생성 문서 (K-LAW_004). 진단은 정적 분석 + 과거 트랜스크립트 관측 기반이며, 라이브 `/gido:harness` 재현은 미수행.

---

## 1. 문제 정의 (BLUF)

`/gido:harness` 오케스트레이션은 **설계대로 단 한 번도 실행된 적이 없다.** 근본 원인은 단일하다:
하네스가 **"에이전트가 에이전트를 디스패치하는 3단 트리"**(coord → 스테이지 → persona)를 전제로 설계됐으나,
**Claude Code는 서브에이전트 내부에서 Task/Agent 도구를 런타임에 차단한다** (서브에이전트는 서브에이전트를 스폰할 수 없음 — 공식 동작, 1단계 한계).

## 2. 증거 (관측)

| 항목 | 관측값 | 출처 |
|------|--------|------|
| 서브에이전트의 서브에이전트 스폰 | **불가**. Agent 도구는 `tools`에 명시돼도 차단 | Claude Code 공식 문서 |
| `gido:harness:coord` 실제 디스패치 | **0회** | 전 세션 `*.jsonl` `subagent_type` 집계 |
| `gido:harness:*` 스테이지 디스패치 | **0회** (문서 본문 언급 ≠ 호출) | 동일 |
| 실제 디스패치된 에이전트 | `corpus`(17), `ratio`(7), `veritas`(1), `Explore`(28) — **메인 스레드에서 직접, 평면적** | 동일 |
| 사용자 `/gido:harness:build` 직후 | 메인 스레드가 **인라인 텍스트로 역할 수행**, `Task(corpus)` 위임 누락 | 세션 bf268a61 |

**결론**: 호출 시 파이프라인은 메인 스레드의 즉흥적 1단계 동작으로 붕괴하고, `coord`/스테이지 계층은 사실상 죽은 코드다.

## 3. 문제 계층 (시급성 순)

1. **[CRITICAL · 근본] 중첩 디스패치 불가**
   - `coord`(서브) → 스테이지(서브) → `Task(persona)`. 2~3단 위임은 전부 차단.
   - 현재 위임 트리:
     - `coord` → contra, corpus, ratio, summa, veritas
     - `plan` → contra, (radix‖astra‖lex), summa
     - `build` → corpus / `verify` → veritas / `review` → ratio
     - `triage`, `ux` → persona 위임 없음 (자체 수행)
2. **[HIGH · 독립 결함] `tools` 필드에 `Task` 누락**
   - `harness-build`/`verify`/`review`는 본문에서 `Task(corpus/veritas/ratio)` 위임을 명시하나, frontmatter `tools`에 `Task` 없음. 중첩 문제와 무관하게도 위임 불가.
   - 참고: `harness-plan`/`harness-ux`만 `tools`에 `Task` 보유.
3. **[MEDIUM · 혼선] 이름 이중 접두사 / 이중 등록**
   - harness 에이전트: `name: gido:harness:coord` (플러그인 `gido`의 flat 파일) → `gido:gido:harness:coord`로 중복 등록.
   - persona 에이전트는 올바름: `name: astra` → `gido:astra`.
   - 가용 스킬/에이전트 목록이 전부 2번씩 노출 = `.gido/plugins/gido` + `~/.claude/plugins/cache/gido-marketplace` 양쪽 로드.

## 4. 설계 제약

- Claude Code 권고: *"중첩 위임이 필요하면 Skill을 쓰거나 메인 대화에서 체이닝하라."*
- 허용되는 유일한 디스패치 패턴: **메인 스레드(스킬) → 서브에이전트 (1단계)**.
- persona 에이전트(corpus/ratio/veritas/contra/radix/astra/lex/summa)는 **잎(leaf)**으로서 그대로 재사용 가능 — 이들은 자신이 다시 서브를 부르지 않으므로 1단계로 호출하면 정상 동작.

## 5. 제안 아키텍처: 메인-스레드 오케스트레이션

핵심 전환: **3단 트리 → 2단 평면**. `coord`와 스테이지 에이전트를 "서브에이전트"가 아니라 **메인 스레드가 따르는 스킬 절차서**로 전환한다.

```
[현재 — 작동 불가]
main ─Task→ coord(sub) ─Task✗→ build(sub) ─Task✗→ corpus
                              ─Task✗→ verify(sub) ─Task✗→ veritas

[제안 — 1단계만]
main(=gido:harness 스킬이 coord 절차를 직접 수행)
   ├─Task→ corpus   (build 단계)
   ├─Task→ veritas  (verify 단계)
   ├─Task→ contra → (radix‖astra‖lex) → summa   (plan 단계)
   └─Task→ ratio    (review 단계)
```

### 5.1 `gido:harness` SKILL (오케스트레이터) 역할 변경
- "coord 에이전트를 디스패치하라" → **"coord 절차(Phase 0~5)를 메인 스레드에서 직접 수행하라"**로 변경.
- coord.md의 파이프라인 로직(현황 감사, Phase Gate, Iteration, 에스컬레이션)을 스킬 절차로 흡수 또는 참조.

### 5.2 스테이지 에이전트 (build/verify/plan/review/triage/ux) 처리 — 택1
- **옵션 A (권장)**: 스테이지 에이전트를 **유지하되 잎으로 강등**. 메인이 `Task(gido:harness:build)`를 1단계로 호출하고, build는 내부에서 corpus를 **부르지 않고 직접 TDD 구현**. (persona 로직을 스테이지에 흡수)
- **옵션 B**: 스테이지 에이전트를 **제거**하고, 메인이 persona를 직접 순차 디스패치 (build=corpus, verify=veritas, …). 스테이지 문서는 메인이 읽는 절차서로만 남김.
- 트레이드오프:
  - A: 기존 스테이지 추상화 유지, persona별 전문성은 일부 희석. 변경 최소.
  - B: persona 전문성 보존, 메인 스레드 오케스트레이션 로직이 무거워짐.

### 5.3 plan 단계의 다중 persona (contra→radix‖astra‖lex→summa)
- 이건 본질적으로 2단계 팬아웃이라 스테이지-서브에이전트로는 불가.
- **메인 스레드가 직접** contra → (radix‖astra‖lex 병렬) → summa 를 1단계로 디스패치해야 한다.
- 즉 plan은 옵션 B 방식(메인이 persona 직접 오케스트레이션)이 불가피.

## 6. 마이그레이션 단계 (제안)

> 모든 편집은 **개발 원본** `GIDO/marketplace/plugins/gido/` 에서 시작 → `.gido/` 미러 → 캐시 동기화 (CLAUDE.md 플러그인 워크플로우). FDE와 달리 harness는 7곳 규칙 아님 — `check-plugin-drift.sh`로 검증.

1. **이름 정리 (MEDIUM, 독립·저위험 선행 가능)**
   - `harness-*.md`의 `name: gido:harness:X` → `name: harness:X` (persona 패턴과 일치, 이중 접두사 제거).
   - coord.md/SKILL.md 등 본문의 `gido:harness:X` 참조를 실제 해소 이름으로 일치.
   - 이중 등록(.gido + 캐시) 점검: 마켓플레이스 단일 소스만 활성화할지 결정.
2. **오케스트레이터 스킬 재작성**
   - `skills/harness/SKILL.md`: "coord 디스패치" → "coord 절차 직접 수행"으로.
3. **스테이지 평면화** (옵션 A 또는 B 확정 후)
   - build/verify/review: `Task(persona)` 위임 제거(흡수) **또는** 메인이 persona 직접 호출.
   - 잔존 위임이 있다면 해당 에이전트 `tools`에 `Task` 추가 — 단, 1단계 규칙상 메인만 Task 가능하므로 사실상 위임은 메인으로 이동.
4. **plan 단계**: 메인 스레드 contra→(radix‖astra‖lex)→summa 시퀀스로 명시.
5. **동기화 + 드리프트 검증**: `bash GIDO/scripts/check-plugin-drift.sh`.

## 7. 검증 기준 (완료 정의, K-VERIFY)

- [ ] `/gido:harness "<작은 작업>"` 1회 실행 → 트랜스크립트에서 **실제 `subagent_type` 디스패치가 설계대로 발생**함을 확인 (인라인 즉흥 동작 아님).
- [ ] 서브에이전트가 Task를 시도하는 경로가 **0건** (모든 디스패치는 메인 스레드 발).
- [ ] `check-plugin-drift.sh` 통과.
- [ ] 에이전트 가용 목록에서 `gido:gido:harness:*` 이중 접두사 소멸.
- [ ] verify FAIL → PARTIAL 재실행 루프가 메인 스레드에서 정상 순환.

## 8. 리스크 / 반론 (contra)

- **R1**: 메인 스레드 오케스트레이션은 컨텍스트를 많이 소모 → 긴 파이프라인에서 컨텍스트 압박. 완화: 각 스테이지 결과를 구조화 요약만 메인에 반환.
- **R2**: persona 전문성(별도 시스템 프롬프트) 희석 — 옵션 A 채택 시. 완화: plan/verify 등 전문성이 중요한 단계는 옵션 B(직접 persona 호출) 혼용.
- **R3**: 이름 변경이 외부에서 `gido:harness:build`를 직접 부르던 사용자 습관/문서와 충돌. 완화: 해소 이름 매핑을 릴리스 노트에 명시.
- **R4 (미검증 가정)**: "메인이 스킬을 통해 coord 역할 수행"이 실제로 안정적으로 트리거되는지는 라이브 재현으로 확인 필요. 본 계획 채택 전 §7 첫 항목을 스파이크로 선검증 권장.

## 9. 열린 결정 사항

1. 스테이지 평면화: **옵션 A(흡수) vs B(메인 직접 persona)** — 단계별 혼용 허용?
2. 이중 등록: `.gido/plugins`와 마켓플레이스 캐시 중 **단일 소스**로 통일할지?
3. 이름 정리를 **선행 독립 PR**로 분리할지(저위험), 재설계와 한 묶음으로 갈지?

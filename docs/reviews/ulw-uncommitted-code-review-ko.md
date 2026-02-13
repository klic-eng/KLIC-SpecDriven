# 미커밋 변경분 코드 검토 보고서 (HEAD vs Working Tree)

- 범위: `git diff --name-only HEAD` (아직 커밋되지 않은 working tree 변경)
- 작성일: 2026-02-13 (local)
- 변경 규모: 91개 파일 변경 (대부분 문서/스킬 Markdown 대량 확장 + 일부 Rust/TSX 로직 변경)

## 커밋 게이트

- 상태: BLOCK
- 사유: PII(개인/민감정보) 필터링 집행 로직 불일치로 인해 LLM 전송 차단이 누락될 수 있음 (아래 CRITICAL 참고)

## 수행한 점검

- 변경 파일 목록: `git diff --name-only HEAD`
- 주요 코드 파일 패치 리뷰: `git diff HEAD -- <path>`
- 시크릿 스캔(working tree + diff): 일반적인 API 키/토큰/프라이빗 키 패턴
- 프론트 XSS 스캔: `dangerouslySetInnerHTML` / `innerHTML` 사용 여부 (`GIDO/web/src`)
- 품질 휴리스틱: 파일 길이(>800 LOC), TODO/FIXME/console, 중복/드리프트 위험

## 이슈 상세

### CRITICAL

1) PII 감지는 되지만, 일부 민감정보가 LLM으로 전송될 수 있는 경로가 남아있음

- 위치: `GIDO/src/llm/executor.rs:149`
- 위치: `GIDO/src/llm/executor.rs:277`
- 모델(Severity) 기준 소스: `GIDO/src/compliance/pii_filter.rs:46`

문제 설명:

- `pii_filter::check_pii(&prompt)`는 다양한 PII 타입을 감지하고 severity(`Absolute`, `Critical`, `High`)를 부여합니다.
- 그런데 `GIDO/src/llm/executor.rs`에서는 severity 기반이 아닌, 하드코딩된 타입 목록 매칭으로 차단/경고를 구현했습니다.
  - “ABSOLUTE” 차단 목록(execute): `GIDO/src/llm/executor.rs:153`
  - “경고 PII” 차단 목록(execute): `GIDO/src/llm/executor.rs:181`
  - 동일한 로직이 SSE 경로에도 반복됨: `GIDO/src/llm/executor.rs:280`, `GIDO/src/llm/executor.rs:305`
- 이 하드코딩 목록이 `GIDO/src/compliance/pii_filter.rs`의 severity 모델과 불일치하여, 감지된 항목이 있어도 집행(차단/경고)이 누락될 수 있습니다.
  - `MedicalInfo`/`HealthCheckup`는 `Absolute`인데도, executor의 “ABSOLUTE” 목록에 포함되어 있지 않음
    - severity 정의: `GIDO/src/compliance/pii_filter.rs:71`
    - 누락된 차단 목록: `GIDO/src/llm/executor.rs:155`
  - `ContractInfo`는 `Critical`인데도, executor의 경고/차단 목록에 포함되어 있지 않음
    - severity 정의: `GIDO/src/compliance/pii_filter.rs:77`
    - 누락된 매칭: `GIDO/src/llm/executor.rs:181`
  - `PhoneNumber`/`Email`/`Address`는 `High`로 감지되지만, executor에서는 별도 처리(경고/차단/사용자 고지) 없이 LLM 호출로 이어질 수 있음

보안/준법 영향:

- 의료정보(절대금지)가 “감지되었는데도” LLM 프롬프트에 포함되어 전송될 수 있습니다.
- 계약/기밀(critical)이 “감지되었는데도” 전송될 수 있습니다.
- 전화/이메일/주소(high)가 사용자에게 고지 없이 전송될 수 있습니다.

권장 수정(최소 변경 + 모델 일관성 유지):

- 타입 하드코딩 목록 대신, severity/계산 결과 기반으로 집행을 통일하세요.
  - `pii_result.allow_ai_input`는 `GIDO/src/compliance/pii_filter.rs:536`에서 이미 계산됨
  - `!pii_result.allow_ai_input` 이면 차단(ExecuteResult 실패 / SSE Error+Done)으로 고정
  - `pii_result.has_pii && pii_result.allow_ai_input` 이면 최소한 사용자에게 경고를 표시(현재는 조용히 통과 가능)

### HIGH

1) 비표준 모듈 임포트 방식: `#[path = "../compliance/pii_filter.rs"]`

- 위치: `GIDO/src/llm/executor.rs:12`

문제 설명:

- `#[path = ...] mod ...;`는 크레이트의 일반적인 모듈 구조를 우회합니다.
- 리스크:
  - 동일 파일이 다른 경로로도 모듈 선언되어 있으면, 타입/로직이 이중 컴파일(또는 중복 정의)될 수 있어 유지보수가 어려워짐
  - 리팩터링/모듈 경계가 불명확해지고 드리프트 위험 증가

권장 수정:

- `crate::compliance::pii_filter`(또는 `GIDO/src/compliance/mod.rs`에서 re-export)로 정상적인 모듈 import로 변경

2) 파일 길이 기준 초과(리뷰 난이도/회귀 위험)

- 위치: `GIDO/src/compliance/constitution.rs` (1058 LOC)

문제 설명:

- 파일이 800라인 휴리스틱 기준을 초과합니다.
- 이번 변경은 주로 식별자 정규화(`KLAW_*` -> `K-LAW_*`)로 보이지만, 거대 파일은 작은 수정도 회귀 위험을 키웁니다.

권장 수정:

- 챕터/규칙군 단위로 모듈 분리(예: `gido_rules.rs`, `k_law_rules.rs`, `remediation.rs`) 후 `mod.rs`에서 조립

### MEDIUM

1) PII 집행 로직 중복으로 인한 불일치 유발

- 위치: `GIDO/src/llm/executor.rs:149` 및 `GIDO/src/llm/executor.rs:277`

문제 설명:

- `execute()`와 `execute_with_events()`에 같은 로직이 복제되어 있습니다.
- 이미 severity 모델과 집행 목록 불일치(누락)를 발생시켰기 때문에, 동일 패턴이 재발할 가능성이 높습니다.

권장 수정:

- “허용/차단 + 사용자 메시지”를 계산하는 헬퍼 함수로 추출 후 두 경로에서 재사용

2) UI 그룹 분류의 문자열 비교(lexicographic) 의존

- 위치: `GIDO/web/src/pages/Constitution.tsx:250`

문제 설명:

- `id >= 'K-LAW_010' && id <= 'K-LAW_019'` 같은 비교는 ID 포맷 변화(패딩/구분자/접두사 추가)에 취약합니다.

권장 수정:

- 숫자 suffix를 파싱해 정수 비교하거나, 범위/챕터별 prefix 매핑을 명시적으로 유지

3) 런타임 산출물(PID 파일) 변경

- 위치: `.gido/web.pid:1`

문제 설명:

- PID 파일은 실행 시점에 바뀌는 런타임 산출물이며 보통 커밋 대상이 아닙니다.
- 또한 diff에 `\ No newline at end of file`이 표시됩니다.

권장 수정:

- `.gido/web.pid`를 gitignore 처리하거나, PR/릴리즈에 포함되지 않도록 정책화

### LOW

1) EOF newline 누락(포맷)

- 위치: `.gido/data/trends/global.json:1`
- 위치: `.gido/web.pid:1`

2) “시크릿처럼 보이는” 예시 문자열 존재

- 관찰: 테스트/문서/예시 코드에 `sk-...`, `ghp_...` 형태의 placeholder가 존재합니다.
- 리스크: 일부 자동 시크릿 스캐너가 placeholder도 오탐으로 잡을 수 있음

권장 수정:

- placeholder를 더 명확한 더미 형태로 바꾸거나(예: `sk-...`), 스캐너 제외 규칙을 적용

## 종합 의견

- 변경의 대부분은 `KLAW_*` -> `K-LAW_*`로의 식별자 정규화(템플릿/문서/UI 반영)입니다.
- 동작 변경(behavior)에 직접 영향이 있는 부분은 `GIDO/src/llm/executor.rs`의 PII 게이트 추가인데, 현재는 severity 모델과 집행이 불일치하여 준법/보안 관점에서 **BLOCK**이 타당합니다.

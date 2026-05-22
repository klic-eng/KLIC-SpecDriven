---
name: gido:brainstorm
description: 브레인스토밍 + 심층질의
category: planning
arguments:
  - name: topic
    description: 브레인스토밍 주제 (예: "사용자 인증 시스템")
    required: false
  - name: --alternatives
    description: 대안 개수 (기본 3)
    required: false
  - name: --with-diagrams
    description: 아키텍처 다이어그램 포함
    required: false
  - name: --quick
    description: 심층질의 생략, 대안 생성만
    required: false
---

# 브레인스토밍 + 심층질의

아이디어 탐색, 대안 생성, 심층질의를 통한 설계 확정을 수행한다.

## Steps

### 1. 탐색 (Explore)

코드베이스를 탐색하여 기존 패턴과 제약을 파악한다.

- `.gido/artifacts/` 스캔 — `consult_when`이 현재 주제와 관련된 아티팩트 로드
- `.gido/artifacts/glossary.md` 로드 — 기존 용어사전 확인
- `docs/adr/` 확인 — 기존 아키텍처 결정 파악
- 관련 스펙(`.gido/specs/`) 탐색 — 중복/충돌 여부 확인
- 코드에서 답을 찾을 수 있으면 코드를 먼저 탐색

**UI/프론트엔드 주제 감지 시 추가 탐색:**

주제에 UI, 화면, 대시보드, 프론트, CSS, 컴포넌트, 페이지 등의 키워드가 포함되면:

```bash
# 스펙에 CSS 프레임워크 이미 정의됐는지
grep -r "css\|tailwind\|bootstrap\|framework" .gido/specs/ 2>/dev/null | head -5

# 프로젝트 기존 CSS 스택 확인
cat package.json 2>/dev/null | grep -E '"tailwind|bootstrap|styled|antd|mui"'
```

기존 결정이 있으면 탐색 결과에 포함하여 중복 결정 방지.

**탐색 완료 후 반드시 가정을 먼저 공개한다:**

```
[가정 공개]
- 이것은 <웹 앱 / 모바일 앱 / API / ...>이라고 가정한다
- <기능 Y>가 필요하다고 가정한다
- 완료 조건은 <Z>라고 가정한다
- <기타 추론한 가정>

맞지 않는 가정이 있으면 지금 수정해줘.
```

가정이 틀렸으면 수정 확인 후 다음 단계로 넘어간다.

### 2. 생성 (Generate)

3개 이상의 대안 접근법을 생성하고 각각의 트레이드오프를 분석한다.

- 평가 기준: 확장성, 보안, 복잡도, 스펙 준수성
- 각 대안의 장단점을 명시적으로 나열
- 사용자에게 대안 선택을 요청

**UI/프론트엔드 주제인 경우 대안에 반드시 포함:**

| 결정 축 | 포함 이유 |
|---------|---------|
| CSS 프레임워크 선택 | Tailwind v4 / Bootstrap / shadcn / Ant Design / MUI / 전자정부 공통 CSS 중 어느 것이 이 프로젝트에 맞는지 |
| 컴포넌트 전략 | 라이브러리 기반 vs 직접 구현 vs 혼합 |
| 디자인 시스템 필요 여부 | 재사용 컴포넌트 규모가 시스템 수준인지 단순 스타일 가이드 수준인지 |

CSS 프레임워크 결정 없이 UI 관련 브레인스토밍을 종료하지 않는다.

### 3. 심층질의 (Deep-Probe / grill-me)

설계 트리의 각 분기를 하나씩 파고들며 결정을 확정한다. `--quick` 시 생략.

**핵심 규칙 (grill-me 원칙)**:
- **한 번에 하나의 질문만**, 사용자 피드백 대기
- **각 질문마다 추천 답변을 함께 제시**한다 — 질문만 던지지 않는다
  > 예: "JWT vs 세션 — 여기선 무상태 스케일링이 필요하므로 JWT를 추천합니다. 어떻게 생각하시나요?"
- 질문으로 답할 수 있는 게 코드베이스에 있으면 **먼저 코드를 탐색**하고 그 결과를 근거로 추천한다
- 결정 간 **의존성을 추적**한다 — 앞 결정이 뒤 질문의 선택지를 좁혀야 한다
  > 예: "MSA 선택 → 서비스 간 통신은 REST vs gRPC — MSA이면 gRPC를 추천합니다"

**추가 압박 규칙**:
- 용어 충돌: "용어사전에 'X'가 Y로 정의됐는데, 지금은 Z처럼 사용 중 — 어느 쪽인가?"
- 엣지 케이스: "사용자가 동시에 두 기기에서 로그인하면 어떻게 되나?"
- 코드 모순: "코드는 전체 취소만 있는데 방금 부분 취소 가능하다고 했다 — 어느 쪽인가?"

### 4. 결정 (Decide)

심층질의 결과를 바탕으로 최종 접근법을 확정한다.

- 선택 근거를 명시적으로 기록
- 제외된 대안과 제외 사유를 간략히 정리

### 5. 기록 (Document)

결정된 내용을 즉시 기록한다.

- `.gido/artifacts/glossary.md` 인라인 업데이트 — 새로 확정된 용어 추가 (배치 금지)
- ADR 생성 — 3조건 모두 충족 시에만:
  1. 되돌리기 어려움
  2. 놀라움 (미래 독자가 의문을 가질 결정)
  3. 실제 트레이드오프 (genuine한 대안이 있었음)

**UI/프론트엔드 결정이 있었으면 추가 기록:**

design.md의 `## Tech Stack` 섹션을 찾아 아래 고정 형식으로 추가한다.
섹션이 없으면 파일 끝에 섹션째 추가한다.

```bash
# design.md에 CSS + 토큰 전략 기록 (spec:new + harness:ux + harness:build가 이 형식으로 읽는다)
# CSS Framework 고정 형식: "- CSS Framework: <값>"
grep -q "CSS Framework:" .gido/specs/<spec>/design.md 2>/dev/null \
  || echo "- CSS Framework: <결정된 프레임워크>" >> .gido/specs/<spec>/design.md

# Design Token Strategy 고정 형식: "- Design Token Strategy: none|basic|3-tier|5-tier"
grep -q "Design Token Strategy:" .gido/specs/<spec>/design.md 2>/dev/null \
  || echo "- Design Token Strategy: <none|basic|3-tier|5-tier>" >> .gido/specs/<spec>/design.md

# Dark Mode / Multi-brand (해당 시에만 기록)
# "- Dark Mode: yes|no"
# "- Multi-brand: yes|no"
```

**토큰 전략 결정 기준 (브레인스토밍 중 판단):**

| 조건 | 권장 전략 |
|------|---------|
| MVP / 빠른 프로토타이핑 | `none` |
| 단일 브랜드, 다크모드 없음 | `basic` |
| 단일 브랜드, 다크모드 지원 | `3-tier` |
| 멀티브랜드 또는 White-label | `5-tier` |
| 크로스플랫폼 (Web + Native) | `5-tier` |

> 위 형식으로 기록하지 않으면 `spec:new`와 `harness:ux`가 다시 물어보게 된다.

### 6. 다음 (Next)

`/gido:spec new`로 확정된 접근법을 정식 스펙으로 변환할 것을 권장한다.

**UI/프론트엔드 주제인 경우:**

CSS 프레임워크는 2~4단계(생성→심층질의→결정)에서 반드시 확정한다.
결정 없이 브레인스토밍을 종료하면 spec:new와 harness:ux가 다시 물어보게 된다.

```
CSS 프레임워크 결정됨 → 5단계에서 design.md 기록 → spec:new (Q9-CSS) → harness:ux
CSS 프레임워크 미결정 → 4단계(결정)로 되돌아가 확정 후 진행
```

> 📎 [심층질의 참고](references/deep-probe-reference.md)
> 📎 [용어사전 형식](references/glossary-format-reference.md)

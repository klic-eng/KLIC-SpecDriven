# 자동 검증 파이프라인 (MANDATORY)

코드 작성 완료 후 **반드시** 아래 3단계 검증을 수행한다. 검증 없이 사용자에게 "완료"라고 말하지 않는다.

## 4-1. fde:ratio — 논리 정합성 분석

`fde:ratio` 에이전트를 호출하여 다음을 검증한다:

```
검증 항목:
□ data.js의 archMap.edges가 실제 코드베이스의 모듈 의존성과 일치하는가?
□ chats[].messages의 actor 순서가 실제 실행 흐름과 일치하는가?
□ charts[].data의 수치가 코드베이스 실태와 부합하는가? (줄 수, 비율 등)
□ modules[] 순서가 "외부→내부" 줌인 구조를 따르는가?
□ 모듈 간 설명이 상호 모순되지 않는가? (M2에서 "6개 언어"라고 했으면 M4에서도 동일)
□ 코드 번역 블록의 코드가 실제 파일 내용과 일치하는가?
□ flow 다이어그램의 단계가 실제 코드 경로와 일치하는가?
```

Agent 호출:
```
Agent(subagent_type="fde:ratio", prompt="
  다음 강좌 파일들을 읽고 논리 정합성을 검증하라:
  - index.html: 모듈 구조와 콘텐츠
  - js/data.js: APP_DATA 스키마 (archMap, chats, charts)
  - 원본 코드베이스: [프로젝트 경로]

  검증 기준: data.js의 노드/엣지가 실제 코드 의존성과 일치하는지,
  chat 메시지의 실행 흐름이 정확한지, 차트 수치가 현실적인지.
  불일치 항목을 파일:줄 단위로 리포트하라.
")
```

## 4-2. fde:veritas — 가이드/규칙 위반 검증

`fde:veritas` 에이전트를 호출하여 다음을 검증한다:

```
검증 항목:
□ fullpage.js: <div class="section"> 사용? (not <section>)
□ fullpage.js: licenseKey: 'gplv3-license' 설정?
□ fullpage.js: fullpage.min.css가 FDE CSS보다 먼저 로드?
□ fullpage.js: lockAnchors + recordHistory 설정? (file:// 안전)
□ tippy.js: popper.min.js → tippy.umd.min.js 로드 순서?
□ tippy.js: allowHTML: true 설정? (HTML 콘텐츠 사용 시)
□ tippy.js: 존재하지 않는 테마(light-border 등) 사용 안 함?
□ CSS: course.css가 @layer custom { } 래퍼 사용?
□ CSS: 하드코딩 hex/rgb 색상 없음? (var() 필수)
□ 코드 블록: white-space: pre 또는 <pre> 태그 사용?
□ 콘텐츠 밀도: 모듈당 HTML 150줄+, <p> 10개+, tippy 5개+?
□ 시각요소 앞뒤 설명 존재?
□ K-LAW_004: AI 생성 콘텐츠 표시 포함?
□ 오프라인 동작: Google Fonts 외 외부 CDN 없음?
```

Agent 호출:
```
Agent(subagent_type="fde:veritas", prompt="
  다음 강좌 폴더를 검증하라: .gido/courses/[name]/
  검증 기준: learn-full 스킬의 주의사항 #1~#28 전체 (`content-guidelines.md` 참조).
  위반 항목을 심각도(CRITICAL/HIGH/MEDIUM)로 분류하여 리포트하라.
")
```

## 4-3. Context7 — 라이브러리 문서 대조 (3회)

Context7 MCP를 사용하여 핵심 라이브러리 3개의 설정을 공식 문서와 대조한다.
**반드시 3회 수행** (라이브러리당 1회):

```
라운드 1: fullpage.js
  resolve-library-id("fullpage.js")
  query-docs(libraryId, "licenseKey, section slide HTML structure,
    scrollOverflow, controlArrows, slidesNavigation, afterLoad callback,
    lockAnchors, recordHistory, CSS file requirement")
  → app.js 설정과 대조

라운드 2: vis-network
  resolve-library-id("vis-network")
  query-docs(libraryId, "Network initialization DataSet,
    node click event, physics barnesHut options, node shapes")
  → components.js의 renderArchMap()과 대조

라운드 3: tippy.js
  resolve-library-id("tippy.js")
  query-docs(libraryId, "data-tippy-content initialization,
    allowHTML option, theme configuration, popper dependency,
    appendTo option, UMD script loading")
  → interactions.js의 initTippy()와 대조
```

각 라운드에서 **불일치가 발견되면 즉시 수정**하고, 수정 내용을 사용자에게 보고한다.

## 4-4. 검증 결과 종합

3단계 검증 결과를 요약 테이블로 보고한다:

```markdown
| 검증 | 에이전트 | 결과 | 발견 이슈 | 수정 |
|------|---------|------|----------|------|
| 논리 정합성 | fde:ratio | PASS/FAIL | ... | ... |
| 가이드 준수 | fde:veritas | PASS/FAIL | ... | ... |
| fullpage.js | Context7 #1 | PASS/FAIL | ... | ... |
| vis-network | Context7 #2 | PASS/FAIL | ... | ... |
| tippy.js | Context7 #3 | PASS/FAIL | ... | ... |
```

**모든 CRITICAL 이슈가 수정된 후에만 사용자에게 완료 보고.**

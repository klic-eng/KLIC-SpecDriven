---
name: analyze:learn
description: >
  코드베이스를 인터랙티브 HTML 강좌로 변환.
  -lite(단일 HTML) 또는 -full(FDE 폴더형 인터랙티브) 플래그로 모드 선택.

  사용법:
  - /gido:analyze:learn -lite [경로]  → 단일 HTML 강좌
  - /gido:analyze:learn -full [경로]  → FDE 폴더형 인터랙티브 강좌
  - /gido:analyze:learn [경로]        → 모드 선택 프롬프트

  트리거:
  - "코드베이스를 강좌로 만들어줘", "이 코드 설명해줘"
  - "인터랙티브 튜토리얼 만들어줘", "이 프로젝트 가르쳐줘"
  - "코드 학습 자료 만들어줘", "이 레포 분석해서 강좌로"
context: fork
---

# 코드베이스 → 인터랙티브 강좌

이 스킬은 코드베이스를 분석하여 인터랙티브 강좌를 생성한다.

## 인자 파싱 (MANDATORY)

ARGUMENTS에서 플래그와 경로를 파싱한다:

```
ARGUMENTS 파싱 규칙:
  -lite  → Lite 모드 (analyze:learn-lite 스킬 로드)
  -full  → Full 모드 (analyze:learn-full 스킬 로드)
  나머지 → 대상 경로 (로컬 폴더 또는 GitHub URL)

예시:
  "-lite ../KLIC-Chatting"      → mode=lite,  path=../KLIC-Chatting
  "-full"                       → mode=full,  path=현재 디렉토리
  "../other-project -full"      → mode=full,  path=../other-project
  "../project Full로 작성"      → mode=full,  path=../project
  "https://github.com/u/r -lite" → mode=lite, path=https://github.com/u/r
  ""                            → mode=없음,  path=없음
```

**텍스트 힌트도 파싱한다:**
- "Full", "풀", "자세하게", "인터랙티브" → `-full`과 동일
- "Lite", "라이트", "가볍게", "빠르게", "단일" → `-lite`와 동일

## 실행 흐름

```
ARGUMENTS 파싱
    ↓
모드 결정됨?
    ├─ YES: -lite → Skill("gido:analyze:learn-lite") 즉시 로드 + 실행
    ├─ YES: -full → Skill("gido:analyze:learn-full") 즉시 로드 + 실행
    └─ NO  → 아래 선택지 표 보여주고 사용자 선택 대기
```

**모드가 결정되면 해당 스킬을 Skill 도구로 로드하고, 대상 경로를 인자로 전달한다.**
**선택지를 보여주고 끝나는 것이 아니라, 스킬을 실제로 호출해야 한다.**

## 모드 선택 프롬프트 (플래그 없을 때만)

플래그가 없을 때 사용자에게 보여줄 선택지:

| | Lite (`-lite`) | Full (`-full`) |
|---|---|---|
| **출력** | 단일 `.html` 파일 | 폴더 (`index.html` + `css/` + `js/` + `components/`) |
| **시각화** | CSS 애니메이션, 코드↔한국어 번역 | Fullpage.js, Vis-network 맵, ApexCharts, Group Chat |
| **용량** | ~100KB | ~2MB (vendor 포함) |
| **장점** | 빠르고 가벼움, 어디서든 열림 | 풍부한 인터랙션, 프레젠테이션급 |
| **적합** | 빠른 개요, 팀 공유 | 깊은 학습, 온보딩 자료 |

> `-lite` 또는 `-full` 을 선택해주세요.

## 원본

[zarazhangrui/codebase-to-course](https://github.com/zarazhangrui/codebase-to-course) 한글화.

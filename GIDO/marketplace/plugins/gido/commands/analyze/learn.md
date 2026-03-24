---
name: gido:analyze:learn
description: 코드베이스를 인터랙티브 HTML 강좌로 변환 — 스크롤 기반 모듈, 애니메이션, 퀴즈, 코드↔한국어 번역
cli_command: gido analyze learn <path|url>
category: analyze
arguments:
  - name: target
    description: "대상 코드베이스 경로 또는 GitHub URL (생략 시 현재 디렉토리)"
    required: false
    type: string
examples:
  - command: gido analyze learn
    description: 현재 프로젝트를 인터랙티브 강좌로 변환
  - command: gido analyze learn ../my-project
    description: 지정 경로의 프로젝트를 강좌로 변환
  - command: gido analyze learn https://github.com/user/repo
    description: GitHub 레포를 클론하여 강좌로 변환
related:
  - gido:analyze:reverse
  - gido:analyze:gap
  - gido:code:review
---

# /gido:analyze:learn — 코드베이스 → 인터랙티브 강좌

코드베이스를 분석하여 단일 HTML 인터랙티브 강좌 파일을 생성한다.

## 사용법

```bash
gido analyze learn                              # 현재 프로젝트
gido analyze learn ../other-project             # 다른 로컬 프로젝트
gido analyze learn https://github.com/user/repo # GitHub 레포
```

## 생성 결과

단일 HTML 파일 (`.gido/courses/<project-name>-course.html`):
- 스크롤 기반 5-8개 모듈
- 코드↔한국어 나란히 번역
- 애니메이션 데이터 흐름 시각화
- 인터랙티브 퀴즈 (적용 테스트, 암기 아님)
- 용어집 툴팁 (모든 기술 용어에 한국어 정의)
- 오프라인 동작 (Google Fonts 외 외부 의존성 없음)

## 프로세스

1. **코드베이스 분석** — 핵심 파일 읽기, 데이터 흐름 추적, 배우 파악
2. **커리큘럼 설계** — 5-8개 모듈, 사용자 경험→코드 내부로 줌인
3. **강좌 빌드** — 기반→모듈별→마감 순서. 한 모듈씩.
4. **리뷰** — 브라우저에서 열고 피드백

## 원본

[zarazhangrui/codebase-to-course](https://github.com/zarazhangrui/codebase-to-course) 한글화.

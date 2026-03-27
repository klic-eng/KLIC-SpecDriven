# 연구 디렉티브

## 도메인
spec

## 목표
스펙 품질 점수를 최적화한다. (방향: higher_is_better)

## 수정 가능한 파일
- GIDO/marketplace/plugins/gido/commands/project/implement.md
- GIDO/marketplace/plugins/gido/commands/project/init.md
- GIDO/marketplace/plugins/gido/commands/project/status.md
- GIDO/marketplace/plugins/gido/commands/project/workflow.md
- GIDO/marketplace/plugins/gido/commands/project/worktree.md

## 수정 불가 파일
- .gido/sponte/eval/ (전체)
- .gido/sponte/meta.toml (불변)
- YAML frontmatter (`---` 블록) — 수정 금지

## 전략 사이클 간격
실험 30회마다 전략 사이클 실행

## 제약 조건
- 커맨드의 기능적 의미를 변경하지 않는다
- 한국어/영어 혼용 유지 (기존 스타일 따름)

## 단순성 원칙
동일한 개선이라면 더 단순한 표현을 선택한다.

## NEVER STOP
루프가 시작되면 사용자가 수동 중단할 때까지 절대 멈추지 않는다.

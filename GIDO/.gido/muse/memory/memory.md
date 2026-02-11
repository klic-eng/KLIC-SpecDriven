# MEMORY

> GIDO가 학습한 영구적인 기억입니다. 사람이 직접 편집할 수 있습니다.

## 프로젝트 구조 규칙

- **Cargo 실행 위치**: 모든 Cargo 명령은 `GIDO/` 디렉토리에서 실행
- **.gido 위치**: 프로젝트 루트
- **경로 접근**: `crate::gido_paths::*` 모듈 사용 (절대 경로 하드코딩 금지)

## 학습한 코딩 패턴

### TDD 워크플로우

1. RED: 실패하는 테스트 먼저 작성
2. GREEN: 최소한의 코드로 테스트 통과
3. REFACTOR: 코드 개선

### 이중 저장소 전략

- **JSONL**: 기계용, 빠른 검색과 분석
- **Markdown**: 사람용, Git 버전 관리, 직접 편집 가능

## 해결한 문제

### Web 명령어 없음
- 문제: `error: unrecognized subcommand 'web'`
- 원인: cli.rs에 Web variant 미등록
- 해결: Commands enum에 Web { action } 추가

## 최근 세션 요약

### 2026-02-08: MUSE Phase 2.5 완료
- Markdown 저장소 구현 (SOUL, MEMORY, HEARTBEAT)
- JSONL ↔ Markdown 동기화
- CLI 명령어 추가

---
*이 파일은 자동으로 생성되었으며 사람이 직접 편집할 수 있습니다.*
## 테스트 엔트리

---
2026-02-09 04:10 
Tags: test, cli
---
이것은 테스트 엔트리입니다


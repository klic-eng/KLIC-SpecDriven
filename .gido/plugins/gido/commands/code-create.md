---
description: 스펙에서 코드 생성 (new hierarchical command)
---

## /gido:code-create

스펙을 기반으로 TDD 방식으로 코드를 생성합니다.

### 사용법
```
/gido:code-create <spec-name> [options]
```

### 옵션
- `--tdd`: 테스트 우선 개발 모드
- `--iterate`: 자동 반복 개선 (갭 분석 → 코드 생성)
- `--max-iterations <n>`: 최대 반복 횟수 (기본: 3)
- `--target-rate <n>`: 목표 매치율 (기본: 90)
- `--output <dir>`: 출력 디렉토리 (기본: src/)
- `--verbose`: 상세 출력
- `--dry-run`: 드라이런 모드

### 예시
```
/gido:code-create user-auth
/gido:code-create user-auth --tdd --iterate
/gido:code-create api-endpoint --output lib/api/
```

### 참고
- **이전 명령어**: `/gido:amen` (deprecated, 0.3.0에서 제거 예정)
- **관련 명령어**: `/gido:code-review`, `/gido:code-fix`
- **문서**: [Code Generation Workflow](https://github.com/klic-sdd/gido/docs/code-generation.md)

### CLI 명령어
```bash
gido code create <spec> [options]
```

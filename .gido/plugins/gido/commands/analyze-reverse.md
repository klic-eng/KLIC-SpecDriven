---
description: 코드 → 스펙 추출 (new hierarchical command)
---

## /gido:analyze-reverse

기존 코드에서 스펙을 추출하여 문서화합니다.

### 사용법
```
/gido:analyze-reverse <path> [options]
```

### 옵션
- `-n, --name <name>`: 스펙 이름
- `-o, --output <file>`: 출력 파일
- `--min-confidence <n>`: 최소 신뢰도 (기본: 0.5)
- `--english`: 영어로 작성
- `--verbose`: 상세 출력
- `--extract-only`: 추출만 수행 (머지 안 함)
- `--show-domains`: 도메인 분석 표시
- `--detailed-confidence`: 상세 신뢰도 표시

### 예시
```
/gido:analyze-reverse src/
/gido:analyze-reverse src/auth/ -n user-auth
/gido:analyze-reverse lib/api/ --show-domains
```

### 참고
- **이전 명령어**: `/gido:reverse` (여전히 사용 가능)
- **관련 명령어**: `/gido:analyze-gap`, `/gido:spec-new`
- **지원 언어**: Python, TypeScript, JavaScript, Rust, Go, Java

### CLI 명령어
```bash
gido analyze reverse <path> [options]
# 또는 이전 명령어 (여전히 지원)
gido reverse scan <path> [options]
```

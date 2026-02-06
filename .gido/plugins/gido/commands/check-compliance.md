---
description: 한국 AI 기본법 준수 검사 (new hierarchical command)
---

## /gido:check-compliance

한국 AI 기본법(2026-01-22 시행) 준수 여부를 검사합니다.

### 사용법
```
/gido:check-compliance <file> [options]
```

### 옵션
- `--pii`: 개인정보 검사
- `--deepfake`: 딥페이크 위험도 평가
- `--bias`: 편향성 검사
- `--watermark`: 워터마크 확인
- `--beginner`: 초보자용 대화형 체크
- `--office`: 직장인 체크리스트 출력
- `--creator`: 크리에이터 체크리스트 출력

### 예시
```
/gido:check-compliance input.txt
/gido:check-compliance input.txt --pii
/gido:check-compliance dataset.csv --bias
```

### 참고
- **이전 명령어**: `/gido:compliance` (deprecated, 0.3.0에서 제거 예정)
- **관련 명령어**: `/gido:check-quality`, `/gido:check-security`
- **법률 정보**: [한국 AI 기본법](https://www.law.go.kr/법령/인공지능법Basic) (2026-01-22 시행)

### CLI 명령어
```bash
gido check compliance <file> [options]
```

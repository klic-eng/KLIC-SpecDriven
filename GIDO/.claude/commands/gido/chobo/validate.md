---
name: chobo:validate
description: Chobo 스펙 유효성 검증
arguments:
  - name: spec-name
    description: 스펙 이름
    required: true
  - name: --strict
    description: 엄격 검증 모드
    required: false
---

# /chobo:validate - 스펙 검증

Chobo 스펙 파일들의 유효성을 검증합니다.

## 검증 항목

### 필수 검증
- [ ] 모든 5개 파일 존재
- [ ] 각 파일에 필수 섹션 포함
- [ ] PDCA 순서 일관성

### 품질 검증
- [ ] 요구사항 명확성
- [ ] 수용 기준 테스트 가능성
- [ ] 작업 목록 구체성

## 출력 형식

```markdown
## 검증 결과: user-login

### 파일 검증
✅ requirements.md (Plan)
✅ design.md (Design)
⚠️ tasks.md (Check) - 3개 작업 미완료
✅ acceptance.md (Act)
⬜ report.md (Report) - 미작성

### 품질 점수: 75/100

### 권장 조치
1. tasks.md 미완료 작업 처리
2. report.md 작성 시작
```

## 사용 예시

```bash
/chobo:validate user-login
/chobo:validate user-login --strict
```

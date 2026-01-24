---
name: compliance
description: 한국 AI 기본법 준수 검사 (2026-01-22 시행). PII, 딥페이크, 편향성 검사.
disable-model-invocation: true
argument-hint: "<check|pii|deepfake|beginner|office|creator> [input]"
---

# GIDO Compliance - AI 기본법 준수 검사

한국 AI 기본법(2026-01-22 시행) 준수 여부를 검사합니다.

## 사용법

```bash
/gido:compliance <subcommand> [input] [options]

# 서브커맨드
check <file>      전체 준법성 검사
pii <file>        개인정보(PII) 검사
deepfake          딥페이크 위험도 평가
beginner          초보자용 대화형 체크
office            직장인 체크리스트 출력
creator           크리에이터 체크리스트 출력
report            AI 위험평가 보고서 생성
```

## 검사 항목

| 항목 | 설명 |
|------|------|
| PII | 주민번호, 계좌번호, 비밀번호 등 개인정보 |
| 딥페이크 | 합성 콘텐츠 위험도 |
| 편향성 | 성별, 인종, 연령 편향 검사 |
| 워터마크 | AI 콘텐츠 워터마크 확인 |

## 초보자용 5가지 질문

```
1. 개인정보가 포함되어 있나요?
2. 다른 사람의 얼굴/목소리를 사용하나요?
3. 그 사람의 동의를 받았나요?
4. AI로 만들었다고 표시할 건가요?
5. 회사 업무용인가요?
```

## 예시

```bash
# 전체 준법성 검사
/gido:compliance check input.txt

# 개인정보 검사
/gido:compliance pii input.txt

# 딥페이크 위험도 평가
/gido:compliance deepfake

# 초보자용 대화형 체크
/gido:compliance beginner

# 직장인 체크리스트
/gido:compliance office

# 크리에이터 체크리스트
/gido:compliance creator

# AI 위험평가 보고서 생성
/gido:compliance report --name my-project
```

## 출력 예시

```
🔒 AI 기본법 준수 검사
═══════════════════════════════════════════════

  검사 결과:
  ─────────────────────────────────────────────
  개인정보 (PII)    ⚠️ 경고     3건 발견
  딥페이크 위험     ✅ 안전     해당 없음
  편향성            ✅ 안전     편향 없음
  AI 워터마크       ❌ 미적용   표시 필요

  발견된 PII:
  ─────────────────────────────────────────────
  Line 15: 주민등록번호 패턴 발견
  Line 23: 휴대전화번호 발견
  Line 45: 이메일 주소 발견

  권장 조치:
  ─────────────────────────────────────────────
  1. 개인정보 마스킹 또는 제거
  2. AI 생성 콘텐츠 워터마크 추가
  3. 고영향 AI 시스템 등록 검토
```

## CLI 동일 명령어

```bash
gido compliance check input.txt
gido compliance pii input.txt
gido compliance deepfake
gido compliance beginner
gido compliance office
gido compliance creator
```

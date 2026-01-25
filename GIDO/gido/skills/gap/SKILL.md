---
name: gap
description: 설계-구현 Gap 분석. requirements.md와 실제 코드 간 차이 분석.
disable-model-invocation: true
argument-hint: "<analyze|all|summary> [spec-name] [-v] [-o output]"
---

# GIDO Gap - 설계-구현 Gap 분석

requirements.md와 실제 구현 코드 간의 차이(Gap)를 분석합니다.

## 사용법

```bash
/gido:gap <subcommand> [args] [options]

# 서브커맨드
analyze <name>    특정 스펙 갭 분석
all               전체 스펙 갭 분석
summary           갭 분석 요약 (대시보드)

# 옵션
-v, --verbose     상세 분석
-o, --output      결과 저장 파일
```

## 매치율 기준

| 매치율 | 상태 | 권장 조치 |
|--------|------|-----------|
| 90% 이상 | 설계-구현 일치 | 완료 |
| 70-89% | 부분 개선 권장 | 수동/자동 선택 |
| 70% 미만 | 자동 반복 개선 권장 | `gido amen --iterate` |

## 예시

```bash
# 특정 스펙 갭 분석
/gido:gap analyze user-auth

# 상세 분석
/gido:gap analyze user-auth -v

# 결과 저장
/gido:gap analyze user-auth -o gap.md

# 전체 스펙 분석
/gido:gap all

# 대시보드 보기
/gido:gap summary
```

## 출력 예시

```
📊 Gap Analysis: user-auth
═══════════════════════════════════════════════

  매치율: 78%
  ─────────────────────────────────────────────
  요구사항     구현 상태      매치
  REQ-001      ✅ 완료        100%
  REQ-002      ⚠️ 부분        60%
  REQ-003      ❌ 미구현      0%

  권장 조치:
  ─────────────────────────────────────────────
  REQ-002: validateCredentials 함수 검증 로직 보완
  REQ-003: generateRefreshToken 함수 구현 필요

  → gido amen user-auth --iterate
```

## CLI 동일 명령어

```bash
gido gap analyze user-auth
gido gap analyze user-auth -v
gido gap analyze user-auth -o gap.md
gido gap all
gido gap summary
```

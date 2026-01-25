---
name: watch
description: 파일 감시 모드. 실시간 변경 감지 및 자동 분석.
disable-model-invocation: true
argument-hint: "<start|status> [path] [options]"
---

# GIDO Watch - 파일 감시 모드

파일 변경을 실시간으로 감지하고 자동으로 영향 분석을 실행합니다.

## 사용법

```bash
/gido:watch <subcommand> [path] [options]

# 서브커맨드
start [path]      파일 감시 시작 (기본: src/)
status            감시 상태 확인

# 옵션
--spec <name>      특정 스펙 관련 파일만 감시
--auto-analyze     변경 시 자동 영향 분석 실행
--debounce <ms>    디바운스 시간 (기본: 500ms)
-v, --verbose      상세 출력
```

## 예시

```bash
# src/ 감시 시작
/gido:watch start

# 현재 디렉토리 전체 감시
/gido:watch start .

# 자동 분석 활성화
/gido:watch start --auto-analyze

# 특정 스펙 관련 파일만
/gido:watch start --spec user-auth

# 1초 디바운스
/gido:watch start --debounce 1000

# 감시 상태 확인
/gido:watch status
```

## 출력 예시

```
👁️ GIDO Watch Mode
═══════════════════════════════════════════════

  감시 대상: src/
  ─────────────────────────────────────────────
  파일 수: 45개
  스펙 연결: user-auth, post-service
  자동 분석: ✅ 활성화
  디바운스: 500ms

  최근 변경:
  ─────────────────────────────────────────────
  21:15:32  src/auth/login.rs      Modified
  21:15:30  src/auth/jwt.rs        Modified
  21:14:55  src/models/user.rs     Created

  자동 분석 결과:
  ─────────────────────────────────────────────
  user-auth: 매치율 85% → 78% (⬇️)
  → src/auth/login.rs 변경으로 REQ-003 영향

  Ctrl+C to stop watching...
```

## 자동 분석 트리거

| 이벤트 | 동작 |
|--------|------|
| 파일 생성 | Gap 분석 + 영향 분석 |
| 파일 수정 | Gap 분석 + 영향 분석 |
| 파일 삭제 | 영향 분석 |
| 스펙 수정 | 전체 영향 분석 |

## CLI 동일 명령어

```bash
gido watch start
gido watch start .
gido watch start --auto-analyze
gido watch start --spec user-auth
gido watch start --debounce 1000
gido watch status
```

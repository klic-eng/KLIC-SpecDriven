---
name: tool
description: 외부 도구 관리. 설치/제거/목록 조회.
disable-model-invocation: true
argument-hint: "<list|install|remove> [tool-name]"
---

# GIDO Tool - 외부 도구 관리

GIDO에서 사용하는 외부 도구들을 관리합니다.

## 사용법

```bash
/gido:tool <subcommand> [args]

# 서브커맨드
list              설치된 도구 목록
install <name>    도구 설치
remove <name>     도구 제거
```

## 설치 가능한 도구

| 도구 | 설명 |
|------|------|
| `agent-browser` | AI 브라우저 자동화 (Playwright 기반) |
| `toon-rs` | 토큰 최적화 압축 라이브러리 |

## 예시

```bash
# 설치된 도구 목록
/gido:tool list

# 도구 설치
/gido:tool install agent-browser

# 도구 제거
/gido:tool remove agent-browser
```

## 출력 예시

```
🔧 GIDO Tool Manager
═══════════════════════════════════════════════

  설치된 도구:
  ─────────────────────────────────────────────
  agent-browser    ✅ v1.2.0    AI 브라우저 자동화
  toon-rs          ✅ v2.1.0    토큰 최적화 라이브러리

  설치 가능:
  ─────────────────────────────────────────────
  agent-skills     ❌          AI 스킬 런타임
```

## CLI 동일 명령어

```bash
gido tool list
gido tool install agent-browser
gido tool remove agent-browser
```

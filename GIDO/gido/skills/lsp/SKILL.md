---
name: lsp
description: LSP 에디터 통합. VS Code, Neovim 등에서 실시간 스펙 검증.
disable-model-invocation: true
argument-hint: "<start|status|setup> [editor]"
---

# GIDO LSP - 에디터 통합

VS Code, Neovim 등 에디터에서 GIDO 스펙 파일을 실시간으로 검증합니다.

## 사용법

```bash
/gido:lsp <subcommand> [args] [options]

# 서브커맨드
start             LSP 서버 시작 (stdio)
status            상태 확인 및 설정 안내
setup [editor]    에디터 설정 생성

# 옵션
--debug           디버그 모드
```

## 지원 기능

| 기능 | 설명 |
|------|------|
| 실시간 검증 | EARS 형식 실시간 검증 |
| 자동완성 | RFC 2119 키워드 자동완성 |
| 스니펫 | 요구사항 패턴 스니펫 |
| 호버 | 키워드 호버 설명 |

## 지원 에디터

| 에디터 | 설정 파일 |
|--------|----------|
| VS Code | `.vscode/settings.json` |
| Neovim | `~/.config/nvim/init.lua` |
| Emacs | `~/.emacs.d/init.el` |

## 예시

```bash
# LSP 서버 시작
/gido:lsp start

# 디버그 모드
/gido:lsp start --debug

# 상태 및 설정 안내
/gido:lsp status

# VS Code 설정 생성
/gido:lsp setup vscode

# Neovim 설정 생성
/gido:lsp setup neovim
```

## VS Code 설정 예시

```json
// .vscode/settings.json
{
  "gido.lsp.enable": true,
  "gido.lsp.path": "gido",
  "gido.lsp.args": ["lsp", "start"],
  "gido.validate.onSave": true,
  "gido.validate.onType": true
}
```

## Neovim 설정 예시

```lua
-- ~/.config/nvim/init.lua
require('lspconfig').gido.setup {
  cmd = { 'gido', 'lsp', 'start' },
  filetypes = { 'markdown' },
  root_dir = function(fname)
    return vim.fn.getcwd()
  end,
}
```

## 자동완성 예시

```
WHEN |  → WHEN user
THE  |  → THE SYSTEM SHALL
MUST |  → MUST / SHALL / SHOULD / MAY
```

## 출력 예시

```
🔌 GIDO LSP Server
═══════════════════════════════════════════════

  상태: 🟢 Running
  ─────────────────────────────────────────────
  포트: stdio
  PID: 12345
  연결: VS Code (1 client)

  기능:
  ─────────────────────────────────────────────
  EARS 검증       ✅ 활성화
  RFC 2119        ✅ 활성화
  자동완성        ✅ 활성화
  호버            ✅ 활성화
```

## CLI 동일 명령어

```bash
gido lsp start
gido lsp start --debug
gido lsp status
gido lsp setup vscode
gido lsp setup neovim
```

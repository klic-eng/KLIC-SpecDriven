#!/bin/bash
# GIDO deps check — 외부 도구 설치 상태 확인
set -e

echo "## GIDO External Dependencies"
echo

check() {
  local name="$1" cmd="$2" install_hint="$3"
  if command -v "$cmd" &>/dev/null; then
    local ver
    ver=$("$cmd" --version 2>&1 | head -1 || echo "installed")
    printf "  ✅ %-20s %s\n" "$name" "$ver"
  else
    printf "  ❌ %-20s 미설치 → %s\n" "$name" "$install_hint"
  fi
}

echo "### 필수"
check "claude"          "claude"          "https://claude.ai/code"
check "cargo"           "cargo"           "https://rustup.rs"
check "node"            "node"            "https://nodejs.org"
check "npm"             "npm"             "https://nodejs.org"

echo
echo "### 브라우저 자동화 (선택)"
check "lightpanda"      "lightpanda"      "curl -L -o ~/.local/bin/lightpanda https://github.com/lightpanda-io/browser/releases/download/nightly/lightpanda-x86_64-linux && chmod +x ~/.local/bin/lightpanda"
check "agent-browser"   "agent-browser"   "cargo install agent-browser"

echo
echo "### 코드 품질 (선택)"
check "rtk"             "rtk"             "cargo install rtk"

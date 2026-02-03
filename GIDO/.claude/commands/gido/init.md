---
name: gido:init
description: GIDO 프로젝트 초기화 (플러그인 설치 후 프로젝트 설정)
arguments:
  - name: path
    description: 초기화할 경로 (기본: 현재 디렉토리)
    required: false
  - name: --global
    description: 글로벌 설치 (~/.gido/)
    required: false
  - name: --platform
    description: "플랫폼 선택 (claude, gemini, codex, all)"
    required: false
---

# /gido:init - 프로젝트 초기화

GIDO Spec-Driven Development 환경을 프로젝트에 설정합니다.

## 설치 구조

```
project/
├── .gido/                    ← GIDO 코어
│   ├── config/               ← 설정 (constitution.toml 등)
│   ├── templates/            ← 스펙 템플릿
│   ├── specs/                ← 프로젝트 스펙 저장소
│   └── main-modules/         ← 코어 모듈
│
└── .claude/                  ← Claude Code 연동
    └── skills/gido/          ← 스킬 링크
```

## 실행

```bash
# 현재 디렉토리에 초기화
gido init .

# 특정 경로에 초기화
gido init ./my-project

# 글로벌 설치
gido init . --global

# 플랫폼 지정
gido init . --platform claude,gemini
```

## Claude 실행 지침

1. **gido CLI 설치 확인**
   ```bash
   which gido || echo "gido CLI not installed"
   ```

2. **설치되어 있으면 실행**
   ```bash
   gido init . --platform claude
   ```

3. **설치 안 되어 있으면 안내**
   ```markdown
   ## GIDO CLI 설치 필요

   GIDO CLI가 설치되어 있지 않습니다.

   ### 설치 방법:

   **Cargo (Rust):**
   ```bash
   cargo install gido
   ```

   **또는 소스에서 빌드:**
   ```bash
   git clone https://github.com/klic-sdd/gido
   cd gido
   cargo install --path .
   ```

   설치 후 다시 `/gido:init`을 실행하세요.
   ```

4. **초기화 완료 후 안내**
   ```markdown
   ## ✨ GIDO 프로젝트 초기화 완료!

   ### 다음 단계:
   1. `/gido:spec` - 스펙 작성
   2. `/gido:plan` - 구현 계획
   3. `/gido:tdd` - TDD 구현
   4. `/gido:verify` - 검증

   ### 웹 대시보드:
   ```bash
   gido web start
   ```
   → http://localhost:5555
   ```

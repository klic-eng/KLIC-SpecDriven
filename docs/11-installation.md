# 11. 설치 & 업데이트

## 11.1 업데이트 체크

```bash
gido check-update
gido self-update
```

---

## 11.2 설치 및 배포 (Rust 기반)

### 배포 채널

```
┌─────────────────────────────────────────────────────────┐
│                    배포 채널                             │
├─────────────────────────────────────────────────────────┤
│  ┌─────────────┐     ┌─────────────┐     ┌────────────┐ │
│  │  crates.io  │     │   GitHub    │     │  Homebrew  │ │
│  │   (Rust)    │     │  Releases   │     │   (Mac)    │ │
│  └──────┬──────┘     └──────┬──────┘     └─────┬──────┘ │
│         │                   │                  │        │
│         └─────────┬─────────┴──────────────────┘        │
│                   │                                      │
│          ┌────────┴────────┐                            │
│          │                 │                            │
│    ┌─────▼─────┐                                           │
│    │   gido    │                                           │
│    │ (binary)  │                                           │
│    └───────────┘                                           │
└─────────────────────────────────────────────────────────┘
```

### 설치 명령어

```bash
# crates.io
cargo install gido

# Homebrew (macOS)
brew install gido-team/tap/gido

# 설치 스크립트
curl -fsSL https://gido.dev/install.sh | bash

# Scoop (Windows)
scoop bucket add gido https://github.com/gido-team/scoop-bucket
scoop install gido
```

### 설치 구조

```
# 글로벌 (~/.gido/)
~/.gido/
├── bin/gido
├── version.toml
├── config/global.toml
├── skills/
└── templates/

# 프로젝트
프로젝트/.gido/
├── preferences.toml
├── constitution.toml
└── skills.toml
```

### 프로젝트 초기화

```bash
gido init
```

```
Claude: 프로젝트를 초기화합니다.

        [1/4] 사용자 경험 수준은?
        [1] 초보 개발자/비개발자
        [2] 주니어 개발자
        [3] 중급 개발자
        [4] 시니어 개발자

        [2/4] 주 언어/프레임워크는?
        [1] TypeScript + React
        [2] TypeScript + Next.js
        [3] Python + FastAPI
        [4] Go + Fiber
        [5] Rust + Axum

        [3/4] 코드 스타일 프리셋은?
        [4/4] TRUST 5 품질 수준은?

        ✅ 초기화 완료!
```

### Cargo.toml

```toml
[package]
name = "gido"
version = "3.2.0"
description = "Spec-Driven Development CLI"

[dependencies]
clap = { version = "4.5", features = ["derive"] }
dialoguer = "0.11"
toml = "0.8"
serde = { version = "1.0", features = ["derive"] }
anyhow = "1.0"
include_dir = "0.7"

[profile.release]
lto = true
strip = true
codegen-units = 1
```

---

[← 가이드라인](./10-guidelines.md) | [목차](../SKILL-DESIGN.md) | [Bootstrap →](./12-bootstrap.md)

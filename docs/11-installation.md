# 11. 설치 & 업데이트

## 18. 자동 업데이트 시스템

### 18.1 업데이트 체크

```bash
# KLIC
klic check-update
klic self-update

# GIDO
gido check-update
gido self-update
```

---

## 19. 설치 및 배포 (Rust 기반)

### 19.1 배포 채널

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
│    ┌─────▼─────┐     ┌─────▼─────┐                     │
│    │   klic    │     │   gido    │                     │
│    │ (binary)  │     │ (binary)  │                     │
│    └───────────┘     └───────────┘                     │
└─────────────────────────────────────────────────────────┘
```

### 19.2 두 테마 비교

| 항목 | KLIC | GIDO |
|------|------|------|
| 컨셉 | Professional, Enterprise | Creative, Indie |
| 설치 | `cargo install klic` | `cargo install gido` |
| 설정 폴더 | `.klic/` | `.gido/` |
| 명령어 프리픽스 | `klic-*` | `gido-*` |

### 19.3 설치 명령어

```bash
# KLIC 테마
cargo install klic
brew install klic-team/tap/klic
curl -fsSL https://klic.dev/install.sh | bash

# GIDO 테마
cargo install gido
brew install gido-team/tap/gido
curl -fsSL https://gido.dev/install.sh | bash

# Windows (Scoop)
scoop bucket add klic https://github.com/klic-team/scoop-bucket
scoop install klic

scoop bucket add gido https://github.com/gido-team/scoop-bucket
scoop install gido
```

### 19.4 설치 구조

```
# KLIC 글로벌 (~/.klic/)
~/.klic/
├── bin/klic
├── version.toml
├── config/global.toml
├── skills/
└── templates/

# GIDO 글로벌 (~/.gido/)
~/.gido/
├── bin/gido
├── version.toml
├── config/global.toml
├── skills/
└── templates/

# 프로젝트 (KLIC 사용 시)
프로젝트/.klic/
├── preferences.toml
├── constitution.toml
└── skills.toml

# 프로젝트 (GIDO 사용 시)
프로젝트/.gido/
├── preferences.toml
├── constitution.toml
└── skills.toml
```

### 19.5 프로젝트 초기화

```bash
# KLIC
klic init

# GIDO
gido init
```

```
Claude: 프로젝트를 초기화합니다.

        [1/4] 사용자 경험 수준은?
        [1] 비개발자/초보자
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

### 19.6 Cargo.toml

```toml
# KLIC
[package]
name = "klic"
version = "2.1.0"
description = "Spec-Driven Development CLI (Professional)"

# GIDO
[package]
name = "gido"
version = "2.1.0"
description = "Spec-Driven Development CLI (Creative)"

# 공통 의존성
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

[← 가이드라인](./10-guidelines.md) | [목차](../SKILL-DESIGN.md)

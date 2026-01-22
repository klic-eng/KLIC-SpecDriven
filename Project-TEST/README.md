# GIDO CLI

```
   ██████╗  ██╗ ██████╗   ██████╗
  ██╔════╝  ██║ ██╔══██╗ ██╔═══██╗
  ██║  ███╗ ██║ ██║  ██║ ██║   ██║
  ██║   ██║ ██║ ██║  ██║ ██║   ██║
  ╚██████╔╝ ██║ ██████╔╝ ╚██████╔╝
   ╚═════╝  ╚═╝ ╚═════╝   ╚═════╝

  Spec-Driven Development CLI
```

EARS + RFC 2119 표기법을 사용한 명세 기반 개발 도구입니다.

## 설치

### 빌드

```bash
cargo build --release
```

### 바이너리 위치

```bash
./target/release/gido
```

### PATH에 추가 (선택)

```bash
# Linux/macOS
sudo cp ./target/release/gido /usr/local/bin/

# Windows
copy .\target\release\gido.exe C:\Windows\System32\
```

## 사용법

### 프로젝트 초기화

```bash
# 새 디렉토리에 프로젝트 생성
gido init my-project

# 현재 디렉토리에 초기화
gido init .

# 특정 워크플로우로 초기화
gido init my-project --workflow gsd
```

### 워크플로우 종류

| 워크플로우 | 설명 |
|-----------|------|
| `spec` (기본) | EARS + RFC 2119 명세 기반 개발 |
| `gsd` | Get Shit Done - 빠른 반복 개발 |
| `moai` | MoAI 멀티 에이전트 자동화 |
| `sp` | Superpowers 스킬 기반 TDD |

### 도구 관리

```bash
# 설치된 도구 목록
gido tool list

# 도구 설치
gido tool install agent-browser

# 도구 제거
gido tool remove agent-browser
```

### 브라우저 자동화

```bash
# 브라우저 세션 시작
gido browser start

# 상태 확인
gido browser status

# 세션 종료
gido browser stop
```

### 서브모듈 업데이트

```bash
# 모든 워크플로우 업데이트
gido update all

# 특정 워크플로우만 업데이트
gido update gsd
gido update moai
```

### 변경사항 조회

```bash
# 전체 변경사항
gido changelog show

# 최신 버전만
gido changelog latest
```

## 프로젝트 구조

```
Project-TEST/
├── Cargo.toml              # Rust 패키지 설정
├── Cargo.lock              # 의존성 잠금
├── src/
│   ├── main.rs             # CLI 엔트리포인트
│   ├── utils.rs            # 공통 유틸리티
│   ├── commands/           # CLI 명령어 처리
│   │   ├── mod.rs
│   │   ├── init.rs         # gido init
│   │   ├── browser.rs      # gido browser
│   │   ├── tools.rs        # gido tool
│   │   └── update.rs       # gido update, changelog
│   └── installers/         # 설치 모듈
│       ├── mod.rs
│       ├── workflow.rs     # 워크플로우 설치
│       └── tools.rs        # 외부 도구 설치
└── target/
    └── release/
        └── gido            # 빌드된 바이너리
```

## 의존성

| 크레이트 | 버전 | 용도 |
|---------|------|------|
| clap | 4.5 | CLI 파서 |
| serde | 1.0 | 직렬화 |
| serde_json | 1.0 | JSON 처리 |
| toon-rs | 2.1.0 | 토큰 최적화 압축 |
| fs_extra | 1.3 | 파일 시스템 유틸 |
| colored | 2.1 | 터미널 색상 |
| chrono | 0.4 | 날짜/시간 |

## 라이선스

KLIC Engineering

## 관련 링크

- [KLIC-SpecDriven](https://github.com/klic-sdd/gido) - 메인 프로젝트

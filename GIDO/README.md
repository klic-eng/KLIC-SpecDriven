# GIDO CLI

<p align="center">
  <img src="docs/compliance.png" alt="GIDO - Korean AI Basic Law Compliance" width="800">
</p>

<p align="center">
  <b>한국 AI 기본법 준수 검사 도구 내장 (2026-01-22 시행)</b>
</p>

```
                                        ╔█╗
   ██████╗  ██╗ ██████╗   ██████╗      ╔█ █╗
  ██╔════╝  ██║ ██╔══██╗ ██╔═══██╗    ╔██ ██╗
  ██║  ███╗ ██║ ██║  ██║ ██║   ██║   ║███ ███║
  ██║   ██║ ██║ ██║  ██║ ██║   ██║    ║██ ██║
  ╚██████╔╝ ██║ ██████╔╝ ╚██████╔╝  ╔████ ████╗
   ╚═════╝  ╚═╝ ╚═════╝   ╚═════╝   ╚═════════╝

  Spec-Driven Development CLI v0.1.0
```

EARS + RFC 2119 표기법을 사용한 명세 기반 개발 도구입니다.

## 주요 기능

- **스펙 기반 개발**: EARS + RFC 2119 표기법으로 요구사항 정의
- **21가지 질문**: 비개발자도 쉽게 요구사항을 정의
- **TDD 워크플로우**: 테스트 주도 개발 지원
- **한국 AI 기본법 준수**: 2026-01-22 시행 법률 준수 검사 내장

## 한국 AI 기본법 준수 (2026-01-22 시행)

GIDO는 한국 AI 기본법 준수를 위한 검사 도구를 내장하고 있습니다.

```bash
# 전체 준법성 검사
gido compliance check input.txt

# 개인정보(PII) 검사
gido compliance pii input.txt

# 딥페이크 위험도 평가
gido compliance deepfake

# 초보자용 안전 체크 (5가지 질문)
gido compliance beginner

# 직장인 체크리스트
gido compliance office

# 크리에이터 체크리스트
gido compliance creator
```

### 초보자용 빠른 체크 (5가지 질문)

1. **개인정보가 포함되어 있나요?** → 주민번호, 계좌번호, 비밀번호 = 절대 NO
2. **다른 사람의 얼굴/목소리를 사용하나요?** → 동의 필수
3. **그 사람의 동의를 받았나요?** → 미동의 시 법적 처벌 가능
4. **AI로 만들었다고 표시할 건가요?** → 표시 권장
5. **회사 업무용인가요?** → 회사 정책 확인 필수

## 설치

### 빌드

```bash
cargo build --release
```

### 바이너리 설치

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
GIDO/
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
│   │   ├── update.rs       # gido update, changelog
│   │   └── compliance.rs   # gido compliance (AI 기본법)
│   ├── compliance/         # AI 기본법 준수 모듈
│   │   ├── mod.rs          # 준법성 검사기
│   │   ├── pii_filter.rs   # 개인정보 필터링
│   │   ├── deepfake.rs     # 딥페이크 위험 평가
│   │   ├── beginner.rs     # 초보자용 체크리스트
│   │   ├── watermark.rs    # AI 콘텐츠 워터마크
│   │   └── bias_filter.rs  # 편향성 필터링
│   └── installers/         # 설치 모듈
│       ├── mod.rs
│       ├── workflow.rs     # 워크플로우 설치
│       └── tools.rs        # 외부 도구 설치
├── docs/
│   └── compliance.png      # AI 기본법 준수 다이어그램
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

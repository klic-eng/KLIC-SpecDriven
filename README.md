# KLIC-SpecDriven

GIDO CLI를 포함한 스펙 주도 개발(Spec-Driven Development) 모노레포입니다.

## GIDO CLI

**GIDO** (Get It Done with Order)는 Rust로 작성된 스펙 주도 개발 도구입니다.

### 주요 기능

- **EARS + RFC 2119 스펙**: 명시적 요구사항 정의 및 검증
- **21가지 질문**: 비개발자도 쉽게 요구사항 도출
- **TDD 워크플로우**: 테스트 주도 개발 강제
- **웹 대시보드**: 스펙 시각화, Gap 분석, 품질 분석
- **AI 기본법 준수**: 한국 AI 기본법 (2026-01-22 시행) 준수 검사
- **다중 언어 분석**: Python, TypeScript, JavaScript, Go, Java, Rust

### 빠른 시작

```bash
# 빌드
cd GIDO
cargo build --release

# 웹 대시보드 빌드 (웹 기능 사용 시)
cd web && npm install && npm run build && cd ..
cargo build --release

# 실행
./target/release/gido              # 웹 대시보드 시작 (기본)
./target/release/gido --help       # 도움말
```

### 주요 명령어

| 명령어 | 설명 |
|--------|------|
| `gido` | 웹 대시보드 시작 (:5555) |
| `gido spec new <name>` | 새 스펙 생성 |
| `gido spec new <name> --questions` | 21가지 질문 모드 |
| `gido spec validate` | 스펙 검증 |
| `gido gap analyze <name>` | Gap 분석 |
| `gido autofix fix --until 90` | 90%까지 자동 수정 |
| `gido compliance check <file>` | AI 기본법 준수 검사 |
| `gido reverse scan` | 코드→스펙 추출 |

### 프로젝트 구조

```
KLIC-SpecDriven/
├── GIDO/                    # GIDO CLI 메인 프로젝트
│   ├── src/                 # Rust 소스 코드
│   ├── web/                 # React 19 웹 대시보드
│   └── .gido/               # 스펙 및 설정 파일
├── CLAUDE.md                # Claude Code 가이드
└── README.md
```

자세한 내용은 [GIDO/README.md](GIDO/README.md)를 참조하세요.

## 기술 스택

- **CLI**: Rust + clap 4.5
- **웹서버**: Axum 0.8 (바이너리 임베딩)
- **프론트엔드**: React 19 + Vite 7 + Tailwind 4
- **코드분석**: tree-sitter, syn, goblin

## 라이선스

MIT License - KLIC Engineering

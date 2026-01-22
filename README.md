# KLIC-SpecDriven

<p align="center">
  <img src="GIDO/docs/compliance.png" alt="GIDO - Korean AI Basic Law Compliance" width="800">
</p>

<p align="center">
  <b>한국 AI 기본법 준수 검사 도구 내장 (2026-01-22 시행)</b>
</p>

---

**Spec-Driven Development (SDD) Toolkit** - 5가지 개발 방법론을 통합한 GIDO 시스템

## 개요

KLIC-SpecDriven은 비개발자부터 숙련 개발자까지 사용할 수 있는 스펙 기반 개발 도구입니다.

| 기능 | 설명 |
|------|------|
| 21-Question Planning | 비개발자를 위한 단계별 프로젝트 기획 |
| Spec-Driven Development | EARS + RFC 2119 표기법 기반 요구사항 정의 |
| Legacy Reverse Engineering | 기존 코드베이스 분석 및 스펙 추출 |
| Token Optimization | toon-rs 압축으로 30-50% 토큰 절감 |
| TDD Workflow | TRUST 5 품질 프레임워크 |
| **AI 기본법 준수** | 한국 AI 기본법(2026) 준수 검사 내장 |

## 한국 AI 기본법 준수 (2026-01-22 시행)

```bash
# 전체 준법성 검사
gido compliance check input.txt

# 개인정보(PII) 검사
gido compliance pii input.txt

# 딥페이크 위험도 평가
gido compliance deepfake

# 초보자용 안전 체크
gido compliance beginner

# 직장인/크리에이터 체크리스트
gido compliance office
gido compliance creator
```

## 설치

```bash
# 레포지토리 클론 (submodule 포함)
git clone --recursive https://github.com/klic-eng/gido.git

# 또는 기존 클론에서 submodule 초기화
git submodule update --init --recursive

# GIDO CLI 빌드
cd GIDO
cargo build --release
```

## 디렉토리 구조

```
KLIC-SpecDriven/
├── .gido-dev/                          # GIDO 설정
│   ├── preferences.toml            # 사용자 설정
│   ├── constitution.toml           # 절대 규칙 (AI 기본법 포함)
│   ├── guidelines/                 # 언어별 코딩 가이드라인
│   └── token-optimization/         # toon 압축 라이브러리
├── .claude/                        # Claude Code 설정
│   ├── everything-claude-code/     # [Submodule] 에이전트/규칙/스킬
│   ├── agents -> everything-claude-code/agents
│   ├── rules -> everything-claude-code/rules
│   ├── commands -> everything-claude-code/commands
│   ├── skills -> everything-claude-code/skills
│   └── hooks.json -> everything-claude-code/hooks/hooks.json
├── .specs/                         # 스펙 파일 (gido spec new 생성)
├── GIDO/                           # Rust CLI 구현
│   ├── src/
│   │   ├── commands/               # CLI 명령어
│   │   └── compliance/             # AI 기본법 준수 모듈
│   └── docs/
│       └── compliance.png          # 준수 다이어그램
├── docs/                           # 설계 문서
└── backup/                         # 참조 구현체 백업
```

## 빠른 시작

### 비개발자/초보자

```bash
/gido-plan              # 21개 질문으로 프로젝트 기획
/gido-plan --analyze    # 기존 프로젝트 분석
```

### 개발자

```bash
gido spec new user-auth     # 새 스펙 생성
gido spec validate          # EARS + RFC 2119 검증
gido amen user-auth         # TDD 기반 코드 생성
gido push --to github       # PR 생성
```

## 핵심 개념

| 용어 | 의미 |
|------|------|
| 기도 (Prayer) | 스펙/요구사항 문서 |
| 아멘 (Amen) | 스펙 기반 코드 생성 |
| 기도북 (Prayer Book) | 스펙 대시보드 |
| GIDO | 창의적 인디 테마 브랜드 |

## 요구사항 표기법 (EARS + RFC 2119)

```markdown
WHEN [조건/이벤트] THE SYSTEM SHALL/MUST/SHOULD/MAY [동작]

예시:
1.1 WHEN 사용자가 유효한 이메일과 비밀번호를 입력하면
    THE SYSTEM SHALL 인증하고 JWT 토큰을 반환해야 한다 (MUST)
```

| 키워드 | 의미 | 예외 허용 |
|--------|------|----------|
| MUST/SHALL | 필수 | 불가 |
| SHOULD | 강력 권장 | 가능 (사유 필요) |
| MAY | 선택 | 가능 |

## 라이선스

MIT

## 관련 링크

- [GIDO CLI](GIDO/) - Rust CLI 구현
- [everything-claude-code](https://github.com/affaan-m/everything-claude-code) - Claude Code 설정 컬렉션

# 정체성 (SOUL)

> 이 프로젝트의 핵심 가치와 원칙을 정의합니다.

---

## 프로젝트 비전

**GIDO CLI**는 스펙 주도 개발(Spec-Driven Development)을 위한 도구입니다.
EARS + RFC 2119 표기법으로 명시적인 요구사항 기반 개발을 지원합니다.

---

## 핵심 가치

### 1. 명확성 (Clarity)
- 모든 요구사항은 EARS + RFC 2119 형식으로 작성
- 모호함을 제거하고 검증 가능한 명세 지향

### 2. 추적성 (Traceability)
- 스펙 → 코드 → 테스트 간 양방향 매핑
- 변경 영향도 즉시 파악

### 3. 품질 우선 (Quality First)
- TDD(테스트 주도 개발) 필수
- 80%+ 테스트 커버리지 유지
- 헌법(Constitution) 규칙 준수

---

## 개발 원칙

| 원칙 | 설명 |
|------|------|
| K-TDD-001 | 프로덕션 코드 전 테스트 먼저 작성 |
| K-SPEC-001 | requirements.md에 없는 기능 구현 금지 |
| K-SEC-001 | 시크릿 하드코딩 금지 |
| K-THINK-001 | AI는 모든 사고 과정을 영어로 수행 |

---

## 기술 스택

| 영역 | 기술 |
|------|------|
| 백엔드 | Rust, Axum, Clap |
| 프론트엔드 | React 19, Vite, Tailwind 4 |
| 분석 | Tree-sitter, syn, goblin |
| AI | Claude API, OpenAI, Gemini |

---

## 아키텍처 원칙

```
.gido/                    # 프로젝트 루트 (gido_paths.rs로 자동 탐색)
├── specs/                # 스펙 파일
├── mappings/             # 스펙-코드 매핑
├── plugins/gido/         # GIDO 내장 플러그인
│   ├── rules/            # 개발 규칙 (헌법)
│   ├── skills/           # 스킬 문서
│   └── templates/        # 스펙 템플릿
└── muse/                 # MUSE 자기 개선 엔진
    ├── memory.md         # 학습된 패턴 요약
    ├── SOUL.md           # 이 파일
    └── HEARTBEAT.md      # 활동 로그
```

---

## 목표

- [ ] 스펙 작성 자동화
- [ ] 코드 품질 자동 검사
- [ ] AI 기반 코드 생성
- [x] 웹 대시보드
- [x] MUSE 자기 개선 엔진

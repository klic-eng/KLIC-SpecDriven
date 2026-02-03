# AGENTS.md

> AI 에이전트 워크플로우 지침서

---

## 프로젝트 개요

**프로젝트**: {{PROJECT_NAME}}
**설명**: {{PROJECT_DESCRIPTION}}

---

## 디렉토리 구조

```
.gido/
├── constitution.toml  # 프로젝트 헌법
├── preferences.toml   # 사용자 설정
└── config/            # 설정 파일

.specs/
└── <feature>/
    ├── requirements.md  # 스펙 문서
    ├── design.md        # 설계 문서
    └── tasks.md         # 태스크 목록
```

---

## 워크플로우

### 신규 기능

1. `/gido:spec` - 스펙 초안 작성
2. `/gido:plan` - 구현 계획 수립
3. `/gido:amen` - TDD 구현
4. `/gido:review` - 리뷰
5. `/gido:verify` - 머지

### 변경 제안

1. `/gido:spec --update` - 스펙 수정
2. `/gido:validate` - 검증
3. 리뷰 및 승인

---

## 컨벤션

- 모든 스펙은 EARS + RFC 2119 표기법 사용
- 모든 요구사항은 WHEN-THE SYSTEM SHALL 형식 포함
- TDD 워크플로우 필수 (Constitution K-TDD-001)

---

## 참조

- [Constitution](.gido/constitution.toml)
- [Specs](.specs/)

## 아티팩트 (Artifacts) 형식

`.gido/artifacts/` 디렉토리에 비코드 지식 소스를 관리한다.
각 아티팩트는 "언제 참조해야 하는가"를 `consult_when` 필드로 선언한다.

### 파일 위치

```
.gido/artifacts/
  glossary.md        ← 도메인 용어사전 (gido init 시 자동 생성)
  database-schema.md ← DB 스키마 (수동 생성)
  api-spec.md        ← API 계약 (수동 생성)
  ...
```

### 아티팩트 형식

모든 아티팩트는 YAML frontmatter + 마크다운 본문:

```markdown
---
name: database-schema
type: schema
consult_when: migration 작성, 스키마 변경, ORM 모델 추가/수정 시
---

# 데이터베이스 스키마

## 테이블: users
- id: UUID (PK)
- email: VARCHAR(255) UNIQUE
...
```

### frontmatter 필드

| 필드 | 필수 | 설명 |
|------|------|------|
| `name` | O | 아티팩트 식별자 (kebab-case) |
| `type` | O | 분류: schema, api, architecture, convention, glossary, other |
| `consult_when` | O | 언제 참조해야 하는지 자연어 기술 |

### 아티팩트 타입

| type | 용도 | 예시 |
|------|------|------|
| schema | DB/데이터 구조 | database-schema.md |
| api | API 인터페이스 계약 | api-spec.md |
| architecture | 시스템 구조 결정 | event-sourcing.md |
| convention | 코딩/명명 규칙 | naming-conventions.md |
| glossary | 도메인 용어 | glossary.md (자동 생성) |
| other | 기타 | deployment-flow.md |

### 스킬에서 아티팩트 활용

각 스킬은 작업 시작 전 `.gido/artifacts/`를 스캔한다:

1. 디렉토리 내 모든 `.md` 파일의 frontmatter를 읽는다
2. `consult_when`이 현재 작업과 관련 있으면 해당 아티팩트를 로드한다
3. 로드된 아티팩트의 내용을 작업 컨텍스트에 포함한다

**관련성 판단은 AI가 수행** — 프로그래밍적 매칭이 아닌 자연어 이해로 판단.

### 편집 규칙

- **추가**: 새 `.md` 파일을 `.gido/artifacts/`에 생성. frontmatter 3필드 필수
- **수정**: 기존 파일의 내용만 수정. 다른 아티팩트를 건드리지 않음
- **삭제**: 파일 제거. 스킬은 존재하지 않는 아티팩트를 무시한다

### 금지 사항

- 코드(소스 파일)를 아티팩트로 넣지 않는다 — 아티팩트는 비코드 지식 소스
- 구현 세부사항이 아닌 도메인/아키텍처 수준의 지식을 담는다
- 파일당 하나의 주제만 다룬다

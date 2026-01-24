---
name: gido:spec
description: EARS + RFC 2119 형식으로 스펙(기도) 작성
arguments:
  - name: feature
    description: 기능명 (예: post-editor, media-gallery)
    required: false
  - name: --21questions
    description: 21개 질문으로 상세 요구사항 도출
    required: false
  - name: --template
    description: 템플릿 사용 (api, ui, batch)
    required: false
---

# /gido:spec - 스펙(기도) 작성

EARS + RFC 2119 형식으로 스펙(요구사항)을 작성합니다.

> **기도(祈禱)** = 스펙/요구사항 문서

## 개요

GIDO의 핵심 명령어입니다. 모든 구현은 스펙(기도)에서 시작합니다.

## EARS 형식 (Easy Approach to Requirements Syntax)

```
WHEN [조건/이벤트] THE SYSTEM SHALL/MUST/SHOULD/MAY [동작]
```

### RFC 2119 키워드

| 키워드 | 의미 | 예외 허용 | 테스트 우선순위 |
|--------|------|----------|----------------|
| **MUST / SHALL** | 절대 필수 | 불가 | 최우선 |
| **SHOULD** | 강력 권장 | 사유 필요 | 높음 |
| **MAY** | 선택적 | 가능 | 낮음 |

## 실행 단계

### 1. 스펙 디렉토리 생성

```
.specs/{feature}/
├── requirements.md   # EARS + RFC 2119 요구사항
├── design.md         # 설계 문서 (선택)
└── tasks.md          # 구현 태스크 (자동 생성)
```

### 2. 요구사항 작성

- EARS 형식으로 각 요구사항 정의
- RFC 2119 키워드로 중요도 명시
- 고유 ID 부여 (예: AUTH-001)

### 3. 검증 가능성 확인

- 각 요구사항이 테스트 가능한지 확인
- 모호한 표현 제거 ("빠르게" → "100ms 이내")

## 스펙 템플릿

```markdown
# {기능명} 요구사항

## 1. 개요
- **목적**:
- **범위**:
- **담당 도메인**:

## 2. 기능 요구사항

### EDIT-001: 콘텐츠 저장
WHEN 사용자가 유효한 콘텐츠를 제출하면
THE SYSTEM SHALL 콘텐츠를 저장하고 버전 ID를 반환해야 한다 (MUST)

**검증 기준:**
- [ ] 유효한 콘텐츠 시 201 응답
- [ ] 버전 ID 포함
- [ ] 자동 저장 1분 간격

### EDIT-002: 마크다운 파싱
WHEN 콘텐츠가 마크다운 형식이면
THE SYSTEM SHALL HTML로 변환하여 미리보기를 제공해야 한다 (MUST)

## 3. 비기능 요구사항
- **성능**: 응답 시간 200ms 이내
- **보안**: 비밀번호 bcrypt 해싱
- **가용성**: 99.9% uptime

## 4. 제약사항
- Node.js 18+ 필수
- PostgreSQL 14+ 필수
```

## 사용 예시

```bash
# 기본 스펙 작성
/gido:spec post-editor

# 21개 질문으로 상세 요구사항 도출
/gido:spec --21questions

# 템플릿 기반 스펙 작성
/gido:spec category-tree --template api

# 기존 스펙 수정
/gido:spec media-gallery --edit
```

## 워크플로우 위임

`.gido/preferences.toml`의 `[workflow]` 설정에 따라 동작합니다:

```toml
[workflow]
delegation = true  # false면 위임 전체 비활성화
gsd = false
superpowers = false
moai = false
```

| 설정 | 동작 | 비활성화 시 |
|------|------|------------|
| `delegation = false` | 모든 위임 OFF | GIDO 기본 스펙 작성 |
| `gsd = true` | GSD discuss-phase 연계 | GIDO 기본 스펙 작성 |
| `superpowers = true` | SP write-plan 연계 | GIDO 기본 스펙 작성 |
| `moai = true` | MoAI SPEC 생성 연계 | GIDO 기본 스펙 작성 |

## 다음 단계

스펙 작성 후:
1. `/gido:validate` - 스펙 검증
2. `/gido:plan` - 구현 계획 수립
3. `/gido:amen` - TDD 구현 시작

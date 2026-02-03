---
name: gido:spec
description: EARS + RFC 2119 형식으로 스펙(기도) 작성
arguments:
  - name: feature
    description: 기능명 (예: post-editor, media-gallery)
    required: false
  - name: --template
    description: 템플릿 사용 (cli-cicd, docs-site, spec-workflow 등)
    required: false
---

# /gido:spec - 스펙(기도) 작성

EARS + RFC 2119 형식으로 스펙(요구사항)을 작성합니다.

> **기도(祈禱)** = 스펙/요구사항 문서

## 템플릿 참조

스펙 작성 시 **반드시** `.gido/templates/` 디렉토리의 기존 템플릿을 참조하세요.

```
.gido/templates/
├── cli-cicd/           # CI/CD 통합 CLI (MVP 11, Core 10)
├── docs-site/          # 문서 사이트 (MVP 13, Core 4)
├── edu-homepage-platform/  # 교육 플랫폼 (MVP 24, Core 10)
├── export-html-ui/     # HTML UI 내보내기 (MVP 18, Core 9)
├── llm-prompt-repeat/  # LLM 프롬프트 반복 (MVP 1, Core 12)
├── spec-diff/          # 스펙 차이 비교 (MVP 8, Core 6)
├── spec-export/        # 스펙 내보내기 (MVP 10, Core 8)
├── spec-sync/          # 스펙 동기화 (MVP 21, Core 7)
├── spec-workflow/      # 스펙 워크플로우 (MVP 18, Core 17)
└── README.md           # 템플릿 가이드
```

## 티어 시스템

| 아이콘 | 티어 | 의미 |
|--------|------|------|
| ✅ | MVP | 최소 기능, 필수 구현 |
| 🔵 | Core | 핵심 기능, 1차 출시 |
| 🟡 | Product | 제품 기능, 차후 추가 |
| 🔴 | RFP | 제안서 수준, 미래 계획 |

## EARS + RFC 2119 형식

```
WHEN [조건/이벤트] THE SYSTEM SHALL/MUST/SHOULD/MAY [동작]
```

| 키워드 | 의미 | 예외 허용 |
|--------|------|----------|
| MUST/SHALL | 절대 필수 | 불가 |
| SHOULD | 강력 권장 | 사유 필요 |
| MAY | 선택적 | 가능 |

## 실행 단계

### 1. 템플릿 참조

```bash
# 유사한 기존 템플릿 확인
cat .gido/templates/README.md
cat .gido/templates/{similar-feature}/requirements.md
```

### 2. 스펙 디렉토리 생성

```
.gido/specs/{feature}/
├── requirements.md   # EARS + RFC 2119 요구사항
├── design.md         # 설계 문서 (선택)
└── tasks.md          # 구현 태스크 (자동 생성)
```

### 3. 요구사항 작성

- 템플릿의 티어 구성 참고
- EARS 형식으로 각 요구사항 정의
- RFC 2119 키워드로 중요도 명시
- 고유 ID 부여 (예: G-SFR-001)

## 스펙 템플릿 형식

```markdown
---
id: feature-name
title: 기능 제목
version: 1.0.0
status: draft
---

# {기능명} 요구사항

## 1. 개요
- **목적**:
- **범위**:

## 2. 기능 요구사항

✅ **[G-SFR-001]** MVP: 콘텐츠 저장
  - WHEN 사용자가 유효한 콘텐츠를 제출하면 THE SYSTEM SHALL 저장하고 버전 ID를 반환해야 한다 (MUST)

🔵 **[G-SFR-002]** Core+: 마크다운 파싱
  - WHEN 콘텐츠가 마크다운 형식이면 THE SYSTEM SHOULD HTML로 변환해야 한다 (SHOULD)

🟡 **[G-SFR-003]** Product: 버전 히스토리
  - WHEN 사용자가 히스토리를 요청하면 THE SYSTEM SHOULD 이전 버전 목록을 제공해야 한다 (SHOULD)

🔴 **[G-SFR-004]** RFP: 협업 편집
  - WHEN 여러 사용자가 동시 편집하면 THE SYSTEM MAY 실시간 동기화를 제공할 수 있다 (MAY)

## 3. 비기능 요구사항
- 응답 시간 200ms 이내
- 가용성 99.9%

## 4. 제약사항
- Node.js 18+ 필수
```

## 사용 예시

```bash
# 기본 스펙 작성 (템플릿 참조)
/gido:spec post-editor

# 특정 템플릿 기반 스펙 작성
/gido:spec category-tree --template cli-cicd
```

## 다음 단계

1. `/gido:validate` - 스펙 검증
2. `/gido:plan` - 구현 계획 수립
3. `/gido:amen` - TDD 구현 시작

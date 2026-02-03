---
name: gido:start
description: 새 프로젝트 또는 기능 개발 시작
arguments:
  - name: feature
    description: 기능명 (예: template-system)
    required: false
  - name: --from-legacy
    description: 레거시 코드에서 역추출
    required: false
---

# /gido:start - 프로젝트/기능 시작

새 프로젝트 또는 기능 개발을 시작합니다.

## 개요

GIDO 워크플로우의 진입점입니다. 스펙 디렉토리를 생성하고 초기 구조를 설정합니다.

## 실행 단계

### 1. 기능 디렉토리 생성

```
.gido/specs/{feature}/
├── requirements.md   # 요구사항 (EARS + RFC 2119)
├── design.md         # 설계 문서
└── tasks.md          # 구현 태스크
```

### 2. 시작 모드 선택

| 모드 | 대상 | 설명 |
|------|------|------|
| 기본 | 개발자 | 스펙 템플릿 직접 작성 |
| `--from-legacy` | 레거시 | 기존 코드에서 역추출 |

> 비개발자/초보자는 `/chobo:new` 명령어를 사용하세요.

### 3. 스펙 템플릿 생성

```markdown
# {feature} 요구사항

## 1. 개요
- **목적**:
- **범위**:

## 2. 기능 요구사항

### {ID}: {기능명}
WHEN [조건/이벤트]
THE SYSTEM SHALL [동작] (MUST/SHOULD/MAY)

## 3. 비기능 요구사항
## 4. 제약사항
```

## 출력 형식

```markdown
## 기능 시작: template-system

### 생성된 파일
✅ .gido/specs/template-system/requirements.md
✅ .gido/specs/template-system/design.md
✅ .gido/specs/template-system/tasks.md

### 다음 단계
1. requirements.md 작성 또는 `/gido:spec template-system`
2. 스펙 검증: `/gido:validate template-system`
3. 구현 시작: `/gido:amen template-system`
```

## 사용 예시

```bash
# 기본 시작
/gido:start template-system

# 레거시 코드에서 역추출
/gido:start --from-legacy
```

## 다음 단계

1. `/gido:spec` - 스펙 작성
2. `/gido:validate` - 스펙 검증

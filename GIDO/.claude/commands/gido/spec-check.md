---
name: gido:spec-check
description: 체크리스트 기반 반복 검토 스펙 작성
arguments:
  - name: feature
    description: 기능명 (예: post-editor)
    required: true
  - name: --resume
    description: 이전 세션 이어서 진행
    required: false
  - name: --checklist
    description: 체크리스트만 출력
    required: false
---

# /gido:spec-check - 반복 검토 스펙 작성

체크리스트를 기반으로 스펙을 작성하고, 승인될 때까지 반복 검토합니다.

## 플로우 개요

```
┌─────────────────────────────────────────────────────────┐
│  Phase 1: 초안 작성                                      │
│  ────────────────────                                    │
│  체크리스트 기반으로 스펙 초안 작성                        │
└───────────────────────────┬─────────────────────────────┘
                            ▼
┌─────────────────────────────────────────────────────────┐
│  Phase 2: AI 검토                                        │
│  ────────────────────                                    │
│  EARS/RFC 2119 준수, 완전성, 명확성 검토                  │
└───────────────────────────┬─────────────────────────────┘
                            ▼
┌─────────────────────────────────────────────────────────┐
│  Phase 3: 피드백 & 수정                                  │
│  ────────────────────                                    │
│  검토 결과 기반 수정, 질문 응답                           │
└───────────────────────────┬─────────────────────────────┘
                            ▼
                    ┌───────────────┐
                    │  승인 여부?    │
                    └───────┬───────┘
                      ▼           ▼
                   [예]         [아니오]
                     │             │
                     ▼             └──→ Phase 2로 복귀
              ┌─────────────┐
              │ Phase 4:    │
              │ 완료 & 저장  │
              └─────────────┘
```

## 체크리스트

### 1. 기본 정보 (필수)

- [ ] 기능명 정의
- [ ] 목적 및 배경 설명
- [ ] 범위 (포함/제외 사항)
- [ ] 이해관계자 식별

### 2. 기능 요구사항 (필수)

- [ ] MVP 티어 (✅) 요구사항 최소 1개
- [ ] 각 요구사항에 고유 ID 부여 (G-SFR-XXX-NNN)
- [ ] EARS 형식 준수 (WHEN... THE SYSTEM SHALL...)
- [ ] RFC 2119 키워드 사용 (MUST/SHOULD/MAY)
- [ ] 검증 가능한 수치/기준 포함

### 3. 비기능 요구사항 (권장)

- [ ] 성능 요구사항 (응답시간, 처리량)
- [ ] 보안 요구사항 (인증, 암호화)
- [ ] 가용성 요구사항 (uptime)

### 4. 제약사항 (권장)

- [ ] 기술 제약 (언어, 프레임워크)
- [ ] 환경 제약 (브라우저, OS)
- [ ] 호환성 제약

### 5. 헌법 준수 (필수)

- [ ] G-COR-CONST-001: GIDO 헌법 준수 명시
- [ ] G-SER-AI-001: AI 생성 표시 (AI 기능 사용 시)
- [ ] G-SER-PII-001: PII 경고 (외부 데이터 처리 시)

## 검토 기준

### 승인 조건

| 항목 | 기준 | 가중치 |
|------|------|--------|
| EARS 형식 | 100% 준수 | 필수 |
| RFC 2119 | 100% 준수 | 필수 |
| 명확성 | 모호한 표현 0건 | 필수 |
| 완전성 | 필수 체크리스트 100% | 필수 |
| 테스트 가능성 | 모든 요구사항 검증 가능 | 90% 이상 |
| 일관성 | 충돌 0건 | 필수 |

### 검토 피드백 유형

| 유형 | 아이콘 | 설명 | 조치 |
|------|--------|------|------|
| BLOCKER | 🔴 | 승인 불가 | 반드시 수정 |
| WARNING | 🟡 | 권장 수정 | 검토 후 결정 |
| SUGGESTION | 🔵 | 개선 제안 | 선택적 |
| QUESTION | ❓ | 추가 정보 필요 | 답변 필요 |

## 세션 상태

반복 검토 상태는 `.gido/specs/{feature}/.check-state.json`에 저장됩니다:

```json
{
  "feature": "post-editor",
  "phase": "review",
  "round": 2,
  "checklist": {
    "basic_info": true,
    "functional_reqs": true,
    "nonfunctional_reqs": false,
    "constraints": false,
    "constitution": true
  },
  "review_history": [
    {
      "round": 1,
      "blockers": 2,
      "warnings": 3,
      "resolved": false
    }
  ],
  "last_updated": "2026-01-26T10:00:00Z"
}
```

## 실행 단계

### Phase 1: 초안 작성

```markdown
## 스펙 작성 시작: post-editor

### 체크리스트 진행 상황
✅ 기본 정보 (4/4)
🔄 기능 요구사항 (2/5)
⬜ 비기능 요구사항 (0/3)
⬜ 제약사항 (0/3)
⬜ 헌법 준수 (0/3)

### 현재 단계: 기능 요구사항

다음 항목을 작성해주세요:
1. MVP 티어 요구사항 (최소 1개)
2. 각 요구사항 ID 부여
3. EARS 형식으로 작성
```

### Phase 2: AI 검토

```markdown
## 검토 결과 (Round #2)

### 요약
- 🔴 BLOCKER: 1건
- 🟡 WARNING: 2건
- 🔵 SUGGESTION: 3건
- ❓ QUESTION: 1건

### BLOCKER (반드시 수정)
🔴 **G-SFR-POST-003**: 모호한 표현
   - 현재: "빠르게 저장해야 한다"
   - 제안: "500ms 이내에 저장해야 한다"

### WARNING (권장 수정)
🟡 **G-SFR-POST-005**: 검증 기준 누락
   - "이미지 최적화" - 구체적 압축률/크기 기준 필요

### QUESTION (답변 필요)
❓ 동시 편집 기능이 MVP에 포함되나요?

### 승인 상태: ❌ 미승인
BLOCKER 해결 후 재검토 필요
```

### Phase 3: 수정

```markdown
## 수정 사항 입력

다음 항목을 수정해주세요:

1. 🔴 G-SFR-POST-003 수정:
   > "빠르게 저장" → 구체적 시간 (예: 500ms)

2. ❓ 동시 편집 기능 포함 여부:
   > [예/아니오 선택]

수정 완료 후 `/gido:spec-check post-editor` 실행
```

### Phase 4: 완료

```markdown
## ✅ 스펙 승인 완료

### 최종 검토 결과
- EARS 형식: 100% ✅
- RFC 2119: 100% ✅
- 완전성: 100% ✅
- 명확성: 100% ✅

### 반복 검토 통계
- 총 반복 횟수: 3회
- 해결된 BLOCKER: 2건
- 해결된 WARNING: 4건

### 생성된 파일
✅ .gido/specs/post-editor/requirements.md
✅ .gido/specs/post-editor/design.md (선택)
✅ .gido/specs/post-editor/tasks.md (선택)

### 다음 단계
1. `/gido:plan post-editor` - 구현 계획 수립
2. `/gido:amen post-editor` - TDD 구현 시작
```

## 사용 예시

```bash
# 새 스펙 반복 검토 시작
/gido:spec-check post-editor

# 이전 세션 이어서 진행
/gido:spec-check post-editor --resume

# 체크리스트만 확인
/gido:spec-check post-editor --checklist

# 특정 라운드로 롤백
/gido:spec-check post-editor --rollback 2
```

## 템플릿 참조

스펙 작성 시 `.gido/templates/` 디렉토리의 기존 템플릿을 참조하세요:

```
.gido/templates/
├── cli-cicd/           # CI/CD 통합 CLI (MVP 11, Core 10)
├── docs-site/          # 문서 사이트 (MVP 13, Core 4)
├── spec-workflow/      # 스펙 워크플로우 (MVP 18, Core 17)
└── README.md           # 템플릿 가이드
```

## 관련 명령어

- `/gido:spec` - 직접 스펙 작성 (검토 없음)
- `/gido:validate` - 단일 검증 (반복 없음)
- `/gido:plan` - 구현 계획 수립

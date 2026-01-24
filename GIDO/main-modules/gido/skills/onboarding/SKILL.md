---
name: tasks-generator
description: TDD 워크플로우, Git Worktree, Phase 번호, 태스크 독립성 규칙이 적용된 TASKS.md를 생성합니다. /socrates 완료 후 자동 호출되거나 독립적으로 실행 가능합니다.
---

# Tasks Generator: AI 개발 파트너용 태스크 목록 생성

## 역할

기획 문서 또는 **기존 코드베이스**를 분석하여
오케스트레이터와 서브 에이전트가 사용할 **TASKS.md**를 생성합니다.

---

## 실행 모드

### 자동 감지 (기본)

```bash
/tasks-generator
```

1. `docs/planning/` 폴더 확인
2. 기획 문서가 있으면 → **문서 기반 모드**
3. 기획 문서가 없으면 → **코드 분석 모드**

### 명시적 모드 선택

```bash
# 기획 문서 기반 (강제)
/tasks-generator from-docs

# 코드 분석 기반 (강제)
/tasks-generator analyze
```

---

## 모드 판별 로직

```
$ARGUMENTS 확인
    ↓
"analyze" 포함? → 코드 분석 모드
"from-docs" 포함? → 문서 기반 모드
둘 다 아님? → 자동 감지
    ↓
docs/planning/*.md 파일 존재?
    ├── 있음 → 문서 기반 모드
    └── 없음 → 코드 분석 모드
```

---

## 모드 A: 문서 기반 모드 (기존)

### 워크플로우

#### 1단계: 기획 문서 읽기

```
docs/planning/
├── 01-prd.md           # 제품 요구사항 → 기능 목록 추출
├── 02-trd.md           # 기술 요구사항 → 기술 스택 확인
├── 03-user-flow.md     # 사용자 흐름 → 마일스톤 구조화
├── 04-database-design.md # DB 설계 → DB 태스크 추출
└── 05-design-system.md # 디자인 시스템 → UI 태스크 참고
```

#### 2단계: 규칙 파일 읽기

```bash
~/.claude/skills/tasks-generator/references/tasks-rules.md
```

#### 3단계: TASKS.md 생성

`docs/planning/06-tasks.md` 생성

---

## 모드 B: 코드 분석 모드 (신규)

> **기존 프로젝트를 분석하여 남은 작업을 TASKS.md로 생성**

### 워크플로우

#### 1단계: 프로젝트 구조 분석

```bash
# 프로젝트 구조 파악
find . -type f -name "*.py" -o -name "*.ts" -o -name "*.tsx" | head -50

# package.json / requirements.txt 확인
cat package.json 2>/dev/null || cat requirements.txt 2>/dev/null

# README 확인
cat README.md 2>/dev/null
```

#### 2단계: 기술 스택 감지

| 파일/패턴 | 감지 |
|----------|------|
| `requirements.txt` + `fastapi` | FastAPI 백엔드 |
| `package.json` + `react` | React 프론트엔드 |
| `package.json` + `next` | Next.js |
| `alembic/` | SQLAlchemy + 마이그레이션 |
| `prisma/` | Prisma ORM |
| `docker-compose.yml` | Docker 환경 |

#### 3단계: 구현 현황 분석

**파일 구조 분석:**
```bash
# API 엔드포인트 파악 (FastAPI)
grep -r "@app\.\|@router\." --include="*.py" .

# 컴포넌트 파악 (React)
find . -path ./node_modules -prune -o -name "*.tsx" -print

# DB 모델 파악
grep -r "class.*Model\|class.*Base" --include="*.py" .
```

**TODO/FIXME 추출:**
```bash
grep -rn "TODO\|FIXME\|XXX\|HACK" --include="*.py" --include="*.ts" --include="*.tsx" .
```

**테스트 현황:**
```bash
# 테스트 파일 존재 여부
find . -name "test_*.py" -o -name "*.test.ts" -o -name "*.spec.ts"

# 테스트 커버리지 (있다면)
cat coverage/coverage-summary.json 2>/dev/null
```

#### 4단계: 완료/미완료 판별

**완료로 판단하는 기준:**
- 해당 기능의 API 엔드포인트 존재
- 해당 기능의 UI 컴포넌트 존재
- 관련 테스트 파일 존재 및 통과

**미완료로 판단하는 기준:**
- TODO/FIXME 주석 존재
- 빈 함수/스텁 구현
- 테스트 없음 또는 실패
- 에러 핸들링 미구현

#### 5단계: TASKS.md 생성

규칙 파일을 적용하여 생성 (완료된 항목은 [x] 체크)

---

## 코드 분석 모드 출력 형식

```markdown
# TASKS: {프로젝트명} - 코드 분석 기반

## 프로젝트 현황 분석

### 감지된 기술 스택
- **백엔드**: FastAPI + SQLAlchemy
- **프론트엔드**: React + Vite + TypeScript
- **데이터베이스**: PostgreSQL
- **인프라**: Docker Compose

### 구현 현황 요약

| 영역 | 상태 | 파일 수 | 테스트 |
|------|------|---------|--------|
| 인증 API | ✅ 완료 | 5 | ✅ |
| 사용자 API | ✅ 완료 | 3 | ✅ |
| 상품 API | ⚠️ 부분 | 2 | ❌ |
| 프론트엔드 | ⚠️ 부분 | 10 | ❌ |

### 발견된 TODO/FIXME
- `src/api/products.py:45` - TODO: 페이지네이션 구현
- `src/components/Cart.tsx:23` - FIXME: 수량 변경 버그

---

## 마일스톤 개요

| 마일스톤 | 설명 | 상태 |
|----------|------|------|
| M0 | 프로젝트 셋업 | ✅ 완료 |
| M1 | 인증 시스템 | ✅ 완료 |
| M2 | 상품 관리 | ⚠️ 진행중 |
| M3 | 장바구니 | ❌ 미시작 |

---

## M0: 프로젝트 셋업 ✅

### [x] Phase 0, T0.1: 프로젝트 구조 초기화
**상태**: 완료됨
**근거**: backend/, frontend/ 디렉토리 존재

### [x] Phase 0, T0.2: Docker 환경 설정
**상태**: 완료됨
**근거**: docker-compose.yml 존재

---

## M1: 인증 시스템 ✅

### [x] Phase 1, T1.1: 인증 API 구현
**상태**: 완료됨
**근거**: src/api/auth.py 존재, 테스트 통과
**파일**: src/api/auth.py, src/services/auth.py

---

## M2: 상품 관리 ⚠️

### [x] Phase 2, T2.1: 상품 모델 정의
**상태**: 완료됨
**근거**: src/models/product.py 존재

### [ ] Phase 2, T2.2: 상품 CRUD API RED→GREEN
**상태**: 부분 구현
**담당**: backend-specialist
**TODO**:
- 페이지네이션 구현 (src/api/products.py:45)
- 테스트 작성

**Git Worktree 설정**:
```bash
git worktree add ../project-phase2-products -b phase/2-products
```

**TDD 사이클**:
1. RED: tests/api/test_products.py 작성
2. GREEN: 페이지네이션 구현
3. REFACTOR: 쿼리 최적화

---

## M3: 장바구니 ❌

### [ ] Phase 3, T3.1: 장바구니 API RED→GREEN
**상태**: 미시작
**담당**: backend-specialist
...

---

## 의존성 그래프

```mermaid
flowchart TD
    T0.1[프로젝트 셋업] --> T1.1[인증 API]
    T1.1 --> T2.1[상품 모델]
    T2.1 --> T2.2[상품 CRUD]
    T2.2 --> T3.1[장바구니 API]

    style T0.1 fill:#90EE90
    style T1.1 fill:#90EE90
    style T2.1 fill:#90EE90
    style T2.2 fill:#FFD700
    style T3.1 fill:#FFB6C1
```

## 다음 우선순위 작업

1. **T2.2**: 상품 CRUD 완성 (테스트 + 페이지네이션)
2. **T3.1**: 장바구니 API 시작
```

---

## 핵심 규칙 (공통)

상세 규칙은 `references/tasks-rules.md` 참조

### Phase 번호 규칙

| Phase | Git Worktree | 설명 |
|-------|-------------|------|
| Phase 0 | 불필요 | main 브랜치에서 직접 작업 |
| Phase 1+ | **필수** | 별도 worktree에서 작업 |

### TDD 워크플로우

```
Phase 1+ 태스크는 반드시:
1. RED: 테스트 먼저 작성 (실패 확인)
2. GREEN: 최소 구현 (테스트 통과)
3. REFACTOR: 리팩토링 (테스트 유지)
```

### 태스크 독립성

```
각 태스크는 독립적으로 실행 가능해야 함:
- 의존성이 있으면 Mock 설정 포함
- 병렬 실행 가능 여부 명시
```

---

## 완료 후 동작

TASKS.md 생성 완료 후, **자동으로 린트 및 테스트를 실행**합니다.

### 1단계: 린트 실행 (자동)

```bash
# 기술 스택에 따라 자동 감지 및 실행
$(
  if [ -f "pyproject.toml" ] || [ -f "requirements.txt" ]; then
    echo "🔍 Python 린트 실행..."
    ruff check . 2>/dev/null || pylint **/*.py 2>/dev/null || flake8 . 2>/dev/null || echo "Python 린터 없음"
  fi

  if [ -f "package.json" ]; then
    echo "🔍 JavaScript/TypeScript 린트 실행..."
    npm run lint 2>/dev/null || npx eslint . 2>/dev/null || echo "ESLint 없음"
  fi
)
```

### 2단계: 테스트 실행 (자동)

```bash
# 기술 스택에 따라 자동 감지 및 실행
$(
  if [ -f "pyproject.toml" ] || [ -f "requirements.txt" ]; then
    echo "🧪 Python 테스트 실행..."
    pytest --tb=short 2>/dev/null || python -m unittest discover 2>/dev/null || echo "테스트 파일 없음"
  fi

  if [ -f "package.json" ]; then
    echo "🧪 JavaScript/TypeScript 테스트 실행..."
    npm test 2>/dev/null || npx vitest run 2>/dev/null || npx jest 2>/dev/null || echo "테스트 없음"
  fi
)
```

### 3단계: 결과 요약 및 다음 단계 질문

린트/테스트 결과를 요약하고, AskUserQuestion으로 질문:

```
✅ TASKS.md 생성 완료!

📊 품질 검사 결과:
- 린트: {통과/실패 요약}
- 테스트: {통과/실패 요약}

다음 단계를 선택해주세요:

1. 에이전트 팀 셋업 - /project-bootstrap으로 에이전트 구성
2. 바로 작업 시작 - /orchestrate로 첫 번째 태스크 시작
3. 린트/테스트 문제 해결 - 발견된 이슈 먼저 수정
4. 완료 - TASKS.md만 필요해요
```

---

## 사용 예시

### 새 프로젝트 (socrates 완료 후)
```
/tasks-generator
→ docs/planning/ 감지 → 문서 기반 모드
```

### 기존 프로젝트 (기획문서 없음)
```
/tasks-generator
→ docs/planning/ 없음 → 코드 분석 모드
```

### 기존 프로젝트 (기획문서 무시하고 분석)
```
/tasks-generator analyze
→ 강제로 코드 분석 모드
```

---

## 실행 시작

**$ARGUMENTS 분석:**

1. "analyze" 포함 → 코드 분석 모드 실행
2. "from-docs" 포함 → 문서 기반 모드 실행
3. 그 외 → 자동 감지 (docs/planning/ 존재 여부 확인)

**자동 로드 정보:**

### 현재 프로젝트 구조
```
$(find . -maxdepth 2 -type d 2>/dev/null | grep -v node_modules | grep -v .git | head -20)
```

### 기획 문서 존재 여부
```
$(ls docs/planning/*.md 2>/dev/null || echo "기획 문서 없음 → 코드 분석 모드 사용")
```

### package.json / requirements.txt
```
$(cat package.json 2>/dev/null | head -20 || cat requirements.txt 2>/dev/null | head -20 || echo "의존성 파일 없음")
```

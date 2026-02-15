# GIDO CLI 축소 계획

> **목표**: CLI는 파일 관리만 담당하고, 지능적 작업(LLM 호출, 대화형 질문)은 Claude Code Skills로 이동

## ✅ Phase 1 완료 (2026-02-16)

| 작업 | 상태 | 커밋 |
|------|------|------|
| `--questions` 옵션 제거 | ✅ 완료 | bb5d4ec |
| `gido amen` deprecation 경고 | ✅ 완료 | eaf51f3 |
| `spec list --filter` 추가 | ✅ 완료 | 93f8c61 |
| `spec export` 명령어 추가 | ✅ 완료 | 2a070f2 |
| DEPRECATION.md 문서 작성 | ✅ 완료 | f0e3f96 |

## 1. 원칙

### CLI가 담당해야 할 것

| 유형 | 설명 | 예시 |
|------|------|------|
| **파일 CRUD** | 템플릿 기반 파일 생성, 조회, 삭제 | `gido spec new`, `gido spec list` |
| **정적 검증** | 정규식, 파싱 기반 검증 | `gido spec validate` |
| **로컬 분석** | 파일 시스템 기반 분석 | `gido analyze reverse`, `gido analyze mapping` |
| **서버 실행** | 웹 서버, 백그라운드 프로세스 | `gido web start`, `gido web stop` |
| **설정 관리** | 디렉토리 구조, 설정 파일 | `gido init`, `gido config` |

### Skills가 담당해야 할 것

| 유형 | 설명 | 예시 |
|------|------|------|
| **LLM 호출** | 코드 생성, 자동 수정 | `/gido:code:create`, `/gido:code:fix` |
| **대화형 질문** | 사용자 입력 기반 스펙 작성 | `/gido:spec` (questions) |
| **품질 평가** | AI 기반 품질 분석 | `/gido:check:quality` (LLM 부분) |
| **창발적 작업** | 브레인스토밍, 계획 수립 | `/gido:brainstorm`, `/gido:project:plan` |

---

## 2. 현재 CLI 명령어 분석

### 유지 (12개)

| 명령어 | 이유 | 비고 |
|--------|------|------|
| `gido init` | 파일/디렉토리 생성 | ✅ 유지 |
| `gido spec new <name>` | 템플릿 파일 생성 (LLM 없이) | ✅ 유지, `--questions` 제거 |
| `gido spec edit <name>` | 에디터 실행 | ✅ 유지 |
| `gido spec validate` | 정규식 기반 검증 | ✅ 유지 |
| `gido spec list` | 파일 목록 조회 | ✅ 유지 |
| `gido spec delete <name>` | 파일 삭제 | ✅ 유지 |
| `gido analyze reverse` | 코드→스펙 추출 (Tree-sitter) | ✅ 유지 |
| `gido analyze mapping` | 스펙-코드 매핑 조회 | ✅ 유지 |
| `gido analyze sync` | 동기화 상태 조회 | ✅ 유지 |
| `gido analyze diff` | 변경사항 비교 | ✅ 유지 |
| `gido web start` | 웹 서버 실행 | ✅ 유지 |
| `gido web stop` | 웹 서버 중지 | ✅ 유지 |

### Skills로 이동 (14개)

| 현재 CLI | Skills로 이동 | 비고 |
|----------|---------------|------|
| `gido spec new --questions` | `/gido:spec` | 대화형 스펙 작성 |
| `gido amen` | `/gido:code:create` | TDD 코드 생성 |
| `gido code create` | `/gido:code:create` | 이미 스킬 존재 |
| `gido code review` | `/gido:code:review` | 이미 스킬 존재 |
| `gido code fix` | `/gido:code:fix` | LLM 자동 수정 |
| `gido check compliance` | `/gido:check:compliance` | 이미 스킬 존재 |
| `gido check quality` | `/gido:check:quality` | 이미 스킬 존재 |
| `gido check security` | `/gido:check:security` | 이미 스킬 존재 |
| `gido check spec` | `/gido:check:spec` | 이미 스킬 존재 |
| `gido analyze gap` | `/gido:analyze:gap` | LLM 갭 분석 |
| `gido analyze impact` | `/gido:analyze:impact` | LLM 영향 분석 |
| `gido project plan` | `/gido:project:plan` | 이미 스킬 존재 |
| `gido project implement` | `/gido:project:implement` | LLM 구현 |
| `gido project status` | `/gido:project:status` | 이미 스킬 존재 |

### 제거 (통합)

| 명령어 | 조치 | 이유 |
|--------|------|------|
| `gido util search` | `gido spec list --filter`로 통합 | 중복 |
| `gido util list` | `gido spec list`로 통합 | 중복 |
| `gido util export` | `gido spec export`로 이동 | 명확성 |
| `gido hooks *` | 제거 | CLI에서 불필요 |
| `gido chobo *` | 제거 | CLI에서 불필요 |
| `gido muse *` | 별도 `gido-muse` 바이너리로 분리? | 또는 스킬로 |
| `gido loop` | 제거 | 사용 안 함 |
| `gido auto` | 제거 | 사용 안 함 |

---

## 3. 축소 후 CLI 구조

```
gido
├── init                      # 프로젝트 초기화
│
├── spec                      # 스펙 파일 관리
│   ├── new <name>            # 템플릿 생성 (--questions 제거)
│   ├── edit <name>           # 에디터 실행
│   ├── validate [name]       # 정적 검증
│   ├── list                  # 목록 조회
│   ├── delete <name>         # 삭제
│   └── export <name>         # 내보내기
│
├── analyze                   # 로컬 분석
│   ├── reverse <path>        # 코드→스펙 추출
│   ├── mapping [spec]        # 스펙-코드 매핑
│   ├── sync [spec]           # 동기화 상태
│   └── diff <spec>           # 변경사항 비교
│
└── web                       # 웹 대시보드
    ├── start [--port]        # 서버 시작
    └── stop                  # 서버 중지
```

**총 12개 명령어** (현재 40+개에서 축소)

---

## 4. Skills 구조 (LLM 작업)

```
/gido:spec                   # 대화형 스펙 작성 (LLM)
/gido:check:spec             # 스펙 검증 (LLM)
/gido:check:compliance       # AI 기본법 준수 (LLM)
/gido:check:quality          # 코드 품질 (LLM)
/gido:check:security         # 보안 검사 (LLM)
/gido:code:create            # TDD 코드 생성 (LLM)
/gido:code:review            # 코드 리뷰 (LLM)
/gido:code:fix               # 자동 수정 (LLM)
/gido:analyze:gap            # 갭 분석 (LLM)
/gido:analyze:impact         # 영향 분석 (LLM)
/gido:project:plan           # 구현 계획 (LLM)
/gido:project:implement      # 순차 구현 (LLM)
/gido:project:status         # 프로젝트 상태 (LLM)
/gido:brainstorm             # 브레인스토밍 (LLM)
/gido:tdd                    # TDD 사이클 (LLM)
/gido:hooks:list             # 훅 목록
/gido:hooks:register         # 훅 등록
/gido:hooks:run              # 훅 실행
```

---

## 5. 마이그레이션 계획

### Phase 1: CLI 정리 (1주)

- [ ] `--questions` 옵션 제거
- [ ] `gido amen` → 사용자에게 `/gido:code:create` 안내
- [ ] `gido util *` → `gido spec *`로 통합
- [ ] 사용 안 하는 명령어 제거 (`loop`, `auto`)

### Phase 2: Skills 강화 (진행 중)

- [x] `/gido:spec:questions` 스킬 추가 (steering.md 기반 대화형 질문)
- [x] `/gido:spec` 스킬에서 questions 참조 추가
- [x] `/gido:code:create` 스킬 개선 (대화형 TDD 모드 추가)
- [x] `/gido:project:plan` 스킬 개선 (대화형 계획 수립 모드 추가)

### Phase 3: 안내 메시지 ✅ 완료 (2026-02-16)

- [x] LLM 호출 명령어 실행 시 Skills 안내 (code, check, analyze, project)
- [x] 예: `gido code create` → "💡 TIP: For better LLM context, use Skill instead"
- [x] 마이그레이션 가이드 작성 (DEPRECATION.md 업데이트)

### Phase 4: 레거시 제거 ✅ 완료 (2026-02-16)

- [x] LLM 호출 CLI 코드 제거 (code create/fix는 deprecation 메시지만 표시)
- [x] `llm/` 모듈은 내부용으로만 유지 (웹 API에서 사용)
- [x] 테스트 업데이트 (빌드 성공)

**참고**: `amen/`, `autofix` 모듈은 웹 API에서 사용하므로 유지. CLI만 LLM 호출 제거.

---

## 6. 코드 변경 사항

### 제거할 파일/모듈

```
GIDO/src/commands/
├── amen/                     # 제거 → /gido:code:create 스킬
├── autofix.rs                # 제거 → /gido:code:fix 스킬
├── loop.rs                   # 제거 (사용 안 함)
└── code.rs 중 LLM 호출 부분  # 제거
```

### 수정할 파일

```rust
// commands/spec/new.rs
// --questions 옵션 제거
pub struct NewOptions {
    pub name: String,
    pub template: Option<String>,
    // --questions 제거
}

// commands/mod.rs
// amen, autofix 모듈 제거
```

### 유지할 파일

```
GIDO/src/
├── commands/
│   ├── spec/                 # 파일 CRUD 유지
│   ├── analyze/              # 로컬 분석 유지
│   └── web/                  # 서버 실행 유지
├── analyzers/                # Tree-sitter 기반 분석 유지
└── llm/                      # 내부용으로 유지 (Skills에서 호출)
```

---

## 7. 사용자 커뮤니케이션

### 변경 전

```bash
gido spec new user-auth --questions
# CLI가 LLM 호출하여 대화형 질문
```

### 변경 후

```bash
# 1. CLI로 템플릿 생성
gido spec new user-auth

# 2. Claude Code에서 스킬 사용
> /gido:spec user-auth
# AI가 대화형으로 질문하고 스펙 작성
```

### 안내 메시지 예시

```
$ gido amen user-auth

⚠️  This command has been moved to Claude Code Skills.

Use instead:
  /gido:code:create user-auth

Benefits:
  - Full LLM context for better code generation
  - Interactive TDD workflow
  - Better error handling

See: .gido/plugins/gido/skills/gido:code:create.md
```

---

## 8. 성공 지표

| 지표 | 현재 | 목표 |
|------|------|------|
| CLI 명령어 수 | 40+ | 12 |
| CLI 코드 라인 | ~5000 | ~1500 |
| LLM 호출 CLI | 10+ | 0 |
| Skills 문서 | 50+ | 15 (중복 제거) |

---

## 9. 리스크 및 대응

| 리스크 | 영향 | 대응 |
|--------|------|------|
| 사용자 혼란 | 중간 | 명확한 안내 메시지, 마이그레이션 가이드 |
| 기능 누락 | 낮음 | Skills에서 동일 기능 제공 |
| 워크플로우 변경 | 중간 | CLI → Skills 전환 가이드 |

---

## 10. 참고

- sdd-tool: 23개 CLI 명령어, 12개 Skills (LLM 작업은 Skills)
- moai-adk: CLI 없음, 10개 Commands, 20개 Agents, 50개 Skills
- GIDO 목표: sdd-tool 수준으로 CLI 축소

---

**작성일**: 2026-02-15
**상태**: Draft
**예상 소요**: 5주

# GIDO Auto-Fix 구현 가이드

이 문서는 GIDO 프로젝트에 Auto-Fix 워크플로우를 통합하기 위한 완전한 구현 가이드입니다.

## 개요

Auto-Fix는 스펙 명세서의 일반적인 문제들을 자동으로 감지하고 수정하는 기능입니다.

### 주요 기능

1. **EARS 형식 위반 자동 수정** - WHEN/IF... THE SYSTEM SHALL... 형식으로 자동 변환
2. **RFC 2119 키워드 오류 수정** - MUST, SHALL, SHOULD, MAY 대문자 사용 강제
3. **누락된 섹션 자동 추가** - 요구사항, 검증 기준, 시나리오 섹션 자동 추가
4. **모호한 표현 제거** - "빠르게", "적절히" 등을 구체적인 수치로 변경 제안
5. **LLM 기반 수정 제안** - Claude API를 활용한 지능형 수정 제안 생성

## 파일 구조

```
GIDO/
├── src/
│   ├── auto_fix/
│   │   ├── mod.rs           # 메인 모듈, 설정, 백업 함수
│   │   ├── types.rs         # 타입 정의 (FixIssue, FixSession 등)
│   │   ├── engine.rs        # 수정 엔진 (정규식 기반 분석)
│   │   └── generator.rs     # LLM 수정 생성기 (Claude API)
│   ├── commands/
│   │   ├── autofix.rs       # CLI 명령어 핸들러
│   │   └── web/
│   │       └── handlers/
│   │           └── autofix.rs  # 웹 API 핸들러
│   ├── main.rs              # 메인 파일 (수정 필요)
│   └── ...
├── web/src/
│   ├── types/
│   │   └── autofix.ts       # TypeScript 타입 정의
│   ├── api/
│   │   └── autofix.ts       # API 클라이언트
│   ├── hooks/
│   │   └── useAutofix.ts    # React Hooks
│   ├── components/autofix/
│   │   ├── FixCard.tsx      # 이슈 카드 컴포넌트
│   │   └── FixPreview.tsx   # 미리보기 모달
│   └── pages/
│       └── AutoFix.tsx      # 메인 페이지
└── .gido/config/
    └── autofix.toml.example # 설정 파일 예시
```

## 통합 방법

### 1. main.rs 수정

`src/main.rs`에 다음을 추가하세요:

```rust
// 모듈 선언 추가
mod auto_fix;

// Commands enum에 AutoFix 추가
#[derive(Subcommand)]
enum Commands {
    // ... 기존 명령어들 ...

    /// Auto-Fix: 스펙 자동 수정
    #[command(alias = "fix")]
    AutoFix {
        #[command(subcommand)]
        action: AutoFixAction,
    },
}

// Commands 매칭에 추가
match command {
    // ... 기존 매칭 ...

    Commands::AutoFix { action } => handle_autofix(action)?,
}

// use 문 추가
use commands::autofix::{AutoFixAction, handle_autofix};
```

### 2. commands/mod.rs 수정

`src/commands/mod.rs`에 다음을 추가하세요:

```rust
pub mod autofix;
```

### 3. commands/web/handlers/mod.rs 수정

`src/commands/web/handlers/mod.rs`에 다음을 추가하세요:

```rust
pub mod autofix;
pub use autofix::*;
```

### 4. commands/web/mod.rs에 라우트 추가

`start_server` 함수에 다음 라우트들을 추가하세요:

```rust
.route("/api/autofix/issues", get(autofix::issues_handler).post(autofix::analyze_handler))
.route("/api/autofix/generate", post(autofix::generate_handler))
.route("/api/autofix/apply", post(autofix::apply_handler))
.route("/api/autofix/sessions", get(autofix::sessions_handler))
.route("/api/autofix/sessions/:id", get(autofix::session_handler))
```

### 5. Cargo.toml 종속성 추가

```toml
[dependencies]
# 기존 종속성...

# Auto-Fix용 추가 종속성
async-trait = "0.1"
tokio = { version = "1.0", features = ["full"] }
reqwest = { version = "0.12", features = ["json"] }
```

### 6. 웹 라우팅 추가

`web/src/App.tsx`에 AutoFix 라우트를 추가하세요:

```tsx
import { AutoFix } from './pages/AutoFix';

// 라우트에 추가
<Route path="/autofix" element={<AutoFix />} />
```

### 7. 네비게이션 메뉴 추가

사이드바나 헤더에 AutoFix 링크를 추가하세요.

## 사용 방법

### CLI 사용

```bash
# 전체 스펙 분석 및 수정
gido autofix fix

# 특정 스펙만 수정
gido autofix fix --name user-auth

# 드라이런 (수정 없이 미리보기만)
gido autofix fix --dry-run

# 대화형 수정
gido autofix fix --interactive

# 자동 적용 (확인 없이)
gido autofix fix --auto

# LLM 사용 (Claude API)
gido autofix fix --llm

# 이슈 목록 조회
gido autofix list

# 심각도 필터
gido autofix list --severity error

# 수정 기록 조회
gido autofix history user-auth
```

### 웹 사용

1. 웹 대시보드 접속: `http://localhost:5555`
2. `/autofix` 페이지로 이동
3. 필터로 이슈 필터링
4. 수정할 이슈 선택
5. "LLM 생성" 또는 "적용" 클릭

## API 엔드포인트

### GET /api/autofix/issues
이슈 목록 조회

쿼리 파라미터:
- `spec_id`: 스펙 ID (선택)
- `severity`: 심각도 필터 (error, warning, suggestion, info)
- `auto_fixable_only`: 자동 수정 가능만 표시 (true/false)

### POST /api/autofix/analyze
스펙 분석 실행

요청:
```json
{
  "spec_id": "user-auth"
}
```

### POST /api/autofix/generate
수정 제안 생성 (LLM 사용)

요청:
```json
{
  "spec_id": "user-auth",
  "issue_ids": ["fix_1", "fix_2"],
  "use_llm": true,
  "style": "template_compliant"
}
```

### POST /api/autofix/apply
수정 적용

요청:
```json
{
  "session_id": "fix_session_123",
  "issue_ids": ["fix_1", "fix_2"],
  "backup": true
}
```

### GET /api/autofix/sessions
세션 목록 조회

### GET /api/autofix/sessions/:id
세션 상세 조회

## 설정

### 환경 변수

```bash
# Claude API 키 (필수 for LLM 기능)
export ANTHROPIC_API_KEY="sk-ant-..."

# 또는 .gido/config/autofix.toml에 설정
```

### 설정 파일

```bash
# 설정 파일 복사
cp .gido/config/autofix.toml.example .gido/config/autofix.toml

# 편집
vim .gido/config/autofix.toml
```

## 테스트

```bash
# 단위 테스트
cargo test --package gido --lib auto_fix

# CLI 통합 테스트
gido autofix fix --dry-run

# 웹 API 테스트
curl http://localhost:5555/api/autofix/issues
```

## 구현 우선순위

### Phase 1: 핵심 수정 엔진 (완료)
- [x] `src/auto_fix/mod.rs` - 기본 모듈
- [x] `src/auto_fix/types.rs` - 타입 정의
- [x] `src/auto_fix/engine.rs` - 수정 엔진

### Phase 2: CLI 명령어 (완료)
- [x] `src/commands/autofix.rs` - CLI 핸들러

### Phase 3: 웹 API (완료)
- [x] `src/commands/web/handlers/autofix.rs` - API 핸들러

### Phase 4: 웹 인터페이스 (완료)
- [x] `web/src/types/autofix.ts`
- [x] `web/src/api/autofix.ts`
- [x] `web/src/hooks/useAutofix.ts`
- [x] `web/src/components/autofix/FixCard.tsx`
- [x] `web/src/components/autofix/FixPreview.tsx`
- [x] `web/src/pages/AutoFix.tsx`

### Phase 5: LLM 연동 (완료)
- [x] `src/auto_fix/generator.rs` - LLM 생성기

### Phase 6: 통합 (TODO)
- [ ] `src/main.rs` 수정
- [ ] `src/commands/mod.rs` 수정
- [ ] `src/commands/web/mod.rs` 라우트 추가
- [ ] `Cargo.toml` 종속성 추가
- [ ] 웹 라우팅 추가

## 트러블슈팅

### API 키 오류
```bash
# 환경 변수 설정 확인
echo $ANTHROPIC_API_KEY

# 설정 파일 확인
cat .gido/config/autofix.toml
```

### 백업 실패
```bash
# 백업 디렉토리 생성
mkdir -p .gido/backups
```

### LLM 타임아웃
설정 파일에서 `timeout_seconds` 값을 늘리세요.

## 라이선스

MIT License - GIDO 프로젝트와 동일

# 코드 리뷰 수정 작업계획

**작성일**: 2026-02-06
**기반**: `/gido:review` 코드 리뷰 결과
**범위**: CRITICAL 5건, HIGH 9건, clippy 빌드 실패 수정

---

## Phase 1: 빌드 수정 (clippy 에러 3건)

빌드가 깨진 상태이므로 최우선 수정.

### 1-1. `rules.rs:272` needless_range_loop

**파일**: `src/code_quality/rules.rs:272`

```rust
// AS-IS
for j in i..lines.len() {

// TO-BE: enumerate + skip 사용
for (j, line) in lines.iter().enumerate().skip(i) {
```

### 1-2. `scanner.rs:72` collapsible_if

**파일**: `src/mapping/scanner.rs:72-91`

```rust
// AS-IS
if matches!(ext, "ts" | "tsx" | "js" | "jsx") {
    if node.kind() == "lexical_declaration" {

// TO-BE: 조건 합치기
if matches!(ext, "ts" | "tsx" | "js" | "jsx")
    && node.kind() == "lexical_declaration"
{
```

### 1-3. `scanner.rs:8` missing Default

**파일**: `src/mapping/scanner.rs:8-10`

```rust
// TO-BE: derive 추가
#[derive(Default)]
pub struct FunctionScanner { ... }
```

### 검증

```bash
cargo clippy -- -D warnings  # 에러 0건
cargo test                    # 179개 통과
```

---

## Phase 2: Rust CRITICAL/HIGH 수정 (6건)

### 2-1. `analysis.rs` 모듈 분리 (C1, C2)

**현재**: 1,057줄, `quality_handler` 272줄
**목표**: 각 파일 < 400줄, 각 함수 < 50줄

**분리 계획**:

| 새 파일 | 추출할 핸들러 | 예상 줄수 |
|---------|-------------|----------|
| `handlers/constitution_api.rs` | `constitution_handler`, `constitution_detail_handler` | ~200 |
| `handlers/sync_api.rs` | `sync_handler`, `sync_detail_handler` | ~200 |
| `handlers/validation_api.rs` | `validate_handler`, `gap_handler` | ~200 |
| `handlers/quality_analysis.rs` | `quality_handler` (분할) | ~250 |
| `handlers/analysis.rs` (잔여) | `phases_handler` 등 나머지 | ~200 |

`quality_handler` 내부 분할:

```rust
// 272줄 → 5개 함수로 분리
fn collect_spec_metrics(specs: &[Spec]) -> SpecMetrics { ... }
fn calculate_trust_scores(metrics: &SpecMetrics) -> Trust5Scores { ... }
fn aggregate_violations(specs: &[Spec]) -> Vec<Violation> { ... }
fn build_trust5_details(scores: &Trust5Scores) -> Trust5Details { ... }
pub async fn quality_handler(...) -> impl IntoResponse {
    let metrics = collect_spec_metrics(&specs);
    let scores = calculate_trust_scores(&metrics);
    let violations = aggregate_violations(&specs);
    let details = build_trust5_details(&scores);
    Json(QualityAnalysisResponse { metrics, scores, violations, details })
}
```

**`mod.rs` 라우터 업데이트**:
- 새 모듈 선언 추가
- 라우트 매핑 변경 없음 (핸들러 경로만 변경)

### 2-2. `io.rs:36` unwrap() 제거 (H1)

**파일**: `src/mapping/io.rs:36`

```rust
// AS-IS
std::fs::create_dir_all(path.parent().unwrap())

// TO-BE
let parent = path.parent()
    .ok_or_else(|| format!("Invalid path: {}", path.display()))?;
std::fs::create_dir_all(parent)
    .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
```

### 2-3. `quality.rs` 파일 크기 축소 (H2)

**현재**: 843줄
**방법**: 출력 포맷팅 로직을 별도 모듈로 추출

```
src/commands/quality.rs (843줄)
  → src/commands/quality.rs (~500줄) - 명령어 로직
  → src/commands/quality_fmt.rs (~350줄) - 포맷팅/출력
```

### 2-4. clippy needless_range_loop 수정 (H9)

Phase 1-1에서 해결됨.

### 검증

```bash
cargo clippy -- -D warnings  # 에러 0건
cargo test                    # 179개+ 통과
wc -l src/commands/web/handlers/analysis.rs  # < 300
wc -l src/commands/quality.rs                # < 600
```

---

## Phase 3: TypeScript CRITICAL/HIGH 수정 (8건)

### 3-1. fetch `response.ok` 검사 추가 (C3)

**대상 파일 5곳**:

| 파일 | 위치 | 엔드포인트 |
|------|------|-----------|
| `api/quality.ts:42` | `useQualityAnalysis` | GET `/api/quality/analyze` |
| `api/quality.ts:73` | `fetchQuality` | GET `/api/quality/analyze` |
| `api/mapping.ts:29` | `useMappingList` | GET `/api/mapping/list` |
| `api/mapping.ts:40` | `useMappingDetail` | GET `/api/mapping/${specId}` |
| `pages/Quality.tsx:152` | useEffect fetch | GET `/api/quality${params}` |

**패턴**:

```typescript
// AS-IS
const response = await fetch('/api/quality/analyze');
return response.json();

// TO-BE
const response = await fetch('/api/quality/analyze');
if (!response.ok) {
  throw new Error(`Quality analysis failed: ${response.status}`);
}
return response.json();
```

### 3-2. `skipAuth()` 환경 가드 추가 (C5)

**파일**: `web/src/contexts/AuthContext.tsx:74-78`

```typescript
// TO-BE
const skipAuth = () => {
  if (import.meta.env.PROD) {
    console.warn('skipAuth is disabled in production');
    return;
  }
  setIsAuthenticated(true);
  sessionStorage.setItem('gido_skip_auth', 'true');
};
```

### 3-3. JWT 클라이언트 검증 강화 (C4)

**파일**: `web/src/contexts/AuthContext.tsx:58-67`

서버사이드 JWT 검증은 별도 이슈로 분리 (Phase 5).
당장은 클라이언트 방어 코드 강화:

```typescript
// TO-BE: null guard 추가
const payload = parseJwt(response.credential);
const email = payload?.email;
if (typeof email !== 'string' || !email.includes('@')) {
  alert('Invalid token: 이메일 정보를 찾을 수 없습니다');
  return;
}
const domain = email.split('@')[1];
```

### 3-4. `parseJwt` 타입 정의 및 중복 제거 (H5, H7)

**새 파일**: `web/src/utils/jwt.ts`

```typescript
export interface JwtPayload {
  email?: string;
  sub?: string;
  name?: string;
  picture?: string;
  [key: string]: unknown;
}

export function parseJwt(token: string): JwtPayload {
  try {
    const base64Url = token.split('.')[1];
    const base64 = base64Url.replace(/-/g, '+').replace(/_/g, '/');
    const jsonPayload = decodeURIComponent(
      atob(base64).split('').map((c) =>
        '%' + ('00' + c.charCodeAt(0).toString(16)).slice(-2)
      ).join('')
    );
    return JSON.parse(jsonPayload);
  } catch {
    return {};
  }
}
```

**수정 파일**:
- `AuthContext.tsx` → `import { parseJwt } from '../utils/jwt'` (로컬 함수 삭제)
- `Sidebar.tsx` → `import { parseJwt } from '../../utils/jwt'` (`getEmail` 내 중복 코드 제거)

### 3-5. `handleSubmit` 에러 처리 추가 (H4)

**파일**: `web/src/components/mapping/AddMappingDialog.tsx:90-102`

```typescript
const handleSubmit = async (e: React.FormEvent) => {
  e.preventDefault();
  try {
    await addMapping.mutateAsync({ ... });
    setSpecId('');
    setFile('');
    setFileSearch('');
    setRules('');
    onClose();
  } catch {
    // addMapping.error로 UI에 표시됨
  }
};
```

### 3-6. `Quality.tsx` 리팩토링 (H5, H6)

**현재**: 946줄
**목표**: 메인 파일 < 400줄

**분리 계획**:

| 새 파일 | 내용 | 예상 줄수 |
|---------|------|----------|
| `pages/quality/QualityPage.tsx` | 메인 오케스트레이터 | ~300 |
| `pages/quality/SpecQualityTab.tsx` | 스펙 품질 탭 | ~200 |
| `pages/quality/CodeQualityTab.tsx` | 코드 품질 탭 | ~200 |
| `pages/quality/trust5-constants.ts` | TRUST5 상수, 타입, 헬퍼 | ~150 |
| `pages/quality/FileViolationRow.tsx` | 위반 사항 행 컴포넌트 | ~70 |
| `pages/quality/SeverityIcon.tsx` | 심각도 아이콘 컴포넌트 | ~20 |

**useEffect → React Query 전환** (H6):

```typescript
// AS-IS: useEffect + useState + fetch (레이스 컨디션 위험)
// TO-BE: React Query
const { data: qualityData, isLoading: qualityLoading } = useQuery({
  queryKey: ['quality', 'trust', Array.from(selectedSpecs).sort()],
  queryFn: async () => {
    const url = new URL('/api/quality', window.location.origin);
    if (selectedSpecs.size > 0) {
      url.searchParams.set('specs', Array.from(selectedSpecs).join(','));
    }
    const response = await fetch(url);
    if (!response.ok) throw new Error(`Failed: ${response.status}`);
    return response.json();
  },
});
```

### 검증

```bash
cd GIDO/web && npm run lint   # 에러 0건
npm run build                 # 빌드 성공
# Quality.tsx 줄수 < 400
```

---

## Phase 4: MEDIUM 이슈 선별 수정 (5건)

우선순위 높은 MEDIUM만 선별.

### 4-1. 쿼리 파라미터 인코딩 (`Quality.tsx`)

Phase 3-6 React Query 전환 시 `URLSearchParams` 사용으로 해결됨.

### 4-2. React key 개선 (`Quality.tsx:932`)

```typescript
// AS-IS
<tr key={i}>

// TO-BE
<tr key={`${v.rule_id}-${v.line}-${v.message}`}>
```

### 4-3. MappingTable key 개선 (`MappingTable.tsx:59`)

```typescript
// AS-IS
<tr key={mapping.spec_id}>

// TO-BE
<tr key={`${mapping.spec_id}-${mapping.file}`}>
```

### 4-4. 매직 넘버 상수화 (`rules.rs`)

```rust
const MAX_BRACE_SEARCH_LINES: usize = 1000;
const DEFAULT_MAX_NESTING: usize = 4;
const DEFAULT_MAX_FN_LINES: usize = 50;
const DEFAULT_MAX_PARAMS: usize = 5;
```

### 4-5. 버전 하드코딩 제거 (`Sidebar.tsx:101`)

```typescript
// AS-IS
<p>GIDO v0.1.0</p>

// TO-BE (Vite define에서 주입)
<p>GIDO {import.meta.env.VITE_APP_VERSION || 'dev'}</p>
```

### 검증

```bash
cargo test && cd web && npm run lint && npm run build
```

---

## Phase 5: 후속 이슈 (별도 작업)

리뷰에서 발견되었으나 이번 작업 범위에서 제외. 별도 이슈로 추적.

| # | 내용 | 이유 |
|---|------|------|
| F1 | 서버사이드 JWT 검증 (Axum 미들웨어) | 아키텍처 변경 필요 |
| F2 | 에러 타입 통합 (`thiserror` 도입) | 전체 코드베이스 영향 |
| F3 | Constitution 체크 API 미들웨어 통합 | Phase 3 (Integration) 범위 |
| F4 | Rate limiting (`tower-governor`) | 인프라 결정 필요 |
| F5 | CSP 헤더 추가 | 배포 환경 확정 후 |

---

## 작업 순서 및 의존성

```
Phase 1 (빌드 수정)
  ├─ 1-1 rules.rs clippy ──┐
  ├─ 1-2 scanner.rs if ────┤ 병렬 가능
  └─ 1-3 scanner.rs Default┘
          │
          ▼
Phase 2 (Rust CRITICAL/HIGH) ─── Phase 3 (TS CRITICAL/HIGH)
  ├─ 2-1 analysis.rs 분리        ├─ 3-1 fetch response.ok
  ├─ 2-2 io.rs unwrap            ├─ 3-2 skipAuth 가드
  └─ 2-3 quality.rs 축소         ├─ 3-3 JWT 검증 강화
          │                       ├─ 3-4 parseJwt 유틸
          │                       ├─ 3-5 handleSubmit 에러
          │                       └─ 3-6 Quality.tsx 분리
          │                              │
          └──────────┬───────────────────┘
                     ▼
              Phase 4 (MEDIUM 선별)
                ├─ 4-1~4-5 병렬 가능
                     │
                     ▼
              최종 검증
                ├─ cargo clippy -- -D warnings
                ├─ cargo test
                ├─ cd web && npm run lint
                └─ cd web && npm run build
```

---

## 예상 영향

| 항목 | Before | After |
|------|--------|-------|
| clippy 에러 | 3건 | 0건 |
| CRITICAL 이슈 | 5건 | 0건 |
| HIGH 이슈 | 9건 | 0건 (F1, F2 제외) |
| `analysis.rs` 줄수 | 1,057 | ~200 |
| `Quality.tsx` 줄수 | 946 | ~300 |
| `quality.rs` 줄수 | 843 | ~500 |
| 신규 파일 | 0 | ~10 (Rust 4 + TS 6) |
| 테스트 | 179 통과 | 179+ 통과 |

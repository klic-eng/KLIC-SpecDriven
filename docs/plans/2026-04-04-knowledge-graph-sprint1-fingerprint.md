# Sprint 1: 지문(Fingerprint) + 변경 감지

> **기간**: 2주 | **출처**: UA `fingerprint.ts`, `change-classifier.ts`, `staleness.ts`
> **상태**: draft | **선행 조건**: Sprint 0 완료
>
> **v2 변경** (2026-04-05 3에이전트 재검토 반영):
> - **rust_analyzer.rs(syn 기반) 통합**: `treesitter.rs`가 Rust를 지원하지 않으믌
     GIDO 자체가 Rust 프로젝트인데, S1 fingerprint의 핵심 가치가 무효화되는 문제 해소.
>     `rust_analyzer.rs`를 FingerprintExtractor에 통합하여 Rust 파일도 AST 분석 대상에 포함.
>     통합 방식: `LanguageAnalyzer` trait 구현으로 `rust_analyzer.rs`를 `AnalyzerRegistry`에 등록.

## 목표

`analyze sync`를 AST 기반 스마트 갱신으로 개선.
파일 전체 재분석 대신 변경된 파일만 타겟팅하여 LLM 호출 비용을 50-80% 절감.

## 출처 매핑

| GIDO 산출물 | UA 참조 | 차용 내용 |
|-------------|---------|----------|
| `analyzers/fingerprint.rs` | `fingerprint.ts` | AST 기반 지문 추출, 3단계 변경 분류 |
| `analyzers/change_classifier.rs` | `change-classifier.ts` | 결정 행렬, 임계값 기반 업데이트 결정 |
| `analyzers/staleness.rs` | `staleness.ts` | git diff 기반 신선도 판단, 증분 병합 |

## Phase 1: Fingerprint 엔진

### S1-01: `fingerprint.rs` 핵심 구현

**파일**: `GIDO/src/analyzers/fingerprint.rs`

**설계**: 기존 `treesitter.rs` 파서를 활용하여 AST에서 지문 추출

```rust
impl FingerprintExtractor {
    /// tree-sitter 파싱이 가능한 파일의 구조적 지문 추출
    pub fn extract_file_fingerprint(
        &self,
        file_path: &Path,
        content: &str,
        language: &str,
    ) -> Result<FileFingerprint>

    /// tree-sitter 파싱 불가능한 파일은 보수적으로 STRUCTURAL 처리
    pub fn extract_fallback_fingerprint(
        &self,
        file_path: &Path,
        content: &str,
    ) -> FileFingerprint
}
```

**UA 패턴 차용**:
- `fingerprint.ts:extractFileFingerprint()` — 함수/클래스/임포트/익스포트 추출 로직
- 파싱 불가 파일은 항상 `STRUCTURAL` 처리 (보수적 접근)

### S1-02: contentHash 유틸

**파일**: `GIDO/src/analyzers/fingerprint.rs` (동일 파일)

```rust
/// SHA-256 기반 파일 전체 해시 (COSMETIC 판별용)
pub fn content_hash(content: &str) -> String {
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    format!("{:x}", hasher.finalize())
}
```

### S1-03: 지문 비교 로직

```rust
impl FingerprintComparator {
    /// 이전 지문 vs 현재 지문 → ChangeLevel 판정
    pub fn compare(
        &self,
        prev: &FileFingerprint,
        curr: &FileFingerprint,
    ) -> ChangeLevel {
        // 1. content_hash 동일 → NONE
        // 2. functions/classes/imports 동일 → COSMETIC (내부 로직만 변경)
        // 3. 공개 API 변경(함수 시그니처, 클래스 메서드, 임포트) → STRUCTURAL
    }
}
```

### S1-04: FingerprintStore 영속화

```rust
/// .gido/data/fingerprints.json 읽기/쓰기
pub fn load_fingerprint_store(gido_dir: &Path) -> Result<FingerprintStore>
pub fn save_fingerprint_store(gido_dir: &Path, store: &FingerprintStore) -> Result<()>
```

### S1-05: 단위 테스트 (15개+)

```
test_fingerprint_extract_python_function
test_fingerprint_extract_rust_struct
test_fingerprint_extract_typescript_imports
test_fingerprint_fallback_for_unknown_language
test_compare_identical_files_returns_none
test_compare_internal_logic_change_returns_cosmetic
test_compare_function_signature_change_returns_structural
test_compare_new_import_returns_structural
test_compare_new_export_returns_structural
test_compare_class_method_change_returns_structural
test_content_hash_deterministic
test_content_hash_different_for_changes
test_store_roundtrip_serialize_deserialize
test_store_handles_empty_file
test_store_handles_corrupted_json_gracefully
```

## Phase 2: ChangeClassifier

### S1-06: `change_classifier.rs` 구현

```rust
impl ChangeClassifier {
    /// ChangeAnalysis 결과를 받아 UpdateDecision 결정
    pub fn classify(
        &self,
        analysis: &ChangeAnalysis,
        dir_changed: bool,
        total_files: usize,
    ) -> UpdateDecision
}
```

### S1-07: 임계값 튜닝

UA `change-classifier.ts` 결정 행렬을 GIDO 컨텍스트에 맞게 조정:

| 조건 | UA 기준 | GIDO 기준 | 이유 |
|------|---------|----------|------|
| structural == 0 && !dir_changed | SKIP | SKIP | 변경 없음 |
| structural > 30 \| ratio > 0.5 | FULL | FULL (ratio > 0.3) | GIDO는 스펙 연동이 더 tight |
| dir_changed \| structural > 10 | ARCHITECTURE | ARCHITECTURE (structural > 5) | GIDO는 디렉토리 구조가 더 안정적 |
| else | PARTIAL | PARTIAL | 일부 재검증 |

### S1-08: `analyze sync` 통합

**파일**: `GIDO/src/commands/analyze.rs` 수정

기존 흐름:
```
analyze sync → 전체 파일 재분석 → 전체 매핑 재생성
```

새 흐름:
```
analyze sync
  → fingerprint 비교 (로컬, 빠름)
  → change_classifier.decision()
  → match action {
      Skip => "동기화 완료 (변경 없음)",
      Partial => 관련 스펙만 gap 분석 + 매핑 증분 업데이트,
      Architecture => 레이어 재계산 + 매핑 재생성,
      Full => 전체 재분석 (기존 동작),
    }
```

## Phase 3: Staleness + 증분 병합

### S1-09: git diff 기반 staleness 감지

**파일**: `GIDO/src/analyzers/staleness.rs` (신규)

```rust
pub struct StalenessResult {
    pub stale: bool,
    pub changed_files: Vec<String>,
}

/// git commit hash 기반 신선도 판단
pub fn check_staleness(
    gido_dir: &Path,
    current_commit: &str,
) -> Result<StalenessResult>

/// git diff로 변경된 파일 목록 추출
pub fn get_changed_files(
    project_dir: &Path,
    base_commit: &str,
) -> Result<Vec<String>>
```

### S1-10: 매핑 증분 병합

```rust
/// 기존 매핑에서 변경 파일 관련 노드만 교체
pub fn merge_mapping_update(
    existing_graph: &GidoKnowledgeGraph,
    changed_file_paths: &[String],
    new_nodes: Vec<GidoNode>,
    new_edges: Vec<GidoEdge>,
    new_commit: &str,
) -> GidoKnowledgeGraph
```

UA `staleness.ts:mergeGraphUpdate()` 패턴:
- 변경되지 않은 노드/엣지는 그대로 보존
- 변경된 파일의 노드 제거 → 새 노드/엣지 추가
- `project.analyzedAt`와 `project.gitCommitHash` 업데이트

### S1-11: Sponte mem.md 증분 업데이트

```rust
/// Sponte 실험 메모리 증분 병합
/// 이전 세션 결과 보존 + 새 실험 결과만 추가
pub fn merge_sponte_memory(
    existing_mem: &str,
    new_entries: &[SponteEntry],
) -> String
```

## 검증 기준

- [ ] COSMETIC 변경 시 LLM 호출 0회 (compliance check만 실행)
- [ ] STRUCTURAL 변경 시 관련 스펙만 gap 분석 (전체 스펙 재검증 아님)
- [ ] 기존 `analyze sync` 동작과 100% 후방 호환 (기존 테스트 전체 통과)
- [ ] 증분 병합 후 매핑 무결성 유지 (dangling reference 0)
- [ ] `cargo test --lib analyzers::fingerprint` 15개+ 통과
- [ ] `cargo test --lib analyzers::change_classifier` 10개+ 통과
- [ ] `cargo test --lib analyzers::staleness` 8개+ 통과

## 의존성

- **선행**: Sprint 0 (타입 정의)
- **후속**: Sprint 2 (무결성 검증), Sprint 4 (그래프 빌더)

## LLM 호출 절감 예상

| 시나리오 | 기존 | 개선 후 | 절감률 |
|----------|------|---------|--------|
| 1파일 COSMETIC 변경 | 전체 스펙 재검증 (10+ LLM 호출) | compliance만 (0 LLM) | ~100% |
| 5파일 STRUCTURAL 변경 | 전체 재분석 | 5파일 관련 스펙만 (2-3 LLM) | ~70% |
| 디렉토리 구조 변경 | 전체 재분석 | ARCHITECTURE (레이어 + 매핑) | ~40% |

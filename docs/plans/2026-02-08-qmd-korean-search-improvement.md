# QMD 한국어 검색 개선 설계

> QMD(=tobi/qmd) 하이브리드 검색 엔진의 한국어 성능을 개선하는 설계 문서

**작성일:** 2026-02-08
**상태:** Design
**우선순위:** High

---

## 목차

1. [문제 정의](#문제-정의)
2. [해결 방안 개요](#해결-방안-개요)
3. [아키텍처](#아키텍처)
4. [데이터 구조](#데이터-구조)
5. [구현 상세](#구현-상세)
6. [테스트 계획](#테스트-계획)
7. [롤백 전략](#롤백-전략)

---

## 문제 정의

### 현재 상황

QMD는 **BM25(FTS5) + Vector(sqlite-vec) + RRF Fusion** 하이브리드 검색을 사용합니다. 그러나 한국어 코퍼스에서 다음 문제가 발생합니다:

| 문제 | 원인 | 영향 |
|------|------|------|
| **BM25 정확도 저하** | FTS5가 `porter unicode61` 토크나이저 사용 (공백 기반 분리) | "서울에서/서울로/서울에서는"이 서로 다른 토큰으로 인식 |
| **형태소 분석 부재** | 한국어 조사/어미/활용을 처리하지 못함 | 검색 재현율(recall) 저하 |
| **띄어쓰기 의존성** | 공백이 유일한 분리 기준 | 띄어쓰기 오류 시 검색 실패 |
| **초성 검색 불가** | 자모 단위 처리 없음 | "ㄷㅇㅌ"(대리점) 검색 불가 |

### QMD 구조 분석

```typescript
// qmd/src/store.ts (현재)
async indexDocument(doc: Document) {
    await this.db.insert('documents', doc);           // 원문
    await this.db_fts.insert('documents_fts', doc);   // ← 문제: 원문 그대로
}

async search(query: string) {
    return this.db_fts.search(query);  // ← 문제: 형태소 분석 없음
}
```

---

## 해결 방안 개요

### 3단계 접근법

| 단계 | 작업 | 난이도 | 효과 | QMD 수정 |
|------|------|--------|------|----------|
| **1단계** | GIDO 측 한국어 토크나이저 구현 | ⭐ | BM25 개선 | 없음 |
| **2단계** | 이중 파이프라인 (원문+형태소) | ⭐⭐ | BM25+Vector 균형 | 없음 |
| **3단계** | QMD 포크 + 한국어 임베딩 | ⭐⭐⭐ | 완전 최적화 | 있음 |

### 기술 스택 선택

| 분야 | 선택 | 이유 |
|------|------|------|
| 형태소 분석 | **kiwi-rs** | Rust 네이티브, 빠름, C++ 코어 |
| 초성 처리 | **직접 구현** | 순수 Rust, es-hangul 의존성 제거 |
| 임베딩 (장기) | KURE-v1 | 한국어 검색 최적화 임베딩 |
| 리랭커 (장기) | bge-reranker-v2-m3 | 다국어 지원 |

---

## 아키텍처

### 전체 구조 (1단계)

```
┌─────────────────────────────────────────────────────────────────────┐
│                           GIDO (Rust)                              │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  ┌──────────────────────────────────────────────────────────────┐  │
│  │                  KoreanTokenizer                            │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │  │
│  │  │   kiwi-rs   │  │  Chosung    │  │   Normalizer        │ │  │
│  │  │  (형태소)   │  │ (초성 변환) │  │ (띄어쓰기/오타)     │ │  │
│  │  └─────────────┘  └─────────────┘  └─────────────────────┘ │  │
│  └──────────────────────────────────────────────────────────────┘  │
│                              │                                     │
│                              ▼                                     │
│  ┌──────────────────────────────────────────────────────────────┐  │
│  │                    DualPipeline                             │  │
│  │  ┌──────────────────┐        ┌──────────────────┐           │  │
│  │  │   Original Text  │        │  Tokenized Text  │           │  │
│  │  │   (임베딩용)      │        │   (BM25용)        │           │  │
│  │  └──────────────────┘        └──────────────────┘           │  │
│  └──────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
                              │
                    ┌─────────▼─────────┐
                    │     QMD API       │
                    │  (수정 없음)       │
                    └───────────────────┘
```

### 검색 흐름

```
[검색 쿼리: "서울에서 회의"]
        │
        ▼
┌───────────────────┐
│ KoreanTokenizer   │
│ - "서울 회의" (형태소)
│ - "ㅅㄱ ㅎㅇ" (초성)
└─────────┬─────────┘
          │
    ┌─────┴─────┐
    │           │
    ▼           ▼
┌───────┐  ┌─────────┐
│ BM25  │  │ Vector  │
│ FTS   │  │ vsearch │
│ (형태소)│  │ (원문)   │
└───┬───┘  └────┬────┘
    │           │
    └─────┬─────┘
          ▼
    ┌─────────┐
    │ RRF Fusion│
    │ (GIDO)   │
    └─────────┘
```

---

## 데이터 구조

### 디렉토리 구조

```
.gido/muse/
├── documents/
│   ├── original/           # 원문 (Vector 임베딩용)
│   │   ├── spec-001.md
│   │   └── pattern-042.json
│   └── tokenized/          # 형태소 토큰 (BM25용)
│       ├── spec-001.md     # "서울 회의 하 다..."
│       └── pattern-042.json
│
├── collections/            # QMD 컬렉션 설정
│   ├── original.json       # { name: "original", path: ".../original" }
│   └── tokenized.json      # { name: "tokenized", path: ".../tokenized" }
│
└── tokenizer/
    └── cache/              # kiwi 모델 캐시
```

### KoreanTokenizer 구조

```rust
// src/muse/search/korean_tokenizer.rs

use kiwi::Kiwi;

/// 한국어 토크나이저
pub struct KoreanTokenizer {
    kiwi: Kiwi,
}

/// 토크나이저 결과
#[derive(Debug, Clone)]
pub struct TokenizedResult {
    /// 형태소 토큰 (공백 분리)
    pub morphemes: String,
    /// 원문
    pub original: String,
    /// 초성 변환
    pub chosung: String,
}

impl KoreanTokenizer {
    /// 초기화 (kiwi 모델 로드)
    pub fn new() -> Result<Self, TokenizerError>;

    /// 형태소 분석 (BM25용)
    pub fn tokenize_for_fts(&self, text: &str) -> String;

    /// 초성 변환
    pub fn to_chosung(&self, text: &str) -> String;

    /// 전체 토크나이즈
    pub fn tokenize(&self, text: &str) -> TokenizedResult;
}

#[derive(Debug)]
pub enum TokenizerError {
    KiwiInitError,
    TokenizationError,
}
```

---

## 구현 상세

### 1단계: KoreanTokenizer 구현

#### 파일 생성

```rust
// src/muse/search/korean_tokenizer.rs
use kiwi::Kiwi;
use once_cell::sync::Lazy;

static KIWI: Lazy<Result<Kiwi, TokenizerError>> = Lazy::new(|| {
    Kiwi::init()
        .map_err(|_| TokenizerError::KiwiInitError)
});

pub struct KoreanTokenizer;

impl KoreanTokenizer {
    pub fn new() -> Result<Self, TokenizerError> {
        KIWI.as_ref()
            .map(|_| Self)
            .cloned()
    }

    /// 형태소 분석 (표면형 추출, 조사/어미 필터링)
    pub fn tokenize_for_fts(&self, text: &str) -> String {
        let kiwi = KIWI.as_ref().unwrap();
        kiwi.tokenize(text)
            .into_iter()
            .filter(|t| {
                // 조사(J), 어미(E), 접미사(X) 제외
                !matches!(t.tag[0], 'J' | 'E' | 'X')
            })
            .map(|t| t.form)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// 초성 변환
    pub fn to_chosung(&self, text: &str) -> String {
        text.chars()
            .map(|c| {
                match c {
                    '가'..'힣' => {
                        let base = (c as u32 - '가' as u32) as u32;
                        let chosung_idx = (base / 28 / 21) as usize;
                        CHOSUNG[chosung_idx]
                    }
                    _ => c,
                }
            })
            .collect()
    }
}

const CHOSUNG: &[char] = &['ㄱ', 'ㄲ', 'ㄴ', 'ㄷ', 'ㄸ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅃ',
                            'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅉ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ'];
```

#### 의존성 추가

```toml
# Cargo.toml
[dependencies]
kiwi = "0.3"
once_cell = "1.19"
```

### 2단계: DualPipeline 구현

```rust
// src/muse/search/dual_pipeline.rs

use crate::muse::search::korean_tokenizer::KoreanTokenizer;
use crate::gido_paths;

pub struct DualPipeline {
    tokenizer: KoreanTokenizer,
    original_dir: PathBuf,
    tokenized_dir: PathBuf,
}

impl DualPipeline {
    pub fn new() -> Result<Self, String> {
        let muse_dir = gido_paths::muse_dir();
        let original_dir = muse_dir.join("documents/original");
        let tokenized_dir = muse_dir.join("documents/tokenized");

        // 디렉토리 생성
        std::fs::create_dir_all(&original_dir)
            .map_err(|e| format!("Failed to create original dir: {}", e))?;
        std::fs::create_dir_all(&tokenized_dir)
            .map_err(|e| format!("Failed to create tokenized dir: {}", e))?;

        Ok(Self {
            tokenizer: KoreanTokenizer::new()
                .map_err(|e| format!("Tokenizer init failed: {:?}", e))?,
            original_dir,
            tokenized_dir,
        })
    }

    /// 문서 추가 (이중 저장)
    pub fn add_document(&self, name: &str, content: &str) -> Result<(), String> {
        // 1. 원문 저장
        let original_path = self.original_dir.join(name);
        std::fs::write(&original_path, content)
            .map_err(|e| format!("Failed to write original: {}", e))?;

        // 2. 형태소 토큰 저장
        let tokenized = self.tokenizer.tokenize_for_fts(content);
        let tokenized_path = self.tokenized_dir.join(name);
        std::fs::write(&tokenized_path, tokenized)
            .map_err(|e| format!("Failed to write tokenized: {}", e))?;

        Ok(())
    }

    /// QMD 컬렉션 경로 반환
    pub fn collection_paths(&self) -> (&Path, &Path) {
        (&self.original_dir, &self.tokenized_dir)
    }
}
```

### 3단계: HybridSearch 개선

```rust
// src/muse/search/hybrid.rs (수정)

use crate::muse::search::korean_tokenizer::KoreanTokenizer;

impl HybridSearch {
    /// 한국어 검색 (형태소 분석 적용)
    pub async fn search_korean(&mut self, query: &str) -> Result<Vec<SearchResult>, String> {
        let tokenizer = KoreanTokenizer::new()
            .map_err(|e| format!("Tokenizer init failed: {:?}", e))?;

        // 1. 검색 쿼리 형태소 분석
        let tokenized_query = tokenizer.tokenize_for_fts(query);

        // 2. BM25는 형태소 컬렉션에서
        let fts_results = if self.client.is_available() {
            match self.client.search(&tokenized_query, Some("tokenized")).await {
                Ok(results) => results,
                Err(_) => self.fallback_search(&tokenized_query).await?,
            }
        } else {
            self.fallback_search(&tokenized_query).await?
        };

        // 3. Vector는 원문 컬렉션에서
        let vec_results = if self.client.is_available() {
            self.client.vsearch(query, Some("original")).await.unwrap_or_default()
        } else {
            Vec::new()
        };

        // 4. RRF Fusion
        Ok(self.rrf_fusion(fts_results, vec_results))
    }

    /// RRF Fusion 구현
    fn rrf_fusion(
        &self,
        fts_results: Vec<QmdSearchResult>,
        vec_results: Vec<QmdSearchResult>
    ) -> Vec<SearchResult> {
        const K: f64 = 60.0;

        let mut scores: std::collections::HashMap<String, f64> = std::collections::HashMap::new();

        // FTS 점수
        for (i, result) in fts_results.iter().enumerate() {
            let score = 1.0 / (K + i as f64);
            *scores.entry(result.id.clone()).or_insert(0.0) += score;
        }

        // Vector 점수
        for (i, result) in vec_results.iter().enumerate() {
            let score = 1.0 / (K + i as f64);
            *scores.entry(result.id.clone()).or_insert(0.0) += score;
        }

        // 결과 변환
        scores.into_iter()
            .map(|(id, score)| SearchResult {
                id,
                content: String::new(),  // 필요시 로드
                score,
                source: SearchSource::Qmd,
            })
            .collect()
    }
}
```

---

## 테스트 계획

### 단위 테스트

```rust
// tests/muse_korean_tokenizer_test.rs

#[test]
fn test_morpheme_tokenization() {
    let tokenizer = KoreanTokenizer::new().unwrap();

    let input = "서울에서 회의를 했습니다";
    let output = tokenizer.tokenize_for_fts(input);

    // 조사 제거 확인
    assert!(output.contains("서울"));
    assert!(output.contains("회의"));
    assert!(!output.contains("에서"));  // 조사
    assert!(!output.contains("를"));    // 조사
}

#[test]
fn test_chosung_conversion() {
    let tokenizer = KoreanTokenizer::new().unwrap();

    assert_eq!(tokenizer.to_chosung("서울"), "ㅅㅜ");
    assert_eq!(tokenizer.to_chosung("대리점"), "ㄷㅇㅌ");
}

#[test]
fn test_search_reproducibility() {
    let tokenizer = KoreanTokenizer::new().unwrap();

    let q1 = tokenizer.tokenize_for_fts("서울에서 회의");
    let q2 = tokenizer.tokenize_for_fts("서울로 회의");
    let q3 = tokenizer.tokenize_for_fts("서울에서는 회의");

    // 모두 "서울 회의"로 정규화되어야 함
    assert_eq!(q1, q2);
    assert_eq!(q2, q3);
}
```

### 통합 테스트

```rust
// tests/phase_korean_search_integration_test.rs

#[tokio::test]
async fn test_dual_pipeline_search() {
    let pipeline = DualPipeline::new().unwrap();

    // 문서 추가
    pipeline.add_document("test.md", "서울에서 회의를 했습니다").unwrap();

    // 파일 생성 확인
    assert!(pipeline.original_dir.join("test.md").exists());
    assert!(pipeline.tokenized_dir.join("test.md").exists());

    // 형태소 토큰 확인
    let tokenized = std::fs::read_to_string(
        pipeline.tokenized_dir.join("test.md")
    ).unwrap();
    assert!(tokenized.contains("서울"));
    assert!(tokenized.contains("회의"));
}
```

---

## 롤백 전략

### 1단계 실패 시

- KoreanTokenizer 초기화 실패 → 영어 토크나이저(fallback) 사용
- kiwi 모델 로드 실패 → 로그 후 기본 공백 분리 사용

```rust
impl KoreanTokenizer {
    pub fn new() -> Result<Self, TokenizerError> {
        match KIWI.as_ref() {
            Ok(_) => Ok(Self),
            Err(e) => {
                eprintln!("Kiwi init failed: {:?}, using fallback", e);
                Err(e)
            }
        }
    }

    pub fn tokenize_for_fts(&self, text: &str) -> String {
        // kiwi 실패 시 공백 분리 fallback
        self.kiwi.tokenize(text)
            .unwrap_or_else(|_| text.split_whitespace().join(" ").to_string())
    }
}
```

### 2단계 실패 시

- tokenized 디렉토리 생성 실패 → original만 사용
- QMD 컬렉션 연결 실패 → 단일 컬렉션 모드로 동작

### 기존 검색과 호환

```rust
impl HybridSearch {
    pub async fn search(&mut self, query: &str) -> Result<Vec<SearchResult>, String> {
        // 한국어 검색 실패 시 기존 검색으로 fallback
        match self.search_korean(query).await {
            Ok(results) if !results.is_empty() => Ok(results),
            _ => self.search_legacy(query).await,
        }
    }
}
```

---

## 다음 단계

### 설계 검증 질문

1. **kiwi-rs 대신 OKT를 사용할까요?** (벤치마크에서 OKT가 더 좋았다는 언급 있음)
2. **초성 검색은 필수인가요?** (선택 사항으로 둘까요?)
3. **QMD 포크는 언제 고려할까요?** (1+2단계 후 성능 측정으로 결정?)

### 구현 전 확인사항

- [ ] kiwi-rs 라이선스 확인 (LGPL v3? GPL?)
- [ ] QMD 컬렉션 2개 운영 시 성능 영향 측정
- [ ] 디스크 사용량 2배 증가 수용 가능 여부

//! Korean Tokenizer for QMD Search
//!
//! 형태소 분석과 초성 변환을 제공하는 한국어 토크나이저
//!
//! Kiwi 연동 시 pure Rust fallback 사용

use serde::{Deserialize, Serialize};

/// 초성 배열
const CHOSUNG: &[char] = &[
    'ㄱ', 'ㄲ', 'ㄴ', 'ㄷ', 'ㄸ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅃ',
    'ㅅ', 'ㅆ', 'ㅇ', 'ㅈ', 'ㅉ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ'
];

/// 중성 배열 (정규화용)
const JUNGSEONG: &[char] = &[
    'ㅏ', 'ㅐ', 'ㅑ', 'ㅒ', 'ㅓ', 'ㅔ', 'ㅕ', 'ㅖ', 'ㅗ', 'ㅘ',
    'ㅙ', 'ㅚ', 'ㅛ', 'ㅜ', 'ㅝ', 'ㅞ', 'ㅟ', 'ㅠ', 'ㅡ', 'ㅢ', 'ㅣ'
];

/// 종성 배열
const JONGSEONG: &[char] = &[
    '\0', 'ㄱ', 'ㄲ', 'ㄳ', 'ㄴ', 'ㄵ', 'ㄶ', 'ㄷ', 'ㄹ', 'ㄺ',
    'ㄻ', 'ㄼ', 'ㄽ', 'ㄾ', 'ㄿ', 'ㅁ', 'ㅂ', 'ㅄ', 'ㅅ', 'ㅆ',
    'ㅇ', 'ㅈ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ'
];

/// 토크나이저 에러
#[derive(Debug, Clone)]
pub enum TokenizerError {
    InitError,
    TokenizationError,
}

impl std::fmt::Display for TokenizerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenizerError::InitError => write!(f, "Tokenizer initialization failed"),
            TokenizerError::TokenizationError => write!(f, "Tokenization failed"),
        }
    }
}

impl std::error::Error for TokenizerError {}

/// 토크나이즈 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenizedResult {
    /// 형태소 토큰 (공백 분리)
    pub morphemes: String,
    /// 원문
    pub original: String,
    /// 초성 변환
    pub chosung: String,
    /// 형태소 태그 (Kiwi 연동 시 사용)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<TagPair>>,
}

/// 형태소 태그 쌍
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagPair {
    pub text: String,
    pub tag: String,
    pub start: usize,
    pub end: usize,
}

/// 한국어 토크나이저
///
/// Kiwi를 사용할 수 있는지 확인하고, 가능하면 Kiwi를 사용합니다.
/// 그렇지 않으면 pure Rust fallback을 사용합니다.
pub struct KoreanTokenizer {
    kiwi_available: bool,
    _private: (),
}

impl KoreanTokenizer {
    /// 새 토크나이저 생성
    pub fn new() -> Result<Self, TokenizerError> {
        // Kiwi C 라이브러리 확인 (선택적)
        let kiwi_available = Self::check_kiwi_library();

        Ok(Self {
            kiwi_available,
            _private: (),
        })
    }

    /// Kiwi C 라이브러리가 사용 가능한지 확인
    fn check_kiwi_library() -> bool {
        // 동적 라이브러리 로드 시도 (선택적)
        // Kiwi가 설치된 경로 확인:
        // - Linux: /usr/local/lib/libkiwi.so
        // - macOS: /usr/local/lib/libkiwi.dylib
        // - 또는 프로젝트 내 모델 파일 경로

        // 현재는 pure Rust fallback만 사용
        false
    }

    /// 형태소 분석 (BM25용)
    ///
    /// Kiwi가 있으면 Kiwi 사용, 없으면 pure Rust fallback
    pub fn tokenize_for_fts(&self, text: &str) -> String {
        if self.kiwi_available {
            // TODO: Kiwi FFI 호출
            // self.tokenize_with_kiwi(text)
        }

        // Pure Rust fallback
        text.chars()
            .map(|c| {
                if c.is_whitespace() { ' ' }
                else if c.is_ascii_punctuation() { ' ' }
                else { c }
            })
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// 한글 자모 분해 (초성 + 중성 + 종성)
    pub fn decompose_hangul(&self, text: &str) -> Vec<String> {
        let mut result = Vec::new();

        for c in text.chars() {
            if c >= '가' && c <= '힣' {
                let base = (c as u32 - '가' as u32) as u32;
                let chosung_idx = (base / 28 / 21) as usize;
                let jungsung_idx = ((base / 28) % 21) as usize;
                let jongsung_idx = (base % 28) as usize;

                let mut decomposed = String::from(CHOSUNG[chosung_idx]);
                decomposed.push(JUNGSEONG[jungsung_idx]);
                if jongsung_idx > 0 {
                    decomposed.push(JONGSEONG[jongsung_idx]);
                }
                result.push(decomposed);
            } else {
                result.push(c.to_string());
            }
        }

        result
    }

    /// 초성 변환
    pub fn to_chosung(&self, text: &str) -> String {
        text.chars()
            .map(|c| {
                if c >= '가' && c <= '힣' {
                    let base = (c as u32 - '가' as u32) as u32;
                    let chosung_idx = (base / 28 / 21) as usize;
                    if chosung_idx < CHOSUNG.len() {
                        CHOSUNG[chosung_idx]
                    } else {
                        c
                    }
                } else {
                    c
                }
            })
            .collect()
    }

    /// 전체 토크나이즈
    pub fn tokenize(&self, text: &str) -> TokenizedResult {
        TokenizedResult {
            morphemes: self.tokenize_for_fts(text),
            original: text.to_string(),
            chosung: self.to_chosung(text),
            tags: if self.kiwi_available {
                Some(self.tokenize_with_tags(text))
            } else {
                None
            },
        }
    }

    /// 태그 기반 형태소 분석 (Kiwi 연동 시)
    #[allow(dead_code)]
    fn tokenize_with_tags(&self, text: &str) -> Vec<TagPair> {
        // TODO: Kiwi FFI 구현 시
        // 현재는 간단한 단어 분리
        let mut result = Vec::new();
        let mut pos = 0;

        for word in text.split_whitespace() {
            let start = pos;
            let end = start + word.len();

            // 간단한 태깅 (개선 필요)
            let tag = self.guess_simple_tag(word);

            result.push(TagPair {
                text: word.to_string(),
                tag,
                start,
                end,
            });

            pos = end + 1;
        }

        result
    }

    /// 간단한 태그 추정 (Kiwi 없을 때 fallback)
    fn guess_simple_tag(&self, word: &str) -> String {
        // 접미사 패턴
        if word.ends_with("다") || word.ends_with("까") || word.ends_with("나") {
            return "EP".to_string(); // 종결 어미
        }
        // 주격 조사 (subject marker): 은/는/가
        if word.ends_with("은") || word.ends_with("는") || word.ends_with("가") {
            return "JKS".to_string();
        }
        // 목적격 조사 (object marker): 을/를
        if word.ends_with("을") || word.ends_with("를") {
            return "JKO".to_string(); // 목적격 조사
        }
        // 관형격 조사 (possessive marker): 의
        if word.ends_with("의") {
            return "JKG".to_string();
        }

        // 명사 추정
        "NNP".to_string()
    }

    /// 검색 쿼리 정규화 (형태소 + 초성)
    pub fn normalize_query(&self, query: &str) -> Vec<String> {
        vec![
            self.tokenize_for_fts(query),
            self.to_chosung(query),
        ]
    }

    /// 토크나이저가 사용 가능한지 확인
    pub fn is_available() -> bool {
        true  // 항상 사용 가능 (pure Rust fallback)
    }

    /// Kiwi C 라이브러리가 사용 가능한지 확인
    pub fn is_kiwi_available() -> bool {
        Self::check_kiwi_library()
    }

    /// 한글 문자인지 확인
    pub fn is_hangul(c: char) -> bool {
        c >= '가' && c <= '힣'
    }

    /// 한글 완성형에서 자모 인덱스 추출
    pub fn extract_jamo(c: char) -> Option<(usize, usize, usize)> {
        if !Self::is_hangul(c) {
            return None;
        }

        let base = (c as u32 - '가' as u32) as u32;
        let chosung_idx = (base / 28 / 21) as usize;
        let jungsung_idx = ((base / 28) % 21) as usize;
        let jongsung_idx = (base % 28) as usize;

        Some((chosung_idx, jungsung_idx, jongsung_idx))
    }

    /// Kiwi 모델 경로 반환 (FFI 구현 시 참고)
    pub fn kiwi_model_path() -> &'static str {
        #[cfg(unix)]
        const MODEL_PATH: &str = "/usr/local/share/kiwi/models";
        #[cfg(windows)]
        const MODEL_PATH: &str = "C:\\Program Files\\Kiwi\\models";
        #[cfg(not(any(unix, windows)))]
        const MODEL_PATH: &str = ".";

        MODEL_PATH
    }
}

impl Default for KoreanTokenizer {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| Self {
            kiwi_available: false,
            _private: (),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chosung_conversion() {
        let tokenizer = KoreanTokenizer::new().unwrap();
        assert_eq!(tokenizer.to_chosung("서울"), "ㅅㅇ");
        assert_eq!(tokenizer.to_chosung("대리점"), "ㄷㄹㅈ");
        assert_eq!(tokenizer.to_chosung("회의"), "ㅎㅇ");
    }

    #[test]
    fn test_hangul_range() {
        let t = KoreanTokenizer::new().unwrap();
        assert_eq!(t.to_chosung("가"), "ㄱ");
        assert_eq!(t.to_chosung("힣"), "ㅎ");
    }

    #[test]
    fn test_mixed_text_chosung() {
        let t = KoreanTokenizer::new().unwrap();
        assert_eq!(t.to_chosung("서울ABC123"), "ㅅㅇABC123");
    }

    #[test]
    fn test_decompose_hangul() {
        let t = KoreanTokenizer::new().unwrap();
        let decomposed = t.decompose_hangul("서울");
        assert!(decomposed.iter().any(|s| s.contains('ㅅ')));
        assert!(decomposed.iter().any(|s| s.contains('ㅓ')));
    }

    #[test]
    fn test_extract_jamo() {
        assert_eq!(KoreanTokenizer::extract_jamo('가'), Some((0, 0, 0)));
        assert_eq!(KoreanTokenizer::extract_jamo('서'), Some((9, 4, 0)));
    }

    #[test]
    fn test_is_hangul() {
        assert!(KoreanTokenizer::is_hangul('가'));
        assert!(KoreanTokenizer::is_hangul('힣'));
        assert!(!KoreanTokenizer::is_hangul('A'));
    }

    #[test]
    fn test_tokenize_for_fts() {
        let t = KoreanTokenizer::new().unwrap();
        let input = "서울에서 회의를 했습니다";
        let output = t.tokenize_for_fts(input);
        assert!(output.contains("서울"));
        assert!(output.contains("회의"));
    }

    #[test]
    fn test_tokenize_result() {
        let t = KoreanTokenizer::new().unwrap();
        let result = t.tokenize("서울 회의");
        assert_eq!(result.original, "서울 회의");
        assert_eq!(result.chosung, "ㅅㅇ ㅎㅇ");
        assert!(result.morphemes.contains("서울"));
        assert!(result.morphemes.contains("회의"));
        // tags는 Kiwi 없으면 None
        assert!(result.tags.is_none());
    }

    #[test]
    fn test_normalize_query() {
        let t = KoreanTokenizer::new().unwrap();
        let queries = t.normalize_query("서울 회의");
        assert_eq!(queries.len(), 2);
        assert!(queries[0].contains("서울"));
        assert_eq!(queries[1], "ㅅㅇ ㅎㅇ");
    }

    #[test]
    fn test_simple_tag_guessing() {
        let t = KoreanTokenizer::new().unwrap();
        assert_eq!(t.guess_simple_tag("합니다"), "EP");
        assert_eq!(t.guess_simple_tag("서울은"), "JKS");
        assert_eq!(t.guess_simple_tag("도서를"), "JKO");
        assert_eq!(t.guess_simple_tag("의"), "JKG");
        assert_eq!(t.guess_simple_tag("형태소"), "NNP");
    }

    #[test]
    fn test_is_kiwi_available() {
        // 현재는 pure Rust fallback만 사용
        assert!(!KoreanTokenizer::is_kiwi_available());
    }

    // Edge case tests

    #[test]
    fn test_empty_string() {
        let t = KoreanTokenizer::new().unwrap();
        assert_eq!(t.to_chosung(""), "");
        assert_eq!(t.tokenize_for_fts(""), "");
        let result = t.tokenize("");
        assert_eq!(result.original, "");
        assert_eq!(result.morphemes, "");
        assert_eq!(result.chosung, "");
    }

    #[test]
    fn test_only_whitespace() {
        let t = KoreanTokenizer::new().unwrap();
        assert_eq!(t.tokenize_for_fts("   \n\t"), "");
        assert_eq!(t.to_chosung("   \n\t"), "   \n\t");
    }

    #[test]
    fn test_only_punctuation() {
        let t = KoreanTokenizer::new().unwrap();
        assert_eq!(t.tokenize_for_fts("!@#$%"), "");
    }

    #[test]
    fn test_double_consonant_chosung() {
        let t = KoreanTokenizer::new().unwrap();
        // 쌍자음 초성: ㄲ, ㄸ, ㅃ, ㅆ, ㅉ
        assert_eq!(t.to_chosung("까치"), "ㄲㅊ");
        assert_eq!(t.to_chosung("빨리"), "ㅃㄹ");
        assert_eq!(t.to_chosung("싸다"), "ㅆㄷ");
        assert_eq!(t.to_chosung("짜다"), "ㅉㄷ");
    }

    #[test]
    fn test_complex_jamo() {
        let t = KoreanTokenizer::new().unwrap();
        // 받침 있는 글자
        let decomposed = t.decompose_hangul("한글");
        assert_eq!(decomposed.len(), 2);
        // 한 = ㅎ + ㅏ + ㄴ
        assert!(decomposed[0].contains('ㅎ'));
        assert!(decomposed[0].contains('ㅏ'));
        assert!(decomposed[0].contains('ㄴ'));
        // 글 = ㄱ + ㅡ + ㄹ
        assert!(decomposed[1].contains('ㄱ'));
        assert!(decomposed[1].contains('ㅡ'));
        assert!(decomposed[1].contains('ㄹ'));
    }

    #[test]
    fn test_vowel_only() {
        let t = KoreanTokenizer::new().unwrap();
        // 모음만 있는 경우 (초성 없음은 한글 완성형에 없음)
        // ㅏ, ㅑ, ㅓ 등은 자음 없이 독립 문자로 사용 가능
        assert_eq!(t.to_chosung("ㅏㅑㅓㅔ"), "ㅏㅑㅓㅔ"); // 변환 없음
    }

    #[test]
    fn test_numbers_and_english() {
        let t = KoreanTokenizer::new().unwrap();
        assert_eq!(t.to_chosung("ABC123"), "ABC123");
        assert_eq!(t.tokenize_for_fts("ABC123 서울"), "ABC123 서울");
    }

    #[test]
    fn test_korean_english_mixed() {
        let t = KoreanTokenizer::new().unwrap();
        let result = t.tokenize("서울 Seoul 도쿄 Tokyo");
        assert_eq!(result.original, "서울 Seoul 도쿄 Tokyo");
        assert!(result.morphemes.contains("서울"));
        assert!(result.morphemes.contains("Seoul"));
        assert!(result.morphemes.contains("도쿄"));
        assert!(result.morphemes.contains("Tokyo"));
    }

    #[test]
    fn test_tokenized_result_serialization() {
        let t = KoreanTokenizer::new().unwrap();
        let result = t.tokenize("서울 회의");
        let json = serde_json::to_string(&result);
        assert!(json.is_ok());

        let deserialized: Result<TokenizedResult, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
        let parsed = deserialized.unwrap();
        assert_eq!(parsed.original, "서울 회의");
        assert_eq!(parsed.chosung, "ㅅㅇ ㅎㅇ");
    }

    #[test]
    fn test_tokenizer_default() {
        let t = KoreanTokenizer::default();
        assert_eq!(t.to_chosung("테스트"), "ㅌㅅㅌ"); // 테=ㅌ, 스=ㅅ, 트=ㅌ
    }

    #[test]
    fn test_all_chosung_chars() {
        let t = KoreanTokenizer::new().unwrap();
        // 모든 초성 확인
        let all_chosung = "ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ";
        // 각 초성으로 시작하는 글자
        let test_words = ["가", "까", "나", "다", "따", "라", "마", "바", "빠", "사",
                         "싸", "아", "자", "짜", "차", "카", "타", "파", "하"];
        let result = t.to_chosung(&test_words.join(""));
        assert_eq!(result, all_chosung);
    }

    #[test]
    fn test_query_with_special_chars() {
        let t = KoreanTokenizer::new().unwrap();
        let queries = t.normalize_query("서울!@# 회의...");
        assert_eq!(queries.len(), 2);
        assert!(queries[0].contains("서울"));
        assert!(queries[0].contains("회의"));
        // chosung conversion keeps special chars
        assert_eq!(queries[1], "ㅅㅇ!@# ㅎㅇ...");
    }
}

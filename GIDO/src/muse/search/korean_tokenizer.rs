//! Korean Tokenizer for QMD Search
//!
//! 형태소 분석과 초성 변환을 제공하는 한국어 토크나이저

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
}

/// 한국어 토크나이저
///
/// Lindera가 사용 가능하면 형태소 분석을, 아니면 단순 공백 분리를 사용합니다.
pub struct KoreanTokenizer {
    _private: (),
}

impl KoreanTokenizer {
    /// 새 토크나이저 생성
    pub fn new() -> Result<Self, TokenizerError> {
        // Lindera 초기화 시도 (비동기로 지연 초기화)
        Ok(Self { _private: () })
    }

    /// 형태소 분석 (BM25용)
    ///
    /// 간단한 전처리:
    /// - 불필요한 공백 제거
    /// - 특수문자 정규화
    /// - 추후 Lindera 통합 예정
    pub fn tokenize_for_fts(&self, text: &str) -> String {
        // 기본 전처리: 공백 정규화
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
        }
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
        true  // 항상 사용 가능 (순수 Rust 구현)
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
}

impl Default for KoreanTokenizer {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| Self { _private: () })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chosung_conversion() {
        let tokenizer = KoreanTokenizer::new().unwrap();
        // 서=ㅅ, 울=ㅇ → ㅅㅇ
        assert_eq!(tokenizer.to_chosung("서울"), "ㅅㅇ");
        // 대=ㄷ, 리=ㄹ, 점=ㅈ → ㄷㄹㅈ
        assert_eq!(tokenizer.to_chosung("대리점"), "ㄷㄹㅈ");
        // 회=ㅎ, 의=ㅇ → ㅎㅇ
        assert_eq!(tokenizer.to_chosung("회의"), "ㅎㅇ");
    }

    #[test]
    fn test_hangul_range() {
        let t = KoreanTokenizer::new().unwrap();
        // 가의 초성은 ㄱ
        assert_eq!(t.to_chosung("가"), "ㄱ");
        // 힣의 초성은 ㅎ
        assert_eq!(t.to_chosung("힣"), "ㅎ");
    }

    #[test]
    fn test_mixed_text_chosung() {
        let t = KoreanTokenizer::new().unwrap();
        // 한글 + 영어 + 숫자
        assert_eq!(t.to_chosung("서울ABC123"), "ㅅㅇABC123");
    }

    #[test]
    fn test_decompose_hangul() {
        let t = KoreanTokenizer::new().unwrap();
        let decomposed = t.decompose_hangul("서울");
        // 서 = ㅅ + ㅓ, 울 = ㅜ + ㄹ
        assert!(decomposed.iter().any(|s| s.contains('ㅅ')));
        assert!(decomposed.iter().any(|s| s.contains('ㅓ')));
        assert!(decomposed.iter().any(|s| s.contains('ㅜ')));
        assert!(decomposed.iter().any(|s| s.contains('ㄹ')));
    }

    #[test]
    fn test_extract_jamo() {
        assert_eq!(KoreanTokenizer::extract_jamo('가'), Some((0, 0, 0))); // ㄱ + ㅏ + (종성없음)
        assert_eq!(KoreanTokenizer::extract_jamo('서'), Some((9, 4, 0))); // ㅅ + ㅓ + (종성없음)
    }

    #[test]
    fn test_is_hangul() {
        assert!(KoreanTokenizer::is_hangul('가'));
        assert!(KoreanTokenizer::is_hangul('힣'));
        assert!(!KoreanTokenizer::is_hangul('A'));
        assert!(!KoreanTokenizer::is_hangul(' '));
    }

    #[test]
    fn test_tokenize_for_fts() {
        let t = KoreanTokenizer::new().unwrap();
        let input = "서울에서 회의를 했습니다";
        let output = t.tokenize_for_fts(input);

        // 공백 정규화 확인
        assert!(output.contains("서울"));
        assert!(output.contains("회의"));
        assert!(output.contains("했습니다"));
    }

    #[test]
    fn test_tokenize_result() {
        let t = KoreanTokenizer::new().unwrap();
        let result = t.tokenize("서울에서 회의");

        assert_eq!(result.original, "서울에서 회의");
        // 서=ㅅ, 울=ㅇ, 에=ㅇ, 서=ㅅ, 회=ㅎ, 의=ㅇ
        assert_eq!(result.chosung, "ㅅㅇㅇㅅ ㅎㅇ");
        assert!(result.morphemes.contains("서울"));
        assert!(result.morphemes.contains("회의"));
    }

    #[test]
    fn test_normalize_query() {
        let t = KoreanTokenizer::new().unwrap();
        let queries = t.normalize_query("서울 회의");

        assert_eq!(queries.len(), 2);
        assert!(queries[0].contains("서울"));
        assert_eq!(queries[1], "ㅅㅇ ㅎㅇ");
    }
}

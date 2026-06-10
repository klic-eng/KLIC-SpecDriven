//! Security Filter
//!
//! PII 및 시크릿 필터링 (한국 AI 기본법 준수)

use regex::Regex;

/// PII 패턴
#[derive(Debug, Clone)]
pub enum PiiPattern {
    Email,
    PhoneNumber,
    APIKey,
    IPAddress,
    CreditCard,
    SSN,
    SecretToken,
}

impl PiiPattern {
    /// 정규식 패턴 반환
    fn regex(&self) -> &str {
        match self {
            PiiPattern::Email => r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}",
            PiiPattern::PhoneNumber => r"\d{2,4}-\d{3,4}-\d{4}",
            PiiPattern::APIKey => r"(sk-|api_key|apikey|token)\s*[:=]\s*[a-zA-Z0-9_\-]{10,}",
            PiiPattern::IPAddress => r"\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}",
            PiiPattern::CreditCard => r"\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}",
            PiiPattern::SSN => r"\d{3}-\d{2}-\d{4}",
            PiiPattern::SecretToken => r"(password|secret|token)\s*[:=]\s*\S+",
        }
    }
}

fn compile_security_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

/// 보안 필터
pub struct SecurityFilter {
    patterns: Vec<(PiiPattern, Regex)>,
}

impl SecurityFilter {
    /// 새 필터 생성
    pub fn new() -> Self {
        let patterns = [
            PiiPattern::Email,
            PiiPattern::PhoneNumber,
            PiiPattern::APIKey,
            PiiPattern::IPAddress,
            PiiPattern::CreditCard,
            PiiPattern::SSN,
            PiiPattern::SecretToken,
        ]
        .into_iter()
        .filter_map(|pattern| {
            compile_security_regex(pattern.regex())
                .ok()
                .map(|regex| (pattern, regex))
        })
        .collect();

        Self { patterns }
    }

    /// PII 포함 여부 확인
    pub fn contains_pii(&self, text: &str) -> bool {
        for (_, regex) in &self.patterns {
            if regex.is_match(text) {
                return true;
            }
        }
        false
    }

    /// PII 레덕팅
    pub fn redact_pii(&self, text: &str) -> String {
        let mut result = text.to_string();

        for (_pattern_type, regex) in &self.patterns {
            result = regex.replace_all(&result, "[REDACTED]").to_string();
        }

        result
    }

    /// 내보내기 안전 여부 확인
    pub fn is_safe_to_export(&self, content: &str) -> bool {
        !self.contains_pii(content)
    }

    /// 본능에서 PII 제거
    pub fn sanitize_instinct(&self, instinct: &mut crate::muse::instincts::Instinct) -> bool {
        let original_action = instinct.action.clone();

        // 액션에서 PII 제거
        instinct.action = self.redact_pii(&instinct.action);
        instinct.evidence = self.redact_pii(&instinct.evidence);

        // 변경 사항 있음
        instinct.action != original_action || !instinct.evidence.is_empty()
    }
}

impl Default for SecurityFilter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pii_patterns_compile() {
        let patterns = [
            PiiPattern::Email,
            PiiPattern::PhoneNumber,
            PiiPattern::APIKey,
            PiiPattern::IPAddress,
            PiiPattern::CreditCard,
            PiiPattern::SSN,
            PiiPattern::SecretToken,
        ];

        for pattern in patterns {
            assert!(compile_security_regex(pattern.regex()).is_ok());
        }
    }

    #[test]
    fn compile_security_regex_reports_invalid_patterns() {
        let err = compile_security_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[test]
    fn test_multiple_pii_types() {
        let filter = SecurityFilter::new();

        let text = "Email: test@example.com, Phone: 010-1234-5678";
        let redacted = filter.redact_pii(text);

        assert!(!redacted.contains("test@example.com"));
        assert!(!redacted.contains("010-1234-5678"));
        assert!(redacted.contains("[REDACTED]"));
    }
}

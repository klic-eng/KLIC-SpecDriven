use regex::Regex;

pub fn extract_metric(log: &str, pattern: &str) -> Result<f64, String> {
    let re = Regex::new(pattern)
        .map_err(|e| format!("메트릭 추출 패턴 오류: {e}"))?;

    let captures = re.captures(log)
        .ok_or_else(|| "run.log에서 메트릭을 찾을 수 없음".to_string())?;

    let value_str = captures.get(1)
        .ok_or_else(|| "메트릭 값 캡처 그룹 없음".to_string())?
        .as_str();

    value_str.parse::<f64>()
        .map_err(|e| format!("메트릭 값 파싱 실패: {e}"))
}

pub fn check_crash(log: &str, crash_pattern: &str) -> bool {
    match Regex::new(crash_pattern) {
        Ok(re) => re.is_match(log),
        Err(_) => false,
    }
}

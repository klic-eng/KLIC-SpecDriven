use serde::Deserialize;
use std::path::Path;
use wait_timeout::ChildExt;

#[derive(Debug, Deserialize)]
pub struct MetricConfig {
    pub metric: MetricDef,
    pub weights: Option<SpecWeights>,
    pub commands: Option<CommandsDef>,
    pub timeout: Option<TimeoutDef>,
    #[serde(default)]
    pub guards: Vec<GuardDef>,
    /// Dual-Score: 측정 도구 자체의 품질 메트릭 (GOAL.md 패턴).
    /// instrument_score < threshold이면 도구를 먼저 고치고, outcome(주 메트릭)은 나중에.
    /// 기존 metric_definition.toml에 [instrument] 섹션이 없으면 None.
    #[serde(default)]
    pub instrument: Option<InstrumentDef>,
}

/// Dual-Score 패턴의 "도구 품질" 메트릭.
/// 에이전트가 자기 측정 도구를 개선할 때, 메트릭 게이밍을 방지한다.
/// Reference: github.com/jmilinovich/goal-md (Split metric mutability)
#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct InstrumentDef {
    /// 도구 품질 메트릭 이름 (예: "test_reliability", "linter_precision")
    pub name: String,
    /// 도구 품질 측정 커맨드
    pub command: String,
    /// 도구 점수 추출 정규식 패턴
    pub extract_pattern: String,
    /// 이 값 이상이면 outcome(주 메트릭) 개선으로 전환.
    /// 미만이면 도구를 먼저 고침. 0.0 이상이어야 함.
    pub threshold: f64,
    /// 커맨드 타임아웃 (초). 기본 30초.
    #[serde(default = "default_instrument_timeout")]
    pub timeout_seconds: u64,
}

fn default_instrument_timeout() -> u64 {
    30
}

/// 보조 메트릭 퇴행 방지 (Guard Metric).
/// 주 메트릭이 KEEP이어도 guard 위반 시 DISCARD로 강등.
#[derive(Debug, Deserialize, Clone)]
pub struct GuardDef {
    pub name: String,
    pub command: String,
    pub extract_pattern: String,
    /// 이 값 미만이면 위반
    pub minimum: Option<f64>,
    /// 이 값 초과하면 위반
    pub maximum: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct MetricDef {
    pub name: String,
    pub direction: String,
    #[serde(default)]
    pub extract_pattern: Option<String>,
    #[serde(default)]
    pub keep_threshold: f64,
    #[serde(default)]
    pub crash_pattern: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SpecWeights {
    pub trust_plus: f64,
    pub ears_compliance: f64,
    pub completeness: f64,
    pub constitution: f64,
}

#[derive(Debug, Deserialize)]
pub struct CommandsDef {
    pub metric: Option<String>,
    pub trust_plus: Option<String>,
    pub ears: Option<String>,
    pub gap: Option<String>,
    pub constitution: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TimeoutDef {
    pub experiment_seconds: u64,
}

impl MetricConfig {
    pub fn load(path: &Path) -> Result<Self, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("metric_definition.toml 읽기 실패: {e}"))?;
        toml::from_str(&content)
            .map_err(|e| format!("metric_definition.toml 파싱 실패: {e}"))
    }

    /// Dual-Score 모드인지 확인
    pub fn is_dual_score(&self) -> bool {
        self.instrument.is_some()
    }

    /// Dual-Score: 도구 점수를 측정하고 threshold와 비교.
    /// true = 도구가 충분히 신뢰할 수 있음 → outcome 개선으로 진행
    /// false = 도구를 먼저 고쳐야 함
    pub fn instrument_ready(&self, working_dir: &Path) -> Result<(bool, f64), String> {
        let inst = match &self.instrument {
            Some(i) => i,
            None => return Ok((true, 1.0)), // 단일 메트릭이면 항상 ready
        };

        if inst.threshold < 0.0 {
            return Err(format!(
                "instrument threshold는 0.0 이상이어야 함 (현재: {})",
                inst.threshold
            ));
        }

        // stdout/stderr를 별도 스레드에서 먼저 읽어 파이프 버퍼 데드락 방지.
        // 패턴: spawn → 스레드에서 읽기 → wait_timeout → 결과 합치기
        let mut child = std::process::Command::new("bash")
            .args(["-c", &inst.command])
            .current_dir(working_dir)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("instrument 커맨드 실행 실패: {e}"))?;

        // stdout/stderr를 소비 스레드로 옮겨 파이프 풀 방지
        let stdout_pipe = child.stdout.take();
        let stderr_pipe = child.stderr.take();
        let stdout_handle = std::thread::spawn(move || {
            let mut buf = String::new();
            if let Some(mut pipe) = stdout_pipe {
                std::io::Read::read_to_string(&mut pipe, &mut buf).ok();
            }
            buf
        });
        let stderr_handle = std::thread::spawn(move || {
            let mut buf = String::new();
            if let Some(mut pipe) = stderr_pipe {
                std::io::Read::read_to_string(&mut pipe, &mut buf).ok();
            }
            buf
        });

        let timeout = std::time::Duration::from_secs(inst.timeout_seconds);
        let exit_status: Option<std::process::ExitStatus> = child
            .wait_timeout(timeout)
            .map_err(|e| format!("instrument 커맨드 대기 실패: {e}"))?;

        match exit_status {
            None => {
                let _ = child.kill();
                let _ = child.wait(); // 좀비 프로세스 방지
                return Err(format!(
                    "instrument 커맨드 타임아웃 ({}초 초과): {}",
                    inst.timeout_seconds, inst.command
                ));
            }
            Some(s) if !s.success() => {
                return Err(format!(
                    "instrument 커맨드 비정상 종료 (exit {}): {}",
                    s.code().unwrap_or(-1),
                    inst.command
                ));
            }
            _ => {}
        }

        let stdout_buf = stdout_handle.join().unwrap_or_default();
        let stderr_buf = stderr_handle.join().unwrap_or_default();
        let combined = format!("{stdout_buf}\n{stderr_buf}");

        let re = regex::Regex::new(&inst.extract_pattern)
            .map_err(|e| format!("instrument extract_pattern 정규식 오류: {e}"))?;

        let score = re
            .captures(&combined)
            .and_then(|c| c.get(1))
            .and_then(|m| m.as_str().parse::<f64>().ok())
            .ok_or_else(|| format!(
                "instrument 점수 추출 실패: 패턴 '{}' 이 출력에서 매치되지 않음",
                inst.extract_pattern
            ))?;

        Ok((score >= inst.threshold, score))
    }
}

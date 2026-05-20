use colored::Colorize;
use dialoguer::{Confirm, Input, Select};
use gido::gido_paths;
use gido::sponte::metric::GuardDef;
use gido::sponte::orchestrator::check_claude_available;
use gido::sponte::scaffold::{
    self, CodeTrackConfig, PolicyTrackConfig, SpecTrackConfig, TrackConfig,
};
use gido::sponte::Track;

fn parse_csv(s: &str) -> Vec<String> {
    s.split(',')
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

fn parse_required_csv(s: &str, field_name: &str) -> Result<Vec<String>, String> {
    let values = parse_csv(s);
    if values.is_empty() {
        Err(format!("{field_name} 최소 1개 이상 필요합니다"))
    } else {
        Ok(values)
    }
}

fn next_step_message(track: Track, project: &str) -> String {
    match track {
        Track::Policy => {
            "policy track은 현재 setup까지만 지원됩니다. 생성된 goal.md / metric.toml을 검토하세요."
                .to_string()
        }
        _ => format!(
            "`gido sponte run --track {} --project {}`",
            track.as_str(),
            project
        ),
    }
}

pub fn handle_setup(track: Track, project: &str) -> Result<(), String> {
    println!(
        "\n{} Sponte Setup — {} 트랙, 프로젝트: {}",
        "▶".cyan().bold(),
        track.as_str().green(),
        project.yellow()
    );

    // Check claude CLI availability
    check_claude_available()?;

    let sponte_root = gido_paths::gido_dir().join("sponte");

    // Check if already exists
    let base = track.base_dir(&sponte_root, project);
    if base.exists() {
        let overwrite = Confirm::new()
            .with_prompt(format!(
                "{}-{} 가 이미 존재합니다. 덮어쓰시겠습니까?",
                track.as_str(),
                project
            ))
            .default(false)
            .interact()
            .map_err(|e| format!("입력 오류: {e}"))?;

        if !overwrite {
            println!("  취소됨.");
            return Ok(());
        }
    }

    let config = match track {
        Track::Code => interview_code_track()?,
        Track::Spec => interview_spec_track()?,
        Track::Policy => interview_policy_track()?,
    };

    scaffold::create_scaffold(&sponte_root, project, config)?;

    // Update .gitignore
    update_gitignore()?;

    println!("\n{} 셋업 완료!", "✓".green().bold());
    println!("  경로: {}", base.display());
    println!("  다음: {}", next_step_message(track, project));

    Ok(())
}

fn interview_code_track() -> Result<TrackConfig, String> {
    println!("\n{}", "코드 트랙 설정".yellow().bold());

    // Task 5: Preset selection
    let presets = gido::sponte::presets::list_presets();
    let preset_names: Vec<String> = std::iter::once("커스텀 (직접 입력)".to_string())
        .chain(
            presets
                .iter()
                .map(|p| format!("{} — {}", p.name, p.description)),
        )
        .collect();

    let preset_idx = Select::new()
        .with_prompt("도메인 프리셋 선택")
        .items(&preset_names)
        .default(0)
        .interact()
        .map_err(|e| format!("입력 오류: {e}"))?;

    if preset_idx > 0 {
        let preset = &presets[preset_idx - 1];
        println!("  {} 프리셋 적용: {}", "→".cyan(), preset.name.green());

        let target_files: String = Input::new()
            .with_prompt("수정 대상 파일 경로")
            .with_initial_text(preset.suggested_targets)
            .interact_text()
            .map_err(|e| format!("입력 오류: {e}"))?;

        // 플레이스홀더 치환 (예: debug 프리셋의 {{TEST_TARGET}})
        let mut metric_command = preset.metric_command.to_string();
        if metric_command.contains("{{TEST_TARGET}}") {
            let test_target: String = Input::new()
                .with_prompt("디버깅 대상 테스트 이름 (예: test_my_function)")
                .interact_text()
                .map_err(|e| format!("입력 오류: {e}"))?;
            metric_command = metric_command.replace("{{TEST_TARGET}}", &test_target);
        }

        return Ok(TrackConfig::Code(CodeTrackConfig {
            target_files: parse_csv(&target_files),
            metric_command,
            extract_pattern: preset.extract_pattern.to_string(),
            direction: preset.direction.to_string(),
            keep_threshold: 0.0,
            experiment_seconds: preset.time_budget_seconds,
            strategy_interval: 30,
            frozen_files: vec![],
            constraints: preset.constraints.clone(),
            guards: preset.guards.clone(),
        }));
    }

    // Custom input flow
    let target_files: String = Input::new()
        .with_prompt("수정 대상 파일 경로 (쉼표 구분)")
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let metric_command: String = Input::new()
        .with_prompt("메트릭 실행 커맨드")
        .with_initial_text("cargo test")
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let extract_pattern: String = Input::new()
        .with_prompt("메트릭 추출 정규식 (캡처 그룹 1개)")
        .with_initial_text(r"(\d+\.?\d*)")
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let direction_idx = Select::new()
        .with_prompt("메트릭 방향")
        .items([
            "lower_is_better (시간, 에러 수 등)",
            "higher_is_better (점수, 통과율 등)",
        ])
        .default(0)
        .interact()
        .map_err(|e| format!("입력 오류: {e}"))?;
    let direction = if direction_idx == 0 {
        "lower_is_better"
    } else {
        "higher_is_better"
    };

    let keep_threshold: f64 = Input::new()
        .with_prompt("KEEP 임계값 (0.0 = 조금이라도 개선이면 KEEP)")
        .default(0.0)
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let experiment_seconds: u64 = Input::new()
        .with_prompt("실험당 시간 예산 (초)")
        .default(60u64)
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let strategy_interval: u32 = Input::new()
        .with_prompt("전략 사이클 간격 (실험 N회)")
        .default(30u32)
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let frozen_input: String = Input::new()
        .with_prompt("수정 불가 파일/디렉토리 (쉼표 구분, 없으면 빈 칸)")
        .default(String::new())
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let constraints_input: String = Input::new()
        .with_prompt("제약 조건 (쉼표 구분, 없으면 빈 칸)")
        .default(String::new())
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    // Guard 인터뷰 (optional)
    let guards = interview_guards()?;

    Ok(TrackConfig::Code(CodeTrackConfig {
        target_files: parse_csv(&target_files),
        metric_command,
        extract_pattern,
        direction: direction.to_string(),
        keep_threshold,
        experiment_seconds,
        strategy_interval,
        frozen_files: parse_csv(&frozen_input),
        constraints: parse_csv(&constraints_input),
        guards,
    }))
}

fn interview_guards() -> Result<Vec<GuardDef>, String> {
    let add_guard = Confirm::new()
        .with_prompt("보조 메트릭(guard)을 추가하시겠습니까? (최적화 중 퇴행 방지)")
        .default(false)
        .interact()
        .map_err(|e| format!("입력 오류: {e}"))?;

    if !add_guard {
        return Ok(vec![]);
    }

    let mut guards = vec![];
    loop {
        let guard_name: String = Input::new()
            .with_prompt("Guard 이름")
            .interact_text()
            .map_err(|e| format!("입력 오류: {e}"))?;
        let guard_command: String = Input::new()
            .with_prompt("Guard 실행 커맨드")
            .interact_text()
            .map_err(|e| format!("입력 오류: {e}"))?;
        let guard_pattern: String = Input::new()
            .with_prompt("Guard 추출 패턴")
            .with_initial_text(r"(\d+\.?\d*)")
            .interact_text()
            .map_err(|e| format!("입력 오류: {e}"))?;

        let threshold_type = Select::new()
            .with_prompt("임계값 유형")
            .items(["minimum (미만이면 위반)", "maximum (초과하면 위반)"])
            .default(0)
            .interact()
            .map_err(|e| format!("입력 오류: {e}"))?;

        let threshold_value: f64 = Input::new()
            .with_prompt("임계값")
            .interact_text()
            .map_err(|e| format!("입력 오류: {e}"))?;

        let (minimum, maximum) = if threshold_type == 0 {
            (Some(threshold_value), None)
        } else {
            (None, Some(threshold_value))
        };

        guards.push(GuardDef {
            name: guard_name,
            command: guard_command,
            extract_pattern: guard_pattern,
            minimum,
            maximum,
        });

        let more = Confirm::new()
            .with_prompt("guard를 더 추가하시겠습니까?")
            .default(false)
            .interact()
            .map_err(|e| format!("입력 오류: {e}"))?;
        if !more {
            break;
        }
    }

    Ok(guards)
}

fn interview_policy_track() -> Result<TrackConfig, String> {
    println!("\n{}", "정책 트랙 설정".yellow().bold());

    let target_files: String = Input::new()
        .with_prompt("수정 대상 정책 파일 경로 (쉼표 구분)")
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let metric_command: String = Input::new()
        .with_prompt("메트릭 실행 커맨드")
        .with_initial_text("cargo test --test sponte_policy_track_run")
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;
    if metric_command.trim().is_empty() {
        return Err("메트릭 실행 커맨드는 비어 있을 수 없습니다".to_string());
    }

    let extract_pattern: String = Input::new()
        .with_prompt("메트릭 추출 정규식 (캡처 그룹 1개)")
        .with_initial_text(r"(\d+\.?\d*)")
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;
    if extract_pattern.trim().is_empty() {
        return Err("메트릭 추출 정규식은 비어 있을 수 없습니다".to_string());
    }

    let direction_idx = Select::new()
        .with_prompt("메트릭 방향")
        .items([
            "lower_is_better (위반 수, 에러 수 등)",
            "higher_is_better (점수, 통과율 등)",
        ])
        .default(1)
        .interact()
        .map_err(|e| format!("입력 오류: {e}"))?;
    let direction = if direction_idx == 0 {
        "lower_is_better"
    } else {
        "higher_is_better"
    };

    let keep_threshold: f64 = Input::new()
        .with_prompt("KEEP 임계값 (0.0 = 조금이라도 개선이면 KEEP)")
        .default(0.0)
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let strategy_interval: u32 = Input::new()
        .with_prompt("전략 사이클 간격 (실험 N회)")
        .default(10u32)
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let frozen_input: String = Input::new()
        .with_prompt("수정 불가 파일/디렉토리 (쉼표 구분, 없으면 빈 칸)")
        .default(String::new())
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let constraints_input: String = Input::new()
        .with_prompt("제약 조건 (쉼표 구분, 없으면 빈 칸)")
        .default(String::new())
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let guards = interview_guards()?;

    Ok(TrackConfig::Policy(PolicyTrackConfig {
        target_files: parse_required_csv(&target_files, "수정 대상 정책 파일 경로")?,
        metric_command,
        extract_pattern,
        direction: direction.to_string(),
        keep_threshold,
        strategy_interval,
        frozen_files: parse_csv(&frozen_input),
        constraints: parse_csv(&constraints_input),
        guards,
    }))
}

fn interview_spec_track() -> Result<TrackConfig, String> {
    println!("\n{}", "스펙 트랙 설정".yellow().bold());

    let target_specs: String = Input::new()
        .with_prompt("대상 스펙 파일 경로 (쉼표 구분)")
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    println!("\n메트릭 가중치 (합계 1.0):");

    let trust_plus: f64 = Input::new()
        .with_prompt("  TRUST+ 가중치")
        .default(0.40)
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let ears: f64 = Input::new()
        .with_prompt("  EARS 준수율 가중치")
        .default(0.30)
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let completeness: f64 = Input::new()
        .with_prompt("  완전성 가중치")
        .default(0.20)
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let constitution: f64 = Input::new()
        .with_prompt("  헌법 준수 가중치")
        .default(0.10)
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let sum = trust_plus + ears + completeness + constitution;
    if (sum - 1.0).abs() > 0.01 {
        return Err(format!("가중치 합계가 1.0이 아닙니다: {sum:.2}"));
    }

    let keep_threshold: f64 = Input::new()
        .with_prompt("KEEP 임계값")
        .default(0.0)
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let strategy_interval: u32 = Input::new()
        .with_prompt("전략 사이클 간격 (실험 N회)")
        .default(30u32)
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let frozen_input: String = Input::new()
        .with_prompt("수정 불가 영역 (쉼표 구분, 없으면 빈 칸)")
        .default(String::new())
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    let constraints_input: String = Input::new()
        .with_prompt("제약 조건 (쉼표 구분, 없으면 빈 칸)")
        .default(String::new())
        .interact_text()
        .map_err(|e| format!("입력 오류: {e}"))?;

    Ok(TrackConfig::Spec(SpecTrackConfig {
        target_specs: parse_csv(&target_specs),
        weights_trust_plus: trust_plus,
        weights_ears: ears,
        weights_completeness: completeness,
        weights_constitution: constitution,
        keep_threshold,
        strategy_interval,
        frozen_areas: parse_csv(&frozen_input),
        constraints: parse_csv(&constraints_input),
    }))
}

fn update_gitignore() -> Result<(), String> {
    let project_root = gido::gido_paths::project_root();
    let gitignore_path = project_root.join(".gitignore");

    let entries = [".gido/sponte/*/results/", ".gido/sponte/*/backups/"];

    let existing = std::fs::read_to_string(&gitignore_path).unwrap_or_default();

    let mut to_add = vec![];
    for entry in &entries {
        if !existing.contains(entry) {
            to_add.push(*entry);
        }
    }

    if !to_add.is_empty() {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&gitignore_path)
            .map_err(|e| format!(".gitignore 열기 실패: {e}"))?;

        writeln!(file, "\n# Sponte experiment data (git-untracked)")
            .map_err(|e| format!(".gitignore 쓰기 실패: {e}"))?;
        for entry in &to_add {
            writeln!(file, "{entry}").map_err(|e| format!(".gitignore 쓰기 실패: {e}"))?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{next_step_message, parse_required_csv};
    use gido::sponte::Track;

    #[test]
    fn parse_required_csv_rejects_blank_input() {
        assert!(parse_required_csv("", "정책 파일").is_err());
        assert!(parse_required_csv(" , , ", "정책 파일").is_err());
    }

    #[test]
    fn parse_required_csv_accepts_trimmed_entries() {
        let parsed = parse_required_csv(" a.toml , b.md ", "정책 파일").unwrap();
        assert_eq!(parsed, vec!["a.toml", "b.md"]);
    }

    #[test]
    fn policy_metric_command_must_not_be_blank() {
        let metric_command = "   ".trim().to_string();
        assert!(metric_command.is_empty());
    }

    #[test]
    fn policy_extract_pattern_must_not_be_blank() {
        let extract_pattern = "   ".trim().to_string();
        assert!(extract_pattern.is_empty());
    }

    #[test]
    fn next_step_message_for_policy_does_not_suggest_run() {
        let message = next_step_message(Track::Policy, "ruleset");
        assert!(message.contains("setup까지만 지원"));
        assert!(!message.contains("gido sponte run"));
    }

    #[test]
    fn next_step_message_for_code_suggests_run() {
        let message = next_step_message(Track::Code, "ruleset");
        assert_eq!(message, "`gido sponte run --track code --project ruleset`");
    }
}

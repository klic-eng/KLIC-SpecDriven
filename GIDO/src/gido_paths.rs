//! Central path resolution for .gido directory
//!
//! Like `.git`, this module discovers the `.gido/` directory by traversing
//! upward from CWD, caching the result for the process lifetime.

use std::path::PathBuf;
use std::sync::LazyLock;

/// Cached project root (the directory containing `.gido/`)
static GIDO_ROOT: LazyLock<PathBuf> = LazyLock::new(|| {
    find_gido_root()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
});

/// Find the project root containing `.gido/`.
/// Priority: GIDO_HOME env → CWD upward traversal (max 10 levels).
/// Skips GIDO CLI's own .gido directory (contains plugins/gido but no specs).
fn find_gido_root() -> Option<PathBuf> {
    // 1. GIDO_HOME environment variable
    if let Ok(home) = std::env::var("GIDO_HOME") {
        let p = PathBuf::from(&home);
        if p.join(".gido").is_dir() {
            return Some(p);
        }
        // GIDO_HOME might point to .gido itself
        if p.is_dir() && p.file_name().map(|n| n == ".gido").unwrap_or(false) {
            return p.parent().map(|p| p.to_path_buf());
        }
    }

    // 2. Traverse upward from CWD, collect all candidates
    let mut candidates: Vec<PathBuf> = Vec::new();
    let mut current = std::env::current_dir().ok()?;

    for _ in 0..10 {
        let gido_path = current.join(".gido");
        if gido_path.is_dir() {
            candidates.push(current.clone());
        }
        if !current.pop() {
            break;
        }
    }

    // 3. Select the best candidate
    // Priority: has specs with actual requirements.md files
    let mut best_candidate: Option<(PathBuf, usize)> = None;

    for candidate in &candidates {
        let gido_dir = candidate.join(".gido");
        let specs_dir = gido_dir.join("specs");

        // Count specs with requirements.md
        let spec_count = if specs_dir.is_dir() {
            std::fs::read_dir(&specs_dir)
                .ok()
                .map(|entries| {
                    entries
                        .filter_map(|e| e.ok())
                        .filter(|e| e.path().is_dir())
                        .filter(|e| e.path().join("requirements.md").is_file())
                        .count()
                })
                .unwrap_or(0)
        } else {
            0
        };

        // Check if this is GIDO CLI's own .gido
        // GIDO CLI's own .gido typically has: src/, Cargo.toml, marketplace/ at parent
        // AND has minimal specs (or specs/ is empty/test data)
        let parent_cargo = candidate.join("Cargo.toml").exists();
        let parent_src = candidate.join("src").is_dir();
        let has_gido_structure = parent_cargo && parent_src;

        // Prefer candidates with actual specs, and skip GIDO CLI's own .gido
        let score = if !has_gido_structure && spec_count > 0 {
            spec_count * 100 // High priority: real project with specs
        } else if has_gido_structure && spec_count > 0 {
            spec_count * 50 // Medium-high priority: has specs and GIDO structure
        } else if !has_gido_structure {
            10 // Low priority: non-GIDO-CLI structure .gido
        } else {
            1 // Lowest priority: has GIDO CLI structure (might be the CLI itself)
        };

        if std::env::var_os("GIDO_DEBUG_PATHS").is_some() {
            eprintln!(
                "DEBUG: candidate={} spec_count={} has_gido_structure={} score={}",
                candidate.display(),
                spec_count,
                has_gido_structure,
                score
            );
        }

        if score > 0
            && (best_candidate.is_none() || Some(score) > best_candidate.as_ref().map(|(_, s)| *s))
        {
            best_candidate = Some((candidate.clone(), score));
        }
    }

    best_candidate.map(|(c, _)| c)
}

// === Public path accessors ===

/// The project root directory containing `.gido/`
pub fn project_root() -> PathBuf {
    GIDO_ROOT.clone()
}

/// The `.gido/` directory absolute path
pub fn gido_dir() -> PathBuf {
    GIDO_ROOT.join(".gido")
}

/// Specs directory: `.gido/specs/`
pub fn specs_dir() -> PathBuf {
    gido_dir().join("specs")
}

/// Config directory: `.gido/config/`
pub fn config_dir() -> PathBuf {
    gido_dir().join("config")
}

/// Mappings directory: `.gido/mappings/`
pub fn mappings_dir() -> PathBuf {
    gido_dir().join("mappings")
}

/// Data directory: `.gido/data/`
pub fn data_dir() -> PathBuf {
    gido_dir().join("data")
}

/// Artifacts directory: `.gido/artifacts/`
pub fn artifacts_dir() -> PathBuf {
    gido_dir().join("artifacts")
}

/// Plugins directory: `.gido/plugins/`
pub fn plugins_dir() -> PathBuf {
    gido_dir().join("plugins")
}

/// Sub-modules directory: `.gido/sub-modules/`
pub fn submodules_dir() -> PathBuf {
    gido_dir().join("sub-modules")
}

/// Templates directory: `.gido/templates/`
pub fn templates_dir() -> PathBuf {
    gido_dir().join("templates")
}

/// Reports directory: `.gido/reports/`
pub fn reports_dir() -> PathBuf {
    gido_dir().join("reports")
}

/// Contracts directory: `.gido/contracts/`
pub fn contracts_dir() -> PathBuf {
    gido_dir().join("contracts")
}

/// Contract file: `.gido/contracts/{spec_id}.toml`
pub fn contract_file(spec_id: &str) -> PathBuf {
    contracts_dir().join(format!("{}.toml", safe_file_stem(spec_id, "contract")))
}

/// Changes directory: `.gido/changes/`
pub fn changes_dir() -> PathBuf {
    gido_dir().join("changes")
}

/// Archive directory: `.gido/archive/`
pub fn archive_dir() -> PathBuf {
    gido_dir().join("archive")
}

/// Sessions directory: `.gido/sessions/`
pub fn sessions_dir() -> PathBuf {
    gido_dir().join("sessions")
}

/// Methodology directory: `.gido/methodology/`
pub fn methodology_dir() -> PathBuf {
    gido_dir().join("methodology")
}

/// Schemas directory: `.gido/schemas/`
pub fn schemas_dir() -> PathBuf {
    gido_dir().join("schemas")
}

/// Modules directory: `.gido/modules/`
pub fn modules_dir() -> PathBuf {
    gido_dir().join("modules")
}

/// Token optimization directory: `.gido/token-optimization/`
pub fn token_optimization_dir() -> PathBuf {
    gido_dir().join("token-optimization")
}

/// Web PID file: `.gido/web.pid`
pub fn web_pid_file() -> PathBuf {
    gido_dir().join("web.pid")
}

/// API PID file: `.gido/api.pid`
pub fn api_pid_file() -> PathBuf {
    gido_dir().join("api.pid")
}

/// Web log file: `.gido/web.log`
pub fn web_log_file() -> PathBuf {
    gido_dir().join("web.log")
}

/// Skills config: `.gido/skills.toml`
pub fn skills_toml() -> PathBuf {
    gido_dir().join("skills.toml")
}

/// Plugins config: `.gido/plugins.toml`
pub fn plugins_toml() -> PathBuf {
    gido_dir().join("plugins.toml")
}

/// Changelog: `.gido/CHANGELOG.md`
pub fn changelog_file() -> PathBuf {
    gido_dir().join("CHANGELOG.md")
}

/// Constitution config: `.gido/config/constitution.toml`
pub fn constitution_toml() -> PathBuf {
    config_dir().join("constitution.toml")
}

/// Copula config: `.gido/config/copula.toml`
pub fn copula_toml() -> PathBuf {
    config_dir().join("copula.toml")
}

/// Hooks directory: `.gido/hooks/`
pub fn hooks_dir() -> PathBuf {
    gido_dir().join("hooks")
}

/// Hooks config JSON: `.gido/hooks/config.json`
pub fn hooks_json() -> PathBuf {
    hooks_dir().join("config.json")
}

/// Hooks config TOML: `.gido/hooks/hooks.toml`
pub fn hooks_toml() -> PathBuf {
    hooks_dir().join("hooks.toml")
}

/// Hooks scripts directory: `.gido/hooks/scripts/`
pub fn hooks_scripts_dir() -> PathBuf {
    hooks_dir().join("scripts")
}

/// Hooks logs directory: `.gido/hooks/logs/`
pub fn hooks_logs_dir() -> PathBuf {
    hooks_dir().join("logs")
}

/// MUSE hooks directory: `.gido/hooks/muse/`
pub fn hooks_muse_dir() -> PathBuf {
    hooks_dir().join("muse")
}

/// HADA 검토 결과 디렉토리
pub fn hada_reviews_dir() -> PathBuf {
    data_dir().join("hada/reviews")
}

/// Trends directory: `.gido/data/trends/`
pub fn trends_dir() -> PathBuf {
    data_dir().join("trends")
}

/// FDE prototypes 디렉토리 반환
pub fn prototypes_dir() -> PathBuf {
    gido_dir().join("prototypes")
}

/// MUSE 데이터 디렉토리 반환
pub fn muse_dir() -> PathBuf {
    gido_dir().join("muse")
}

/// MUSE runtime 디렉토리 반환
pub fn muse_runtime_dir() -> PathBuf {
    muse_dir().join("runtime")
}

/// MUSE generated 디렉토리 반환
pub fn muse_generated_dir() -> PathBuf {
    muse_dir().join("generated")
}

/// SOUL.md 경로 반환
pub fn soul_md() -> PathBuf {
    muse_dir().join("SOUL.md")
}

/// MEMORY.md 경로 반환
pub fn memory_md() -> PathBuf {
    muse_dir().join("memory.md")
}

/// HEARTBEAT.md 경로 반환
pub fn heartbeat_md() -> PathBuf {
    muse_dir().join("HEARTBEAT.md")
}

// === MUSE 파일 경로 (Flat 구조) ===

/// MUSE observations.jsonl 경로
pub fn muse_observations_jsonl() -> PathBuf {
    muse_dir().join("observations.jsonl")
}

/// MUSE instincts.jsonl 경로
pub fn muse_instincts_jsonl() -> PathBuf {
    muse_dir().join("instincts.jsonl")
}

/// MUSE patterns.jsonl 경로
pub fn muse_patterns_jsonl() -> PathBuf {
    muse_dir().join("patterns.jsonl")
}

/// MUSE context.jsonl 경로
pub fn muse_context_jsonl() -> PathBuf {
    muse_dir().join("context.jsonl")
}

/// MUSE suggestions.jsonl 경로
pub fn muse_suggestions_jsonl() -> PathBuf {
    muse_dir().join("suggestions.jsonl")
}

/// MUSE feedback.jsonl 경로
pub fn muse_feedback_jsonl() -> PathBuf {
    muse_dir().join("feedback.jsonl")
}

/// MUSE corrections.jsonl 경로
pub fn muse_corrections_jsonl() -> PathBuf {
    muse_dir().join("corrections.jsonl")
}

// === Memory Domain paths ===

/// MUSE domains 디렉토리 반환
pub fn muse_domains_dir() -> PathBuf {
    muse_dir().join("domains")
}

/// 특정 memory domain 디렉토리 반환
pub fn muse_domain_dir(name: &str) -> PathBuf {
    muse_domains_dir().join(name)
}

/// MUSE shared 디렉토리 반환
pub fn muse_shared_dir() -> PathBuf {
    muse_dir().join("shared")
}

/// Resolve promotion target — local plugin mirror
pub fn muse_promotion_target_local(key: &str) -> PathBuf {
    plugins_dir().join("gido").join("skills").join(key)
}

/// Resolve promotion target — Claude Code plugin cache
pub fn muse_promotion_target_cache(key: &str) -> Option<PathBuf> {
    dirs::home_dir().map(|h| {
        h.join(".claude/plugins/cache/gido-marketplace/gido/0.3.0/skills")
            .join(key)
    })
}

/// Dual-path instinct file resolution (migration safety)
/// Checks new domain path first, falls back to legacy root path
pub fn muse_instincts_file(memory_domain: &str) -> PathBuf {
    let new_path = muse_domain_dir(memory_domain).join("instincts.jsonl");
    if new_path.exists() {
        return new_path;
    }
    let legacy = muse_dir().join("instincts.jsonl");
    if legacy.exists() {
        return legacy;
    }
    new_path
}

// === 플래닝 경로 ===

/// ID 문자열 검증 (경로 탈출 방지)
fn sanitize_id(id: &str) -> Result<&str, std::io::Error> {
    if id.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "ID는 비어있을 수 없습니다",
        ));
    }
    if id.contains('/') || id.contains('\\') || id.contains("..") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("ID에 잘못된 문자가 포함되어 있습니다: '{}'", id),
        ));
    }
    Ok(id)
}

fn safe_file_stem(value: &str, fallback: &str) -> String {
    let mut stem = String::new();
    let mut last_was_dash = false;

    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            stem.push(ch.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash {
            stem.push('-');
            last_was_dash = true;
        }

        if stem.len() >= 96 {
            break;
        }
    }

    let stem = stem.trim_matches('-');
    if stem.is_empty() {
        fallback.to_string()
    } else {
        stem.to_string()
    }
}

/// 플래닝 디렉토리
pub fn planning_dir() -> PathBuf {
    gido_dir().join("planning")
}

/// 플랜 인덱스 파일
pub fn plan_index_file() -> PathBuf {
    planning_dir().join("index.json")
}

/// 플래닝 세션 디렉토리 (기존 sessions_dir()과 충돌 방지)
pub fn planning_sessions_dir() -> PathBuf {
    planning_dir().join("sessions")
}

/// 플래닝 세션 파일 (경로 검증 포함)
pub fn planning_session_file(session_id: &str) -> Result<PathBuf, std::io::Error> {
    let safe_id = sanitize_id(session_id)?;
    Ok(planning_sessions_dir().join(format!("{}.json", safe_id)))
}

/// 플랜 파일 (경로 검증 포함)
pub fn plan_file(plan_id: &str) -> Result<PathBuf, std::io::Error> {
    let safe_id = sanitize_id(plan_id)?;
    Ok(planning_dir().join(format!("{}.md", safe_id)))
}

/// 플래닝 디렉토리 초기화
pub fn init_planning_dir() -> Result<(), std::io::Error> {
    std::fs::create_dir_all(planning_dir())?;
    std::fs::create_dir_all(planning_sessions_dir())?;
    Ok(())
}

// === Memvid 통합 경로 ===

/// MUSE memvid 파일: `.gido/muse/knowledge.muse`
pub fn muse_memvid() -> PathBuf {
    muse_dir().join("knowledge.muse")
}

/// Sponte memvid 파일: `.gido/sponte/{track}/beliefs.sponte`
pub fn sponte_memvid(track: &str) -> Result<PathBuf, std::io::Error> {
    let safe_track = sanitize_id(track)?;
    Ok(gido_dir()
        .join("sponte")
        .join(safe_track)
        .join("beliefs.sponte"))
}

// === Harness 경로 ===

/// Harness 디렉토리: `.gido/harness/`
pub fn harness_dir() -> PathBuf {
    gido_dir().join("harness")
}

/// Harness seals 파일: `.gido/harness/seals.json`
pub fn harness_seals_file() -> PathBuf {
    harness_dir().join("seals.json")
}

/// Harness results 파일: `.gido/harness/results.tsv`
pub fn harness_results_file() -> PathBuf {
    harness_dir().join("results.tsv")
}

/// Harness config 파일: `.gido/harness/config.toml`
pub fn harness_config_file() -> PathBuf {
    harness_dir().join("config.toml")
}

/// Harness summary 파일: `.gido/harness/summary.json`
pub fn harness_summary_file() -> PathBuf {
    harness_dir().join("summary.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_artifacts_dir_returns_gido_artifacts_path() {
        let path = artifacts_dir();
        assert!(
            path.ends_with("artifacts"),
            "artifacts_dir()은 artifacts로 끝나야 함: {:?}",
            path
        );
    }

    #[test]
    fn test_artifacts_dir_is_under_gido_dir() {
        let gido = gido_dir();
        let artifacts = artifacts_dir();
        assert_eq!(
            artifacts.parent(),
            Some(gido.as_path()),
            "artifacts는 .gido/ 아래여야 함"
        );
    }

    #[test]
    fn contract_file_sanitizes_spec_id_file_stem() {
        assert!(contract_file("../outside").ends_with("outside.toml"));
        assert!(contract_file("product/auth").ends_with("product-auth.toml"));
        assert!(contract_file("스펙").ends_with("contract.toml"));
    }
}

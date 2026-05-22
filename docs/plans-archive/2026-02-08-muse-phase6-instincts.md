# MUSE Phase 6: Instincts & Evolution Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Homunculus 영감의 본능 관리, 도메인 클러스터링, 진화 시스템 구축

**Architecture:**
- Instinct Management: 학습된 패턴을 본능으로 저장 및 관리
- Domain Clustering: 도메인별 본능 그룹화 (testing, code-style, debugging 등)
- Evolution Generator: 본능 클러스터에서 스킬/규칙 진화 제안
- Export/Import: 팀 간 본능 공유 (tar.gz)
- Security Filter: PII/시크릿 필터링

**Tech Stack:**
- std::fs (파일 CRUD)
- tar (아카이빙 for export/import)
-flate2 (압축)
- serde_json (instincts/*.json 직렬화)
- regex (PII 필터링)

**PREREQUISITE:** Phase 3 완료 필수 (analyzers 패턴 감지)

---

## Task 1: Instinct 모듈 스캐폴딩 및 타입 정의

**Files:**
- Create: `GIDO/src/muse/instincts.rs`
- Test: `GIDO/tests/muse/instincts_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/instincts_test.rs
use gido::muse::instincts::{Instinct, InstinctSource, InstinctStore};
use tempfile::TempDir;

#[test]
fn test_instinct_creation() {
    let instinct = Instinct::new(
        "test-001".to_string(),
        "testing".to_string(),
        "Write tests first".to_string(),
        0.8
    );

    assert_eq!(instinct.id, "test-001");
    assert_eq!(instinct.domain, "testing");
    assert_eq!(instinct.confidence, 0.8);
}

#[test]
fn test_instinct_promotion_threshold() {
    let instinct = Instinct::new(
        "test-002".to_string(),
        "code-style".to_string(),
        "Use functional patterns".to_string(),
        0.75
    );

    // 0.7 이상이면 승격 가능
    assert!(instinct.can_promote(0.7));
}

#[test]
fn test_instinct_serialization() {
    let instinct = Instinct::new(
        "test-003".to_string(),
        "debugging".to_string(),
        "Use print debugging".to_string(),
        0.6
    );

    let json = instinct.to_json().unwrap();
    assert!(json.contains("debugging"));
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cd GIDO
cargo test instincts
```

Expected: `module not found` 에러

**Step 3: Instinct 타입 구현**

```rust
// src/muse/instincts.rs
//! Instinct Management (Homunculus 영감)
//!
//! 학습된 패턴을 영구 본능으로 저장 및 관리

use serde::{Deserialize, Serialize};
use std::path::Path;

/// 본능 소스
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstinctSource {
    /// 자동 발견
    AutoDiscovered,
    /// 사용자 수동 추가
    Manual,
    /// 팀원 것 (import)
    Inherited,
}

/// 본능 (학습된 패턴)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instinct {
    pub id: String,
    pub domain: String,
    pub trigger: String,
    pub action: String,
    pub confidence: f64,
    pub evidence: String,
    pub source: InstinctSource,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_used: Option<chrono::DateTime<chrono::Utc>>,
}

impl Instinct {
    /// 새 본능 생성
    pub fn new(id: String, domain: String, action: String, confidence: f64) -> Self {
        Self {
            id,
            domain,
            trigger: String::new(), // 나중에 설정
            action,
            confidence,
            evidence: String::new(),
            source: InstinctSource::AutoDiscovered,
            created_at: chrono::Utc::now(),
            last_used: None,
        }
    }

    /// 승격 가능 여부 확인
    pub fn can_promote(&self, threshold: f64) -> bool {
        self.confidence >= threshold && self.source == InstinctSource::AutoDiscovered
    }

    /// JSON 직렬화
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize instinct: {}", e))
    }

    /// JSON에서 역직렬화
    pub fn from_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json)
            .map_err(|e| format!("Failed to deserialize instinct: {}", e))
    }

    /// 마지막 사용 시간 업데이트
    pub fn mark_used(&mut self) {
        self.last_used = Some(chrono::Utc::now());
    }
}

/// 본능 저장소
pub struct InstinctStore {
    base_dir: std::path::PathBuf,
}

impl InstinctStore {
    /// 새 저장소 생성
    pub fn new(base_dir: &Path) -> Self {
        Self {
            base_dir: base_dir.to_path_buf(),
        }
    }

    /// 프로젝트 루트에서 생성
    pub fn from_project() -> Self {
        Self::new(&crate::gido_paths::muse_dir().join("instincts"))
    }

    /// 본능 저장
    pub fn save(&self, instinct: &Instinct) -> Result<(), String> {
        // personal 디렉토리
        let personal_dir = self.base_dir.join("personal");
        std::fs::create_dir_all(&personal_dir)
            .map_err(|e| format!("Failed to create instincts dir: {}", e))?;

        // 파일 경로
        let file_path = personal_dir.join(format!("{}.json", instinct.id));

        // JSON 파일 저장
        let json = instinct.to_json()?;
        std::fs::write(&file_path, json)
            .map_err(|e| format!("Failed to write instinct file: {}", e))
    }

    /// 본능 로드
    pub fn load(&self, id: &str) -> Result<Instinct, String> {
        let file_path = self.base_dir.join("personal").join(format!("{}.json", id));

        let json = std::fs::read_to_string(&file_path)
            .map_err(|e| format!("Failed to read instinct file: {}", e))?;

        Instinct::from_json(&json)
    }

    /// 전체 본능 목록
    pub fn list_all(&self) -> Result<Vec<Instinct>, String> {
        let personal_dir = self.base_dir.join("personal");

        if !personal_dir.exists() {
            return Ok(Vec::new());
        }

        let mut instincts = Vec::new();

        for entry in std::fs::read_dir(&personal_dir)
            .map_err(|e| format!("Failed to read instincts dir: {}", e))?
        {
            let entry = entry.map_err(|e| format!("Failed to read dir entry: {}", e))?;
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                let json = std::fs::read_to_string(&path)
                    .map_err(|e| format!("Failed to read instinct file: {}", e))?;

                let instinct = Instinct::from_json(&json)?;
                instincts.push(instinct);
            }
        }

        instincts.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(instincts)
    }

    /// 도메인별 본능 목록
    pub fn list_by_domain(&self, domain: &str) -> Result<Vec<Instinct>, String> {
        let all = self.list_all()?;
        Ok(all.into_iter()
            .filter(|i| i.domain == domain)
            .collect())
    }

    /// 본능 삭제
    pub fn delete(&self, id: &str) -> Result<(), String> {
        let file_path = self.base_dir.join("personal").join(format!("{}.json", id));

        std::fs::remove_file(&file_path)
            .map_err(|e| format!("Failed to delete instinct file: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_instinct_store_roundtrip() {
        let temp_dir = TempDir::new().unwrap();
        let store = InstinctStore::new(temp_dir.path());

        let instinct = Instinct::new(
            "test-001".to_string(),
            "testing".to_string(),
            "Write tests first".to_string(),
            0.8
        );

        store.save(&instinct).unwrap();

        let loaded = store.load("test-001").unwrap();
        assert_eq!(loaded.id, "test-001");
        assert_eq!(loaded.action, "Write tests first");
    }

    #[test]
    fn test_instinct_store_list() {
        let temp_dir = TempDir::new().unwrap();
        let store = InstinctStore::new(temp_dir.path());

        let instinct1 = Instinct::new(
            "test-001".to_string(),
            "testing".to_string(),
            "TDD".to_string(),
            0.7
        );

        let instinct2 = Instinct::new(
            "test-002".to_string(),
            "debugging".to_string(),
            "Debug".to_string(),
            0.6
        );

        store.save(&instinct1).unwrap();
        store.save(&instinct2).unwrap();

        let all = store.list_all().unwrap();
        assert_eq!(all.len(), 2);
    }
}
```

**Step 4: mod.rs에 instincts 추가**

```rust
// src/muse/mod.rs (수정)
pub mod instincts;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test instincts
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/instincts.rs src/muse/mod.rs tests/muse/instincts_test.rs
git commit -m "feat(muse): implement Instinct management (Homunculus inspired)

- Instinct: learned pattern with domain, trigger, action, confidence
- InstinctSource: AutoDiscovered, Manual, Inherited
- InstinctStore: save/load/list/delete instincts/*.json
- Promotion threshold check for evolution"
```

---

## Task 2: Domain Clustering 구현

**Files:**
- Create: `GIDO/src/muse/domains.rs`
- Test: `GIDO/tests/muse/domains_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/domains_test.rs
use gido::muse::domains::{Domain, DomainClusterer};
use gido::muse::instincts::Instinct;

#[test]
fn test_domain_from_keyword() {
    assert_eq!(Domain::from_keyword("test"), Domain::Testing);
    assert_eq!(Domain::from_keyword("debug"), Domain::Debugging);
    assert_eq!(Domain::from_keyword("refactor"), Domain::CodeStyle);
    assert_eq!(Domain::from_keyword("unknown"), Domain::Other);
}

#[test]
fn test_cluster_by_domain() {
    let clusterer = DomainClusterer::new();

    let instincts = vec![
        Instinct::new("i1".to_string(), "testing".to_string(), "TDD".to_string(), 0.8),
        Instinct::new("i2".to_string(), "testing".to_string(), "Unit test".to_string(), 0.7),
        Instinct::new("i3".to_string(), "debugging".to_string(), "Debug".to_string(), 0.6),
    ];

    let clusters = clusterer.cluster(&instincts);

    assert!(clusters.contains_key(&Domain::Testing));
    assert!(clusters.contains_key(&Domain::Debugging));
    assert_eq!(clusters[&Domain::Testing].len(), 2);
}

#[test]
fn test_domain_evolution_ready() {
    let clusterer = DomainClusterer::new();

    let instincts = vec![
        Instinct::new("i1".to_string(), "testing".to_string(), "TDD".to_string(), 0.8),
        Instinct::new("i2".to_string(), "testing".to_string(), "Unit".to_string(), 0.7),
        Instinct::new("i3".to_string(), "testing".to_string(), "Mock".to_string(), 0.6),
        Instinct::new("i4".to_string(), "testing".to_string(), "Assert".to_string(), 0.7),
        Instinct::new("i5".to_string(), "testing".to_string(), "Coverage".to_string(), 0.8),
    ];

    let clusters = clusterer.cluster(&instincts);

    // 5개 본능, 평균 0.7+ → 진화 가능
    assert!(clusterer.is_evolution_ready(&Domain::Testing, &clusters));
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test domains
```

Expected: `module not found` 에러

**Step 3: Domain Clustering 구현**

```rust
// src/muse/domains.rs
//! Domain Clustering (Homunculus 영감)
//!
//! 도메인별 본능 클러스터링 및 진화 제안

use crate::muse::instincts::Instinct;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 도메인
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Domain {
    Testing,
    CodeStyle,
    Debugging,
    Git,
    Build,
    Documentation,
    Security,
    Performance,
    Other,
}

impl Domain {
    /// 키워드에서 도메인 추론
    pub fn from_keyword(keyword: &str) -> Self {
        let lower = keyword.to_lowercase();

        if lower.contains("test") || lower.contains("spec") || lower.contains("tdd") {
            Domain::Testing
        } else if lower.contains("style") || lower.contains("format") || lower.contains("lint") {
            Domain::CodeStyle
        } else if lower.contains("debug") || lower.contains("error") || lower.contains("fix") {
            Domain::Debugging
        } else if lower.contains("commit") || lower.contains("push") || lower.contains("branch") {
            Domain::Git
        } else if lower.contains("build") || lower.contains("compile") {
            Domain::Build
        } else if lower.contains("doc") || lower.contains("readme") {
            Domain::Documentation
        } else if lower.contains("security") || lower.contains("auth") {
            Domain::Security
        } else if lower.contains("perf") || lower.contains("optimize") {
            Domain::Performance
        } else {
            Domain::Other
        }
    }

    /// 진화 임계값 (최소 본능 수)
    pub fn evolution_min_instincts(&self) -> usize {
        match self {
            Domain::Testing => 5,
            Domain::CodeStyle => 5,
            Domain::Debugging => 3,
            _ => 3,
        }
    }

    /// 진화 최소 신뢰도
    pub fn evolution_min_confidence(&self) -> f64 {
        0.6
    }
}

impl std::fmt::Display for Domain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Domain::Testing => write!(f, "testing"),
            Domain::CodeStyle => write!(f, "code-style"),
            Domain::Debugging => write!(f, "debugging"),
            Domain::Git => write!(f, "git"),
            Domain::Build => write!(f, "build"),
            Domain::Documentation => write!(f, "documentation"),
            Domain::Security => write!(f, "security"),
            Domain::Performance => write!(f, "performance"),
            Domain::Other => write!(f, "other"),
        }
    }
}

/// 도메인 클러스터러
pub struct DomainClusterer {
    min_confidence: f64,
}

impl DomainClusterer {
    /// 새 클러스터러 생성
    pub fn new() -> Self {
        Self { min_confidence: 0.5 }
    }

    /// 최소 신뢰도 설정
    pub fn with_min_confidence(mut self, min: f64) -> Self {
        self.min_confidence = min;
        self
    }

    /// 본능을 도메인별로 클러스터링
    pub fn cluster(&self, instincts: &[Instinct]) -> HashMap<Domain, Vec<&Instinct>> {
        let mut clusters: HashMap<Domain, Vec<&Instinct>> = HashMap::new();

        for instinct in instincts {
            if instinct.confidence >= self.min_confidence {
                let domain = self.parse_domain(&instinct.domain);
                clusters.entry(domain).or_insert_with(Vec::new).push(instinct);
            }
        }

        clusters
    }

    /// 도메인 문자열 파싱
    fn parse_domain(&self, domain_str: &str) -> Domain {
        match domain_str {
            "testing" => Domain::Testing,
            "code-style" => Domain::CodeStyle,
            "debugging" => Domain::Debugging,
            "git" => Domain::Git,
            "build" => Domain::Build,
            "documentation" => Domain::Documentation,
            "security" => Domain::Security,
            "performance" => Domain::Performance,
            _ => Domain::Other,
        }
    }

    /// 진화 가능 여부 확인
    ///
    /// 조건:
    /// - 도메인 내 본능 ≥ 5개
    /// - 평균 confidence ≥ 0.6
    pub fn is_evolution_ready(&self, domain: &Domain, clusters: &HashMap<Domain, Vec<&Instinct>>) -> bool {
        let instincts = match clusters.get(domain) {
            Some(i) => i,
            None => return false,
        };

        // 최소 본능 수 확인
        if instincts.len() < domain.evolution_min_instincts() {
            return false;
        }

        // 평균 신뢰도 확인
        let avg_confidence: f64 = instincts.iter()
            .map(|i| i.confidence)
            .sum::<f64>() / instincts.len() as f64;

        avg_confidence >= domain.evolution_min_confidence()
    }

    /// 진화 가능한 도메인 목록
    pub fn evolution_ready_domains(&self, instincts: &[Instinct]) -> Vec<Domain> {
        let clusters = self.cluster(instincts);

        clusters.keys()
            .filter(|domain| self.is_evolution_ready(domain, &clusters))
            .copied()
            .collect()
    }
}

impl Default for DomainClusterer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_domain_display() {
        assert_eq!(Domain::Testing.to_string(), "testing");
        assert_eq!(Domain::CodeStyle.to_string(), "code-style");
    }

    #[test]
    fn test_evolution_thresholds() {
        assert_eq!(Domain::Testing.evolution_min_instincts(), 5);
        assert_eq!(Domain::Debugging.evolution_min_instincts(), 3);
        assert_eq!(Domain::Testing.evolution_min_confidence(), 0.6);
    }
}
```

**Step 4: mod.rs에 domains 추가**

```rust
// src/muse/mod.rs (수정)
pub mod domains;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test domains
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/domains.rs src/muse/mod.rs tests/muse/domains_test.rs
git commit -m "feat(muse): implement Domain Clustering

- Domain enum: Testing, CodeStyle, Debugging, Git, etc.
- DomainClusterer: group instincts by domain
- Evolution readiness: 5+ instincts, 0.6+ avg confidence
- Keyword to domain inference"
```

---

## Task 3: Evolution Generator 구현

**Files:**
- Create: `GIDO/src/muse/evolve.rs`
- Test: `GIDO/tests/muse/evolve_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/evolve_test.rs
use gido::muse::evolve::{EvolutionGenerator, EvolutionProposal};
use gido::muse::domains::{Domain, DomainClusterer};
use gido::muse::instincts::Instinct;

#[test]
fn test_evolution_proposal_creation() {
    let proposal = EvolutionProposal {
        domain: Domain::Testing,
        instinct_count: 5,
        avg_confidence: 0.75,
        suggested_skill_name: "Testing Workflow".to_string(),
        instincts: vec![],
    };

    assert_eq!(proposal.domain, Domain::Testing);
    assert_eq!(proposal.instinct_count, 5);
}

#[test]
fn test_evolution_generator() {
    let generator = EvolutionGenerator::new();

    let instincts = vec![
        Instinct::new("i1".to_string(), "testing".to_string(), "TDD".to_string(), 0.8),
        Instinct::new("i2".to_string(), "testing".to_string(), "Unit".to_string(), 0.7),
        Instinct::new("i3".to_string(), "testing".to_string(), "Mock".to_string(), 0.7),
        Instinct::new("i4".to_string(), "testing".to_string(), "Assert".to_string(), 0.7),
        Instinct::new("i5".to_string(), "testing".to_string(), "Coverage".to_string(), 0.8),
    ];

    let proposals = generator.generate(&instincts);

    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].domain, Domain::Testing);
}

#[test]
fn test_evolution_not_ready() {
    let generator = EvolutionGenerator::new();

    let instincts = vec![
        Instinct::new("i1".to_string(), "testing".to_string(), "TDD".to_string(), 0.8),
        // Only 1 instinct, not enough for evolution
    ];

    let proposals = generator.generate(&instincts);

    assert_eq!(proposals.len(), 0);
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test evolve
```

Expected: `module not found` 에러

**Step 3: Evolution Generator 구현**

```rust
// src/muse/evolve.rs
//! Evolution Generator (Homunculus 영감)
//!
//! 도메인 클러스터에서 스킬/규칙 진화 제안 생성

use crate::muse::domains::{Domain, DomainClusterer};
use crate::muse::instincts::Instinct;
use serde::{Deserialize, Serialize};

/// 진화 제안
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionProposal {
    pub domain: Domain,
    pub instinct_count: usize,
    pub avg_confidence: f64,
    pub suggested_skill_name: String,
    pub suggested_actions: Vec<String>,
    pub instincts: Vec<String>, // instinct IDs
}

impl EvolutionProposal {
    /// 제안 생성
    pub fn new(
        domain: Domain,
        instincts: &[&Instinct],
        avg_confidence: f64,
    ) -> Self {
        let skill_name = match domain {
            Domain::Testing => "TDD Testing Skill".to_string(),
            Domain::CodeStyle => "Code Style Guide Skill".to_string(),
            Domain::Debugging => "Debugging Workflow Skill".to_string(),
            Domain::Git => "Git Workflow Skill".to_string(),
            Domain::Build => "Build System Skill".to_string(),
            Domain::Documentation => "Documentation Skill".to_string(),
            Domain::Security => "Security Practice Skill".to_string(),
            Domain::Performance => "Performance Optimization Skill".to_string(),
            Domain::Other => "Custom Workflow Skill".to_string(),
        };

        let suggested_actions: Vec<String> = instincts
            .iter()
            .map(|i| i.action.clone())
            .collect();

        let instinct_ids: Vec<String> = instincts
            .iter()
            .map(|i| i.id.clone())
            .collect();

        Self {
            domain,
            instinct_count: instincts.len(),
            avg_confidence,
            suggested_skill_name: skill_name,
            suggested_actions,
            instincts: instinct_ids,
        }
    }

    /// 설명 생성
    pub fn description(&self) -> String {
        format!(
            "Domain: {} ({} instincts, {:.2} avg confidence)",
            self.domain,
            self.instinct_count,
            self.avg_confidence
        )
    }
}

/// 진화 생성기
pub struct EvolutionGenerator {
    clusterer: DomainClusterer,
}

impl EvolutionGenerator {
    /// 새 생성기
    pub fn new() -> Self {
        Self {
            clusterer: DomainClusterer::new(),
        }
    }

    /// 진화 제안 생성
    pub fn generate(&self, instincts: &[Instinct]) -> Vec<EvolutionProposal> {
        let mut proposals = Vec::new();

        // 도메인별 클러스터링
        let clusters = self.clusterer.cluster(instincts);

        // 진화 가능한 도메인 확인
        for domain in self.clusterer.evolution_ready_domains(instincts) {
            if let Some(domain_instincts) = clusters.get(&domain) {
                // 평균 신뢰도 계산
                let avg_confidence: f64 = domain_instincts
                    .iter()
                    .map(|i| i.confidence)
                    .sum::<f64>() / domain_instincts.len() as f64;

                let proposal = EvolutionProposal::new(domain, domain_instincts, avg_confidence);
                proposals.push(proposal);
            }
        }

        proposals
    }

    /// 제안을 파일로 저장
    pub async fn save_proposals(&self, proposals: &[EvolutionProposal]) -> Result<(), String> {
        use crate::muse::storage::JsonlStorage;
        use crate::gido_paths;

        let storage = JsonlStorage::new(
            gido_paths::muse_dir().join("proposals.jsonl")
        );

        for proposal in proposals {
            storage.append(proposal).await?;
        }

        Ok(())
    }
}

impl Default for EvolutionGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_proposal_description() {
        let proposal = EvolutionProposal {
            domain: Domain::Testing,
            instinct_count: 5,
            avg_confidence: 0.75,
            suggested_skill_name: "Test".to_string(),
            suggested_actions: vec![],
            instincts: vec![],
        };

        let desc = proposal.description();
        assert!(desc.contains("testing"));
        assert!(desc.contains("5 instincts"));
    }
}
```

**Step 4: mod.rs에 evolve 추가**

```rust
// src/muse/mod.rs (수정)
pub mod evolve;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test evolve
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/evolve.rs src/muse/mod.rs tests/muse/evolve_test.rs
git commit -m "feat(muse): implement Evolution Generator

- EvolutionProposal: domain-based skill generation proposal
- EvolutionGenerator: generate proposals from instinct clusters
- Requirements: 5+ instincts, 0.6+ avg confidence
- Save proposals to proposals.jsonl"
```

---

## Task 4: Export/Import 구현 (팀 공유)

**Files:**
- Create: `GIDO/src/muse/export_import.rs`
- Test: `GIDO/tests/muse/export_import_test.rs`

**Step 1: Cargo.toml에 tar/flate2 추가**

```bash
cd GIDO
cargo add tar flate2
```

**Step 2: 테스트 작성**

```rust
// tests/muse/export_import_test.rs
use gido::muse::export_import::{InstinctExporter, InstinctImporter};
use gido::muse::instincts::{Instinct, InstinctStore};
use tempfile::TempDir;

#[tokio::test]
async fn test_export_instincts() {
    let temp_dir = TempDir::new().unwrap();
    let store = InstinctStore::new(temp_dir.path());

    // 테스트 본능 저장
    let instinct = Instinct::new(
        "test-001".to_string(),
        "testing".to_string(),
        "TDD".to_string(),
        0.8
    );
    store.save(&instinct).unwrap();

    // 내보내기
    let exporter = InstinctExporter::new(temp_dir.path());
    let export_path = temp_dir.path().join("export.tar.gz");

    exporter.export(&export_path).await.unwrap();

    assert!(export_path.exists());
}

#[tokio::test]
async fn test_import_instincts() {
    let temp_dir = TempDir::new().unwrap();

    // 먼저 내보내기
    let store = InstinctStore::new(temp_dir.path());
    let instinct = Instinct::new(
        "test-002".to_string(),
        "debugging".to_string(),
        "Debug".to_string(),
        0.7
    );
    store.save(&instinct).unwrap();

    let exporter = InstinctExporter::new(temp_dir.path());
    let export_path = temp_dir.path().join("export.tar.gz");
    exporter.export(&export_path).await.unwrap();

    // 다른 디렉토리로 가져오기
    let import_dir = TempDir::new().unwrap();
    let importer = InstinctImporter::new(import_dir.path());

    let imported = importer.import(&export_path).await.unwrap();

    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].action, "Debug");
}
```

**Step 3: Export/Import 구현**

```rust
// src/muse/export_import.rs
//! Instinct Export/Import (Homunculus 영감)
//!
//! 팀 간 본능 공유를 위한 tar.gz 아카이빙

use crate::muse::instincts::{Instinct, InstinctSource};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::path::Path;
use tar::{Archive, Builder};

/// 본능 내보내기
pub struct InstinctExporter {
    base_dir: std::path::PathBuf,
}

impl InstinctExporter {
    /// 새 내보내기 생성
    pub fn new(base_dir: &Path) -> Self {
        Self {
            base_dir: base_dir.to_path_buf(),
        }
    }

    /// 본능들을 tar.gz로 내보내기
    pub async fn export(&self, output_path: &Path) -> Result<(), String> {
        use crate::muse::instincts::InstinctStore;

        let store = InstinctStore::new(&self.base_dir);
        let instincts = store.list_all()?;

        if instincts.is_empty() {
            return Ok(()); // 내보낼 본능 없음
        }

        // tar.gz 생성
        let tar_gz = std::fs::File::create(output_path)
            .map_err(|e| format!("Failed to create export file: {}", e))?;

        let enc = GzEncoder::new(tar_gz, Compression::default());
        let mut builder = Builder::new(enc);

        // 각 본능을 tar에 추가
        for instinct in &instincts {
            let json = instinct.to_json()?;
            let mut header = tar::Header::new_gnu();
            header.set_path(format!("instincts/{}.json", instinct.id));
            header.set_size(json.len() as u64);
            header.set_mode(0o644);

            builder.append_data(&mut header.as_bytes(), json.as_bytes())
                .map_err(|e| format!("Failed to append to tar: {}", e))?;
        }

        builder.into_inner()
            .map_err(|e| format!("Failed to finish tar: {}", e))?
            .finish()
            .map_err(|e| format!("Failed to finish gzip: {}", e))?;

        Ok(())
    }
}

/// 본능 가져오기
pub struct InstinctImporter {
    target_dir: std::path::PathBuf,
}

impl InstinctImporter {
    /// 새 가져오기 생성
    pub fn new(target_dir: &Path) -> Self {
        Self {
            target_dir: target_dir.to_path_buf(),
        }
    }

    /// tar.gz에서 본능 가져오기
    pub async fn import(&self, archive_path: &Path) -> Result<Vec<Instinct>, String> {
        let tar_gz = std::fs::File::open(archive_path)
            .map_err(|e| format!("Failed to open archive: {}", e))?;

        let decoder = GzDecoder::new(tar_gz);
        let mut archive = Archive::new(decoder);

        let mut imported_instincts = Vec::new();

        for entry in archive.entries()
            .map_err(|e| format!("Failed to read archive entries: {}", e))?
        {
            let mut entry = entry.map_err(|e| format!("Failed to read entry: {}", e))?;

            // instincts/*.json 파일만 처리
            let path = entry.path();
            if let Some(path_str) = path.to_str() {
                if path_str.contains("instincts/") && path_str.ends_with(".json") {
                    let mut json = String::new();
                    entry.read_to_string(&mut json)
                        .map_err(|e| format!("Failed to read file: {}", e))?;

                    let mut instinct = Instinct::from_json(&json)?;

                    // 가져온 본능은 Inherited로 표시
                    instinct.source = InstinctSource::Inherited;
                    instinct.id = format!("imported-{}", instinct.id); // ID 충돌 방지

                    // 저장
                    let store = crate::muse::instincts::InstinctStore::new(&self.target_dir);
                    store.save(&instinct)?;

                    imported_instincts.push(instinct);
                }
            }
        }

        Ok(imported_instincts)
    }
}
```

**Step 4: mod.rs에 export_import 추가**

```rust
// src/muse/mod.rs (수정)
pub mod export_import;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test export_import
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/export_import.rs src/muse/mod.rs tests/muse/export_import_test.rs Cargo.toml Cargo.lock
git commit -m "feat(muse): implement Instinct Export/Import

- InstinctExporter: export instincts to tar.gz archive
- InstinctImporter: import tar.gz and mark as Inherited
- Team sharing: export personal instincts, import shared ones
- ID collision prevention: imported- prefix"
```

---

## Task 5: Security Filter (PII 필터링) 구현

**Files:**
- Create: `GIDO/src/muse/security.rs`
- Test: `GIDO/tests/muse/security_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/security_test.rs
use gido::muse::security::{SecurityFilter, PII_PATTERN};

#[test]
fn test_pii_pattern_detection() {
    let filter = SecurityFilter::new();

    // 이메일 주소
    assert!(filter.contains_pii("user@example.com"));

    // IP 주소
    assert!(filter.contains_pii("192.168.1.1"));

    // API 키
    assert!(filter.contains_pii("sk-proj-12345"));

    // 일반 텍스트
    assert!(!filter.contains_pii("Hello world"));
}

#[test]
fn test_redact_pii() {
    let filter = SecurityFilter::new();

    let text = "Contact user@example.com for API key sk-proj-12345";
    let redacted = filter.redact_pii(text);

    assert!(!redacted.contains("user@example.com"));
    assert!(!redacted.contains("sk-proj-12345"));
    assert!(redacted.contains("[REDACTED]"));
}

#[test]
fn test_filter_instinct() {
    let filter = SecurityFilter::new();

    let instinct_text = "My email is admin@test.com and password is secret123";
    let is_safe = filter.is_safe_to_export(instinct_text);

    assert!(!is_safe); // PII 포함
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test security
```

Expected: `module not found` 에러

**Step 3: Security Filter 구현**

```rust
// src/muse/security.rs
//! Security Filter
//!
//! PII 및 시크릿 필터링 (한국 AI 기본법 준수)

use regex::Regex;

/// PII 패턴
#[derive(Debug, Clone)]
pub enum PII_PATTERN {
    Email,
    PhoneNumber,
    APIKey,
    IPAddress,
    CreditCard,
    SSN,
    SecretToken,
}

impl PII_PATTERN {
    /// 정규식 패턴 반환
    fn regex(&self) -> &str {
        match self {
            PII_PATTERN::Email => r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}",
            PII_PATTERN::PhoneNumber => r"\d{2,4}-\d{3,4}-\d{4}",
            PII_PATTERN::APIKey => r"(sk-|api_key|apikey|token)\s*[:=]\s*[a-zA-Z0-9_\-]{10,}",
            PII_PATTERN::IPAddress => r"\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}",
            PII_PATTERN::CreditCard => r"\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}",
            PII_PATTERN::SSN => r"\d{3}-\d{2}-\d{4}",
            PII_PATTERN::SecretToken => r"(password|secret|token)\s*[:=]\s*\S+",
        }
    }
}

/// 보안 필터
pub struct SecurityFilter {
    patterns: Vec<(PII_PATTERN, Regex)>,
}

impl SecurityFilter {
    /// 새 필터 생성
    pub fn new() -> Self {
        let patterns = vec![
            (PII_PATTERN::Email, Regex::new(PII_PATTERN::Email.regex()).unwrap()),
            (PII_PATTERN::PhoneNumber, Regex::new(PII_PATTERN::PhoneNumber.regex()).unwrap()),
            (PII_PATTERN::APIKey, Regex::new(PII_PATTERN::APIKey.regex()).unwrap()),
            (PII_PATTERN::IPAddress, Regex::new(PII_PATTERN::IPAddress.regex()).unwrap()),
            (PII_PATTERN::CreditCard, Regex::new(PII_PATTERN::CreditCard.regex()).unwrap()),
            (PII_PATTERN::SSN, Regex::new(PII_PATTERN::SSN.regex()).unwrap()),
            (PII_PATTERN::SecretToken, Regex::new(PII_PATTERN::SecretToken.regex()).unwrap()),
        ];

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

        for (pattern_type, regex) in &self.patterns {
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
    fn test_multiple_pii_types() {
        let filter = SecurityFilter::new();

        let text = "Email: test@example.com, Phone: 010-1234-5678";
        let redacted = filter.redact_pii(text);

        assert!(!redacted.contains("test@example.com"));
        assert!(!redacted.contains("010-1234-5678"));
        assert!(redacted.matches(&format!("[REDACTED].*[REDACTED]")));
    }
}
```

**Step 4: mod.rs에 security 추가**

```rust
// src/muse/mod.rs (수정)
pub mod security;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test security
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/security.rs src/muse/mod.rs tests/muse/security_test.rs
git commit -m "feat(muse): implement Security Filter for PII detection

- PII patterns: Email, Phone, API Key, IP, Credit Card, SSN, Secret
- contains_pii: detect PII in text
- redact_pii: replace with [REDACTED]
- is_safe_to_export: check before sharing instincts
- sanitize_instinct: remove PII from instinct data"
```

---

## Task 6: CLI evolve 명령어 구현

**Files:**
- Modify: `GIDO/src/commands/muse.rs`
- Test: `GIDO/tests/muse/evolve_cli_test.rs`

**Step 1: CLI 테스트 작성**

```rust
// tests/muse/evolve_cli_test.rs
use gido::commands::muse::MuseCommand;

#[test]
fn test_evolve_command() {
    let cmd = MuseCommand::parse_from(["gido", "muse", "evolve"]);
    assert!(matches!(cmd, MuseCommand::Evolve));
}

#[test]
fn test_evolve_domain_command() {
    let cmd = MuseCommand::parse_from(["gido", "muse", "evolve", "--domain", "testing"]);
    assert!(matches!(cmd, MuseCommand::Evolve { .. }));
}
```

**Step 2: muse.rs에 Evolve 명령어 추가**

```rust
// src/commands/muse.rs (수정)
use crate::muse::evolve::EvolutionGenerator;
use crate::muse::instincts::InstinctStore;
use crate::muse::domains::Domain;

#[derive(Debug, clap::Subcommand)]
pub enum MuseCommand {
    // ... 기존 명령어 ...

    /// 진화 제안 생성
    Evolve {
        /// 특정 도메인만 (선택)
        #[arg(short, long)]
        domain: Option<String>,
    },
}

impl MuseCommand {
    pub async fn run(self) -> Result<(), String> {
        match self {
            // ... 기존 명령어 ...

            MuseCommand::Evolve { domain } => {
                self.evolve(domain).await
            }
        }
    }

    /// 진화 제안 생성
    async fn evolve(&self, domain_filter: Option<String>) -> Result<(), String> {
        println!("🧬 Analyzing instincts for evolution...\n");

        // 1. 본능 로드
        let store = InstinctStore::from_project();
        let instincts = store.list_all()?;

        if instincts.is_empty() {
            println!("ℹ️  No instincts found. Learn more patterns first!");
            println!("   Run 'gido muse analyze' to detect patterns.");
            return Ok(());
        }

        println!("📊 Loaded {} instincts\n", instincts.len());

        // 2. 진화 생성기 실행
        let generator = EvolutionGenerator::new();

        let proposals = if let Some(domain_name) = domain_filter {
            // 특정 도메인만
            let domain = match domain_name.as_str() {
                "testing" => Domain::Testing,
                "code-style" => Domain::CodeStyle,
                "debugging" => Domain::Debugging,
                _ => return Err(format!("Unknown domain: {}", domain_name)),
            };

            let filtered: Vec<_> = instincts.iter()
                .filter(|i| i.domain == domain_name)
                .cloned()
                .collect();

            generator.generate(&filtered)
        } else {
            // 전체 도메인
            generator.generate(&instincts)
        };

        if proposals.is_empty() {
            println!("ℹ️  No domains ready for evolution.");
            println!("   Requirements: 5+ instincts, 0.6+ avg confidence\n");

            // 도메인별 현황
            let clusterer = generator.clusterer;
            let clusters = clusterer.cluster(&instincts);

            for (domain, instincts) in clusters {
                println!("  {} ({} instincts)", domain, instincts.len());
            }

            return Ok(());
        }

        // 3. 제안 출력
        println!("✅ Found {} evolution proposals:\n", proposals.len());

        for (i, proposal) in proposals.iter().enumerate() {
            println!("{}. {}", i + 1, proposal.suggested_skill_name);
            println!("   {}", proposal.description());
            println!("   Instincts: {}", proposal.instincts.join(", "));
            println!();
        }

        // 4. 저장
        generator.save_proposals(&proposals).await?;

        println!("💾 Proposals saved to .gido/muse/proposals.jsonl");
        println!("💡 Review proposals and accept applicable ones");

        Ok(())
    }
}
```

**Step 3: 수동 테스트**

```bash
cd GIDO
cargo run -- muse evolve
cargo run -- muse evolve --domain testing
```

Expected: 진화 제안 출력

**Step 4: 커밋**

```bash
git add src/commands/muse.rs tests/muse/evolve_cli_test.rs
git commit -m "feat(muse): add evolve CLI command

- gido muse evolve: analyze all domains for evolution
- gido muse evolve --domain <name>: specific domain analysis
- Display proposals with instinct details
- Save to proposals.jsonl
- Show domain status if not ready"
```

---

## Task 7: Phase 6 완료 검증 (통합 테스트)

**Files:**
- Create: `GIDO/tests/phase6_integration_test.rs`

**Step 1: 통합 테스트 작성**

```rust
// tests/phase6_integration_test.rs
//! Phase 6 Instincts & Evolution 완료 검증

use gido::muse::instincts::{Instinct, InstinctStore, InstinctSource};
use gido::muse::domains::{Domain, DomainClusterer};
use gido::muse::evolve::EvolutionGenerator;
use gido::muse::security::SecurityFilter;
use tempfile::TempDir;

#[tokio::test]
async fn test_phase6_instinct_lifecycle() {
    let temp_dir = TempDir::new().unwrap();
    let store = InstinctStore::new(temp_dir.path());

    // 1. 본능 생성
    let instinct = Instinct::new(
        "test-001".to_string(),
        "testing".to_string(),
        "Write tests first".to_string(),
        0.8
    );
    store.save(&instinct).unwrap();

    // 2. 본능 로드
    let loaded = store.load("test-001").await.unwrap();
    assert_eq!(loaded.action, "Write tests first");

    // 3. 목록 조회
    let all = store.list_all().unwrap();
    assert_eq!(all.len(), 1);
}

#[test]
fn test_phase6_domain_clustering() {
    let clusterer = DomainClusterer::new();

    let instincts = vec![
        Instinct::new("i1".to_string(), "testing".to_string(), "TDD".to_string(), 0.8),
        Instinct::new("i2".to_string(), "testing".to_string(), "Unit".to_string(), 0.7),
        Instinct::new("i3".to_string(), "testing".to_string(), "Mock".to_string(), 0.7),
        Instinct::new("i4".to_string(), "testing".to_string(), "Assert".to_string(), 0.7),
        Instinct::new("i5".to_string(), "testing".to_string(), "Coverage".to_string(), 0.8),
    ];

    let clusters = clusterer.cluster(&instincts);

    // Testing 도메인에 5개 본능
    assert!(clusters.contains_key(&Domain::Testing));
    assert_eq!(clusters[&Domain::Testing].len(), 5);

    // 진화 가능 확인
    assert!(clusterer.is_evolution_ready(&Domain::Testing, &clusters));
}

#[test]
fn test_phase6_evolution_ready() {
    let generator = EvolutionGenerator::new();

    let instincts = vec![
        Instinct::new("i1".to_string(), "testing".to_string(), "TDD".to_string(), 0.8),
        Instinct::new("i2".to_string(), "testing".to_string(), "Unit".to_string(), 0.7),
        Instinct::new("i3".to_string(), "testing".to_string(), "Mock".to_string(), 0.7),
        Instinct::new("i4".to_string(), "testing".to_string(), "Assert".to_string(), 0.7),
        Instinct::new("i5".to_string(), "testing".to_string(), "Coverage".to_string(), 0.8),
    ];

    let proposals = generator.generate(&instincts);

    // 진화 제안 생성됨
    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].domain, Domain::Testing);
    assert_eq!(proposals[0].instinct_count, 5);
}

#[test]
fn test_phase6_security_filter() {
    let filter = SecurityFilter::new();

    let text_with_pii = "Contact admin@test.com for API key sk-proj-12345";

    assert!(filter.contains_pii(text_with_pii));
    assert!(!filter.is_safe_to_export(text_with_pii));

    let redacted = filter.redact_pii(text_with_pii);
    assert!(redacted.contains("[REDACTED]"));
}
```

**Step 2: 전체 테스트 실행**

```bash
cargo test
```

Expected:
- Phase 0: 10+ passed
- Phase 1: 15+ passed
- Phase 2: 20+ passed
- Phase 2.5: 10+ passed
- Phase 3: 15+ passed
- Phase 4: 12+ passed
- Phase 5: 12+ passed
- Phase 6: 10+ passed

**Step 3: 커버리지 확인**

```bash
cargo test --lib muse::instincts muse::domains muse::evolve muse::security -- --nocapture
```

Expected: 75%+ 커버리지

**Step 4: CLI 기능 확인**

```bash
# 전체 진화 워크플로우
cd GIDO
cargo run -- muse instincts list
cargo run -- muse evolve
cargo run -- muse evolve --domain testing
cargo run -- muse instincts export
```

Expected: 전체 워크플로우 작동

**Step 5: 최종 커밋**

```bash
git add tests/phase6_integration_test.rs
git commit -m "test(muse): add Phase 6 integration verification tests

Phase 6 Instincts & Evolution Complete:
✅ Instinct: save/load/list/delete learned patterns
✅ DomainClustering: group instincts by domain
✅ EvolutionGenerator: propose skills from clusters
✅ Export/Import: tar.gz team sharing
✅ SecurityFilter: PII detection and redaction
✅ CLI: evolve, instincts list/export commands

Test Results: 10+ passing, 75%+ coverage
PREREQUISITE satisfied (Phase 3 analyzers complete)
CAN START: Phase 7 (QMD Hybrid Search) or Phase 9 (MCP Server)"
```

---

## 다음 단계

Phase 6 완료 후:
1. **검토**: 코드 리뷰
2. **병합**: main 브랜치에 머지
3. **계속**: Phase 7 (QMD Hybrid Search) 또는 Phase 9 (MCP Server) 시작

**병렬 가능한 Phase:**
- Phase 7: QMD Hybrid Search (토큰 절감 92%)
- Phase 9: MCP Server (Claude Desktop 연동)

Phase 7 계획: `docs/plans/2026-02-08-muse-phase7-qmd.md`

---

## 검증 체크리스트

- [ ] 모든 단위 테스트 통과 (75%+ 커버리지)
- [ ] 통합 테스트 통과
- [ ] CLI `gido muse evolve` 명령어 정상 작동
- [ ] CLI `gido muse instincts list` 명령어 정상 작동
- [ ] CLI `gido muse instincts export` 명령어 정상 작동
- [ ] instincts/personal/*.json에 본능 저장됨
- [ ] 도메인 클러스터링 작동 (5+ 본능, 0.6+ 신뢰도)
- [ ] 진화 제안 생성됨
- [ ] Export/Import tar.gz 작동
- [ ] PII 필터링 작동 (이메일, API 키, 비밀번호)

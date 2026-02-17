//! Domain 관리 타입 정의
//!
//! 도메인, 의존성, 레지스트리, 컨텍스트 타입

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 의존성 타입
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum DependencyType {
    /// 다른 도메인을 사용 (호출)
    #[default]
    Uses,
    /// 다른 도메인을 확장
    Extends,
    /// 다른 도메인의 인터페이스 구현
    Implements,
}

impl DependencyType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "uses" => Some(Self::Uses),
            "extends" => Some(Self::Extends),
            "implements" => Some(Self::Implements),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Uses => "uses",
            Self::Extends => "extends",
            Self::Implements => "implements",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::Uses => "→",
            Self::Extends => "⇒",
            Self::Implements => "⊳",
        }
    }
}

/// 도메인 간 의존성
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainDependency {
    /// 대상 도메인 ID
    pub target: String,
    /// 의존성 타입
    #[serde(default)]
    pub dependency_type: DependencyType,
    /// 의존성 설명 (선택)
    pub description: Option<String>,
}

/// 도메인 정의
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Domain {
    /// 도메인 ID (고유 식별자)
    pub id: String,
    /// 도메인 설명
    pub description: String,
    /// 도메인 디렉토리 경로 (상대 경로)
    pub path: String,
    /// 연결된 스펙 ID 목록
    #[serde(default)]
    pub specs: Vec<String>,
    /// 의존성 목록
    #[serde(default)]
    pub dependencies: Vec<DomainDependency>,
    /// 태그
    #[serde(default)]
    pub tags: Vec<String>,
    /// 생성 시간
    pub created_at: String,
    /// 수정 시간
    pub updated_at: String,
}

impl Domain {
    /// 새 도메인 생성
    pub fn new(id: &str, description: &str) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        Self {
            id: id.to_string(),
            description: description.to_string(),
            path: crate::gido_paths::gido_dir()
                .join("domains")
                .join(id)
                .to_string_lossy()
                .to_string(),
            specs: Vec::new(),
            dependencies: Vec::new(),
            tags: Vec::new(),
            created_at: now.clone(),
            updated_at: now,
        }
    }

    /// 스펙 연결
    pub fn link_spec(&mut self, spec_id: &str) {
        if !self.specs.contains(&spec_id.to_string()) {
            self.specs.push(spec_id.to_string());
            self.touch();
        }
    }

    /// 스펙 연결 해제
    pub fn unlink_spec(&mut self, spec_id: &str) -> bool {
        if let Some(pos) = self.specs.iter().position(|s| s == spec_id) {
            self.specs.remove(pos);
            self.touch();
            true
        } else {
            false
        }
    }

    /// 의존성 추가
    pub fn add_dependency(
        &mut self,
        target: &str,
        dep_type: DependencyType,
        description: Option<String>,
    ) {
        // 기존 의존성 업데이트 또는 추가
        if let Some(dep) = self.dependencies.iter_mut().find(|d| d.target == target) {
            dep.dependency_type = dep_type;
            dep.description = description;
        } else {
            self.dependencies.push(DomainDependency {
                target: target.to_string(),
                dependency_type: dep_type,
                description,
            });
        }
        self.touch();
    }

    /// 의존성 제거
    pub fn remove_dependency(&mut self, target: &str) -> bool {
        if let Some(pos) = self.dependencies.iter().position(|d| d.target == target) {
            self.dependencies.remove(pos);
            self.touch();
            true
        } else {
            false
        }
    }

    /// 수정 시간 갱신
    fn touch(&mut self) {
        self.updated_at = chrono::Utc::now().to_rfc3339();
    }
}

/// 도메인 레지스트리 (모든 도메인 관리)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DomainRegistry {
    /// 도메인 맵 (ID → Domain)
    #[serde(default)]
    pub domains: HashMap<String, Domain>,
}

impl DomainRegistry {
    /// 새 레지스트리 생성
    pub fn new() -> Self {
        Self::default()
    }

    /// 도메인 추가
    pub fn add(&mut self, domain: Domain) {
        self.domains.insert(domain.id.clone(), domain);
    }

    /// 도메인 조회
    pub fn get(&self, id: &str) -> Option<&Domain> {
        self.domains.get(id)
    }

    /// 도메인 수정 가능 조회
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Domain> {
        self.domains.get_mut(id)
    }

    /// 도메인 삭제
    pub fn remove(&mut self, id: &str) -> Option<Domain> {
        self.domains.remove(id)
    }

    /// 도메인 존재 여부
    pub fn contains(&self, id: &str) -> bool {
        self.domains.contains_key(id)
    }

    /// 모든 도메인 ID 목록
    pub fn ids(&self) -> Vec<String> {
        self.domains.keys().cloned().collect()
    }

    /// 도메인 개수
    pub fn len(&self) -> usize {
        self.domains.len()
    }

    /// 비어있는지 확인
    pub fn is_empty(&self) -> bool {
        self.domains.is_empty()
    }

    /// 모든 도메인 목록 (정렬)
    pub fn list(&self) -> Vec<&Domain> {
        let mut domains: Vec<_> = self.domains.values().collect();
        domains.sort_by(|a, b| a.id.cmp(&b.id));
        domains
    }
}

/// 활성 도메인 컨텍스트
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DomainContext {
    /// 활성 도메인 ID 목록 (읽기/쓰기 가능)
    #[serde(default)]
    pub active_domains: Vec<String>,
    /// 읽기 전용 도메인 ID 목록
    #[serde(default)]
    pub read_only_domains: Vec<String>,
}

impl DomainContext {
    /// 새 컨텍스트 생성
    pub fn new() -> Self {
        Self::default()
    }

    /// 활성 도메인 설정
    pub fn set_active(&mut self, domains: Vec<String>) {
        self.active_domains = domains;
    }

    /// 활성 도메인 추가
    pub fn add_active(&mut self, domain: &str) {
        if !self.active_domains.contains(&domain.to_string()) {
            self.active_domains.push(domain.to_string());
        }
    }

    /// 활성 도메인 제거
    pub fn remove_active(&mut self, domain: &str) {
        self.active_domains.retain(|d| d != domain);
    }

    /// 읽기 전용 도메인 추가
    pub fn add_read_only(&mut self, domain: &str) {
        if !self.read_only_domains.contains(&domain.to_string()) {
            self.read_only_domains.push(domain.to_string());
        }
    }

    /// 컨텍스트 초기화
    pub fn clear(&mut self) {
        self.active_domains.clear();
        self.read_only_domains.clear();
    }

    /// 활성 여부 확인
    pub fn is_active(&self, domain: &str) -> bool {
        self.active_domains.contains(&domain.to_string())
    }

    /// 읽기 전용 여부 확인
    pub fn is_read_only(&self, domain: &str) -> bool {
        self.read_only_domains.contains(&domain.to_string())
    }
}

/// 도메인 그래프 엣지
#[derive(Debug, Clone)]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
    pub dep_type: DependencyType,
    pub description: Option<String>,
}

/// 사이클 감지 결과
#[derive(Debug, Clone)]
pub struct CycleResult {
    pub has_cycle: bool,
    pub cycles: Vec<Vec<String>>,
}

/// 그래프 검증 결과
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub cycles: Vec<Vec<String>>,
    pub orphan_specs: Vec<String>,
    pub missing_targets: Vec<(String, String)>, // (source, missing_target)
}

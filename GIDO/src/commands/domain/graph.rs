//! Domain 의존성 그래프
//!
//! Mermaid/DOT 그래프 생성, 사이클 감지, 위상 정렬

use super::helpers::{list_all_specs, load_registry};
use super::types::{CycleResult, DomainRegistry, GraphEdge};
use colored::Colorize;
use std::collections::{HashMap, HashSet, VecDeque};

/// 그래프 출력 포맷
#[derive(Debug, Clone, PartialEq)]
pub enum GraphFormat {
    Mermaid,
    Dot,
    Json,
}

impl GraphFormat {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "mermaid" => Some(Self::Mermaid),
            "dot" => Some(Self::Dot),
            "json" => Some(Self::Json),
            _ => None,
        }
    }
}

/// 그래프 생성 핸들러
pub fn handle_graph(format_str: &str, output: Option<&str>) -> Result<(), String> {
    let format = GraphFormat::from_str(format_str)
        .ok_or_else(|| format!("잘못된 포맷: {} (mermaid, dot, json 중 하나)", format_str))?;

    let registry = load_registry()?;

    if registry.is_empty() {
        println!("{} 등록된 도메인이 없습니다", "Info:".yellow());
        return Ok(());
    }

    let graph_content = match format {
        GraphFormat::Mermaid => generate_mermaid(&registry),
        GraphFormat::Dot => generate_dot(&registry),
        GraphFormat::Json => generate_json(&registry)?,
    };

    if let Some(path) = output {
        std::fs::write(path, &graph_content).map_err(|e| format!("파일 저장 실패: {}", e))?;
        println!("{} 그래프를 저장했습니다: {}", "Saved".green().bold(), path);
    } else {
        println!("{}", graph_content);
    }

    Ok(())
}

/// Mermaid 그래프 생성
fn generate_mermaid(registry: &DomainRegistry) -> String {
    let mut lines = vec!["graph TD".to_string()];

    // 노드 정의
    for domain in registry.list() {
        let spec_count = domain.specs.len();
        let label = if spec_count > 0 {
            format!("{}[{}<br/>specs: {}]", domain.id, domain.id, spec_count)
        } else {
            format!("{}[{}]", domain.id, domain.id)
        };
        lines.push(format!("    {}", label));
    }

    lines.push(String::new());

    // 엣지 정의
    for domain in registry.list() {
        for dep in &domain.dependencies {
            let arrow = match dep.dependency_type.as_str() {
                "uses" => "-->",
                "extends" => "-.->",
                "implements" => "==>",
                _ => "-->",
            };
            let label = dep
                .description
                .as_ref()
                .map(|s| format!("|{}|", s))
                .unwrap_or_default();
            lines.push(format!("    {}{}{}{}", domain.id, arrow, label, dep.target));
        }
    }

    lines.join("\n")
}

/// DOT 그래프 생성
fn generate_dot(registry: &DomainRegistry) -> String {
    let mut lines = vec![
        "digraph DomainGraph {".to_string(),
        "    rankdir=LR;".to_string(),
        "    node [shape=box, style=rounded];".to_string(),
        String::new(),
    ];

    // 노드 정의
    for domain in registry.list() {
        let spec_count = domain.specs.len();
        let label = if spec_count > 0 {
            format!("{}\\nspecs: {}", domain.id, spec_count)
        } else {
            domain.id.clone()
        };
        lines.push(format!("    \"{}\" [label=\"{}\"];", domain.id, label));
    }

    lines.push(String::new());

    // 엣지 정의
    for domain in registry.list() {
        for dep in &domain.dependencies {
            let style = match dep.dependency_type.as_str() {
                "uses" => "",
                "extends" => ", style=dashed",
                "implements" => ", style=bold",
                _ => "",
            };
            let label = dep
                .description
                .as_ref()
                .map(|s| format!(", label=\"{}\"", s))
                .unwrap_or_default();
            lines.push(format!(
                "    \"{}\" -> \"{}\" [{}{}{}];",
                domain.id,
                dep.target,
                dep.dependency_type.as_str(),
                style,
                label,
            ));
        }
    }

    lines.push("}".to_string());
    lines.join("\n")
}

/// JSON 그래프 생성
fn generate_json(registry: &DomainRegistry) -> Result<String, String> {
    let edges: Vec<GraphEdge> = registry
        .list()
        .iter()
        .flat_map(|d| {
            d.dependencies.iter().map(move |dep| GraphEdge {
                from: d.id.clone(),
                to: dep.target.clone(),
                dep_type: dep.dependency_type.clone(),
                description: dep.description.clone(),
            })
        })
        .collect();

    let output = serde_json::json!({
        "nodes": registry.list().iter().map(|d| {
            serde_json::json!({
                "id": d.id,
                "description": d.description,
                "specs": d.specs,
                "tags": d.tags,
            })
        }).collect::<Vec<_>>(),
        "edges": edges.iter().map(|e| {
            serde_json::json!({
                "from": e.from,
                "to": e.to,
                "type": e.dep_type.as_str(),
                "description": e.description,
            })
        }).collect::<Vec<_>>(),
    });

    serde_json::to_string_pretty(&output).map_err(|e| format!("JSON 변환 실패: {}", e))
}

/// 사이클 감지 (Tarjan의 강결합 요소 알고리즘 기반 DFS)
pub fn detect_cycles(registry: &DomainRegistry) -> Result<CycleResult, String> {
    let mut visited = HashSet::new();
    let mut rec_stack = HashSet::new();
    let mut path = Vec::new();
    let mut cycles = Vec::new();

    fn dfs(
        node: &str,
        registry: &DomainRegistry,
        visited: &mut HashSet<String>,
        rec_stack: &mut HashSet<String>,
        path: &mut Vec<String>,
        cycles: &mut Vec<Vec<String>>,
    ) {
        visited.insert(node.to_string());
        rec_stack.insert(node.to_string());
        path.push(node.to_string());

        if let Some(domain) = registry.get(node) {
            for dep in &domain.dependencies {
                if !visited.contains(&dep.target) {
                    dfs(&dep.target, registry, visited, rec_stack, path, cycles);
                } else if rec_stack.contains(&dep.target) {
                    // 사이클 발견
                    if let Some(start) = path.iter().position(|p| p == &dep.target) {
                        let mut cycle = path[start..].to_vec();
                        cycle.push(dep.target.clone());
                        cycles.push(cycle);
                    }
                }
            }
        }

        path.pop();
        rec_stack.remove(node);
    }

    for domain in registry.list() {
        if !visited.contains(&domain.id) {
            dfs(
                &domain.id,
                registry,
                &mut visited,
                &mut rec_stack,
                &mut path,
                &mut cycles,
            );
        }
    }

    Ok(CycleResult {
        has_cycle: !cycles.is_empty(),
        cycles,
    })
}

/// 위상 정렬 (Kahn's Algorithm)
/// A depends on B (A → B) means B must be built before A
pub fn topological_sort(registry: &DomainRegistry) -> Result<Vec<String>, String> {
    // 모든 노드 초기화
    let mut in_degree: HashMap<String, usize> = HashMap::new();
    let mut dependents: HashMap<String, Vec<String>> = HashMap::new();

    for domain in registry.list() {
        in_degree.entry(domain.id.clone()).or_insert(0);
        dependents.entry(domain.id.clone()).or_default();
    }

    // A → B (A depends on B) 이면 A의 진입 차수 증가, B의 dependents에 A 추가
    for domain in registry.list() {
        for dep in &domain.dependencies {
            // domain.id가 dep.target에 의존
            *in_degree.entry(domain.id.clone()).or_insert(0) += 1;
            dependents
                .entry(dep.target.clone())
                .or_default()
                .push(domain.id.clone());
        }
    }

    // 진입 차수가 0인 노드부터 시작 (의존성 없는 노드)
    let mut queue: VecDeque<String> = in_degree
        .iter()
        .filter(|(_, &deg)| deg == 0)
        .map(|(id, _)| id.clone())
        .collect();

    let mut result = Vec::new();

    while let Some(node) = queue.pop_front() {
        result.push(node.clone());

        // 이 노드에 의존하는 노드들의 진입 차수 감소
        if let Some(deps) = dependents.get(&node) {
            for dependent in deps {
                if let Some(degree) = in_degree.get_mut(dependent) {
                    *degree = degree.saturating_sub(1);
                    if *degree == 0 {
                        queue.push_back(dependent.clone());
                    }
                }
            }
        }
    }

    if result.len() != registry.len() {
        return Err("그래프에 사이클이 있어 위상 정렬이 불가능합니다".to_string());
    }

    Ok(result)
}

/// 도메인 구조 검증
pub fn handle_validate() -> Result<(), String> {
    let registry = load_registry()?;

    if registry.is_empty() {
        println!("{} 등록된 도메인이 없습니다", "Info:".yellow());
        return Ok(());
    }

    println!("{} 도메인 구조 검증", "Validating".cyan().bold());
    println!();

    let mut is_valid = true;

    // 1. 사이클 검사
    let cycle_result = detect_cycles(&registry)?;
    if cycle_result.has_cycle {
        is_valid = false;
        println!("  {} 의존성 사이클 감지", "✗".red());
        for cycle in &cycle_result.cycles {
            println!("    {} {}", "Cycle:".red(), cycle.join(" → "));
        }
    } else {
        println!("  {} 사이클 없음", "✓".green());
    }

    // 2. 존재하지 않는 의존성 대상 검사
    let mut missing_targets = Vec::new();
    for domain in registry.list() {
        for dep in &domain.dependencies {
            if !registry.contains(&dep.target) {
                missing_targets.push((domain.id.clone(), dep.target.clone()));
            }
        }
    }

    if !missing_targets.is_empty() {
        is_valid = false;
        println!("  {} 존재하지 않는 의존성 대상", "✗".red());
        for (source, target) in &missing_targets {
            println!("    {} {} → {}", "누락:".red(), source, target);
        }
    } else {
        println!("  {} 모든 의존성 대상 존재", "✓".green());
    }

    // 3. 고아 스펙 검사 (어느 도메인에도 연결되지 않은 스펙)
    let all_specs = list_all_specs()?;
    let linked_specs: HashSet<_> = registry
        .list()
        .iter()
        .flat_map(|d| d.specs.iter().cloned())
        .collect();

    let orphan_specs: Vec<_> = all_specs
        .iter()
        .filter(|s| !linked_specs.contains(*s))
        .cloned()
        .collect();

    if !orphan_specs.is_empty() {
        println!(
            "  {} 도메인에 연결되지 않은 스펙 ({}개)",
            "!".yellow(),
            orphan_specs.len()
        );
        for spec in &orphan_specs {
            println!("    {} {}", "•".yellow(), spec);
        }
    } else {
        println!("  {} 모든 스펙이 도메인에 연결됨", "✓".green());
    }

    // 4. 빌드 순서 출력
    println!();
    if let Ok(order) = topological_sort(&registry) {
        println!("  {} 빌드 순서:", "빌드 순서".cyan());
        for (i, domain) in order.iter().enumerate() {
            println!("    {}. {}", i + 1, domain);
        }
    }

    println!();
    if is_valid {
        println!("{} 도메인 구조가 유효합니다", "유효함".green().bold());
    } else {
        println!("{} 도메인 구조에 문제가 있습니다", "잘못됨".red().bold());
    }

    Ok(())
}

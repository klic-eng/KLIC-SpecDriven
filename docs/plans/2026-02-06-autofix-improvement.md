# LLM Autofix Improvement Plan

**Version**: 1.0
**Date**: 2026-02-06
**Status**: Proposal

## Current State

The `autofix` module already implements:
- **Evaluator-Optimizer Pattern**: Iterative fix cycle with evaluation
- **Multiple Evaluators**: EARS, RFC 2119, Gap analysis
- **Configurable Targets**: `--until 90` for target match rate
- **Dry Run Mode**: Preview changes without applying
- **Report Generation**: JSON/Markdown output

## Proposed Improvements

### 1. Enhanced Gap Analysis

**Current**: Simple keyword matching for requirement-to-code mapping

**Proposed**: AST-based semantic analysis

```rust
// New: SemanticGapAnalyzer
pub struct SemanticGapAnalyzer {
    ast_cache: HashMap<String, CodeAst>,
    embedding_cache: HashMap<String, Embedding>,
}

impl SemanticGapAnalyzer {
    pub fn analyze_semantic_gap(&self, spec: &Spec, code: &Codebase) -> GapReport {
        // Use embeddings to find semantic similarity
        // between requirements and code functions
        let similarities = self.compute_semantic_similarity(spec, code);

        GapReport {
            semantic_match_rate: similarities.avg(),
            matched_requirements: similarities.above_threshold(0.8),
            unmatched_requirements: similarities.below_threshold(0.5),
        }
    }
}
```

### 2. Adaptive Iteration Strategy

**Current**: Fixed max_iterations (5)

**Proposed**: Adaptive stopping criteria

```rust
pub struct AdaptiveIterationConfig {
    pub min_iterations: u32,
    pub max_iterations: u32,
    pub convergence_threshold: f64,  // Stop if improvement < 1% for 3 iterations
    pub target_rate: u32,
}

impl AdaptiveIterationConfig {
    pub fn should_continue(&self, history: &[IterationResult]) -> bool {
        if history.len() < self.min_iterations as usize {
            return true;
        }
        if history.len() >= self.max_iterations as usize {
            return false;
        }

        // Check convergence
        let recent = &history[history.len().saturating_sub(3)..];
        let improvement = recent.last().unwrap().gap_score - recent.first().unwrap().gap_score;

        improvement > self.convergence_threshold
    }
}
```

### 3. Multi-Evaluator Strategy

**Current**: Single evaluator (gap, ears, rfc, or all)

**Proposed**: Weighted multi-evaluator scoring

```rust
pub struct MultiEvaluator {
    evaluators: Vec<Box<dyn Evaluator>>,
    weights: Vec<f64>,
}

impl MultiEvaluator {
    pub fn evaluate(&self, spec: &Spec) -> MultiEvalResult {
        let scores: Vec<_> = self.evaluators
            .iter()
            .map(|e| e.evaluate(spec))
            .collect();

        let weighted_score: f64 = scores.iter()
            .zip(&self.weights)
            .map(|(s, w)| s.score * w)
            .sum();

        MultiEvalResult {
            overall_score: weighted_score,
            individual_scores: scores,
            recommended_fixes: self.recommend_fixes(&scores),
        }
    }
}
```

### 4. LLM Prompt Optimization

**Current**: Generic prompt for all fixes

**Proposed**: Context-aware prompts

```rust
pub struct PromptBuilder {
    pub template: PromptTemplate,
    pub examples: Vec<FixExample>,
}

impl PromptBuilder {
    pub fn build_for_issue(&self, issue: &Issue) -> String {
        match issue.category {
            IssueCategory::EarsSyntax => self.build_ears_prompt(issue),
            IssueCategory::RfcKeyword => self.build_rfc_prompt(issue),
            IssueCategory::MissingMapping => self.build_mapping_prompt(issue),
        }
    }

    fn build_ears_prompt(&self, issue: &Issue) -> String {
        format!(
            "Fix the following requirement to use EARS format:

Current: {current}

Context:
- The requirement describes: {intent}
- It should be: {earstype}

Expected format:
WHEN <condition> THE SYSTEM SHALL <action>

Output only the corrected requirement.",
            current = issue.text,
            intent = issue.intent,
            earstype = issue.ears_type,
        )
    }
}
```

### 5. Incremental Fix Strategy

**Current**: Fix all issues in each iteration

**Proposed**: Prioritized incremental fixes

```rust
pub enum FixStrategy {
    /// Fix all issues at once (current)
    AllAtOnce,

    /// Fix critical first, then medium, then low
    Prioritized {
        order: Vec<Severity>,
    },

    /// Fix one category at a time
    Incremental {
        categories: Vec<IssueCategory>,
    },

    /// Fix issues with highest impact first
    ImpactDriven {
        impact_fn: Box<dyn Fn(&Issue) -> f64>,
    },
}
```

### 6. Validation & Rollback

**Current**: No validation after fix

**Proposed**: Post-fix validation with rollback

```rust
pub struct ValidatedAutofix {
    backup_dir: PathBuf,
}

impl ValidatedAutofix {
    pub fn fix_with_validation(&self, spec: &mut Spec) -> Result<FixResult, String> {
        // 1. Backup original
        let backup = self.backup_spec(spec)?;

        // 2. Apply fixes
        self.apply_fixes(spec)?;

        // 3. Validate
        let validation = self.validate(spec)?;
        if !validation.passed {
            // Rollback
            self.restore_from_backup(backup)?;
            return Err(format!("Validation failed: {}", validation.errors.join(", ")));
        }

        Ok(FixResult {
            success: true,
            validation,
            backup_path: backup,
        })
    }
}
```

### 7. Parallel Processing

**Current**: Sequential spec processing

**Proposed**: Parallel multi-spec autofix

```rust
pub async fn fix_multiple_specs_parallel(
    specs: Vec<PathBuf>,
    config: AutofixConfig,
) -> Vec<Result<IterationSummary, String>> {
    use futures::future::join_all;

    let tasks: Vec<_> = specs.into_iter()
        .map(|spec| {
            let config = config.clone();
            tokio::spawn(async move {
                run_iteration_cycle(&spec, &config).await
            })
        })
        .collect();

    let results = join_all(tasks).await;
    results.into_iter().map(|r| r.unwrap()).collect()
}
```

## Implementation Timeline

| Phase | Feature | Version |
|-------|---------|---------|
| 1 | Adaptive iteration strategy | v0.3.0 |
| 2 | Multi-evaluator strategy | v0.3.0 |
| 3 | Enhanced gap analysis (semantic) | v0.4.0 |
| 4 | LLM prompt optimization | v0.4.0 |
| 5 | Validation & rollback | v0.4.0 |
| 6 | Parallel processing | v0.5.0 |
| 7 | Incremental fix strategy | v0.5.0 |

## API Examples

### v0.3.0: Adaptive Iteration

```bash
# New adaptive mode (default)
gido autofix fix user-auth --until 90 --adaptive

# Explicit configuration
gido autofix fix --adaptive \
  --min-iterations 2 \
  --max-iterations 10 \
  --convergence 0.01 \
  --until 90
```

### v0.4.0: Multi-Evaluator

```bash
# Weighted evaluators
gido autofix fix --multi-evaluator \
  --evaluator ears:0.3 \
  --evaluator rfc:0.3 \
  --evaluator gap:0.4
```

### v0.5.0: Parallel Processing

```bash
# Fix all specs in parallel
gido autofix fix --parallel --jobs 4
```

## Code Structure

```
src/commands/autofix.rs (current)
├── evaluators/
│   ├── mod.rs
│   ├── ears_evaluator.rs
│   ├── rfc_evaluator.rs
│   ├── gap_evaluator.rs
│   └── multi_evaluator.rs (new)
├── strategies/
│   ├── mod.rs
│   ├── adaptive.rs (new)
│   ├── incremental.rs (new)
│   └── prioritized.rs (new)
├── validation/
│   ├── mod.rs
│   ├── validator.rs (new)
│   └── rollback.rs (new)
└── llm/
    ├── mod.rs
    ├── prompt_builder.rs (new)
    └── examples.rs (new)
```

## Testing Strategy

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adaptive_iteration_converges() {
        let config = AdaptiveIterationConfig {
            min_iterations: 2,
            max_iterations: 10,
            convergence_threshold: 0.01,
            target_rate: 90,
        };

        let history = vec![
            IterationResult { gap_score: 0.70, ... },
            IterationResult { gap_score: 0.80, ... },
            IterationResult { gap_score: 0.85, ... },
            IterationResult { gap_score: 0.851, ... }, // Converged
        ];

        assert!(!config.should_continue(&history));
    }

    #[test]
    fn test_multi_evaluator_weights() {
        let multi = MultiEvaluator::new()
            .with_evaluator(Box::new(EarsEvaluator::new()), 0.3)
            .with_evaluator(Box::new(RfcEvaluator::new()), 0.3)
            .with_evaluator(Box::new(GapEvaluator::new()), 0.4);

        let result = multi.evaluate(&spec);
        assert_eq!(result.overall_score, 0.82); // Weighted avg
    }
}
```

## Performance Targets

| Metric | Current | Target (v0.4.0) |
|--------|---------|-----------------|
| Gap analysis accuracy | ~70% | 85% |
| Fix success rate | ~60% | 80% |
| Avg iterations to converge | 3.5 | 2.5 |
| Multi-spec processing | Sequential | 4x parallel |

## References

- [Current autofix.rs](../../src/commands/autofix.rs)
- [Gap analysis](../../src/commands/gap.rs)
- [LLM client](../../src/llm/mod.rs)
- [Service Layer](../../src/services/)

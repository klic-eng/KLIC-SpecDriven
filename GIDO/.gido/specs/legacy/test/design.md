---
spec_id: "test"
version: "1.0.0"
---

# Test - 설계 문서

## 1. 아키텍처

```mermaid
graph TD
    subgraph System["시스템 구조"]
        M0["Types"]
        M1["Markdown"]
        M2["Framework"]
        M3["Generator"]
    end
```

## 2. 파일 구조

```
src/reverse/framework.rs
src/reverse/generator.rs
src/reverse/markdown.rs
src/reverse/mod.rs
src/reverse/types.rs
```

## 3. 데이터 모델

> 역공학으로 추출된 데이터 구조입니다. 상세 정의는 소스 코드를 참조하세요.

### FrameworkFilter

> Source: `src/reverse/framework.rs`

### SpecGenerator

> Source: `src/reverse/generator.rs`

### GeneratedRequirement

> Source: `src/reverse/types.rs`

### RequirementSource

> Source: `src/reverse/types.rs`

### GeneratedSpec

> Source: `src/reverse/types.rs`


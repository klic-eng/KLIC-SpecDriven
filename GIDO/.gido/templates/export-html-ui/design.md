# HTML Export UI Enhancement - 설계 문서

---
spec_id: "export-html-ui"
phase: "design"
version: "1.0.0"
created_at: "2026-01-25"
updated_at: "2026-01-26"

# 자동화용 컴포넌트 테이블
components:
  - { id: COMP-001, name: MarkdownParser, type: parser, status: pending }
  - { id: COMP-002, name: HTMLRenderer, type: renderer, status: pending }
  - { id: COMP-003, name: MermaidDetector, type: utility, status: pending }
  - { id: COMP-004, name: TOCGenerator, type: utility, status: pending }

# 파일 매핑
file_mapping:
  - { component: COMP-001, path: "src/commands/export/markdown.rs" }
  - { component: COMP-002, path: "src/commands/export/html.rs" }
  - { component: COMP-003, path: "src/commands/export/html.rs" }
  - { component: COMP-004, path: "src/commands/export/html.rs" }

# 의존성
dependencies:
  external: ["pulldown-cmark"]
  internal: ["export.rs"]
---

## 1. 시스템 아키텍처

```mermaid
graph TB
    subgraph "GIDO CLI"
        CMD[export.rs]
        PARSE[Markdown Parser]
        RENDER[HTML Renderer]
        MERMAID[Mermaid Detector]
        TOC[TOC Generator]
    end

    subgraph "Input Files"
        REQ[requirements.md]
        DES[design.md]
        TASK[tasks.md]
        STAT[status.toml]
    end

    subgraph "Output"
        HTML[Enhanced HTML]
        CDN[CDN Resources]
    end

    REQ --> PARSE
    DES --> PARSE
    TASK --> PARSE
    STAT --> CMD

    PARSE --> MERMAID
    PARSE --> TOC
    MERMAID --> RENDER
    TOC --> RENDER
    RENDER --> HTML
    HTML --> CDN
```

## 2. 컴포넌트 설계

### 2.1 Markdown 파서 개선

현재 `simple_md_to_html()` 함수의 한계:
- 테이블 파싱 미지원
- 중첩 리스트 미지원
- Mermaid 코드 블록 미인식

**개선 방안**: `pulldown-cmark` 크레이트 도입

```rust
use pulldown_cmark::{Parser, Options, html};

fn enhanced_md_to_html(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(markdown, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    // Mermaid 블록 후처리
    post_process_mermaid(&html_output)
}
```

### 2.2 Mermaid 감지 및 렌더링

```rust
fn post_process_mermaid(html: &str) -> String {
    // <pre><code class="language-mermaid"> 패턴 감지
    let re = Regex::new(r#"<pre><code class="language-mermaid">([\s\S]*?)</code></pre>"#).unwrap();

    re.replace_all(html, |caps: &Captures| {
        let diagram = html_decode(&caps[1]);
        format!(r#"<div class="mermaid">{}</div>"#, diagram)
    }).to_string()
}

fn include_mermaid_script(has_mermaid: bool) -> String {
    if has_mermaid {
        r#"<script src="https://cdn.jsdelivr.net/npm/mermaid/dist/mermaid.min.js"></script>
<script>mermaid.initialize({startOnLoad: true, theme: 'default'});</script>"#.to_string()
    } else {
        String::new()
    }
}
```

### 2.3 TOC 자동 생성

```rust
fn generate_toc(content: &str) -> String {
    let re = Regex::new(r"^(#{1,3})\s+(.+)$").unwrap();
    let mut toc = String::from("<nav class=\"toc\">\n<h2>목차</h2>\n<ul>\n");

    for cap in re.captures_iter(content) {
        let level = cap[1].len();
        let title = &cap[2];
        let id = slugify(title);
        let indent = "  ".repeat(level - 1);
        toc.push_str(&format!("{}<li><a href=\"#{}\">{}</a></li>\n", indent, id, title));
    }

    toc.push_str("</ul>\n</nav>\n");
    toc
}

fn slugify(text: &str) -> String {
    text.to_lowercase()
        .replace(' ', "-")
        .replace(|c: char| !c.is_alphanumeric() && c != '-', "")
}
```

### 2.4 요구사항 카드 개선

```rust
fn render_requirement_card(id: &str, req_type: &str, description: &str) -> String {
    // RFC 2119 키워드 강조
    let desc = highlight_rfc2119(description);

    // GIDO Style 색상 매핑
    let (bg_class, border_color) = match req_type {
        "G-FUN" => ("req-fun", "#4CAF50"),
        "G-OPS" => ("req-ops", "#FF9800"),
        "G-BIZ" => ("req-biz", "#2196F3"),
        "G-DAT" => ("req-dat", "#9C27B0"),
        _ => ("req-default", "#666"),
    };

    format!(r#"
<div class="requirement {}" style="border-left-color: {}">
    <div class="req-header">
        <span class="req-id">{}</span>
        <span class="req-type" style="background: {}">{}</span>
    </div>
    <div class="req-body">{}</div>
</div>
"#, bg_class, border_color, id, border_color, req_type, desc)
}

fn highlight_rfc2119(text: &str) -> String {
    text.replace("MUST", "<strong class=\"rfc-must\">MUST</strong>")
        .replace("SHALL", "<strong class=\"rfc-must\">SHALL</strong>")
        .replace("SHOULD", "<strong class=\"rfc-should\">SHOULD</strong>")
        .replace("MAY", "<strong class=\"rfc-may\">MAY</strong>")
}
```

## 3. HTML 템플릿 구조

```html
<!DOCTYPE html>
<html lang="ko" data-theme="{theme}">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <meta name="description" content="{spec_description}">
    <meta name="generator" content="GIDO CLI">
    <title>{spec_name} - GIDO Spec</title>
    <style>{inline_css}</style>
</head>
<body>
    <header class="spec-header">
        <h1>{spec_name}</h1>
        <div class="spec-meta">
            <span class="status">{status}</span>
            <span class="date">Generated: {date}</span>
        </div>
    </header>

    <nav class="toc">
        {toc_content}
    </nav>

    <main class="spec-content">
        <section class="requirements">
            <h2>Requirements</h2>
            {requirements_html}
        </section>

        <section class="design">
            <h2>Design</h2>
            {design_html}
        </section>

        <section class="tasks">
            <h2>Tasks</h2>
            {tasks_html}
        </section>
    </main>

    <footer class="spec-footer">
        <p>Generated by GIDO CLI - Spec-Driven Development</p>
    </footer>

    {mermaid_script}
</body>
</html>
```

## 4. CSS 설계

### 4.1 라이트/다크 테마 변수

```css
:root {
    /* Light Theme (default) */
    --bg-primary: #ffffff;
    --bg-secondary: #f8f9fa;
    --text-primary: #333333;
    --text-secondary: #666666;
    --border-color: #e0e0e0;
    --accent-color: #4a90d9;

    /* GIDO Style Colors */
    --color-fun: #4CAF50;
    --color-ops: #FF9800;
    --color-biz: #2196F3;
    --color-dat: #9C27B0;

    /* RFC 2119 */
    --color-must: #e53935;
    --color-should: #fb8c00;
    --color-may: #43a047;
}

[data-theme="dark"] {
    --bg-primary: #1a1a2e;
    --bg-secondary: #2d2d44;
    --text-primary: #eaeaea;
    --text-secondary: #b0b0b0;
    --border-color: #404060;
}
```

### 4.2 반응형 레이아웃

```css
/* Mobile first */
.spec-content {
    padding: 1rem;
    max-width: 100%;
}

.toc {
    position: relative;
    padding: 1rem;
    margin-bottom: 2rem;
}

/* Tablet */
@media (min-width: 768px) {
    .spec-content {
        padding: 2rem;
        max-width: 768px;
        margin: 0 auto;
    }
}

/* Desktop */
@media (min-width: 1024px) {
    body {
        display: grid;
        grid-template-columns: 250px 1fr;
        gap: 2rem;
    }

    .toc {
        position: sticky;
        top: 1rem;
        height: fit-content;
    }

    .spec-content {
        max-width: 900px;
    }
}
```

### 4.3 요구사항 카드 스타일

```css
.requirement {
    background: var(--bg-secondary);
    border-left: 4px solid var(--accent-color);
    border-radius: 8px;
    padding: 1rem 1.5rem;
    margin: 1rem 0;
    transition: box-shadow 0.2s;
}

.requirement:hover {
    box-shadow: 0 4px 12px rgba(0,0,0,0.1);
}

.req-header {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-bottom: 0.75rem;
}

.req-id {
    font-family: 'JetBrains Mono', monospace;
    font-weight: 600;
    color: var(--accent-color);
}

.req-type {
    display: inline-block;
    padding: 0.25rem 0.75rem;
    border-radius: 9999px;
    font-size: 0.75rem;
    font-weight: 500;
    color: white;
}

/* RFC 2119 키워드 */
.rfc-must { color: var(--color-must); font-weight: 700; }
.rfc-should { color: var(--color-should); font-weight: 600; }
.rfc-may { color: var(--color-may); font-weight: 500; }
```

### 4.4 테이블 스타일

```css
table {
    width: 100%;
    border-collapse: collapse;
    margin: 1rem 0;
    font-size: 0.9rem;
}

th, td {
    padding: 0.75rem 1rem;
    text-align: left;
    border-bottom: 1px solid var(--border-color);
}

th {
    background: var(--bg-secondary);
    font-weight: 600;
}

tr:hover {
    background: var(--bg-secondary);
}

/* 반응형 테이블 */
@media (max-width: 768px) {
    table {
        display: block;
        overflow-x: auto;
        white-space: nowrap;
    }
}
```

## 5. JavaScript 기능

### 5.1 TOC 스무스 스크롤

```javascript
document.querySelectorAll('.toc a').forEach(anchor => {
    anchor.addEventListener('click', function(e) {
        e.preventDefault();
        const target = document.querySelector(this.getAttribute('href'));
        if (target) {
            target.scrollIntoView({ behavior: 'smooth', block: 'start' });
        }
    });
});
```

### 5.2 Mermaid 초기화

```javascript
document.addEventListener('DOMContentLoaded', () => {
    if (typeof mermaid !== 'undefined') {
        mermaid.initialize({
            startOnLoad: true,
            theme: document.documentElement.dataset.theme === 'dark' ? 'dark' : 'default',
            securityLevel: 'loose'
        });
    }
});
```

### 5.3 인쇄 최적화

```javascript
window.addEventListener('beforeprint', () => {
    // Mermaid SVG 확장
    document.querySelectorAll('.mermaid svg').forEach(svg => {
        svg.style.maxWidth = 'none';
    });
});
```

## 6. 파일 구조 변경

```
GIDO/src/commands/
├── export.rs          # 메인 export 핸들러
├── export/
│   ├── mod.rs         # 모듈 정의
│   ├── html.rs        # HTML 생성 (개선)
│   ├── json.rs        # JSON 생성
│   ├── markdown.rs    # Markdown 병합
│   ├── csv.rs         # CSV 생성
│   └── templates/
│       ├── base.html  # 기본 HTML 템플릿
│       ├── light.css  # 라이트 테마 CSS
│       └── dark.css   # 다크 테마 CSS
```

## 7. Cargo.toml 변경

```toml
[dependencies]
# 기존 의존성
clap = { version = "4.5", features = ["derive"] }
colored = "2.1"
regex = "1.10"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
toml = "0.8"

# 추가 의존성
pulldown-cmark = "0.10"  # Markdown 파싱

[features]
default = []
syntax-highlight = ["syntect"]  # 선택적 구문 강조

[dependencies.syntect]
version = "5.2"
optional = true
```

## 8. 테스트 계획

### 8.1 단위 테스트

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_markdown_table_parsing() {
        let md = "| A | B |\n|---|---|\n| 1 | 2 |";
        let html = enhanced_md_to_html(md);
        assert!(html.contains("<table>"));
        assert!(html.contains("<th>A</th>"));
    }

    #[test]
    fn test_mermaid_detection() {
        let content = "```mermaid\ngraph TD\n```";
        assert!(detect_mermaid_blocks(content));
    }

    #[test]
    fn test_toc_generation() {
        let content = "# Title\n## Section 1\n## Section 2";
        let toc = generate_toc(content);
        assert!(toc.contains("href=\"#title\""));
        assert!(toc.contains("href=\"#section-1\""));
    }

    #[test]
    fn test_rfc2119_highlight() {
        let text = "THE SYSTEM MUST do something";
        let highlighted = highlight_rfc2119(text);
        assert!(highlighted.contains("class=\"rfc-must\""));
    }
}
```

### 8.2 통합 테스트

```rust
#[test]
fn test_full_html_generation() {
    let spec_dir = PathBuf::from("test_fixtures/sample-spec");
    let html = generate_html(&spec_dir, "sample-spec", "light").unwrap();

    // 기본 구조 검증
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("<title>sample-spec - GIDO Spec</title>"));

    // 테이블 렌더링 검증
    assert!(html.contains("<table>"));

    // Mermaid 스크립트 포함 검증
    assert!(html.contains("mermaid.min.js"));

    // TOC 검증
    assert!(html.contains("class=\"toc\""));

    // GIDO 브랜딩 검증
    assert!(html.contains("Generated by GIDO CLI"));
}
```

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-01-25 | 초안 작성 | GIDO SPEC Builder |

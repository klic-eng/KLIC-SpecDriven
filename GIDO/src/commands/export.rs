//! Export - 스펙 내보내기 모듈
//!
//! 스펙을 다양한 형식으로 내보냅니다.
//! GIDO Style ID: G-FUN-*, G-OPS-*, G-BIZ-*, G-DAT-*
//! EARS 형식: WHEN [조건] THE SYSTEM SHALL [행동] (MUST/SHOULD/MAY)
//!
//! 서브커맨드:
//! - html: HTML 형식 (pulldown-cmark 기반, Mermaid.js 지원)
//! - json: JSON 형식
//! - markdown: Markdown 병합
//! - csv: CSV 요구사항 목록

use clap::Subcommand;
use colored::Colorize;
use pulldown_cmark::{Parser, Options, Event, Tag, TagEnd, CodeBlockKind, HeadingLevel};
use regex::Regex;
use std::fs;
use std::path::PathBuf;

/// 스펙 디렉토리 찾기 (.gido/specs 우선, .specs 폴백)
fn find_specs_dir() -> PathBuf {
    let current = std::env::current_dir().unwrap_or_default();

    // .gido/specs 확인
    let gido_specs = current.join(".gido").join("specs");
    if gido_specs.exists() {
        return gido_specs;
    }

    // GIDO/.gido/specs 확인 (개발 환경)
    let dev_specs = current.join("GIDO").join(".gido").join("specs");
    if dev_specs.exists() {
        return dev_specs;
    }

    // .specs 확인 (레거시)
    let legacy_specs = current.join(".specs");
    if legacy_specs.exists() {
        return legacy_specs;
    }

    // 기본값: .gido/specs
    gido_specs
}

/// Export 액션
#[derive(Subcommand, Clone)]
pub enum ExportAction {
    /// HTML로 내보내기
    Html {
        /// 스펙 이름 (없으면 전체)
        name: Option<String>,

        /// 출력 파일/디렉토리
        #[arg(short, long)]
        output: Option<String>,

        /// 색상 모드 (light, dark)
        #[arg(long, default_value = "light")]
        theme: String,

        /// 테마 이름 (.gido/themes/ 디렉토리에서 로드)
        #[arg(long, default_value = "default")]
        theme_name: String,

        /// TOC 포함
        #[arg(long)]
        toc: bool,
    },
    /// JSON으로 내보내기
    Json {
        /// 스펙 이름 (없으면 전체)
        name: Option<String>,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,

        /// 들여쓰기 (pretty print)
        #[arg(long)]
        pretty: bool,
    },
    /// Markdown 병합
    Markdown {
        /// 스펙 이름
        name: String,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,

        /// TOC (목차) 포함
        #[arg(long)]
        toc: bool,
    },
    /// CSV 요구사항 목록
    Csv {
        /// 스펙 이름 (없으면 전체)
        name: Option<String>,

        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,

        /// 구분자 (기본: ,)
        #[arg(long, default_value = ",")]
        delimiter: String,
    },
}

/// 요구사항 정보
#[derive(Debug, Clone)]
struct Requirement {
    id: String,
    req_type: String,
    description: String,
    priority: String,
    spec_name: String,
}

/// TOC 항목
#[derive(Debug, Clone)]
struct TocEntry {
    level: u8,
    text: String,
    anchor: String,
}

/// 테마 설정
#[derive(Debug, Clone)]
struct ThemeConfig {
    name: String,
    colors_light: ThemeColors,
    colors_dark: ThemeColors,
    typography: ThemeTypography,
    layout: ThemeLayout,
    header_html: Option<String>,
    footer_html: Option<String>,
    branding: ThemeBranding,
    css_content: String,
}

#[derive(Debug, Clone)]
struct ThemeColors {
    primary: String,
    background: String,
    text: String,
    card_bg: String,
    border: String,
    code_bg: String,
    g_fun: String,
    g_ops: String,
    g_biz: String,
    g_dat: String,
    kw_must: String,
    kw_should: String,
    kw_may: String,
}

#[derive(Debug, Clone)]
struct ThemeTypography {
    font_family: String,
    heading_font: String,
    code_font: String,
    font_size: String,
}

#[derive(Debug, Clone)]
struct ThemeLayout {
    max_width: String,
    toc_width: String,
    content_padding: String,
    card_radius: String,
}

#[derive(Debug, Clone)]
struct ThemeBranding {
    logo_url: String,
    company_name: String,
    tagline: String,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            colors_light: ThemeColors {
                primary: "#4a90d9".to_string(),
                background: "#ffffff".to_string(),
                text: "#24292f".to_string(),
                card_bg: "#f6f8fa".to_string(),
                border: "#d0d7de".to_string(),
                code_bg: "#f6f8fa".to_string(),
                g_fun: "#4CAF50".to_string(),
                g_ops: "#FF9800".to_string(),
                g_biz: "#2196F3".to_string(),
                g_dat: "#9C27B0".to_string(),
                kw_must: "linear-gradient(135deg, #ef4444, #dc2626)".to_string(),
                kw_should: "linear-gradient(135deg, #f97316, #ea580c)".to_string(),
                kw_may: "linear-gradient(135deg, #22c55e, #16a34a)".to_string(),
            },
            colors_dark: ThemeColors {
                primary: "#58a6ff".to_string(),
                background: "#0d1117".to_string(),
                text: "#c9d1d9".to_string(),
                card_bg: "#161b22".to_string(),
                border: "#30363d".to_string(),
                code_bg: "#21262d".to_string(),
                g_fun: "#3fb950".to_string(),
                g_ops: "#d29922".to_string(),
                g_biz: "#58a6ff".to_string(),
                g_dat: "#a371f7".to_string(),
                kw_must: "linear-gradient(135deg, #f85149, #da3633)".to_string(),
                kw_should: "linear-gradient(135deg, #d29922, #bb8009)".to_string(),
                kw_may: "linear-gradient(135deg, #3fb950, #2ea043)".to_string(),
            },
            typography: ThemeTypography {
                font_family: "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Noto Sans KR', sans-serif".to_string(),
                heading_font: "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Noto Sans KR', sans-serif".to_string(),
                code_font: "'SF Mono', 'Monaco', 'Consolas', monospace".to_string(),
                font_size: "16px".to_string(),
            },
            layout: ThemeLayout {
                max_width: "1400px".to_string(),
                toc_width: "280px".to_string(),
                content_padding: "40px 60px".to_string(),
                card_radius: "12px".to_string(),
            },
            header_html: None,
            footer_html: Some(r#"<footer class="footer">
    <p>Generated by <a href="https://github.com/klic-sdd/gido">GIDO CLI</a> - Spec-Driven Development</p>
    <p>GIDO Style • EARS + RFC 2119</p>
</footer>"#.to_string()),
            branding: ThemeBranding {
                logo_url: String::new(),
                company_name: "GIDO".to_string(),
                tagline: "Spec-Driven Development".to_string(),
            },
            css_content: String::new(),
        }
    }
}

/// 테마 로드
fn load_theme(theme_name: &str) -> ThemeConfig {
    // .gido-dev/modules/themes/ (개발) 또는 .gido/modules/themes/ (프로덕션) 순서로 탐색
    let theme_dir = if PathBuf::from(".gido-dev/modules/themes").join(theme_name).exists() {
        PathBuf::from(".gido-dev/modules/themes").join(theme_name)
    } else {
        PathBuf::from(".gido/modules/themes").join(theme_name)
    };
    let mut config = ThemeConfig::default();
    config.name = theme_name.to_string();

    // theme.toml 로드
    let toml_path = theme_dir.join("theme.toml");
    if toml_path.exists() {
        if let Ok(content) = fs::read_to_string(&toml_path) {
            if let Ok(parsed) = content.parse::<toml::Table>() {
                // Branding
                if let Some(branding) = parsed.get("branding").and_then(|v| v.as_table()) {
                    if let Some(v) = branding.get("logo_url").and_then(|v| v.as_str()) {
                        config.branding.logo_url = v.to_string();
                    }
                    if let Some(v) = branding.get("company_name").and_then(|v| v.as_str()) {
                        config.branding.company_name = v.to_string();
                    }
                    if let Some(v) = branding.get("tagline").and_then(|v| v.as_str()) {
                        config.branding.tagline = v.to_string();
                    }
                }

                // Colors Light
                if let Some(colors) = parsed.get("colors").and_then(|v| v.as_table()) {
                    if let Some(light) = colors.get("light").and_then(|v| v.as_table()) {
                        load_colors(&mut config.colors_light, light);
                    }
                    if let Some(dark) = colors.get("dark").and_then(|v| v.as_table()) {
                        load_colors(&mut config.colors_dark, dark);
                    }
                }

                // Typography
                if let Some(typo) = parsed.get("typography").and_then(|v| v.as_table()) {
                    if let Some(v) = typo.get("font_family").and_then(|v| v.as_str()) {
                        config.typography.font_family = v.to_string();
                    }
                    if let Some(v) = typo.get("heading_font").and_then(|v| v.as_str()) {
                        config.typography.heading_font = v.to_string();
                    }
                    if let Some(v) = typo.get("code_font").and_then(|v| v.as_str()) {
                        config.typography.code_font = v.to_string();
                    }
                    if let Some(v) = typo.get("font_size").and_then(|v| v.as_str()) {
                        config.typography.font_size = v.to_string();
                    }
                }

                // Layout
                if let Some(layout) = parsed.get("layout").and_then(|v| v.as_table()) {
                    if let Some(v) = layout.get("max_width").and_then(|v| v.as_str()) {
                        config.layout.max_width = v.to_string();
                    }
                    if let Some(v) = layout.get("toc_width").and_then(|v| v.as_str()) {
                        config.layout.toc_width = v.to_string();
                    }
                    if let Some(v) = layout.get("content_padding").and_then(|v| v.as_str()) {
                        config.layout.content_padding = v.to_string();
                    }
                    if let Some(v) = layout.get("card_radius").and_then(|v| v.as_str()) {
                        config.layout.card_radius = v.to_string();
                    }
                }

                // Header
                if let Some(header) = parsed.get("header").and_then(|v| v.as_table()) {
                    if header.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false) {
                        if let Some(html) = header.get("html").and_then(|v| v.as_str()) {
                            config.header_html = Some(html.to_string());
                        }
                    }
                }

                // Footer
                if let Some(footer) = parsed.get("footer").and_then(|v| v.as_table()) {
                    if footer.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true) {
                        if let Some(html) = footer.get("html").and_then(|v| v.as_str()) {
                            config.footer_html = Some(html.to_string());
                        }
                    } else {
                        config.footer_html = None;
                    }
                }
            }
        }
    }

    // style.css 로드
    let css_path = theme_dir.join("style.css");
    if css_path.exists() {
        if let Ok(css) = fs::read_to_string(&css_path) {
            config.css_content = css;
        }
    }

    config
}

fn load_colors(colors: &mut ThemeColors, table: &toml::Table) {
    if let Some(v) = table.get("primary").and_then(|v| v.as_str()) {
        colors.primary = v.to_string();
    }
    if let Some(v) = table.get("background").and_then(|v| v.as_str()) {
        colors.background = v.to_string();
    }
    if let Some(v) = table.get("text").and_then(|v| v.as_str()) {
        colors.text = v.to_string();
    }
    if let Some(v) = table.get("card_bg").and_then(|v| v.as_str()) {
        colors.card_bg = v.to_string();
    }
    if let Some(v) = table.get("border").and_then(|v| v.as_str()) {
        colors.border = v.to_string();
    }
    if let Some(v) = table.get("code_bg").and_then(|v| v.as_str()) {
        colors.code_bg = v.to_string();
    }
    if let Some(v) = table.get("g_fun").and_then(|v| v.as_str()) {
        colors.g_fun = v.to_string();
    }
    if let Some(v) = table.get("g_ops").and_then(|v| v.as_str()) {
        colors.g_ops = v.to_string();
    }
    if let Some(v) = table.get("g_biz").and_then(|v| v.as_str()) {
        colors.g_biz = v.to_string();
    }
    if let Some(v) = table.get("g_dat").and_then(|v| v.as_str()) {
        colors.g_dat = v.to_string();
    }
    if let Some(v) = table.get("kw_must").and_then(|v| v.as_str()) {
        colors.kw_must = v.to_string();
    }
    if let Some(v) = table.get("kw_should").and_then(|v| v.as_str()) {
        colors.kw_should = v.to_string();
    }
    if let Some(v) = table.get("kw_may").and_then(|v| v.as_str()) {
        colors.kw_may = v.to_string();
    }
}

/// Export 명령어 핸들러
pub fn handle_export(action: ExportAction) -> Result<(), String> {
    match action {
        ExportAction::Html { name, output, theme, theme_name, toc } => handle_html(name.as_deref(), output.as_deref(), &theme, &theme_name, toc),
        ExportAction::Json { name, output, pretty } => handle_json(name.as_deref(), output.as_deref(), pretty),
        ExportAction::Markdown { name, output, toc } => handle_markdown(&name, output.as_deref(), toc),
        ExportAction::Csv { name, output, delimiter } => handle_csv(name.as_deref(), output.as_deref(), &delimiter),
    }
}

fn handle_html(name: Option<&str>, output: Option<&str>, color_mode: &str, theme_name: &str, include_toc: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📄 HTML 내보내기".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = find_specs_dir();
    if !spec_dir.exists() {
        return Err("스펙 디렉토리가 존재하지 않습니다. (.gido/specs 또는 .specs)".to_string());
    }

    // 테마 로드
    let theme_config = load_theme(theme_name);
    let theme_loaded = !theme_config.css_content.is_empty();

    let specs = if let Some(n) = name {
        vec![n.to_string()]
    } else {
        collect_spec_names(&spec_dir)?
    };

    if specs.is_empty() {
        println!("\n  {} 내보낼 스펙이 없습니다.", "ℹ️".blue());
        return Ok(());
    }

    println!("\n  {} 스펙: {} 개", "📜".cyan(), specs.len());
    println!("  {} 테마: {} ({})", "🎨".cyan(), theme_name, if theme_loaded { "외부 CSS" } else { "내장" });
    println!("  {} 모드: {}", "🌓".cyan(), color_mode);
    println!("  {} TOC: {}", "📑".cyan(), if include_toc { "포함" } else { "미포함" });

    for spec_name in &specs {
        let html = generate_html_v2(&spec_dir, spec_name, color_mode, include_toc, &theme_config)?;

        let out_path = if let Some(o) = output {
            if specs.len() == 1 {
                o.to_string()
            } else {
                format!("{}/{}.html", o, spec_name)
            }
        } else {
            format!("{}/{}/{}.html", spec_dir.display(), spec_name, spec_name)
        };

        // 디렉토리 생성
        if let Some(parent) = PathBuf::from(&out_path).parent() {
            fs::create_dir_all(parent).ok();
        }

        fs::write(&out_path, &html).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
        println!("  {} {} → {}", "✅".green(), spec_name, out_path);
    }

    Ok(())
}

/// 개선된 HTML 생성 (pulldown-cmark 기반)
/// G-FUN-HTML-001 ~ G-FUN-HTML-022 구현
fn generate_html_v2(spec_dir: &PathBuf, name: &str, color_mode: &str, include_toc: bool, theme: &ThemeConfig) -> Result<String, String> {
    let spec_path = spec_dir.join(name);

    // 스펙 파일 읽기
    let req_content = read_spec_file(&spec_path, "requirements.md")?;
    let design_content = read_spec_file(&spec_path, "design.md").ok();
    let tasks_content = read_spec_file(&spec_path, "tasks.md").ok();

    // TOC 생성
    let toc_entries = if include_toc {
        extract_toc_entries(&req_content, design_content.as_deref(), tasks_content.as_deref())
    } else {
        Vec::new()
    };

    // Mermaid 블록 감지
    let has_mermaid = req_content.contains("```mermaid")
        || design_content.as_ref().map_or(false, |c| c.contains("```mermaid"))
        || tasks_content.as_ref().map_or(false, |c| c.contains("```mermaid"));

    // HTML 시작
    let mut html = generate_html_header_v2(name, color_mode, has_mermaid, theme);

    // Header (optional)
    if let Some(header_html) = &theme.header_html {
        let header = header_html
            .replace("{logo_url}", &theme.branding.logo_url)
            .replace("{company_name}", &theme.branding.company_name)
            .replace("{tagline}", &theme.branding.tagline);
        html.push_str(&header);
        html.push('\n');
    }

    // TOC 렌더링
    if include_toc && !toc_entries.is_empty() {
        html.push_str(&render_toc(&toc_entries));
    }

    // Requirements 섹션
    html.push_str("<main class=\"content\">\n");
    html.push_str("<section id=\"requirements\">\n");
    html.push_str("<h2>📋 Requirements</h2>\n");
    html.push_str(&render_markdown_to_html(&req_content, true));
    html.push_str("</section>\n");

    // Design 섹션
    if let Some(content) = design_content {
        html.push_str("<section id=\"design\">\n");
        html.push_str("<h2>🏗️ Design</h2>\n");
        html.push_str(&render_markdown_to_html(&content, false));
        html.push_str("</section>\n");
    }

    // Tasks 섹션
    if let Some(content) = tasks_content {
        html.push_str("<section id=\"tasks\">\n");
        html.push_str("<h2>✅ Tasks</h2>\n");
        html.push_str(&render_markdown_to_html(&content, false));
        html.push_str("</section>\n");
    }

    html.push_str("</main>\n");

    // Footer
    html.push_str(&generate_html_footer_v2(has_mermaid, theme, color_mode));

    Ok(html)
}

/// HTML 헤더 생성 v2 (외부 테마 지원)
fn generate_html_header_v2(name: &str, color_mode: &str, has_mermaid: bool, theme: &ThemeConfig) -> String {
    let colors = if color_mode == "dark" {
        &theme.colors_dark
    } else {
        &theme.colors_light
    };

    // CSS 변수 생성
    let css_variables = format!(
        r#":root {{
    /* Colors */
    --primary: {primary};
    --bg-color: {bg};
    --text-color: {text};
    --card-bg: {card_bg};
    --border-color: {border};
    --code-bg: {code_bg};

    /* GIDO Style Colors */
    --g-fun: {g_fun};
    --g-ops: {g_ops};
    --g-biz: {g_biz};
    --g-dat: {g_dat};

    /* RFC 2119 Keywords */
    --kw-must: {kw_must};
    --kw-should: {kw_should};
    --kw-may: {kw_may};

    /* Typography */
    --font-family: {font_family};
    --heading-font: {heading_font};
    --code-font: {code_font};
    --font-size: {font_size};

    /* Layout */
    --max-width: {max_width};
    --toc-width: {toc_width};
    --content-padding: {content_padding};
    --card-radius: {card_radius};
}}"#,
        primary = colors.primary,
        bg = colors.background,
        text = colors.text,
        card_bg = colors.card_bg,
        border = colors.border,
        code_bg = colors.code_bg,
        g_fun = colors.g_fun,
        g_ops = colors.g_ops,
        g_biz = colors.g_biz,
        g_dat = colors.g_dat,
        kw_must = colors.kw_must,
        kw_should = colors.kw_should,
        kw_may = colors.kw_may,
        font_family = theme.typography.font_family,
        heading_font = theme.typography.heading_font,
        code_font = theme.typography.code_font,
        font_size = theme.typography.font_size,
        max_width = theme.layout.max_width,
        toc_width = theme.layout.toc_width,
        content_padding = theme.layout.content_padding,
        card_radius = theme.layout.card_radius,
    );

    // 외부 CSS가 있으면 사용, 없으면 기본 CSS
    let css_content = if !theme.css_content.is_empty() {
        format!("{}\n\n{}", css_variables, theme.css_content)
    } else {
        // 기본 내장 CSS (fallback)
        format!("{}\n\n{}", css_variables, get_default_css())
    };

    format!(
        r##"<!DOCTYPE html>
<html lang="ko" data-theme="{color_mode}">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <meta name="generator" content="GIDO CLI">
    <meta name="theme" content="{theme_name}">
    <meta name="description" content="{name} - GIDO Spec Document">
    <title>{name} - GIDO Spec</title>
    {mermaid_cdn}
    <style>
{css}
    </style>
</head>
<body>
<div class="container">
"##,
        color_mode = color_mode,
        theme_name = theme.name,
        name = name,
        mermaid_cdn = if has_mermaid {
            "<script src=\"https://cdn.jsdelivr.net/npm/mermaid@10/dist/mermaid.min.js\"></script>"
        } else { "" },
        css = css_content
    )
}

/// HTML Footer 생성 v2 (외부 테마 지원)
fn generate_html_footer_v2(has_mermaid: bool, theme: &ThemeConfig, color_mode: &str) -> String {
    let mut footer = String::new();

    // 테마에서 footer HTML 사용
    if let Some(footer_html) = &theme.footer_html {
        let processed = footer_html
            .replace("{logo_url}", &theme.branding.logo_url)
            .replace("{company_name}", &theme.branding.company_name)
            .replace("{tagline}", &theme.branding.tagline);
        footer.push_str(&processed);
    }

    footer.push_str("\n</div>\n");

    // Mermaid 초기화 스크립트
    if has_mermaid {
        footer.push_str(&format!(r#"
<script>
    mermaid.initialize({{
        startOnLoad: true,
        theme: '{}'
    }});
</script>
"#, if color_mode == "dark" { "dark" } else { "default" }));
    }

    footer.push_str("</body>\n</html>");
    footer
}

/// 기본 CSS (테마 파일이 없을 때 사용)
fn get_default_css() -> &'static str {
    r#"/* Reset & Base */
* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
}

body {
    font-family: var(--font-family);
    line-height: 1.7;
    color: var(--text-color);
    background-color: var(--bg-color);
    font-size: var(--font-size);
}

/* Layout */
.container {
    display: flex;
    max-width: var(--max-width);
    margin: 0 auto;
    min-height: 100vh;
}

/* TOC Sidebar */
.toc-sidebar {
    width: var(--toc-width);
    position: sticky;
    top: 0;
    height: 100vh;
    overflow-y: auto;
    padding: 24px;
    border-right: 1px solid var(--border-color);
    background: var(--card-bg);
    flex-shrink: 0;
}

.toc-title {
    font-size: 14px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    color: var(--text-color);
    opacity: 0.7;
    margin-bottom: 16px;
}

.toc-list {
    list-style: none;
}

.toc-list li {
    margin: 4px 0;
}

.toc-list a {
    display: block;
    padding: 6px 12px;
    color: var(--text-color);
    text-decoration: none;
    border-radius: var(--card-radius);
    font-size: 14px;
    transition: all 0.2s ease;
}

.toc-list a:hover {
    background: var(--primary);
    color: white;
}

.toc-list .level-2 { padding-left: 24px; font-size: 13px; opacity: 0.85; }
.toc-list .level-3 { padding-left: 36px; font-size: 12px; opacity: 0.7; }

/* Main Content */
.content {
    flex: 1;
    padding: var(--content-padding);
    max-width: 900px;
}

/* Typography */
h1 {
    font-family: var(--heading-font);
    font-size: 2.5rem;
    font-weight: 700;
    margin-bottom: 8px;
    background: linear-gradient(135deg, var(--primary), var(--g-fun));
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
}

h2 {
    font-family: var(--heading-font);
    font-size: 1.5rem;
    font-weight: 600;
    margin: 48px 0 24px;
    padding-bottom: 12px;
    border-bottom: 2px solid var(--border-color);
    color: var(--text-color);
}

h3 {
    font-family: var(--heading-font);
    font-size: 1.25rem;
    font-weight: 600;
    margin: 32px 0 16px;
    color: var(--text-color);
}

h4 {
    font-family: var(--heading-font);
    font-size: 1.1rem;
    font-weight: 600;
    margin: 24px 0 12px;
    color: var(--text-color);
}

p {
    margin: 16px 0;
}

/* Requirement Cards */
.requirement {
    background: var(--card-bg);
    border: 1px solid var(--border-color);
    border-radius: var(--card-radius);
    padding: 20px 24px;
    margin: 16px 0;
    transition: all 0.2s ease;
}

.requirement:hover {
    border-color: var(--primary);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
}

.requirement-header {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 12px;
}

.req-id {
    font-family: var(--code-font);
    font-weight: 600;
    font-size: 14px;
}

.req-badge {
    display: inline-flex;
    align-items: center;
    padding: 4px 10px;
    border-radius: 20px;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.3px;
    color: white;
}

.req-badge.G-FUN, .req-badge.REQ { background: var(--g-fun); }
.req-badge.G-OPS, .req-badge.NFR { background: var(--g-ops); }
.req-badge.G-BIZ, .req-badge.BIZ { background: var(--g-biz); }
.req-badge.G-DAT, .req-badge.DATA { background: var(--g-dat); }

.requirement-body {
    color: var(--text-color);
    line-height: 1.8;
}

/* RFC 2119 Keywords */
.kw-must {
    background: var(--kw-must);
    color: white;
    padding: 2px 8px;
    border-radius: 4px;
    font-weight: 600;
    font-size: 12px;
}
.kw-should {
    background: var(--kw-should);
    color: white;
    padding: 2px 8px;
    border-radius: 4px;
    font-weight: 600;
    font-size: 12px;
}
.kw-may {
    background: var(--kw-may);
    color: white;
    padding: 2px 8px;
    border-radius: 4px;
    font-weight: 600;
    font-size: 12px;
}

/* Tables */
table {
    width: 100%;
    border-collapse: collapse;
    margin: 20px 0;
    font-size: 14px;
}

th, td {
    padding: 12px 16px;
    text-align: left;
    border: 1px solid var(--border-color);
}

th {
    background: var(--card-bg);
    font-weight: 600;
}

tr:nth-child(even) {
    background: var(--card-bg);
}

/* Code */
code {
    font-family: var(--code-font);
    background: var(--code-bg);
    padding: 2px 6px;
    border-radius: 4px;
    font-size: 0.9em;
}

pre {
    background: var(--code-bg);
    border: 1px solid var(--border-color);
    border-radius: var(--card-radius);
    padding: 16px 20px;
    overflow-x: auto;
    margin: 16px 0;
}

pre code {
    background: none;
    padding: 0;
    font-size: 13px;
    line-height: 1.6;
}

/* Mermaid */
.mermaid {
    background: var(--card-bg);
    border: 1px solid var(--border-color);
    border-radius: var(--card-radius);
    padding: 20px;
    margin: 20px 0;
    text-align: center;
}

/* Lists */
ul, ol {
    margin: 16px 0;
    padding-left: 24px;
}

li {
    margin: 8px 0;
}

/* Blockquote */
blockquote {
    border-left: 4px solid var(--primary);
    margin: 16px 0;
    padding: 12px 20px;
    background: var(--card-bg);
    border-radius: 0 var(--card-radius) var(--card-radius) 0;
}

/* Checkbox */
input[type="checkbox"] {
    margin-right: 8px;
    width: 16px;
    height: 16px;
}

/* Footer */
.footer {
    text-align: center;
    padding: 40px;
    color: var(--text-color);
    opacity: 0.5;
    font-size: 13px;
    border-top: 1px solid var(--border-color);
    margin-top: 60px;
}

.footer a {
    color: var(--primary);
    text-decoration: none;
}

.custom-footer {
    text-align: center;
    padding: 24px;
    border-top: 1px solid var(--border-color);
    background: var(--card-bg);
    font-size: 13px;
    color: var(--text-color);
    opacity: 0.7;
}

/* Responsive */
@media (max-width: 1024px) {
    .toc-sidebar {
        display: none;
    }
    .content {
        padding: 24px;
    }
}

@media (max-width: 768px) {
    h1 { font-size: 1.8rem; }
    h2 { font-size: 1.3rem; }
    .content { padding: 16px; }
    .requirement { padding: 16px; }
}

/* Print */
@media print {
    .toc-sidebar { display: none; }
    .content { max-width: 100%; padding: 0; }
    .requirement { break-inside: avoid; }
}
"#
}

/// (구) HTML 헤더 생성 - 하위 호환용
#[allow(dead_code)]
fn generate_html_header(
    name: &str,
    theme: &str,
    bg_color: &str,
    text_color: &str,
    card_bg: &str,
    border_color: &str,
    code_bg: &str,
    has_mermaid: bool
) -> String {
    let accent_color = "#4a90d9";

    format!(r##"<!DOCTYPE html>
<html lang="ko" data-theme="{theme}">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <meta name="generator" content="GIDO CLI">
    <meta name="description" content="{name} - GIDO Spec Document">
    <title>{name} - GIDO Spec</title>
    {mermaid_cdn}
    <style>
        :root {{
            --bg-color: {bg_color};
            --text-color: {text_color};
            --card-bg: {card_bg};
            --border-color: {border_color};
            --code-bg: {code_bg};
            --accent: {accent_color};
            --g-fun: #4CAF50;
            --g-ops: #FF9800;
            --g-biz: #2196F3;
            --g-dat: #9C27B0;
        }}

        * {{
            box-sizing: border-box;
            margin: 0;
            padding: 0;
        }}

        body {{
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Noto Sans KR', sans-serif;
            line-height: 1.7;
            color: var(--text-color);
            background-color: var(--bg-color);
            font-size: 16px;
        }}

        .container {{
            display: flex;
            max-width: 1400px;
            margin: 0 auto;
            min-height: 100vh;
        }}

        /* TOC Sidebar */
        .toc-sidebar {{
            width: 280px;
            position: sticky;
            top: 0;
            height: 100vh;
            overflow-y: auto;
            padding: 24px;
            border-right: 1px solid var(--border-color);
            background: var(--card-bg);
            flex-shrink: 0;
        }}

        .toc-title {{
            font-size: 14px;
            font-weight: 600;
            text-transform: uppercase;
            letter-spacing: 0.5px;
            color: var(--text-color);
            opacity: 0.7;
            margin-bottom: 16px;
        }}

        .toc-list {{
            list-style: none;
        }}

        .toc-list li {{
            margin: 4px 0;
        }}

        .toc-list a {{
            display: block;
            padding: 6px 12px;
            color: var(--text-color);
            text-decoration: none;
            border-radius: 6px;
            font-size: 14px;
            transition: all 0.2s ease;
        }}

        .toc-list a:hover {{
            background: var(--accent);
            color: white;
        }}

        .toc-list .level-2 {{ padding-left: 24px; font-size: 13px; opacity: 0.85; }}
        .toc-list .level-3 {{ padding-left: 36px; font-size: 12px; opacity: 0.7; }}

        /* Main Content */
        .content {{
            flex: 1;
            padding: 40px 60px;
            max-width: 900px;
        }}

        h1 {{
            font-size: 2.5rem;
            font-weight: 700;
            margin-bottom: 8px;
            background: linear-gradient(135deg, var(--accent), var(--g-fun));
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
        }}

        .spec-meta {{
            color: var(--text-color);
            opacity: 0.6;
            font-size: 14px;
            margin-bottom: 32px;
        }}

        h2 {{
            font-size: 1.5rem;
            font-weight: 600;
            margin: 48px 0 24px;
            padding-bottom: 12px;
            border-bottom: 2px solid var(--border-color);
            color: var(--text-color);
        }}

        h3 {{
            font-size: 1.25rem;
            font-weight: 600;
            margin: 32px 0 16px;
            color: var(--text-color);
        }}

        h4 {{
            font-size: 1.1rem;
            font-weight: 600;
            margin: 24px 0 12px;
            color: var(--text-color);
        }}

        p {{
            margin: 16px 0;
        }}

        /* Requirement Cards */
        .requirement {{
            background: var(--card-bg);
            border: 1px solid var(--border-color);
            border-radius: 12px;
            padding: 20px 24px;
            margin: 16px 0;
            transition: all 0.2s ease;
        }}

        .requirement:hover {{
            border-color: var(--accent);
            box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
        }}

        .requirement-header {{
            display: flex;
            align-items: center;
            gap: 12px;
            margin-bottom: 12px;
        }}

        .req-id {{
            font-family: 'SF Mono', 'Monaco', 'Consolas', monospace;
            font-weight: 600;
            font-size: 14px;
        }}

        .req-badge {{
            display: inline-flex;
            align-items: center;
            padding: 4px 10px;
            border-radius: 20px;
            font-size: 11px;
            font-weight: 600;
            text-transform: uppercase;
            letter-spacing: 0.3px;
            color: white;
        }}

        .req-badge.G-FUN, .req-badge.REQ {{ background: var(--g-fun); }}
        .req-badge.G-OPS, .req-badge.NFR {{ background: var(--g-ops); }}
        .req-badge.G-BIZ, .req-badge.BIZ {{ background: var(--g-biz); }}
        .req-badge.G-DAT, .req-badge.DATA {{ background: var(--g-dat); }}

        .requirement-body {{
            color: var(--text-color);
            line-height: 1.8;
        }}

        /* RFC 2119 Keywords */
        .kw-must {{
            background: linear-gradient(135deg, #ef4444, #dc2626);
            color: white;
            padding: 2px 8px;
            border-radius: 4px;
            font-weight: 600;
            font-size: 12px;
        }}
        .kw-should {{
            background: linear-gradient(135deg, #f97316, #ea580c);
            color: white;
            padding: 2px 8px;
            border-radius: 4px;
            font-weight: 600;
            font-size: 12px;
        }}
        .kw-may {{
            background: linear-gradient(135deg, #22c55e, #16a34a);
            color: white;
            padding: 2px 8px;
            border-radius: 4px;
            font-weight: 600;
            font-size: 12px;
        }}

        /* Tables */
        table {{
            width: 100%;
            border-collapse: collapse;
            margin: 20px 0;
            font-size: 14px;
        }}

        th, td {{
            padding: 12px 16px;
            text-align: left;
            border: 1px solid var(--border-color);
        }}

        th {{
            background: var(--card-bg);
            font-weight: 600;
        }}

        tr:nth-child(even) {{
            background: var(--card-bg);
        }}

        /* Code Blocks */
        code {{
            font-family: 'SF Mono', 'Monaco', 'Consolas', monospace;
            background: var(--code-bg);
            padding: 2px 6px;
            border-radius: 4px;
            font-size: 0.9em;
        }}

        pre {{
            background: var(--code-bg);
            border: 1px solid var(--border-color);
            border-radius: 8px;
            padding: 16px 20px;
            overflow-x: auto;
            margin: 16px 0;
        }}

        pre code {{
            background: none;
            padding: 0;
            font-size: 13px;
            line-height: 1.6;
        }}

        /* Mermaid Diagrams */
        .mermaid {{
            background: var(--card-bg);
            border: 1px solid var(--border-color);
            border-radius: 8px;
            padding: 20px;
            margin: 20px 0;
            text-align: center;
        }}

        /* Lists */
        ul, ol {{
            margin: 16px 0;
            padding-left: 24px;
        }}

        li {{
            margin: 8px 0;
        }}

        /* Blockquote */
        blockquote {{
            border-left: 4px solid var(--accent);
            margin: 16px 0;
            padding: 12px 20px;
            background: var(--card-bg);
            border-radius: 0 8px 8px 0;
        }}

        /* Checkbox */
        input[type="checkbox"] {{
            margin-right: 8px;
            width: 16px;
            height: 16px;
        }}

        /* Footer */
        .footer {{
            text-align: center;
            padding: 40px;
            color: var(--text-color);
            opacity: 0.5;
            font-size: 13px;
            border-top: 1px solid var(--border-color);
            margin-top: 60px;
        }}

        .footer a {{
            color: var(--accent);
            text-decoration: none;
        }}

        /* Responsive */
        @media (max-width: 1024px) {{
            .toc-sidebar {{
                display: none;
            }}
            .content {{
                padding: 24px;
            }}
        }}

        @media (max-width: 768px) {{
            h1 {{ font-size: 1.8rem; }}
            h2 {{ font-size: 1.3rem; }}
            .content {{ padding: 16px; }}
            .requirement {{ padding: 16px; }}
        }}

        /* Print */
        @media print {{
            .toc-sidebar {{ display: none; }}
            .content {{ max-width: 100%; padding: 0; }}
            .requirement {{ break-inside: avoid; }}
        }}
    </style>
</head>
<body>
<div class="container">
"##,
        theme = theme,
        name = name,
        bg_color = bg_color,
        text_color = text_color,
        card_bg = card_bg,
        border_color = border_color,
        code_bg = code_bg,
        accent_color = accent_color,
        mermaid_cdn = if has_mermaid {
            "<script src=\"https://cdn.jsdelivr.net/npm/mermaid@10/dist/mermaid.min.js\"></script>"
        } else { "" }
    )
}

/// TOC 렌더링
fn render_toc(entries: &[TocEntry]) -> String {
    let mut html = String::from(r#"<nav class="toc-sidebar">
    <div class="toc-title">📑 목차</div>
    <ul class="toc-list">
"#);

    for entry in entries {
        html.push_str(&format!(
            "        <li><a href=\"#{}\" class=\"level-{}\">{}</a></li>\n",
            entry.anchor, entry.level, entry.text
        ));
    }

    html.push_str("    </ul>\n</nav>\n");
    html
}

/// Markdown을 HTML로 변환 (pulldown-cmark 사용)
fn render_markdown_to_html(content: &str, is_requirements: bool) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(content, options);
    let mut html = String::new();
    let mut in_code_block = false;
    let mut code_lang = String::new();
    let mut code_content = String::new();
    let mut current_heading_text = String::new();
    let mut in_heading = false;

    for event in parser {
        match event {
            Event::Start(tag) => {
                match tag {
                    Tag::Heading { level, .. } => {
                        in_heading = true;
                        current_heading_text.clear();
                        let tag_name = heading_level_to_tag(level);
                        let anchor = format!("heading-{}", html.len());
                        html.push_str(&format!("<{} id=\"{}\">", tag_name, anchor));
                    }
                    Tag::Paragraph => {
                        html.push_str("<p>");
                    }
                    Tag::List(Some(_)) => {
                        html.push_str("<ol>");
                    }
                    Tag::List(None) => {
                        html.push_str("<ul>");
                    }
                    Tag::Item => {
                        html.push_str("<li>");
                    }
                    Tag::CodeBlock(kind) => {
                        in_code_block = true;
                        code_content.clear();
                        code_lang = match kind {
                            CodeBlockKind::Fenced(lang) => lang.to_string(),
                            CodeBlockKind::Indented => String::new(),
                        };
                    }
                    Tag::Table(_) => {
                        html.push_str("<table>");
                    }
                    Tag::TableHead => {
                        html.push_str("<thead><tr>");
                    }
                    Tag::TableRow => {
                        html.push_str("<tr>");
                    }
                    Tag::TableCell => {
                        html.push_str("<td>");
                    }
                    Tag::Strong => {
                        html.push_str("<strong>");
                    }
                    Tag::Emphasis => {
                        html.push_str("<em>");
                    }
                    Tag::BlockQuote => {
                        html.push_str("<blockquote>");
                    }
                    Tag::Link { dest_url, .. } => {
                        html.push_str(&format!("<a href=\"{}\">", dest_url));
                    }
                    _ => {}
                }
            }
            Event::End(tag) => {
                match tag {
                    TagEnd::Heading(level) => {
                        in_heading = false;
                        let tag_name = heading_level_to_tag(level);
                        html.push_str(&format!("</{}>", tag_name));
                    }
                    TagEnd::Paragraph => {
                        html.push_str("</p>\n");
                    }
                    TagEnd::List(true) => {
                        html.push_str("</ol>\n");
                    }
                    TagEnd::List(false) => {
                        html.push_str("</ul>\n");
                    }
                    TagEnd::Item => {
                        html.push_str("</li>\n");
                    }
                    TagEnd::CodeBlock => {
                        in_code_block = false;
                        if code_lang == "mermaid" {
                            html.push_str(&format!("<div class=\"mermaid\">\n{}</div>\n", code_content.trim()));
                        } else {
                            html.push_str(&format!(
                                "<pre><code class=\"language-{}\">{}</code></pre>\n",
                                if code_lang.is_empty() { "text" } else { &code_lang },
                                escape_html(&code_content)
                            ));
                        }
                    }
                    TagEnd::Table => {
                        html.push_str("</table>\n");
                    }
                    TagEnd::TableHead => {
                        html.push_str("</tr></thead><tbody>");
                    }
                    TagEnd::TableRow => {
                        html.push_str("</tr>");
                    }
                    TagEnd::TableCell => {
                        html.push_str("</td>");
                    }
                    TagEnd::Strong => {
                        html.push_str("</strong>");
                    }
                    TagEnd::Emphasis => {
                        html.push_str("</em>");
                    }
                    TagEnd::BlockQuote => {
                        html.push_str("</blockquote>\n");
                    }
                    TagEnd::Link => {
                        html.push_str("</a>");
                    }
                    _ => {}
                }
            }
            Event::Text(text) => {
                if in_code_block {
                    code_content.push_str(&text);
                } else if in_heading {
                    current_heading_text.push_str(&text);
                    html.push_str(&escape_html(&text));
                } else if is_requirements {
                    // 요구사항에서 GIDO Style ID와 RFC 2119 키워드 강조
                    let processed = process_requirement_text(&text);
                    html.push_str(&processed);
                } else {
                    html.push_str(&escape_html(&text));
                }
            }
            Event::Code(code) => {
                html.push_str(&format!("<code>{}</code>", escape_html(&code)));
            }
            Event::SoftBreak | Event::HardBreak => {
                html.push_str("<br>");
            }
            Event::TaskListMarker(checked) => {
                html.push_str(&format!(
                    "<input type=\"checkbox\" disabled {} /> ",
                    if checked { "checked" } else { "" }
                ));
            }
            _ => {}
        }
    }

    // tbody 닫기 (테이블이 있었다면)
    if html.contains("<tbody>") && !html.contains("</tbody>") {
        html.push_str("</tbody>");
    }

    html
}

/// 요구사항 텍스트 처리 (GIDO Style ID, RFC 2119 키워드 강조)
fn process_requirement_text(text: &str) -> String {
    let mut result = escape_html(text);

    // GIDO Style ID 감지 및 카드화
    let req_re = Regex::new(r"\*\*((G-(FUN|OPS|BIZ|DAT)|REQ|NFR|BIZ|DATA)-[A-Z0-9-]+)\*\*").unwrap();
    result = req_re.replace_all(&result, |caps: &regex::Captures| {
        let id = &caps[1];
        let badge_type = if id.starts_with("G-") {
            &id[..5]
        } else {
            id.split('-').next().unwrap_or("REQ")
        };
        format!(
            r#"<div class="requirement"><div class="requirement-header"><span class="req-id">{}</span><span class="req-badge {}">{}</span></div><div class="requirement-body">"#,
            id, badge_type, badge_type
        )
    }).to_string();

    // RFC 2119 키워드 강조
    result = result
        .replace("(MUST)", "<span class=\"kw-must\">MUST</span>")
        .replace("(SHALL)", "<span class=\"kw-must\">SHALL</span>")
        .replace("(MUST NOT)", "<span class=\"kw-must\">MUST NOT</span>")
        .replace("(SHOULD)", "<span class=\"kw-should\">SHOULD</span>")
        .replace("(SHOULD NOT)", "<span class=\"kw-should\">SHOULD NOT</span>")
        .replace("(MAY)", "<span class=\"kw-may\">MAY</span>");

    // EARS 패턴 강조
    result = result
        .replace("WHEN ", "<strong>WHEN</strong> ")
        .replace("WHILE ", "<strong>WHILE</strong> ")
        .replace("WHERE ", "<strong>WHERE</strong> ")
        .replace("THE SYSTEM SHALL", "<strong>THE SYSTEM SHALL</strong>")
        .replace("THE SYSTEM SHOULD", "<strong>THE SYSTEM SHOULD</strong>")
        .replace("THE SYSTEM MAY", "<strong>THE SYSTEM MAY</strong>")
        .replace("IF ", "<strong>IF</strong> ")
        .replace("THEN ", "<strong>THEN</strong> ");

    result
}

/// HTML Footer 생성
fn generate_html_footer(has_mermaid: bool) -> String {
    let mut footer = String::from(r#"
<footer class="footer">
    <p>Generated by <a href="https://github.com/klic-sdd/gido">GIDO CLI</a> - Spec-Driven Development</p>
    <p>GIDO Style • EARS + RFC 2119</p>
</footer>
</div>
"#);

    if has_mermaid {
        footer.push_str(r#"
<script>
    mermaid.initialize({
        startOnLoad: true,
        theme: document.documentElement.dataset.theme === 'dark' ? 'dark' : 'default'
    });
</script>
"#);
    }

    footer.push_str("</body>\n</html>");
    footer
}

/// TOC 항목 추출
fn extract_toc_entries(req: &str, design: Option<&str>, tasks: Option<&str>) -> Vec<TocEntry> {
    let mut entries = Vec::new();

    entries.push(TocEntry {
        level: 1,
        text: "📋 Requirements".to_string(),
        anchor: "requirements".to_string(),
    });

    // Requirements 섹션의 헤딩 추출
    extract_headings_from_content(req, &mut entries);

    if design.is_some() {
        entries.push(TocEntry {
            level: 1,
            text: "🏗️ Design".to_string(),
            anchor: "design".to_string(),
        });
    }

    if tasks.is_some() {
        entries.push(TocEntry {
            level: 1,
            text: "✅ Tasks".to_string(),
            anchor: "tasks".to_string(),
        });
    }

    entries
}

/// 컨텐츠에서 헤딩 추출
fn extract_headings_from_content(content: &str, entries: &mut Vec<TocEntry>) {
    for line in content.lines() {
        if line.starts_with("## ") {
            let text = line[3..].trim().to_string();
            let anchor = slugify(&text);
            entries.push(TocEntry { level: 2, text, anchor });
        } else if line.starts_with("### ") {
            let text = line[4..].trim().to_string();
            let anchor = slugify(&text);
            entries.push(TocEntry { level: 3, text, anchor });
        }
    }
}

/// 텍스트를 URL 친화적인 형태로 변환
fn slugify(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// HeadingLevel을 HTML 태그로 변환
fn heading_level_to_tag(level: HeadingLevel) -> &'static str {
    match level {
        HeadingLevel::H1 => "h1",
        HeadingLevel::H2 => "h2",
        HeadingLevel::H3 => "h3",
        HeadingLevel::H4 => "h4",
        HeadingLevel::H5 => "h5",
        HeadingLevel::H6 => "h6",
    }
}

/// 스펙 파일 읽기
fn read_spec_file(spec_path: &PathBuf, filename: &str) -> Result<String, String> {
    let file_path = spec_path.join(filename);
    if !file_path.exists() {
        return Err(format!("파일이 존재하지 않습니다: {}", filename));
    }
    fs::read_to_string(&file_path).map_err(|e| format!("파일 읽기 실패: {}", e))
}

// ============================================================
// 기존 함수들 (JSON, Markdown, CSV)
// ============================================================

fn handle_json(name: Option<&str>, output: Option<&str>, pretty: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📊 JSON 내보내기".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = find_specs_dir();
    if !spec_dir.exists() {
        return Err("스펙 디렉토리가 존재하지 않습니다. (.gido/specs 또는 .specs)".to_string());
    }

    let specs = if let Some(n) = name {
        vec![n.to_string()]
    } else {
        collect_spec_names(&spec_dir)?
    };

    if specs.is_empty() {
        println!("\n  {} 내보낼 스펙이 없습니다.", "ℹ️".blue());
        return Ok(());
    }

    println!("\n  {} 스펙: {} 개", "📜".cyan(), specs.len());

    let mut all_data = Vec::new();

    for spec_name in &specs {
        let data = generate_json_data(&spec_dir, spec_name)?;
        all_data.push(data);
    }

    let json = if specs.len() == 1 {
        if pretty {
            format_json_pretty(&all_data[0])
        } else {
            format_json(&all_data[0])
        }
    } else {
        let combined = format!("{{\"specs\": [{}]}}", all_data.join(", "));
        if pretty {
            combined.replace("{", "{\n  ").replace("}", "\n}").replace(",", ",\n  ")
        } else {
            combined
        }
    };

    if let Some(out_path) = output {
        fs::write(out_path, &json).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
        println!("  {} → {}", "✅".green(), out_path);
    } else {
        println!("\n{}", json);
    }

    Ok(())
}

fn handle_markdown(name: &str, output: Option<&str>, toc: bool) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📝 Markdown 병합".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = find_specs_dir().join(name);
    if !spec_dir.exists() {
        return Err(format!("스펙이 존재하지 않습니다: {}", name));
    }

    println!("\n  {} 스펙: {}", "📜".cyan(), name.bold());

    let mut merged = String::new();
    merged.push_str(&format!("# {} Specification\n\n", name));

    if toc {
        merged.push_str("## Table of Contents\n\n");
        merged.push_str("- [Requirements](#requirements)\n");
        if spec_dir.join("design.md").exists() {
            merged.push_str("- [Design](#design)\n");
        }
        if spec_dir.join("tasks.md").exists() {
            merged.push_str("- [Tasks](#tasks)\n");
        }
        merged.push_str("\n---\n\n");
    }

    let req_path = spec_dir.join("requirements.md");
    if req_path.exists() {
        merged.push_str("## Requirements\n\n");
        let content = fs::read_to_string(&req_path)
            .map_err(|e| format!("파일 읽기 실패: {}", e))?;
        let content = remove_first_heading(&content);
        merged.push_str(&content);
        merged.push_str("\n\n");
    }

    let design_path = spec_dir.join("design.md");
    if design_path.exists() {
        merged.push_str("## Design\n\n");
        let content = fs::read_to_string(&design_path)
            .map_err(|e| format!("파일 읽기 실패: {}", e))?;
        let content = remove_first_heading(&content);
        merged.push_str(&content);
        merged.push_str("\n\n");
    }

    let tasks_path = spec_dir.join("tasks.md");
    if tasks_path.exists() {
        merged.push_str("## Tasks\n\n");
        let content = fs::read_to_string(&tasks_path)
            .map_err(|e| format!("파일 읽기 실패: {}", e))?;
        let content = remove_first_heading(&content);
        merged.push_str(&content);
        merged.push_str("\n\n");
    }

    let out_path = output.map(|s| s.to_string())
        .unwrap_or_else(|| format!("{}/{}-merged.md", spec_dir.display(), name));

    fs::write(&out_path, &merged).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
    println!("  {} → {}", "✅".green(), out_path);

    let line_count = merged.lines().count();
    let word_count = merged.split_whitespace().count();
    println!("\n  {}", "📊 통계".yellow());
    println!("  {}", "─".repeat(40));
    println!("    {} 줄 수: {}", "📄".cyan(), line_count);
    println!("    {} 단어 수: {}", "📝".cyan(), word_count);

    Ok(())
}

fn handle_csv(name: Option<&str>, output: Option<&str>, delimiter: &str) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📊 CSV 내보내기".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let spec_dir = find_specs_dir();
    if !spec_dir.exists() {
        return Err("스펙 디렉토리가 존재하지 않습니다. (.gido/specs 또는 .specs)".to_string());
    }

    let specs = if let Some(n) = name {
        vec![n.to_string()]
    } else {
        collect_spec_names(&spec_dir)?
    };

    if specs.is_empty() {
        println!("\n  {} 내보낼 스펙이 없습니다.", "ℹ️".blue());
        return Ok(());
    }

    println!("\n  {} 스펙: {} 개", "📜".cyan(), specs.len());
    println!("  {} 구분자: '{}'", "📊".cyan(), delimiter);

    let mut all_reqs = Vec::new();
    for spec_name in &specs {
        let reqs = extract_requirements(&spec_dir, spec_name)?;
        all_reqs.extend(reqs);
    }

    let mut csv = String::new();
    csv.push_str(&format!("ID{}Type{}Description{}Priority{}Spec\n",
        delimiter, delimiter, delimiter, delimiter));

    for req in &all_reqs {
        let desc = req.description.replace(delimiter, " ").replace('\n', " ");
        csv.push_str(&format!("{}{}{}{}{}{}{}{}{}",
            req.id, delimiter,
            req.req_type, delimiter,
            truncate(&desc, 100), delimiter,
            req.priority, delimiter,
            req.spec_name
        ));
        csv.push('\n');
    }

    if let Some(out_path) = output {
        fs::write(out_path, &csv).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
        println!("  {} → {}", "✅".green(), out_path);
    } else {
        let default_path = format!("{}/requirements.csv", spec_dir.display());
        fs::write(&default_path, &csv).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
        println!("  {} → {}", "✅".green(), default_path);
    }

    println!("\n  {} 총 {} 개 요구사항 내보냄", "📊".cyan(), all_reqs.len());

    Ok(())
}

/// 스펙 이름 목록 수집
fn collect_spec_names(spec_dir: &PathBuf) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(spec_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    names.push(name.to_string());
                }
            }
        }
    }
    Ok(names)
}

/// JSON 데이터 생성
fn generate_json_data(spec_dir: &PathBuf, name: &str) -> Result<String, String> {
    let spec_path = spec_dir.join(name);
    let reqs = extract_requirements(spec_dir, name)?;
    let has_design = spec_path.join("design.md").exists();
    let has_tasks = spec_path.join("tasks.md").exists();

    let reqs_json: Vec<String> = reqs.iter()
        .map(|r| format!(
            "{{\"id\":\"{}\",\"type\":\"{}\",\"description\":\"{}\",\"priority\":\"{}\"}}",
            r.id, r.req_type, escape_json(&r.description), r.priority
        ))
        .collect();

    Ok(format!(
        "{{\"name\":\"{}\",\"hasDesign\":{},\"hasTasks\":{},\"requirements\":[{}]}}",
        name, has_design, has_tasks, reqs_json.join(",")
    ))
}

/// 요구사항 추출
fn extract_requirements(spec_dir: &PathBuf, name: &str) -> Result<Vec<Requirement>, String> {
    let req_path = spec_dir.join(name).join("requirements.md");
    if !req_path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(&req_path)
        .map_err(|e| format!("파일 읽기 실패: {}", e))?;

    let re = Regex::new(r"\*\*((G-(FUN|OPS|BIZ|DAT)|REQ|NFR|BIZ|DATA)-[A-Z0-9-]+)\*\*[:\s]*(.*)").unwrap();
    let mut reqs = Vec::new();

    for cap in re.captures_iter(&content) {
        let id = cap[1].to_string();
        let req_type = if id.starts_with("G-") {
            id[2..5].to_string()
        } else {
            id.split('-').next().unwrap_or("REQ").to_string()
        };
        let description = cap.get(4).map_or("", |m| m.as_str()).to_string();

        let priority = if description.contains("MUST") || description.contains("SHALL") {
            "P0".to_string()
        } else if description.contains("SHOULD") {
            "P1".to_string()
        } else if description.contains("MAY") {
            "P2".to_string()
        } else {
            "P1".to_string()
        };

        reqs.push(Requirement {
            id,
            req_type,
            description,
            priority,
            spec_name: name.to_string(),
        });
    }

    Ok(reqs)
}

fn format_json_pretty(json: &str) -> String {
    json.replace("{", "{\n  ")
        .replace("}", "\n}")
        .replace(",", ",\n  ")
        .replace("[", "[\n    ")
        .replace("]", "\n  ]")
}

fn format_json(json: &str) -> String {
    json.to_string()
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn remove_first_heading(content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut result = Vec::new();
    let mut found_first = false;

    for line in lines {
        if !found_first && line.starts_with('#') && !line.starts_with("##") {
            found_first = true;
            continue;
        }
        result.push(line);
    }

    result.join("\n")
}

/// HTML 이스케이프
fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// 문자열 자르기
fn truncate(s: &str, max_len: usize) -> String {
    if s.len() > max_len {
        format!("{}...", &s[..max_len])
    } else {
        s.to_string()
    }
}

//! HTML 내보내기 모듈
//!
//! 스펙을 HTML 형식으로 내보내기 (pulldown-cmark, Mermaid.js 지원)

use colored::Colorize;
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use regex::Regex;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::helpers::{
    collect_spec_names, escape_html, export_spec_dir_path, extract_toc_entries, find_specs_dir,
    is_real_dir, read_spec_file,
};
use super::theme::load_theme;
use super::types::{ThemeConfig, TocEntry};

const REQUIREMENT_ID_MARKER_PATTERN: &str =
    r"\*\*((G-(FUN|OPS|BIZ|DAT)|REQ|NFR|BIZ|DATA)-[A-Z0-9-]+)\*\*";

fn compile_export_html_regex(pattern: &str) -> Result<Regex, regex::Error> {
    Regex::new(pattern)
}

pub fn handle_html(
    name: Option<&str>,
    output: Option<&str>,
    color_mode: &str,
    theme_name: &str,
    include_toc: bool,
) -> Result<(), String> {
    println!(
        "\n{}",
        "═══════════════════════════════════════════════".cyan()
    );
    println!("{}", "       📄 HTML 내보내기".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════".cyan()
    );

    let spec_dir = find_specs_dir();
    if !is_real_dir(&spec_dir) {
        return Err(
            "스펙 디렉토리가 존재하지 않습니다. (.gido/specs 또는 .gido/specs)".to_string(),
        );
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
    println!(
        "  {} 테마: {} ({})",
        "🎨".cyan(),
        theme_name,
        if theme_loaded { "외부 CSS" } else { "내장" }
    );
    println!("  {} 모드: {}", "🌓".cyan(), color_mode);
    println!(
        "  {} TOC: {}",
        "📑".cyan(),
        if include_toc { "포함" } else { "미포함" }
    );

    for spec_name in &specs {
        let html = generate_html_v2(&spec_dir, spec_name, color_mode, include_toc, &theme_config)?;

        let out_path = if let Some(o) = output {
            if specs.len() == 1 {
                PathBuf::from(o)
            } else {
                PathBuf::from(o).join(format!("{}.html", spec_name))
            }
        } else {
            spec_dir.join(spec_name).join(format!("{}.html", spec_name))
        };

        write_html_output(&out_path, &html)?;
        println!("  {} {} → {}", "✅".green(), spec_name, out_path.display());
    }

    Ok(())
}

fn ensure_output_parent(path: &Path) -> Result<(), String> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    if parent.as_os_str().is_empty() {
        return Ok(());
    }

    match parent.symlink_metadata() {
        Ok(metadata) if metadata.file_type().is_dir() => Ok(()),
        Ok(_) => Err(format!(
            "출력 디렉토리가 실제 디렉토리가 아닙니다: {}",
            parent.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            fs::create_dir_all(parent).map_err(|e| format!("출력 디렉토리 생성 실패: {}", e))?;
            if is_real_dir(parent) {
                Ok(())
            } else {
                Err(format!(
                    "출력 디렉토리가 실제 디렉토리가 아닙니다: {}",
                    parent.display()
                ))
            }
        }
        Err(e) => Err(format!("출력 디렉토리 확인 실패: {}", e)),
    }
}

fn write_html_output(path: &Path, content: &str) -> Result<(), String> {
    ensure_output_parent(path)?;

    match path.symlink_metadata() {
        Ok(metadata) if metadata.file_type().is_file() => {}
        Ok(_) => {
            return Err(format!(
                "출력 파일이 실제 파일이 아닙니다: {}",
                path.display()
            ));
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(format!("출력 파일 확인 실패: {}", e)),
    }

    fs::write(path, content).map_err(|e| format!("파일 쓰기 실패: {}", e))
}

/// 개선된 HTML 생성 (pulldown-cmark 기반)
fn generate_html_v2(
    spec_dir: &Path,
    name: &str,
    color_mode: &str,
    include_toc: bool,
    theme: &ThemeConfig,
) -> Result<String, String> {
    let spec_path = export_spec_dir_path(spec_dir, name)?;

    // 스펙 파일 읽기
    let req_content = read_spec_file(&spec_path, "requirements.md")?;
    let design_content = read_spec_file(&spec_path, "design.md").ok();
    let tasks_content = read_spec_file(&spec_path, "tasks.md").ok();

    // TOC 생성
    let toc_entries = if include_toc {
        extract_toc_entries(
            &req_content,
            design_content.as_deref(),
            tasks_content.as_deref(),
        )
    } else {
        Vec::new()
    };

    // Mermaid 블록 감지
    let has_mermaid = req_content.contains("```mermaid")
        || design_content
            .as_ref()
            .is_some_and(|c| c.contains("```mermaid"))
        || tasks_content
            .as_ref()
            .is_some_and(|c| c.contains("```mermaid"));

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
fn generate_html_header_v2(
    name: &str,
    color_mode: &str,
    has_mermaid: bool,
    theme: &ThemeConfig,
) -> String {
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
        } else {
            ""
        },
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
        footer.push_str(&format!(
            r#"
<script>
    mermaid.initialize({{
        startOnLoad: true,
        theme: '{}'
    }});
</script>
"#,
            if color_mode == "dark" {
                "dark"
            } else {
                "default"
            }
        ));
    }

    footer.push_str("</body>\n</html>");
    footer
}

/// TOC 렌더링
fn render_toc(entries: &[TocEntry]) -> String {
    let mut html = String::from(
        r#"<nav class="toc-sidebar">
    <div class="toc-title">📑 목차</div>
    <ul class="toc-list">
"#,
    );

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
            Event::Start(tag) => match tag {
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
            },
            Event::End(tag) => match tag {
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
                        html.push_str(&format!(
                            "<div class=\"mermaid\">\n{}</div>\n",
                            code_content.trim()
                        ));
                    } else {
                        html.push_str(&format!(
                            "<pre><code class=\"language-{}\">{}</code></pre>\n",
                            if code_lang.is_empty() {
                                "text"
                            } else {
                                &code_lang
                            },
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
            },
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
    if let Ok(req_re) = compile_export_html_regex(REQUIREMENT_ID_MARKER_PATTERN) {
        result = req_re
            .replace_all(&result, |caps: &regex::Captures| {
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
            })
            .to_string();
    }

    // RFC 2119 키워드 강조
    result = result
        .replace("(MUST)", "<span class=\"kw-must\">MUST</span>")
        .replace("(SHALL)", "<span class=\"kw-must\">SHALL</span>")
        .replace("(MUST NOT)", "<span class=\"kw-must\">MUST NOT</span>")
        .replace("(SHOULD)", "<span class=\"kw-should\">SHOULD</span>")
        .replace(
            "(SHOULD NOT)",
            "<span class=\"kw-should\">SHOULD NOT</span>",
        )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_requirement_text_cardizes_gido_ids() {
        let html = process_requirement_text("**G-FUN-AUTH-001** (MUST)");

        assert!(html.contains(r#"<span class="req-id">G-FUN-AUTH-001</span>"#));
        assert!(html.contains(r#"<span class="kw-must">MUST</span>"#));
    }

    #[test]
    fn requirement_id_marker_pattern_compiles() {
        assert!(compile_export_html_regex(REQUIREMENT_ID_MARKER_PATTERN).is_ok());
    }

    #[test]
    fn compile_export_html_regex_reports_invalid_patterns() {
        let err = compile_export_html_regex("(").unwrap_err();

        assert!(!err.to_string().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn write_html_output_rejects_symlinked_output_file() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.html");
        let output = dir.path().join("demo.html");
        fs::write(&outside, "unchanged").unwrap();
        std::os::unix::fs::symlink(&outside, &output).unwrap();

        assert!(write_html_output(&output, "changed").is_err());
        assert_eq!(fs::read_to_string(outside).unwrap(), "unchanged");
    }

    #[cfg(unix)]
    #[test]
    fn write_html_output_rejects_symlinked_parent_dir() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let linked_parent = dir.path().join("out");
        std::os::unix::fs::symlink(outside.path(), &linked_parent).unwrap();

        assert!(write_html_output(&linked_parent.join("demo.html"), "changed").is_err());
        assert!(!outside.path().join("demo.html").exists());
    }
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

/// 기본 CSS (테마 파일이 없을 때 사용)
fn get_default_css() -> &'static str {
    include_str!("default_css.inc")
}

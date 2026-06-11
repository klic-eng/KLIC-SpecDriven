//! 테마 로딩 모듈
//!
//! .gido/modules/themes/ 디렉토리에서 테마 로드

use std::fs;

use super::types::{ThemeColors, ThemeConfig};

/// 테마 로드
pub fn load_theme(theme_name: &str) -> ThemeConfig {
    // .gido/modules/themes/ 디렉토리에서 테마 탐색
    let themes_base = crate::gido_paths::modules_dir().join("themes");
    let safe_theme_name = safe_theme_dir_name(theme_name).unwrap_or("default");
    let theme_dir = themes_base.join(safe_theme_name);
    let mut config = ThemeConfig {
        name: safe_theme_name.to_string(),
        ..ThemeConfig::default()
    };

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
                    if header
                        .get("enabled")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false)
                    {
                        if let Some(html) = header.get("html").and_then(|v| v.as_str()) {
                            config.header_html = Some(html.to_string());
                        }
                    }
                }

                // Footer
                if let Some(footer) = parsed.get("footer").and_then(|v| v.as_table()) {
                    if footer
                        .get("enabled")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(true)
                    {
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

fn safe_theme_dir_name(theme_name: &str) -> Option<&str> {
    let is_safe = !theme_name.is_empty()
        && theme_name != "."
        && theme_name != ".."
        && !theme_name.contains('/')
        && !theme_name.contains('\\')
        && !theme_name.contains("..")
        && !theme_name.chars().any(char::is_control);

    is_safe.then_some(theme_name)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_theme_dir_name_rejects_path_like_names() {
        for name in [
            "",
            ".",
            "..",
            "../outside",
            "nested/theme",
            r"nested\theme",
            "a..b",
        ] {
            assert!(safe_theme_dir_name(name).is_none());
        }
    }

    #[test]
    fn load_theme_falls_back_for_unsafe_theme_name() {
        assert_eq!(load_theme("../outside").name, "default");
    }
}

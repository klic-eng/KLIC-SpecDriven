//! Markdown CLI Commands
//!
//! MUSE Markdown Storage 관리 CLI 명령어

use clap::Subcommand;
use colored::Colorize;
use gido::muse::markdown::{MarkdownEntry, MarkdownStorage, MarkdownType};

#[derive(Subcommand, Clone, Debug)]
pub enum MarkdownAction {
    /// Markdown 파일 초기화
    Init {
        /// 강제 초기화 (기존 파일 덮어쓰기)
        #[arg(long)]
        force: bool,
    },

    /// Markdown 파일 목록 조회
    List {
        /// 내용도 표시
        #[arg(short, long)]
        content: bool,
    },

    /// Markdown 파일 읽기
    Read {
        /// 파일 타입 (soul, memory, heartbeat)
        #[arg(short, long)]
        r#type: String,
    },

    /// Markdown 파일에 엔트리 추가
    Append {
        /// 파일 타입 (soul, memory, heartbeat)
        #[arg(short, long)]
        r#type: String,

        /// 제목
        #[arg(long)]
        title: String,

        /// 내용
        #[arg(short, long)]
        content: String,

        /// 태그 (쉼표로 구분)
        #[arg(long)]
        tags: Option<String>,
    },

    /// Markdown 파일 직접 쓰기
    Write {
        /// 파일 타입 (soul, memory, heartbeat)
        #[arg(short, long)]
        r#type: String,

        /// 내용 (파일로부터 읽기: @filename)
        #[arg(long)]
        content: String,
    },
}

pub fn handle_markdown(action: MarkdownAction) -> Result<(), String> {
    match action {
        MarkdownAction::Init { force } => init_markdown(force),
        MarkdownAction::List { content } => list_markdown(content),
        MarkdownAction::Read { r#type } => read_markdown(&r#type),
        MarkdownAction::Append {
            r#type,
            title,
            content,
            tags,
        } => {
            let rt = tokio::runtime::Runtime::new()
                .map_err(|e| format!("Tokio 런타임 생성 실패: {}", e))?;
            rt.block_on(async { append_markdown(&r#type, &title, &content, tags).await })
        }
        MarkdownAction::Write { r#type, content } => {
            let rt = tokio::runtime::Runtime::new()
                .map_err(|e| format!("Tokio 런타임 생성 실패: {}", e))?;
            rt.block_on(async { write_markdown(&r#type, &content).await })
        }
    }
}

/// 문자열을 MarkdownType으로 변환
fn parse_markdown_type(s: &str) -> Result<MarkdownType, String> {
    match s.to_lowercase().as_str() {
        "soul" => Ok(MarkdownType::Soul),
        "memory" => Ok(MarkdownType::Memory),
        "heartbeat" => Ok(MarkdownType::Heartbeat),
        _ => Err(format!(
            "잘못된 markdown 타입: {}. 예상값: soul, memory, heartbeat",
            s
        )),
    }
}

/// Markdown 초기화
fn init_markdown(force: bool) -> Result<(), String> {
    let storage = MarkdownStorage::from_project_root();
    let muse_dir = storage.muse_dir();

    if muse_dir.exists() && !force {
        println!(
            "{} Markdown 디렉토리가 이미 존재합니다",
            "Info:".yellow().bold()
        );
        println!("  {} {}", "Path:".cyan(), muse_dir.display());
        println!("  {} --force 옵션을 사용하여 초기화하세요", "Use:".yellow());
        return Ok(());
    }

    println!("{} Markdown 초기화 중...", "초기화 중".cyan().bold());

    let rt =
        tokio::runtime::Runtime::new().map_err(|e| format!("Tokio 런타임 생성 실패: {}", e))?;

    rt.block_on(async {
        if force && muse_dir.exists() {
            // 기존 파일 백업
            for md_type in [
                MarkdownType::Soul,
                MarkdownType::Memory,
                MarkdownType::Heartbeat,
            ] {
                let path = muse_dir.join(md_type.filename());
                if path.exists() {
                    let backup_path =
                        path.with_extension(format!("md.{}", chrono::Utc::now().timestamp()));
                    std::fs::copy(&path, &backup_path)
                        .map_err(|e| format!("{} 백업 실패: {}", md_type.filename(), e))?;
                    println!(
                        "  {} {} -> {}",
                        "백업 완료:".yellow(),
                        md_type.filename(),
                        backup_path.display()
                    );
                }
            }
        }

        storage.initialize().await
    })?;

    println!("{} Markdown 초기화 완료", "성공".green().bold());
    println!("  {} {}", "경로:".cyan(), muse_dir.display());
    println!();
    println!("생성된 파일:");
    println!("  - soul.md       어시스턴트 정체성");
    println!("  - memory.md     영구 기억");
    println!("  - heartbeat.md  활동 로그");

    Ok(())
}

/// Markdown 목록 조회
fn list_markdown(show_content: bool) -> Result<(), String> {
    let storage = MarkdownStorage::from_project_root();
    let muse_dir = storage.muse_dir();

    if !muse_dir.exists() {
        println!("{} Markdown 디렉토리가 없습니다", "Info:".yellow().bold());
        println!("  {} gido markdown init", "Run:".cyan());
        return Ok(());
    }

    println!("{} Markdown 파일", "Files:".cyan().bold());
    println!("  {} {}\n", "Path:".yellow(), muse_dir.display());

    let rt =
        tokio::runtime::Runtime::new().map_err(|e| format!("Tokio 런타임 생성 실패: {}", e))?;

    rt.block_on(async {
        for md_type in [
            MarkdownType::Soul,
            MarkdownType::Memory,
            MarkdownType::Heartbeat,
        ] {
            let path = muse_dir.join(md_type.filename());

            if path.exists() {
                let metadata = std::fs::metadata(&path)
                    .map_err(|e| format!("메타데이터 가져오기 실패: {}", e))?;

                let modified = metadata
                    .modified()
                    .ok()
                    .map(|t| {
                        chrono::DateTime::<chrono::Utc>::from(t)
                            .format("%Y-%m-%d %H:%M")
                            .to_string()
                    })
                    .unwrap_or_else(|| "Unknown".to_string());

                println!("  {} {}", "File:".green(), md_type.filename());
                println!("    {} {} bytes", "Size:".yellow(), metadata.len());
                println!("    {} {}", "Modified:".yellow(), modified);

                if show_content {
                    let content = storage.read(md_type).await?;
                    let preview: String = content.lines().take(5).collect::<Vec<_>>().join("\n");
                    println!("    {} \n{}", "Preview:".yellow(), preview);
                    if content.lines().count() > 5 {
                        println!(
                            "    {} (... {} more lines)",
                            "...".dimmed(),
                            content.lines().count() - 5
                        );
                    }
                }
                println!();
            } else {
                println!(
                    "  {} {} ({} -)",
                    "File:".yellow(),
                    md_type.filename(),
                    "not found".red()
                );
                println!();
            }
        }

        Ok::<(), String>(())
    })?;

    Ok(())
}

/// Markdown 파일 읽기
fn read_markdown(type_str: &str) -> Result<(), String> {
    let md_type = parse_markdown_type(type_str)?;
    let storage = MarkdownStorage::from_project_root();
    let muse_dir = storage.muse_dir();

    if !muse_dir.exists() {
        return Err("Markdown 디렉토리가 없습니다. `gido markdown init`을 실행하세요.".to_string());
    }

    let path = muse_dir.join(md_type.filename());

    if !path.exists() {
        return Err(format!(
            "{} 파일이 없습니다. `gido markdown init`을 실행하세요.",
            md_type.filename()
        ));
    }

    let rt =
        tokio::runtime::Runtime::new().map_err(|e| format!("Tokio 런타임 생성 실패: {}", e))?;

    let content = rt.block_on(async { storage.read(md_type).await })?;

    println!("{}", content);

    Ok(())
}

/// Markdown 파일에 엔트리 추가
async fn append_markdown(
    type_str: &str,
    title: &str,
    content: &str,
    tags: Option<String>,
) -> Result<(), String> {
    let md_type = parse_markdown_type(type_str)?;
    let storage = MarkdownStorage::from_project_root();
    let muse_dir = storage.muse_dir();

    if !muse_dir.exists() {
        return Err("Markdown 디렉토리가 없습니다. `gido markdown init`을 실행하세요.".to_string());
    }

    let path = muse_dir.join(md_type.filename());

    if !path.exists() {
        return Err(format!(
            "{} 파일이 없습니다. `gido markdown init`을 실행하세요.",
            md_type.filename()
        ));
    }

    // 태그 파싱
    let tag_list: Vec<String> = tags
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    // 엔트리 생성
    let entry = MarkdownEntry::new(title.to_string(), content.to_string(), tag_list);

    // 추가
    storage.append(md_type, &entry).await?;

    println!("{} 엔트리를 추가했습니다", "Added".green().bold());
    println!("  {} {}", "File:".cyan(), md_type.filename());
    println!("  {} {}", "Title:".cyan(), title);

    Ok(())
}

/// Markdown 파일 직접 쓰기
async fn write_markdown(type_str: &str, content: &str) -> Result<(), String> {
    let md_type = parse_markdown_type(type_str)?;
    let storage = MarkdownStorage::from_project_root();
    let muse_dir = storage.muse_dir();

    if !muse_dir.exists() {
        return Err("Markdown 디렉토리가 없습니다. `gido markdown init`을 실행하세요.".to_string());
    }

    storage.write(md_type, content).await?;

    println!("{} 파일을 썼습니다", "Wrote".green().bold());
    println!("  {} {}", "File:".cyan(), md_type.filename());
    println!("  {} {} bytes", "Size:".cyan(), content.len());

    Ok(())
}

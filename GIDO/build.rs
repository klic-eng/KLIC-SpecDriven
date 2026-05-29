use std::{
    env,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::SystemTime,
};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let web_dir = manifest_dir.join("web");
    let src_dir = web_dir.join("src");
    let dist_dir = web_dir.join("dist");

    if !src_dir.exists() {
        return;
    }

    watch_path(&web_dir.join("package.json"));
    watch_path(&web_dir.join("bun.lock"));
    watch_path(&web_dir.join("index.html"));
    watch_path(&web_dir.join("vite.config.ts"));
    watch_path(&web_dir.join("tsconfig.json"));
    watch_path(&web_dir.join("tsconfig.app.json"));
    watch_path(&web_dir.join("tsconfig.node.json"));
    watch_path(&web_dir.join("components.json"));
    watch_dir(&src_dir);
    watch_dir(&web_dir.join("public"));

    if !needs_web_build(&web_dir, &dist_dir) {
        return;
    }

    println!("cargo:warning=Building embedded web dashboard bundle");
    ensure_bun_available();
    ensure_web_dependencies(&web_dir);
    run(&mut Command::new("bun")
        .arg("run")
        .arg("build")
        .current_dir(&web_dir));
}

fn needs_web_build(web_dir: &Path, dist_dir: &Path) -> bool {
    if !dist_dir.join("index.html").exists() {
        return true;
    }

    let Some(dist_mtime) = latest_modified(dist_dir) else {
        return true;
    };

    let watched = [
        web_dir.join("package.json"),
        web_dir.join("bun.lock"),
        web_dir.join("index.html"),
        web_dir.join("vite.config.ts"),
        web_dir.join("tsconfig.json"),
        web_dir.join("tsconfig.app.json"),
        web_dir.join("tsconfig.node.json"),
        web_dir.join("components.json"),
        web_dir.join("src"),
        web_dir.join("public"),
    ];

    watched
        .iter()
        .filter_map(|path| latest_modified(path))
        .any(|mtime| mtime > dist_mtime)
}

fn ensure_bun_available() {
    let status = Command::new("bun")
        .arg("--version")
        .status()
        .unwrap_or_else(|err| panic!("bun is required to build embedded web dashboard: {err}"));

    if !status.success() {
        panic!("bun is required to build embedded web dashboard");
    }
}

fn ensure_web_dependencies(web_dir: &Path) {
    if web_dir.join("node_modules").exists() {
        return;
    }

    run(Command::new("bun")
        .arg("install")
        .arg("--frozen-lockfile")
        .current_dir(web_dir));
}

fn run(command: &mut Command) {
    let program = command.get_program().to_string_lossy().into_owned();
    let args = command
        .get_args()
        .map(OsStr::to_string_lossy)
        .collect::<Vec<_>>()
        .join(" ");

    let status = command
        .status()
        .unwrap_or_else(|err| panic!("failed to run `{program} {args}`: {err}"));

    if !status.success() {
        panic!("`{program} {args}` failed with status {status}");
    }
}

fn watch_path(path: &Path) {
    if path.exists() {
        println!("cargo:rerun-if-changed={}", path.display());
    }
}

fn watch_dir(path: &Path) {
    if !path.exists() {
        return;
    }

    println!("cargo:rerun-if-changed={}", path.display());

    let Ok(entries) = fs::read_dir(path) else {
        return;
    };

    for entry in entries.flatten() {
        let child = entry.path();
        if child.is_dir() {
            watch_dir(&child);
        } else {
            watch_path(&child);
        }
    }
}

fn latest_modified(path: &Path) -> Option<SystemTime> {
    let metadata = fs::metadata(path).ok()?;
    if metadata.is_file() {
        return metadata.modified().ok();
    }

    let entries = fs::read_dir(path).ok()?;
    let mut latest = metadata.modified().ok();

    for entry in entries.flatten() {
        if let Some(modified) = latest_modified(&entry.path()) {
            latest = Some(match latest {
                Some(current) if current >= modified => current,
                _ => modified,
            });
        }
    }

    latest
}

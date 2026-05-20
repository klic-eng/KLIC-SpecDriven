use gido::sponte::worktree::WorktreeManager;
use std::process::Command;
use tempfile::TempDir;

fn setup_git_repo() -> TempDir {
    let tmp = TempDir::new().unwrap();
    // Configure git user for commits (required in some environments)
    Command::new("git")
        .args(["init"])
        .current_dir(tmp.path())
        .output()
        .unwrap();
    Command::new("git")
        .args(["config", "user.email", "test@test.com"])
        .current_dir(tmp.path())
        .output()
        .unwrap();
    Command::new("git")
        .args(["config", "user.name", "Test"])
        .current_dir(tmp.path())
        .output()
        .unwrap();
    Command::new("git")
        .args(["commit", "--allow-empty", "-m", "init"])
        .current_dir(tmp.path())
        .output()
        .unwrap();
    tmp
}

#[test]
fn test_create_worktree() {
    let repo = setup_git_repo();
    let wt_dir = repo.path().join("worktrees");
    let mgr = WorktreeManager::new(repo.path(), &wt_dir);
    let info = mgr.create(1).unwrap();
    assert!(info.path.exists(), "worktree path should exist");
    assert_eq!(info.branch, "sponte-w1");
    assert_eq!(info.worker_id, 1);
}

#[test]
fn test_remove_worktree() {
    let repo = setup_git_repo();
    let wt_dir = repo.path().join("worktrees");
    let mgr = WorktreeManager::new(repo.path(), &wt_dir);
    mgr.create(1).unwrap();
    mgr.remove(1).unwrap();
    assert!(
        !wt_dir.join("w1").exists(),
        "worktree dir should be removed"
    );
}

#[test]
fn test_list_worktrees() {
    let repo = setup_git_repo();
    let wt_dir = repo.path().join("worktrees");
    let mgr = WorktreeManager::new(repo.path(), &wt_dir);
    mgr.create(1).unwrap();
    mgr.create(2).unwrap();
    let list = mgr.list().unwrap();
    assert_eq!(list.len(), 2, "should list 2 worktrees");
}

#[test]
fn test_remove_all() {
    let repo = setup_git_repo();
    let wt_dir = repo.path().join("worktrees");
    let mgr = WorktreeManager::new(repo.path(), &wt_dir);
    mgr.create(1).unwrap();
    mgr.create(2).unwrap();
    mgr.remove_all().unwrap();
    assert!(
        mgr.list().unwrap().is_empty(),
        "should have no worktrees after remove_all"
    );
}

#[test]
fn test_create_worktree_idempotent() {
    // Second create with same id should succeed using -B flag
    let repo = setup_git_repo();
    let wt_dir = repo.path().join("worktrees");
    let mgr = WorktreeManager::new(repo.path(), &wt_dir);
    let info1 = mgr.create(3).unwrap();
    assert!(info1.path.exists());
    // Remove worktree but keep branch, then re-create
    Command::new("git")
        .args([
            "worktree",
            "remove",
            info1.path.to_str().unwrap(),
            "--force",
        ])
        .current_dir(repo.path())
        .output()
        .unwrap();
    // Re-create should work with -B
    let info2 = mgr.create(3).unwrap();
    assert!(info2.path.exists());
    assert_eq!(info2.branch, "sponte-w3");
}

#[test]
fn test_reset_to() {
    let repo = setup_git_repo();
    let wt_dir = repo.path().join("worktrees");
    let mgr = WorktreeManager::new(repo.path(), &wt_dir);
    mgr.create(4).unwrap();

    // Get HEAD commit hash
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(repo.path())
        .output()
        .unwrap();
    let commit_hash = String::from_utf8_lossy(&output.stdout).trim().to_string();

    // reset_to should succeed
    mgr.reset_to(4, &commit_hash).unwrap();
}

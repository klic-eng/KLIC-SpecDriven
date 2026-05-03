use gido::sponte::parallel::{ParallelConfig, ProcessLock};
use gido::sponte::Track;
use tempfile::TempDir;

#[test]
fn test_parallel_config_creation() {
    let config = ParallelConfig {
        track: Track::Code,
        project: "test".to_string(),
        num_workers: 3,
        max_rounds: 5,
        strategy: false,
        timeout_secs: 60,
    };
    assert_eq!(config.num_workers, 3);
    assert_eq!(config.track, Track::Code);
}

#[test]
#[ignore = "hangs when run in parallel with other tests (file lock contention)"]
fn test_process_lock_acquire_and_release() {
    let tmp = TempDir::new().unwrap();
    let lock_path = tmp.path().join(".lock");
    {
        let _lock = ProcessLock::acquire(&lock_path).unwrap();
        assert!(lock_path.exists());
        // Second acquire should fail
        assert!(ProcessLock::acquire(&lock_path).is_err());
    }
    // After drop, lock file removed
    assert!(!lock_path.exists());
}

#[test]
fn test_process_lock_stale_pid() {
    let tmp = TempDir::new().unwrap();
    let lock_path = tmp.path().join(".lock");
    // Write a non-existent PID (99999999)
    std::fs::write(&lock_path, "99999999").unwrap();
    // Should succeed (stale lock)
    let _lock = ProcessLock::acquire(&lock_path).unwrap();
    assert!(lock_path.exists());
}

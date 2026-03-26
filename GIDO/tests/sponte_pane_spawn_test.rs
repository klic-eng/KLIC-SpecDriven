use gido::sponte::pane_spawn::{detect_spawner, SubprocessSpawner, PaneSpawner};

#[test]
fn test_subprocess_always_available() {
    let spawner = SubprocessSpawner;
    assert!(spawner.is_available());
    assert_eq!(spawner.name(), "subprocess");
}

#[test]
fn test_detect_spawner_returns_something() {
    let spawner = detect_spawner();
    assert!(!spawner.name().is_empty());
}

#[test]
fn test_subprocess_spawn_and_kill() {
    let spawner = SubprocessSpawner;
    let handle = spawner.spawn(1, "sleep 60").unwrap();
    assert_eq!(handle.worker_id, 1);
    assert_eq!(handle.backend, "subprocess");
    assert!(handle.pid.is_some());
    spawner.kill(&handle).unwrap();
}

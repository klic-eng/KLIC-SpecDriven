use gido::gido_paths;
use gido::sponte::worker;
use gido::sponte::Track;

pub fn handle_worker(track: Track, project: &str, worker_id: u32) -> Result<(), String> {
    let sponte_root = gido_paths::gido_dir().join("sponte");
    let queue_dir = track.queue_dir(&sponte_root, project);
    worker::run_worker(worker_id, &queue_dir, 500)
}

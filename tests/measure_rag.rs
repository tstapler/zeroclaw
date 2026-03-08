use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::Instant;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_hardware_rag_load_blocks_runtime() {
    let workspace_dir = std::env::current_dir().unwrap();
    let datasheet_dir = "mock_datasheets";

    println!("Starting HardwareRag::load baseline benchmark...");

    let start = Instant::now();

    // Spawn a background task to measure if it gets blocked
    let ticks = Arc::new(Mutex::new(0));
    let ticks_clone = ticks.clone();

    let bg = tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(10)).await;
            *ticks_clone.lock().unwrap() += 1;
        }
    });

    // Simulate what happens in process_message
    let hardware_rag: Option<zeroclaw::rag::HardwareRag> = Some(datasheet_dir)
        .filter(|d| !d.trim().is_empty())
        .map(|dir| zeroclaw::rag::HardwareRag::load(&workspace_dir, dir.trim()))
        .and_then(Result::ok)
        .filter(|r: &zeroclaw::rag::HardwareRag| !r.is_empty());

    let elapsed = start.elapsed();
    bg.abort();

    let tick_count = *ticks.lock().unwrap();

    println!("Loaded HardwareRag in {:?}", elapsed);
    println!("Background ticks during load: {}", tick_count);

    // We expect tick_count to be low because the runtime is blocked
    // The elapsed time should be > 10ms
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_hardware_rag_load_nonblocking() {
    let workspace_dir = std::env::current_dir().unwrap();
    let datasheet_dir = "mock_datasheets";

    println!("Starting HardwareRag::load non-blocking benchmark...");

    let start = Instant::now();

    let ticks = Arc::new(Mutex::new(0));
    let ticks_clone = ticks.clone();

    let bg = tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(10)).await;
            *ticks_clone.lock().unwrap() += 1;
        }
    });

    // Wrapped in spawn_blocking
    let workspace_dir_clone = workspace_dir.clone();
    let dir_clone = datasheet_dir.to_string();

    let hardware_rag: Option<zeroclaw::rag::HardwareRag> = tokio::task::spawn_blocking(move || {
        zeroclaw::rag::HardwareRag::load(&workspace_dir_clone, &dir_clone)
    })
    .await
    .unwrap()
    .ok()
    .filter(|r: &zeroclaw::rag::HardwareRag| !r.is_empty());

    let elapsed = start.elapsed();
    bg.abort();

    let tick_count = *ticks.lock().unwrap();

    println!("Loaded HardwareRag in {:?}", elapsed);
    println!(
        "Background ticks during load (non-blocking): {}",
        tick_count
    );

    // We expect tick_count to be much higher because the runtime is NOT blocked
}

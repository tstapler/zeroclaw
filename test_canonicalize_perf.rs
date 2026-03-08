use std::time::Instant;

#[tokio::main]
async fn main() {
    let now = Instant::now();
    let p = std::path::Path::new(".");
    for _ in 0..1000 {
        let _ = std::fs::canonicalize(p);
    }
    println!("Sync: {:?}", now.elapsed());

    let now = Instant::now();
    for _ in 0..1000 {
        let _ = tokio::fs::canonicalize(p).await;
    }
    println!("Async: {:?}", now.elapsed());
}

use axum::{routing::get, Router};
use std::net::SocketAddr;
use tokio::time::{self, Duration};

#[tokio::main]
async fn main() {
    // 1. Initialize Logging
    tracing_subscriber::fmt::init();

    // 2. Spawn the Heartbeat (Background Worker)
    tokio::spawn(async move {
        let mut interval = time::interval(Duration::from_secs(60)); // Check every minute
        loop {
            interval.tick().await;
            // TODO: Poll SQLite for scheduled posts
            tracing::info!("❤️‍🔥 Heartbeat: Checking for scheduled posts... ❤️‍🔥");
        }
    });

    // 3. Build the Router
    let app = Router::new()
        .route("/health", get(|| async { "⚡ Voltio is Energized" }));

    // 4. Run the Server
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    tracing::info!("🚀 Voltio Backend listening on {} 🚀", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

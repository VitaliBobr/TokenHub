mod PoolKey;
mod handlers;

use PoolKey::PoolKey as StructPoolKey;
use axum::{Router, routing::get, routing::post};
use std::sync::Arc;

#[tokio::main]
async fn main() {
    // build our application with a single route
    let key_state: Arc<StructPoolKey> = Arc::new(StructPoolKey::new());

    let app = Router::new()
        .route("/add_key", post(handlers::post_add_key))
        .route("/add_key_2", post(handlers::post_add_key_two))
        .route("/remove_key", post(|| async { "Hello, World!" }))
        .route("/get_free_key", get(|| async { "get_key" }))
        .route("/return_key", post(|| async { "hello, world" }))
        .with_state(key_state);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

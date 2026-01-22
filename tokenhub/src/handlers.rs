use axum::extract::Query;
use axum::response::Json;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug)]
pub struct post_add_key_incoming {
    key: u32,
}

pub async fn post_add_key(Query(args): Query<HashMap<String, u32>>) -> String {
    let key = args.get("key").unwrap();
    println!("key is {}", key);
    key.to_string()
}

pub async fn post_add_key_two(
    Json(req): Json<post_add_key_incoming>,
) -> Json<post_add_key_incoming> {
    println!("key is {}", req.key);
    Json(req)
}

/*.route("/add_key", post(|Query(query):u32| async { "Hello, World!" }))
.route("/remove_key", post(|| async { "Hello, World!" }))
.route("/get_free_key", get(|| async {"get_key"}))
.route("/return_key", post(|| async {"hello, world"}));
*/

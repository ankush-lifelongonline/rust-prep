pub async fn root() -> &'static str {
    "taskr is alive"
}

pub async fn health() -> &'static str {
    "ok"
}

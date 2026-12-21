use axum::serve;
use dotenvy::dotenv;
use std::net::SocketAddr;
use tc_project::app::{app };
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3100);

    let addr: SocketAddr = ([0, 0, 0, 0], port).into();

    let listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind");

    println!("listening on {}", addr);

    serve(listener, app())
        .await
        .expect("server error");
}

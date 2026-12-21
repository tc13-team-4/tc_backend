use axum::serve;
use std::net::SocketAddr;
use tc_project::app;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("0.0.0.0:3100")
        .await
        .expect("failed to bind to port 3100");

    let addr = listener.local_addr().unwrap();
    println!("listening on {}", addr);

    serve(listener, app().into_make_service())
        .await
        .expect("server error");
}

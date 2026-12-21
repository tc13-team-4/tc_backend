use axum::serve;
use dotenvy::dotenv;
use tc_project::{app::app, db::pool::create_pool, state::AppState};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = create_pool(&database_url)
        .await
        .expect("failed to create db pool");

    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let state = AppState::new(pool, jwt_secret);

    let listener = TcpListener::bind("0.0.0.0:3100")
        .await
        .expect("failed to bind to port 3100");

    let addr = listener.local_addr().unwrap();
    println!("listening on {}", addr);

    serve(listener, app(state)).await.expect("server error");
}

use axum::serve;
use dotenvy::dotenv;
use std::net::SocketAddr;
use tc_project::{app::app, db::pool::create_pool, email, state::AppState};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = create_pool(&database_url)
        .await
        .expect("failed to create db pool");

    let mut migrator = sqlx::migrate!("./migrations");
    migrator.set_ignore_missing(true);
    migrator
        .run(&pool)
        .await
        .expect("failed to run database migrations");

    let email_sender = email::SmtpEmailSender::from_env()
        .unwrap_or_else(|error| panic!("invalid SMTP configuration: {error}"));
    if email_sender.is_none() {
        eprintln!("SMTP is not configured; hire congratulations emails cannot be sent");
    }

    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let state = AppState::new(pool, jwt_secret, email_sender);

    let port = std::env::var("PORT")
        .expect("PORT must be set")
        .parse::<u16>()
        .expect("PORT must be a valid port number");
    let listener = TcpListener::bind(("0.0.0.0", port))
        .await
        .expect("failed to bind to 0.0.0.0 on PORT");

    let addr = listener.local_addr().unwrap();
    println!("listening on {}", addr);

    serve(
        listener,
        app(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("server error");
}

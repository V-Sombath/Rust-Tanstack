#[path = "../handlers/mod.rs"]
mod handlers;
use handlers::students;

use axum::{
    Router,
    http::{HeaderValue, Method, header},
    routing::get,
};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::env;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let db = env::var("DATABASE_URL").expect("DATABASE_URL Required!");

    let pool: PgPool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db)
        .await
        .expect("DB Connection Failed!");

    let credential = env::var("CREDENTIAL_URL").expect("CREDENTIAL_URL Required");

    let cors = CorsLayer::new()
        .allow_origin(credential.parse::<HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]);

    let port = env::var("PORT").unwrap_or(3000.to_string());
    let address = format!("127.0.0.1:{port}");
    print!("Server is listening on port {port}");

    let app = Router::new()
        .route(
            "/students",
            get(students::list_students).post(students::create_student),
        )
        .route(
            "/students/{id}",
            get(students::select_student)
                .patch(students::update_student)
                .delete(students::delete_student),
        )
        .layer(cors)
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("Internal Server Error!");

    axum::serve(listener, app).await.unwrap();
}

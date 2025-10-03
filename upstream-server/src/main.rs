use axum::{error_handling::HandleErrorLayer, http::StatusCode, Router};
use tower::{limit::ConcurrencyLimitLayer, load_shed::LoadShedLayer, BoxError, ServiceBuilder};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    // Create a service to serve files from the data directory
    let serve_dir = ServeDir::new("data");

    // Build our application with the file server route
    let app = Router::new().nest_service("/", serve_dir);

    // Apply middleware: handle errors as 503 when overloaded, shed excess load, and cap to 5 in-flight
    let middleware = ServiceBuilder::new()
        .layer(HandleErrorLayer::new(|_err: BoxError| async move {
            StatusCode::SERVICE_UNAVAILABLE
        }))
        .layer(LoadShedLayer::new())
        .layer(ConcurrencyLimitLayer::new(5));

    // Run the server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("File server running on http://0.0.0.0:3000");

    // Serve with middleware. Over-capacity requests will be shed with 503.
    axum::serve(listener, app.layer(middleware)).await.unwrap();
}

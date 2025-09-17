mod models;
mod core;
mod handlers;

use actix_web::{web, App, HttpServer, middleware::Logger};
use std::sync::Arc;

use core::MatrixCore;
use handlers::{auth_request, rathole_connect, connection_test, list_connections, health_check};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logger
    env_logger::init();

    // Initialize Matrix Core
    let matrix_core = Arc::new(MatrixCore::new());
    
    // Start cleanup task for expired sessions
    let core_cleanup = matrix_core.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(300)); // 5 minutes
        loop {
            interval.tick().await;
            if let Err(e) = core_cleanup.cleanup_expired() {
                log::error!("Cleanup failed: {}", e);
            }
        }
    });

    log::info!("Starting Matrix Terminal Server on http://localhost:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(matrix_core.clone()))
            .wrap(Logger::default())
            .service(
                web::scope("/api")
                    // Authentication endpoint
                    .route("/auth/request", web::post().to(auth_request))
                    
                    // Rathole connection endpoint
                    .route("/rathole/connect", web::post().to(rathole_connect))
                    
                    // Connection test endpoint
                    .route("/connection/test", web::post().to(connection_test))
                    
                    // Additional utility endpoints
                    .route("/connections/{session_id}", web::get().to(list_connections))
            )
            // Health check endpoint
            .route("/health", web::get().to(health_check))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
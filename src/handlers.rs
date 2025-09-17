use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;

use crate::core::MatrixCore;
use crate::models::{
    AuthRequest, AuthResponse, 
    RatholeConnectRequest, RatholeConnectResponse,
    ConnectionTestRequest, ConnectionTestResponse, TestResults,
    ErrorResponse
};

pub async fn auth_request(
    matrix_core: web::Data<MatrixCore>,
    request: web::Json<AuthRequest>,
) -> Result<HttpResponse> {
    log::info!("Authorization request from terminal: {}", request.terminal_id);

    match matrix_core.perform_handshake(
        &request.terminal_id,
        &request.terminal_type,
        request.auth_token.as_deref(),
        &request.requested_permissions,
    ) {
        Ok(session) => {
            let response = AuthResponse {
                success: true,
                session_id: Some(session.id),
                matrix_key: Some(session.matrix_key),
                expires_at: Some(session.expires_at),
                message: "Authentication successful - Matrix handshake completed".to_string(),
            };
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            log::warn!("Authentication failed for terminal {}: {}", request.terminal_id, e);
            let response = AuthResponse {
                success: false,
                session_id: None,
                matrix_key: None,
                expires_at: None,
                message: format!("Authentication failed: {}", e),
            };
            Ok(HttpResponse::Unauthorized().json(response))
        }
    }
}

pub async fn rathole_connect(
    matrix_core: web::Data<MatrixCore>,
    request: web::Json<RatholeConnectRequest>,
) -> Result<HttpResponse> {
    log::info!("Rathole connection request for session: {}", request.session_id);

    match matrix_core.create_connection(
        request.session_id,
        &request.tunnel_name,
        request.local_port,
        &request.remote_host,
        request.remote_port,
        &request.protocol,
    ) {
        Ok(connection) => {
            let response = RatholeConnectResponse {
                success: true,
                connection_id: Some(connection.id),
                tunnel_status: format!("{:?}", connection.status),
                local_endpoint: Some(format!("127.0.0.1:{}", connection.local_port)),
                remote_endpoint: Some(format!("{}:{}", connection.remote_host, connection.remote_port)),
                message: format!("Rathole tunnel '{}' established successfully", request.tunnel_name),
            };
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            log::error!("Failed to create rathole connection: {}", e);
            let response = RatholeConnectResponse {
                success: false,
                connection_id: None,
                tunnel_status: "Error".to_string(),
                local_endpoint: None,
                remote_endpoint: None,
                message: format!("Failed to establish connection: {}", e),
            };
            Ok(HttpResponse::BadRequest().json(response))
        }
    }
}

pub async fn connection_test(
    matrix_core: web::Data<MatrixCore>,
    request: web::Json<ConnectionTestRequest>,
) -> Result<HttpResponse> {
    log::info!("Connection test request for session: {}", request.session_id);

    match matrix_core.test_connection(&request.session_id, request.connection_id.as_ref()) {
        Ok(connections) => {
            if connections.is_empty() {
                let response = ConnectionTestResponse {
                    success: false,
                    test_results: TestResults {
                        latency_ms: None,
                        throughput_mbps: None,
                        packet_loss: None,
                        status: "No connections found".to_string(),
                    },
                    connection_status: "Not Found".to_string(),
                    message: "No active connections found for testing".to_string(),
                };
                return Ok(HttpResponse::NotFound().json(response));
            }

            // Mock test results based on test type
            let test_results = match request.test_type.as_str() {
                "ping" => TestResults {
                    latency_ms: Some(15.7),
                    throughput_mbps: None,
                    packet_loss: Some(0.0),
                    status: "Healthy".to_string(),
                },
                "throughput" => TestResults {
                    latency_ms: Some(18.2),
                    throughput_mbps: Some(945.6),
                    packet_loss: Some(0.1),
                    status: "Good".to_string(),
                },
                "latency" => TestResults {
                    latency_ms: Some(12.1),
                    throughput_mbps: None,
                    packet_loss: Some(0.0),
                    status: "Excellent".to_string(),
                },
                _ => TestResults {
                    latency_ms: Some(16.5),
                    throughput_mbps: Some(850.2),
                    packet_loss: Some(0.2),
                    status: "OK".to_string(),
                },
            };

            let response = ConnectionTestResponse {
                success: true,
                test_results,
                connection_status: "Active".to_string(),
                message: format!("Connection test '{}' completed successfully. Tested {} connection(s)", 
                               request.test_type, connections.len()),
            };
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            log::error!("Connection test failed: {}", e);
            let response = ConnectionTestResponse {
                success: false,
                test_results: TestResults {
                    latency_ms: None,
                    throughput_mbps: None,
                    packet_loss: None,
                    status: "Error".to_string(),
                },
                connection_status: "Error".to_string(),
                message: format!("Connection test failed: {}", e),
            };
            Ok(HttpResponse::BadRequest().json(response))
        }
    }
}

// Additional endpoint to list active connections
pub async fn list_connections(
    matrix_core: web::Data<MatrixCore>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let session_id = path.into_inner();
    log::info!("List connections request for session: {}", session_id);

    match matrix_core.get_session_connections(&session_id) {
        Ok(connections) => Ok(HttpResponse::Ok().json(connections)),
        Err(e) => {
            let error_response = ErrorResponse {
                error: "Failed to retrieve connections".to_string(),
                code: 400,
                message: format!("Error: {}", e),
            };
            Ok(HttpResponse::BadRequest().json(error_response))
        }
    }
}

// Health check endpoint
pub async fn health_check() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "service": "Matrix Terminal Server",
        "version": "0.1.0"
    })))
}
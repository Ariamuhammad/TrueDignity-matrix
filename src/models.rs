use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

// Authorization Request Models
#[derive(Debug, Serialize, Deserialize)]
pub struct AuthRequest {
    pub terminal_id: String,
    pub terminal_type: String,
    pub auth_token: Option<String>,
    pub requested_permissions: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthResponse {
    pub success: bool,
    pub session_id: Option<Uuid>,
    pub matrix_key: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub message: String,
}

// Rathole Connection Models
#[derive(Debug, Serialize, Deserialize)]
pub struct RatholeConnectRequest {
    pub session_id: Uuid,
    pub tunnel_name: String,
    pub local_port: u16,
    pub remote_host: String,
    pub remote_port: u16,
    pub protocol: String, // tcp/udp
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RatholeConnectResponse {
    pub success: bool,
    pub connection_id: Option<Uuid>,
    pub tunnel_status: String,
    pub local_endpoint: Option<String>,
    pub remote_endpoint: Option<String>,
    pub message: String,
}

// Connection Test Models
#[derive(Debug, Serialize, Deserialize)]
pub struct ConnectionTestRequest {
    pub session_id: Uuid,
    pub connection_id: Option<Uuid>,
    pub test_type: String, // "ping", "throughput", "latency"
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConnectionTestResponse {
    pub success: bool,
    pub test_results: TestResults,
    pub connection_status: String,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TestResults {
    pub latency_ms: Option<f64>,
    pub throughput_mbps: Option<f64>,
    pub packet_loss: Option<f64>,
    pub status: String,
}

// Core Connection Management Models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connection {
    pub id: Uuid,
    pub session_id: Uuid,
    pub terminal_id: String,
    pub tunnel_name: String,
    pub local_port: u16,
    pub remote_host: String,
    pub remote_port: u16,
    pub protocol: String,
    pub status: ConnectionStatus,
    pub created_at: DateTime<Utc>,
    pub last_activity: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConnectionStatus {
    Pending,
    Active,
    Inactive,
    Error,
    Disconnected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: Uuid,
    pub terminal_id: String,
    pub matrix_key: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub is_active: bool,
}

// Error Response Model
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
    pub code: u16,
    pub message: String,
}
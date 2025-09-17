use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;
use chrono::{DateTime, Utc, Duration};
use anyhow::Result;

use crate::models::{Session, Connection, ConnectionStatus};

pub type SessionStore = Arc<Mutex<HashMap<Uuid, Session>>>;
pub type ConnectionStore = Arc<Mutex<HashMap<Uuid, Connection>>>;

pub struct MatrixCore {
    pub sessions: SessionStore,
    pub connections: ConnectionStore,
}

impl MatrixCore {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
            connections: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Matrix-Terminal Handshake Protocol
    pub fn perform_handshake(
        &self,
        terminal_id: &str,
        terminal_type: &str,
        auth_token: Option<&str>,
        permissions: &[String],
    ) -> Result<Session> {
        // Basic authentication logic (in real implementation, verify token)
        let is_authenticated = match auth_token {
            Some(token) => self.validate_auth_token(token),
            None => false,
        };

        if !is_authenticated {
            return Err(anyhow::anyhow!("Authentication failed"));
        }

        // Check permissions
        if !self.validate_permissions(permissions) {
            return Err(anyhow::anyhow!("Insufficient permissions"));
        }

        // Generate session
        let session_id = Uuid::new_v4();
        let matrix_key = self.generate_matrix_key();
        let now = Utc::now();
        let expires_at = now + Duration::hours(24); // 24 hour session

        let session = Session {
            id: session_id,
            terminal_id: terminal_id.to_string(),
            matrix_key,
            created_at: now,
            expires_at,
            is_active: true,
        };

        // Store session
        {
            let mut sessions = self.sessions.lock().unwrap();
            sessions.insert(session_id, session.clone());
        }

        log::info!("Handshake successful for terminal: {}", terminal_id);
        Ok(session)
    }

    /// Validate session for incoming requests
    pub fn validate_session(&self, session_id: &Uuid) -> Result<Session> {
        let sessions = self.sessions.lock().unwrap();
        
        match sessions.get(session_id) {
            Some(session) => {
                if session.expires_at < Utc::now() {
                    return Err(anyhow::anyhow!("Session expired"));
                }
                if !session.is_active {
                    return Err(anyhow::anyhow!("Session inactive"));
                }
                Ok(session.clone())
            }
            None => Err(anyhow::anyhow!("Session not found")),
        }
    }

    /// Create new connection through rathole
    pub fn create_connection(
        &self,
        session_id: Uuid,
        tunnel_name: &str,
        local_port: u16,
        remote_host: &str,
        remote_port: u16,
        protocol: &str,
    ) -> Result<Connection> {
        // Validate session first
        let session = self.validate_session(&session_id)?;

        let connection_id = Uuid::new_v4();
        let now = Utc::now();

        let connection = Connection {
            id: connection_id,
            session_id,
            terminal_id: session.terminal_id,
            tunnel_name: tunnel_name.to_string(),
            local_port,
            remote_host: remote_host.to_string(),
            remote_port,
            protocol: protocol.to_string(),
            status: ConnectionStatus::Pending,
            created_at: now,
            last_activity: now,
        };

        // Store connection
        {
            let mut connections = self.connections.lock().unwrap();
            connections.insert(connection_id, connection.clone());
        }

        // In real implementation, establish actual rathole tunnel here
        self.establish_rathole_tunnel(&connection)?;

        log::info!("Connection created: {} for session: {}", connection_id, session_id);
        Ok(connection)
    }

    /// Test connection status and performance
    pub fn test_connection(&self, session_id: &Uuid, connection_id: Option<&Uuid>) -> Result<Vec<Connection>> {
        // Validate session
        self.validate_session(session_id)?;

        let connections = self.connections.lock().unwrap();
        
        let test_connections: Vec<Connection> = if let Some(conn_id) = connection_id {
            // Test specific connection
            connections.get(conn_id)
                .filter(|conn| &conn.session_id == session_id)
                .map(|conn| conn.clone())
                .into_iter()
                .collect()
        } else {
            // Test all connections for this session
            connections.values()
                .filter(|conn| &conn.session_id == session_id)
                .cloned()
                .collect()
        };

        // In real implementation, perform actual connection tests here
        for connection in &test_connections {
            self.perform_connection_test(connection)?;
        }

        Ok(test_connections)
    }

    /// Get active connections for a session
    pub fn get_session_connections(&self, session_id: &Uuid) -> Result<Vec<Connection>> {
        self.validate_session(session_id)?;
        
        let connections = self.connections.lock().unwrap();
        let session_connections: Vec<Connection> = connections.values()
            .filter(|conn| &conn.session_id == session_id)
            .cloned()
            .collect();

        Ok(session_connections)
    }

    /// Cleanup expired sessions and connections
    pub fn cleanup_expired(&self) -> Result<()> {
        let now = Utc::now();
        
        // Remove expired sessions
        {
            let mut sessions = self.sessions.lock().unwrap();
            sessions.retain(|_, session| session.expires_at > now);
        }

        // Remove connections for expired sessions
        {
            let sessions = self.sessions.lock().unwrap();
            let mut connections = self.connections.lock().unwrap();
            connections.retain(|_, conn| sessions.contains_key(&conn.session_id));
        }

        Ok(())
    }

    // Private helper methods
    fn validate_auth_token(&self, token: &str) -> bool {
        // Mock validation - in real implementation, verify against database/service
        !token.is_empty() && token.len() > 10
    }

    fn validate_permissions(&self, _permissions: &[String]) -> bool {
        // Mock validation - in real implementation, check user permissions
        true
    }

    fn generate_matrix_key(&self) -> String {
        // Generate secure key for session
        format!("matrix_key_{}", Uuid::new_v4())
    }

    fn establish_rathole_tunnel(&self, connection: &Connection) -> Result<()> {
        // Mock rathole tunnel establishment
        // In real implementation, configure and start rathole tunnel
        log::info!("Establishing rathole tunnel: {} -> {}:{}", 
                  connection.local_port, connection.remote_host, connection.remote_port);
        
        // Update connection status to active
        {
            let mut connections = self.connections.lock().unwrap();
            if let Some(conn) = connections.get_mut(&connection.id) {
                conn.status = ConnectionStatus::Active;
                conn.last_activity = Utc::now();
            }
        }

        Ok(())
    }

    fn perform_connection_test(&self, connection: &Connection) -> Result<()> {
        // Mock connection test
        // In real implementation, ping remote endpoint, measure latency, etc.
        log::info!("Testing connection: {} ({}:{})", 
                  connection.id, connection.remote_host, connection.remote_port);
        
        // Update last activity
        {
            let mut connections = self.connections.lock().unwrap();
            if let Some(conn) = connections.get_mut(&connection.id) {
                conn.last_activity = Utc::now();
            }
        }

        Ok(())
    }
}
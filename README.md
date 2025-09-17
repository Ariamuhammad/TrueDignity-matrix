# Matrix Terminal Server

Actix Web server untuk Matrix-Terminal handshake dan connection management dengan 3 endpoint API utama.

## Fitur

- **Matrix-Terminal Handshake Protocol**: Protokol autentikasi aman antara Matrix dan Terminal
- **Rathole Connection Management**: Manajemen koneksi tunnel menggunakan rathole
- **Connection Testing**: Testing koneksi real-time dengan metrics performance
- **Session Management**: Manajemen sesi dengan expiration dan cleanup otomatis

## API Endpoints

### 1. Authorization Request (`POST /api/auth/request`)

Endpoint untuk melakukan authorized request untuk koneksi.

**Request Body:**

```json
{
  "terminal_id": "terminal_001",
  "terminal_type": "secure_terminal",
  "auth_token": "your_auth_token_here",
  "requested_permissions": ["read", "write", "tunnel"]
}
```

**Response (Success):**

```json
{
  "success": true,
  "session_id": "550e8400-e29b-41d4-a716-446655440000",
  "matrix_key": "matrix_key_550e8400-e29b-41d4-a716-446655440000",
  "expires_at": "2025-09-17T10:30:00Z",
  "message": "Authentication successful - Matrix handshake completed"
}
```

### 2. Rathole Connects (`POST /api/rathole/connect`)

Endpoint untuk membuat koneksi rathole tunnel.

**Request Body:**

```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440000",
  "tunnel_name": "secure_tunnel_01",
  "local_port": 8001,
  "remote_host": "remote.server.com",
  "remote_port": 22,
  "protocol": "tcp"
}
```

**Response (Success):**

```json
{
  "success": true,
  "connection_id": "660e8400-e29b-41d4-a716-446655440000",
  "tunnel_status": "Active",
  "local_endpoint": "127.0.0.1:8001",
  "remote_endpoint": "remote.server.com:22",
  "message": "Rathole tunnel 'secure_tunnel_01' established successfully"
}
```

### 3. Connection Test (`POST /api/connection/test`)

Endpoint untuk testing koneksi dan performance metrics.

**Request Body:**

```json
{
  "session_id": "550e8400-e29b-41d4-a716-446655440000",
  "connection_id": "660e8400-e29b-41d4-a716-446655440000",
  "test_type": "ping"
}
```

**Response (Success):**

```json
{
  "success": true,
  "test_results": {
    "latency_ms": 15.7,
    "throughput_mbps": null,
    "packet_loss": 0.0,
    "status": "Healthy"
  },
  "connection_status": "Active",
  "message": "Connection test 'ping' completed successfully. Tested 1 connection(s)"
}
```

## Additional Endpoints

### Health Check (`GET /health`)

```json
{
  "status": "healthy",
  "service": "Matrix Terminal Server",
  "version": "0.1.0"
}
```

### List Connections (`GET /api/connections/{session_id}`)

Menampilkan semua koneksi aktif untuk session tertentu.

## Cara Menjalankan

1. **Install Rust** (jika belum terinstall):

   ```powershell
   # Download dan install dari https://rustup.rs/
   ```

2. **Clone dan build project**:

   ```powershell
   cd d:\CORE\matrix
   cargo build
   ```

3. **Jalankan server**:

   ```powershell
   cargo run
   ```

4. **Server akan berjalan di**: `http://localhost:8080`

## Testing dengan cURL

### 1. Test Authorization

```powershell
curl -X POST http://localhost:8080/api/auth/request `
  -H "Content-Type: application/json" `
  -d '{
    "terminal_id": "terminal_001",
    "terminal_type": "secure_terminal",
    "auth_token": "valid_token_123456",
    "requested_permissions": ["read", "write", "tunnel"]
  }'
```

### 2. Test Rathole Connection

```powershell
curl -X POST http://localhost:8080/api/rathole/connect `
  -H "Content-Type: application/json" `
  -d '{
    "session_id": "YOUR_SESSION_ID_FROM_AUTH",
    "tunnel_name": "test_tunnel",
    "local_port": 8001,
    "remote_host": "example.com",
    "remote_port": 80,
    "protocol": "tcp"
  }'
```

### 3. Test Connection

```powershell
curl -X POST http://localhost:8080/api/connection/test `
  -H "Content-Type: application/json" `
  -d '{
    "session_id": "YOUR_SESSION_ID_FROM_AUTH",
    "test_type": "ping"
  }'
```

## Arsitektur

- **MatrixCore**: Core logic untuk handshake, session management, dan connection management
- **Models**: Data structures untuk request/response dan internal models
- **Handlers**: HTTP request handlers untuk setiap endpoint
- **Main**: Server configuration dan routing setup

## Dependencies

- `actix-web`: Web framework
- `tokio`: Async runtime
- `serde`: Serialization/deserialization
- `uuid`: UUID generation
- `chrono`: Date/time handling
- `log` + `env_logger`: Logging

## Notes

- Mock data digunakan untuk connection testing dan rathole tunnel establishment
- Session memiliki expiration 24 jam
- Cleanup otomatis untuk session expired setiap 5 menit
- Logging tersedia untuk debugging dan monitoring

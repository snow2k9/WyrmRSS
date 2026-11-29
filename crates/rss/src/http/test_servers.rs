use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Local server that answers 304 when the request carries
/// `If-None-Match: "v1"`, and otherwise 200 with that ETag.
pub(super) async fn spawn_etag_server() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();

    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buffer = [0u8; 4096];
            let read = socket.read(&mut buffer).await.unwrap();
            let request = String::from_utf8_lossy(&buffer[..read]).to_ascii_lowercase();

            let response = if request.contains("if-none-match: \"v1\"") {
                "HTTP/1.1 304 Not Modified\r\nconnection: close\r\n\r\n"
            } else {
                "HTTP/1.1 200 OK\r\netag: \"v1\"\r\ncontent-length: 4\r\nconnection: close\r\n\r\nbody"
            };
            socket.write_all(response.as_bytes()).await.unwrap();
        }
    });

    format!("http://{address}/feed")
}

/// Local server that answers 200 with the request's `x-api-key` value as the body,
/// or `none` when the header is missing.
pub(super) async fn spawn_api_key_echo_server() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();

    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buffer = [0u8; 4096];
            let read = socket.read(&mut buffer).await.unwrap();
            let request = String::from_utf8_lossy(&buffer[..read]).to_ascii_lowercase();

            let api_key = request
                .lines()
                .find_map(|line| line.strip_prefix("x-api-key:"))
                .map(str::trim)
                .unwrap_or("none");
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{api_key}",
                api_key.len()
            );
            socket.write_all(response.as_bytes()).await.unwrap();
        }
    });

    format!("http://{address}/feed")
}

use std::env;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

fn main() {
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("127.0.0.1:{port}");

    let listener = TcpListener::bind(&addr).expect("Failed to bind to address");
    println!("Server listening on http://{addr}");

    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Connection failed: {e}");
                continue;
            }
        };

        let reader = BufReader::new(&stream);
        let request_line = match reader.lines().next() {
            Some(Ok(line)) => line,
            _ => continue,
        };

        let (status, content_type, body) = match request_line.as_str() {
            "GET / HTTP/1.1" => ("200 OK", "text/plain", "Hello, World!\n"),
            "GET /health HTTP/1.1" => ("200 OK", "application/json", "{\"status\":\"ok\"}\n"),
            _ => ("404 Not Found", "text/plain", "Not Found\n"),
        };

        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );

        let _ = stream.write_all(response.as_bytes());
    }
}

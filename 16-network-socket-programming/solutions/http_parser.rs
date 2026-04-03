/// # HTTP Parser Kata -- Solution
///
/// Parsing HTTP request lines, headers, and building responses.

use kata_harness::run_tests;

fn parse_request_line(line: &str) -> Option<(String, String, String)> {
    let parts: Vec<&str> = line.trim().split_whitespace().collect();
    if parts.len() != 3 {
        return None;
    }
    Some((
        parts[0].to_string(),
        parts[1].to_string(),
        parts[2].to_string(),
    ))
}

fn parse_headers(raw: &str) -> Vec<(String, String)> {
    let mut headers = Vec::new();
    for line in raw.lines() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        if let Some((key, value)) = line.split_once(": ") {
            headers.push((key.to_string(), value.to_string()));
        }
    }
    headers
}

fn build_response(status: u16, body: &str) -> String {
    let reason = status_reason(status);
    format!(
        "HTTP/1.1 {} {}\r\nContent-Length: {}\r\n\r\n{}",
        status,
        reason,
        body.len(),
        body,
    )
}

fn get_content_type(path: &str) -> &'static str {
    if path.ends_with(".html") {
        "text/html"
    } else if path.ends_with(".css") {
        "text/css"
    } else if path.ends_with(".js") {
        "application/javascript"
    } else if path.ends_with(".json") {
        "application/json"
    } else if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".txt") {
        "text/plain"
    } else {
        "application/octet-stream"
    }
}

fn status_reason(code: u16) -> &'static str {
    match code {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "Unknown",
    }
}

run_tests! {
    "HTTP Parser",

    "parse GET request line" => {
        let result = parse_request_line("GET /index.html HTTP/1.1").unwrap();
        assert_eq!(result.0, "GET");
        assert_eq!(result.1, "/index.html");
        assert_eq!(result.2, "HTTP/1.1");
    },

    "parse POST request line" => {
        let result = parse_request_line("POST /api/data HTTP/1.1").unwrap();
        assert_eq!(result.0, "POST");
        assert_eq!(result.1, "/api/data");
    },

    "parse invalid request line" => {
        assert!(parse_request_line("INVALID").is_none());
        assert!(parse_request_line("GET /path").is_none());
    },

    "parse headers" => {
        let raw = "Host: example.com\r\nContent-Type: text/html\r\nAccept: */*";
        let headers = parse_headers(raw);
        assert_eq!(headers.len(), 3);
        assert_eq!(headers[0], ("Host".to_string(), "example.com".to_string()));
        assert_eq!(headers[1], ("Content-Type".to_string(), "text/html".to_string()));
    },

    "parse empty headers" => {
        let headers = parse_headers("");
        assert!(headers.is_empty());
    },

    "build 200 response" => {
        let resp = build_response(200, "Hello, World!");
        assert!(resp.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(resp.contains("Content-Length: 13\r\n"));
        assert!(resp.ends_with("Hello, World!"));
    },

    "build 404 response" => {
        let resp = build_response(404, "Not Found");
        assert!(resp.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(resp.contains("Content-Length: 9\r\n"));
    },

    "content type for html" => {
        assert_eq!(get_content_type("/index.html"), "text/html");
    },

    "content type for css and js" => {
        assert_eq!(get_content_type("/style.css"), "text/css");
        assert_eq!(get_content_type("/app.js"), "application/javascript");
    },

    "content type for unknown extension" => {
        assert_eq!(get_content_type("/file.xyz"), "application/octet-stream");
        assert_eq!(get_content_type("/noext"), "application/octet-stream");
    },
}

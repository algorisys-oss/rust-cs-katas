/// # HTTP Parser Kata (Full Request/Response) -- Solution
///
/// Complete HTTP request parsing and response building.

use kata_harness::run_tests;

#[derive(Debug, PartialEq)]
struct HttpRequest {
    method: String,
    path: String,
    version: String,
    headers: Vec<(String, String)>,
    body: String,
}

#[derive(Debug, PartialEq)]
struct HttpResponse {
    status_code: u16,
    reason: String,
    headers: Vec<(String, String)>,
    body: String,
}

fn status_reason(code: u16) -> &'static str {
    match code {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        500 => "Internal Server Error",
        _ => "Unknown",
    }
}

fn parse_http_request(raw: &str) -> Option<HttpRequest> {
    // Split headers from body on the blank line
    let (header_section, body) = match raw.split_once("\r\n\r\n") {
        Some((h, b)) => (h, b.to_string()),
        None => return None,
    };

    let mut lines = header_section.split("\r\n");

    // Parse request line
    let request_line = lines.next()?;
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() != 3 {
        return None;
    }

    // Parse headers
    let mut headers = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if let Some((key, value)) = line.split_once(": ") {
            headers.push((key.to_string(), value.to_string()));
        }
    }

    Some(HttpRequest {
        method: parts[0].to_string(),
        path: parts[1].to_string(),
        version: parts[2].to_string(),
        headers,
        body,
    })
}

impl HttpResponse {
    fn new(status_code: u16, body: &str) -> HttpResponse {
        let reason = status_reason(status_code).to_string();
        let headers = vec![
            ("Content-Length".to_string(), body.len().to_string()),
        ];
        HttpResponse {
            status_code,
            reason,
            headers,
            body: body.to_string(),
        }
    }

    fn with_header(mut self, key: &str, value: &str) -> HttpResponse {
        self.headers.push((key.to_string(), value.to_string()));
        self
    }

    fn to_string(&self) -> String {
        let mut result = format!("HTTP/1.1 {} {}\r\n", self.status_code, self.reason);
        for (key, value) in &self.headers {
            result.push_str(&format!("{}: {}\r\n", key, value));
        }
        result.push_str("\r\n");
        result.push_str(&self.body);
        result
    }
}

run_tests! {
    "HTTP Parser (Full)",

    "parse simple GET request" => {
        let raw = "GET / HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let req = parse_http_request(raw).unwrap();
        assert_eq!(req.method, "GET");
        assert_eq!(req.path, "/");
        assert_eq!(req.version, "HTTP/1.1");
    },

    "parse request headers" => {
        let raw = "GET /page HTTP/1.1\r\nHost: example.com\r\nAccept: text/html\r\n\r\n";
        let req = parse_http_request(raw).unwrap();
        assert_eq!(req.headers.len(), 2);
        assert_eq!(req.headers[0], ("Host".to_string(), "example.com".to_string()));
        assert_eq!(req.headers[1], ("Accept".to_string(), "text/html".to_string()));
    },

    "parse POST request with body" => {
        let raw = "POST /api/data HTTP/1.1\r\nContent-Length: 13\r\n\r\nHello, World!";
        let req = parse_http_request(raw).unwrap();
        assert_eq!(req.method, "POST");
        assert_eq!(req.path, "/api/data");
        assert_eq!(req.body, "Hello, World!");
    },

    "parse request with no headers" => {
        let raw = "GET / HTTP/1.1\r\n\r\n";
        let req = parse_http_request(raw).unwrap();
        assert!(req.headers.is_empty());
        assert!(req.body.is_empty());
    },

    "malformed request returns None" => {
        assert!(parse_http_request("").is_none());
        assert!(parse_http_request("INVALID\r\n\r\n").is_none());
    },

    "status_reason maps codes correctly" => {
        assert_eq!(status_reason(200), "OK");
        assert_eq!(status_reason(404), "Not Found");
        assert_eq!(status_reason(500), "Internal Server Error");
    },

    "HttpResponse::new sets Content-Length" => {
        let resp = HttpResponse::new(200, "Hello");
        assert_eq!(resp.status_code, 200);
        assert_eq!(resp.reason, "OK");
        assert_eq!(resp.body, "Hello");
        assert!(resp.headers.contains(&("Content-Length".to_string(), "5".to_string())));
    },

    "HttpResponse::new with empty body" => {
        let resp = HttpResponse::new(404, "");
        assert_eq!(resp.status_code, 404);
        assert!(resp.headers.contains(&("Content-Length".to_string(), "0".to_string())));
    },

    "HttpResponse with_header adds header" => {
        let resp = HttpResponse::new(200, "hi")
            .with_header("Content-Type", "text/plain");
        assert!(resp.headers.contains(&("Content-Type".to_string(), "text/plain".to_string())));
    },

    "HttpResponse to_string format" => {
        let resp = HttpResponse::new(200, "OK!");
        let s = resp.to_string();
        assert!(s.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(s.contains("Content-Length: 3\r\n"));
        assert!(s.contains("\r\n\r\nOK!"));
    },

    "HttpResponse to_string with multiple headers" => {
        let resp = HttpResponse::new(200, "body")
            .with_header("Content-Type", "text/html");
        let s = resp.to_string();
        assert!(s.contains("Content-Type: text/html\r\n"));
        assert!(s.contains("Content-Length: 4\r\n"));
    },

    "HttpResponse 500 to_string" => {
        let resp = HttpResponse::new(500, "Server Error");
        let s = resp.to_string();
        assert!(s.starts_with("HTTP/1.1 500 Internal Server Error\r\n"));
        assert!(s.ends_with("Server Error"));
    },
}

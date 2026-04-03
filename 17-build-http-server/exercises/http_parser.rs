/// # HTTP Parser Kata (Full Request/Response)
///
/// Parse complete HTTP requests into a struct and build HTTP responses.
/// This builds on Module 16's basic HTTP parsing with full struct-based
/// request/response types.
///
/// ## Types to define:
///
/// - `struct HttpRequest { method, path, version, headers, body }`
/// - `struct HttpResponse { status_code, reason, headers, body }`
///
/// ## Functions to implement:
///
/// - `parse_http_request(raw: &str) -> Option<HttpRequest>` -- parse a full HTTP request
/// - `HttpResponse::new(status_code: u16, body: &str) -> HttpResponse`
///   -- create response with auto Content-Length header
/// - `HttpResponse::to_string(&self) -> String` -- serialize to HTTP wire format
/// - `status_reason(code: u16) -> &'static str` -- map code to reason phrase
///
/// ## Hints:
/// - An HTTP request has: request line, then headers, then blank line, then body
/// - Split on "\r\n\r\n" to separate headers from body
/// - The first line is the request line (method path version)
/// - Remaining lines before the blank are headers (Key: Value)
/// - `HttpResponse::new` should automatically add Content-Length
/// - `to_string` format: "HTTP/1.1 <code> <reason>\r\n<headers>\r\n\r\n<body>"
///
/// ## Tests: 12

use kata_harness::run_tests;

// --- Types ---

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

/// Map a status code to its standard reason phrase.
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

/// Parse a full HTTP request from a raw string.
/// Returns None if the request is malformed.
fn parse_http_request(_raw: &str) -> Option<HttpRequest> {
    // TODO: split raw on "\r\n\r\n" to get header section and body
    // TODO: split header section on "\r\n" to get individual lines
    // TODO: parse first line as request line (method, path, version)
    // TODO: parse remaining lines as headers (Key: Value)
    // TODO: return HttpRequest struct
    todo!()
}

impl HttpResponse {
    /// Create a new HTTP response with the given status code and body.
    /// Automatically sets the Content-Length header and reason phrase.
    fn new(_status_code: u16, _body: &str) -> HttpResponse {
        // TODO: create HttpResponse with:
        // - status_code and reason from status_reason()
        // - Content-Length header set to body length
        // - the body string
        todo!()
    }

    /// Add a header to the response.
    fn with_header(mut self, key: &str, value: &str) -> HttpResponse {
        // TODO: push (key, value) onto self.headers and return self
        todo!()
    }

    /// Serialize the response to HTTP wire format.
    fn to_string(&self) -> String {
        // TODO: build the response string:
        // "HTTP/1.1 <code> <reason>\r\n"
        // "<Key>: <Value>\r\n" for each header
        // "\r\n"
        // "<body>"
        todo!()
    }
}

// --- Tests ---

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

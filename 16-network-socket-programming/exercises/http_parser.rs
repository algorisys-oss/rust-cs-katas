/// # HTTP Parser Kata
///
/// Parse HTTP request lines and headers, and build HTTP responses.
/// HTTP is a text-based protocol -- understanding its format is essential
/// for network programming.
///
/// ## HTTP Request format:
/// ```text
/// GET /index.html HTTP/1.1\r\n
/// Host: example.com\r\n
/// Content-Type: text/html\r\n
/// \r\n
/// ```
///
/// ## Functions to implement:
///
/// - `parse_request_line(line: &str) -> Option<(String, String, String)>`
///   Parse "GET /path HTTP/1.1" into (method, path, version)
///
/// - `parse_headers(raw: &str) -> Vec<(String, String)>`
///   Parse header lines "Key: Value" into a vec of (key, value) pairs
///
/// - `build_response(status: u16, body: &str) -> String`
///   Build a complete HTTP response string with status line, Content-Length, and body
///
/// - `get_content_type(path: &str) -> &'static str`
///   Map a file extension to its MIME type
///
/// ## Hints:
/// - Request line has exactly 3 parts separated by spaces
/// - Headers are split by ": " (colon-space)
/// - Status codes: 200 -> "OK", 404 -> "Not Found", 500 -> "Internal Server Error"
/// - Common MIME types: .html -> "text/html", .css -> "text/css",
///   .js -> "application/javascript", .json -> "application/json",
///   .png -> "image/png", default -> "application/octet-stream"
///
/// ## Tests: 10

use kata_harness::run_tests;

/// Parse an HTTP request line into (method, path, version).
/// Example: "GET /index.html HTTP/1.1" -> Some(("GET", "/index.html", "HTTP/1.1"))
fn parse_request_line(_line: &str) -> Option<(String, String, String)> {
    // TODO: split by whitespace, expect exactly 3 parts
    todo!()
}

/// Parse HTTP header lines into a vec of (key, value) pairs.
/// Each line has format "Key: Value". Skip empty lines.
fn parse_headers(_raw: &str) -> Vec<(String, String)> {
    // TODO: split by newlines, for each non-empty line split on ": "
    todo!()
}

/// Build a complete HTTP response string.
/// Includes status line, Content-Length header, blank line, and body.
fn build_response(_status: u16, _body: &str) -> String {
    // TODO: construct response with:
    // "HTTP/1.1 <status> <reason>\r\n"
    // "Content-Length: <len>\r\n"
    // "\r\n"
    // "<body>"
    todo!()
}

/// Map a file path's extension to its MIME type.
fn get_content_type(_path: &str) -> &'static str {
    // TODO: check the file extension and return the appropriate MIME type
    // .html -> "text/html"
    // .css  -> "text/css"
    // .js   -> "application/javascript"
    // .json -> "application/json"
    // .png  -> "image/png"
    // .txt  -> "text/plain"
    // other -> "application/octet-stream"
    todo!()
}

/// Map a status code to its reason phrase.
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

// --- Tests ---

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

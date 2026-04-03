/// # HTTP Server Kata
///
/// Build an in-memory HTTP request handler with routing, static file serving,
/// and path traversal prevention. No actual networking -- we test the handler
/// logic directly.
///
/// ## Types (reused from http_parser):
///
/// - `struct HttpRequest { method, path, version, headers, body }`
/// - `struct HttpResponse { status_code, reason, headers, body }`
///
/// ## Functions to implement:
///
/// - `handle_request(request: &HttpRequest) -> HttpResponse`
///   Route requests: GET / -> 200 welcome, GET /hello -> 200 greeting, else 404
///
/// - `serve_static(path: &str, files: &[(&str, &str)]) -> HttpResponse`
///   Look up path in a file table; return 200 with content or 404
///
/// - `is_path_safe(path: &str) -> bool`
///   Return false if path contains ".." (path traversal attack prevention)
///
/// - `get_content_type(path: &str) -> &'static str`
///   Map file extension to MIME type
///
/// ## Hints:
/// - `handle_request` uses simple if/else on request.method and request.path
/// - `serve_static` iterates the files slice looking for a matching path
/// - `is_path_safe` checks for ".." anywhere in the path components
/// - Split path on "/" and check each component for ".."
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- Types (defined here so this file compiles standalone) ---

#[derive(Debug)]
struct HttpRequest {
    method: String,
    path: String,
    #[allow(dead_code)]
    version: String,
    #[allow(dead_code)]
    headers: Vec<(String, String)>,
    #[allow(dead_code)]
    body: String,
}

struct HttpResponse {
    status_code: u16,
    reason: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl HttpResponse {
    fn new(status_code: u16, body: &str) -> HttpResponse {
        let reason = match status_code {
            200 => "OK",
            201 => "Created",
            400 => "Bad Request",
            404 => "Not Found",
            405 => "Method Not Allowed",
            500 => "Internal Server Error",
            _ => "Unknown",
        };
        HttpResponse {
            status_code,
            reason: reason.to_string(),
            headers: vec![
                ("Content-Length".to_string(), body.len().to_string()),
            ],
            body: body.to_string(),
        }
    }

    fn with_header(mut self, key: &str, value: &str) -> HttpResponse {
        self.headers.push((key.to_string(), value.to_string()));
        self
    }
}

/// Handle an HTTP request and return a response.
/// Routes:
/// - GET /        -> 200, body: "Welcome!"
/// - GET /hello   -> 200, body: "Hello, World!"
/// - GET /health  -> 200, body: "OK"
/// - anything else -> 404, body: "Not Found"
fn handle_request(_request: &HttpRequest) -> HttpResponse {
    // TODO: match on request.method and request.path
    // Return appropriate HttpResponse for each route
    todo!()
}

/// Serve a static "file" by looking up the path in a file table.
/// files is a slice of (path, content) pairs.
/// Returns 200 with the file content, or 404 if not found.
/// Should check is_path_safe first and return 400 if unsafe.
fn serve_static(_path: &str, _files: &[(&str, &str)]) -> HttpResponse {
    // TODO: check if path is safe (no ".." traversal)
    // TODO: look up path in the files slice
    // TODO: return 200 with content, or 404 if not found
    todo!()
}

/// Check if a URL path is safe (no path traversal).
/// Returns false if the path contains ".." components.
fn is_path_safe(_path: &str) -> bool {
    // TODO: split on "/" and check if any component is ".."
    todo!()
}

/// Map a file path's extension to its MIME type.
fn get_content_type(_path: &str) -> &'static str {
    // TODO: check extension and return MIME type
    // .html -> "text/html", .css -> "text/css", .js -> "application/javascript"
    // .json -> "application/json", .png -> "image/png", .txt -> "text/plain"
    // default -> "application/octet-stream"
    todo!()
}

// --- Helper to create a test request ---

fn make_request(method: &str, path: &str) -> HttpRequest {
    HttpRequest {
        method: method.to_string(),
        path: path.to_string(),
        version: "HTTP/1.1".to_string(),
        headers: Vec::new(),
        body: String::new(),
    }
}

// --- Tests ---

run_tests! {
    "HTTP Server",

    "GET / returns welcome" => {
        let req = make_request("GET", "/");
        let resp = handle_request(&req);
        assert_eq!(resp.status_code, 200);
        assert_eq!(resp.body, "Welcome!");
    },

    "GET /hello returns greeting" => {
        let req = make_request("GET", "/hello");
        let resp = handle_request(&req);
        assert_eq!(resp.status_code, 200);
        assert_eq!(resp.body, "Hello, World!");
    },

    "GET /health returns OK" => {
        let req = make_request("GET", "/health");
        let resp = handle_request(&req);
        assert_eq!(resp.status_code, 200);
        assert_eq!(resp.body, "OK");
    },

    "GET unknown path returns 404" => {
        let req = make_request("GET", "/nonexistent");
        let resp = handle_request(&req);
        assert_eq!(resp.status_code, 404);
    },

    "serve_static finds existing file" => {
        let files = vec![
            ("/index.html", "<h1>Home</h1>"),
            ("/about.html", "<h1>About</h1>"),
        ];
        let resp = serve_static("/index.html", &files);
        assert_eq!(resp.status_code, 200);
        assert_eq!(resp.body, "<h1>Home</h1>");
    },

    "serve_static returns 404 for missing file" => {
        let files = vec![("/index.html", "<h1>Home</h1>")];
        let resp = serve_static("/missing.html", &files);
        assert_eq!(resp.status_code, 404);
    },

    "serve_static rejects path traversal" => {
        let files = vec![("/etc/passwd", "secret")];
        let resp = serve_static("/../etc/passwd", &files);
        assert_eq!(resp.status_code, 400);
    },

    "is_path_safe rejects .." => {
        assert!(!is_path_safe("/../etc/passwd"));
        assert!(!is_path_safe("/foo/../../bar"));
        assert!(!is_path_safe("/.."));
    },

    "is_path_safe accepts normal paths" => {
        assert!(is_path_safe("/index.html"));
        assert!(is_path_safe("/css/style.css"));
        assert!(is_path_safe("/"));
    },

    "get_content_type maps extensions" => {
        assert_eq!(get_content_type("/index.html"), "text/html");
        assert_eq!(get_content_type("/style.css"), "text/css");
        assert_eq!(get_content_type("/app.js"), "application/javascript");
        assert_eq!(get_content_type("/data.json"), "application/json");
        assert_eq!(get_content_type("/unknown.bin"), "application/octet-stream");
    },
}

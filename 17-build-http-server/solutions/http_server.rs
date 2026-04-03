/// # HTTP Server Kata -- Solution
///
/// In-memory HTTP request handler with routing, static file serving,
/// and path traversal prevention.

use kata_harness::run_tests;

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

fn handle_request(request: &HttpRequest) -> HttpResponse {
    if request.method == "GET" {
        match request.path.as_str() {
            "/" => HttpResponse::new(200, "Welcome!"),
            "/hello" => HttpResponse::new(200, "Hello, World!"),
            "/health" => HttpResponse::new(200, "OK"),
            _ => HttpResponse::new(404, "Not Found"),
        }
    } else {
        HttpResponse::new(404, "Not Found")
    }
}

fn serve_static(path: &str, files: &[(&str, &str)]) -> HttpResponse {
    if !is_path_safe(path) {
        return HttpResponse::new(400, "Bad Request");
    }

    for (file_path, content) in files {
        if *file_path == path {
            return HttpResponse::new(200, content)
                .with_header("Content-Type", get_content_type(path));
        }
    }

    HttpResponse::new(404, "Not Found")
}

fn is_path_safe(path: &str) -> bool {
    for component in path.split('/') {
        if component == ".." {
            return false;
        }
    }
    true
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

fn make_request(method: &str, path: &str) -> HttpRequest {
    HttpRequest {
        method: method.to_string(),
        path: path.to_string(),
        version: "HTTP/1.1".to_string(),
        headers: Vec::new(),
        body: String::new(),
    }
}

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

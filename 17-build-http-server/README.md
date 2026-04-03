# Module 17: Build an HTTP Server

## HTTP From First Principles

HTTP (HyperText Transfer Protocol) is the language web browsers and servers
speak. It is a text-based, request-response protocol: the client sends a
request, the server sends back a response. That's it.

Every web page, API call, image download, and form submission uses HTTP.

## Anatomy of an HTTP Request

```
  +--------------------------------------------------------------+
  | Request Line                                                  |
  | GET /index.html HTTP/1.1\r\n                                 |
  +--------------------------------------------------------------+
  | Headers                                                       |
  | Host: example.com\r\n                                        |
  | User-Agent: curl/7.68.0\r\n                                  |
  | Accept: text/html\r\n                                        |
  +--------------------------------------------------------------+
  | Blank Line (separates headers from body)                      |
  | \r\n                                                         |
  +--------------------------------------------------------------+
  | Body (optional, used in POST/PUT)                             |
  | {"name": "Alice"}                                            |
  +--------------------------------------------------------------+
```

The **request line** has three parts:
1. **Method**: what to do (GET = fetch, POST = submit, PUT = update, DELETE = remove)
2. **Path**: which resource (`/index.html`, `/api/users`)
3. **Version**: protocol version (`HTTP/1.1`)

## Anatomy of an HTTP Response

```
  +--------------------------------------------------------------+
  | Status Line                                                   |
  | HTTP/1.1 200 OK\r\n                                         |
  +--------------------------------------------------------------+
  | Headers                                                       |
  | Content-Type: text/html\r\n                                  |
  | Content-Length: 45\r\n                                       |
  +--------------------------------------------------------------+
  | Blank Line                                                    |
  | \r\n                                                         |
  +--------------------------------------------------------------+
  | Body                                                          |
  | <html><body>Hello, World!</body></html>                      |
  +--------------------------------------------------------------+
```

**Status codes** tell the client what happened:
- **200 OK** -- success
- **201 Created** -- resource created (POST)
- **400 Bad Request** -- client sent malformed data
- **404 Not Found** -- resource doesn't exist
- **500 Internal Server Error** -- server crashed

## Key Headers

- **Content-Type**: what kind of data is in the body (`text/html`, `application/json`)
- **Content-Length**: how many bytes the body is (so the reader knows when to stop)
- **Host**: which website (needed because one server can host many sites)

## Request Flow

```
  Browser                         Server
     |                               |
     |  GET /hello HTTP/1.1          |
     |  Host: localhost:8080         |
     |  ---------------------------->>
     |                               |
     |                         parse request
     |                         match route
     |                         build response
     |                               |
     |  HTTP/1.1 200 OK             |
     |  Content-Length: 12           |
     |  <<----------------------------
     |  Hello World!                 |
     |                               |
```

## Serving Static Files

A simple HTTP server serves files from a directory on disk. When a request
comes in for `/style.css`, the server:
1. Maps the path to a file: `./public/style.css`
2. Reads the file contents
3. Determines the Content-Type from the extension
4. Sends the content back with a 200 response

## Path Traversal Security

A major security concern: what if the client requests `/../../../etc/passwd`?
The `..` segments would navigate outside the public directory and expose
sensitive system files.

**Always validate paths**: reject any path containing `..` components.
This is called **path traversal prevention** and it's one of the first
security concepts every web developer must understand.

## Concurrency Strategies

A real server needs to handle many clients at once. Three main approaches:

1. **Fork per connection** (classic Unix): create a new process for each client.
   Simple but expensive.
2. **Thread per connection**: create a new thread for each client.
   Lighter than fork, but still limited by OS thread count.
3. **Event loop** (epoll/kqueue): a single thread handles many connections
   using non-blocking I/O. This is what Tokio (by Carl Lerche) implements
   for async Rust.

## Exercises

1. **http_parser.rs** -- Parse full HTTP requests and build HTTP responses
2. **http_server.rs** -- Build an in-memory HTTP request handler with routing

## References

- Carl Lerche's Tokio patterns (async HTTP)
- *The Rust Programming Language*, Chapter 20: Building a Multithreaded Web Server
- RFC 7230-7235 (HTTP/1.1 specification)

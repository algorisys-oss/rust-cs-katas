/// # Echo Server Kata
///
/// Build an in-memory echo server simulation. No actual networking needed --
/// we simulate the socket API with structs and methods to learn the concepts.
///
/// An echo server receives data from a client and sends back exactly what it
/// received. It's the "Hello World" of network programming.
///
/// ## Types to define:
///
/// - `struct EchoServer { connections: Vec<Vec<u8>> }`
///
/// ## Functions to implement:
///
/// - `EchoServer::new() -> EchoServer`
/// - `EchoServer::accept(&mut self) -> usize` -- create a new connection, return its ID
/// - `EchoServer::receive(&mut self, conn_id: usize, data: &[u8])` -- buffer incoming data
/// - `EchoServer::send(&self, conn_id: usize) -> Vec<u8>` -- echo back buffered data
/// - `EchoServer::connection_count(&self) -> usize` -- how many connections exist
/// - `EchoServer::disconnect(&mut self, conn_id: usize)` -- clear a connection's buffer
///
/// ## Hints:
/// - Each connection is identified by its index in the `connections` Vec
/// - `accept()` pushes a new empty Vec<u8> and returns the index
/// - `receive()` extends the connection's buffer with the incoming data
/// - `send()` returns a clone of the buffered data
/// - `disconnect()` clears the buffer for that connection
///
/// ## Tests: 8

use kata_harness::run_tests;

// --- Echo Server ---

struct EchoServer {
    connections: Vec<Vec<u8>>,
}

impl EchoServer {
    /// Create a new echo server with no connections.
    fn new() -> EchoServer {
        // TODO: initialize with empty connections vec
        todo!()
    }

    /// Accept a new connection. Returns the connection ID.
    fn accept(&mut self) -> usize {
        // TODO: push a new empty buffer, return the index
        todo!()
    }

    /// Receive data on a connection, buffering it.
    fn receive(&mut self, _conn_id: usize, _data: &[u8]) {
        // TODO: extend the connection's buffer with the data
        todo!()
    }

    /// Send (echo) back the buffered data for a connection.
    fn send(&self, _conn_id: usize) -> Vec<u8> {
        // TODO: return a clone of the connection's buffer
        todo!()
    }

    /// Return the number of active connections.
    fn connection_count(&self) -> usize {
        // TODO: return the length of the connections vec
        todo!()
    }

    /// Disconnect a connection by clearing its buffer.
    fn disconnect(&mut self, _conn_id: usize) {
        // TODO: clear the buffer for the given connection
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "Echo Server",

    "new server has no connections" => {
        let server = EchoServer::new();
        assert_eq!(server.connection_count(), 0);
    },

    "accept creates a connection" => {
        let mut server = EchoServer::new();
        let id = server.accept();
        assert_eq!(id, 0);
        assert_eq!(server.connection_count(), 1);
    },

    "multiple accepts create multiple connections" => {
        let mut server = EchoServer::new();
        let id0 = server.accept();
        let id1 = server.accept();
        assert_eq!(id0, 0);
        assert_eq!(id1, 1);
        assert_eq!(server.connection_count(), 2);
    },

    "receive and send echo data" => {
        let mut server = EchoServer::new();
        let id = server.accept();
        server.receive(id, b"hello");
        let echoed = server.send(id);
        assert_eq!(echoed, b"hello");
    },

    "receive accumulates data" => {
        let mut server = EchoServer::new();
        let id = server.accept();
        server.receive(id, b"hello ");
        server.receive(id, b"world");
        let echoed = server.send(id);
        assert_eq!(echoed, b"hello world");
    },

    "connections are independent" => {
        let mut server = EchoServer::new();
        let id0 = server.accept();
        let id1 = server.accept();
        server.receive(id0, b"alice");
        server.receive(id1, b"bob");
        assert_eq!(server.send(id0), b"alice");
        assert_eq!(server.send(id1), b"bob");
    },

    "send on empty connection returns empty" => {
        let mut server = EchoServer::new();
        let id = server.accept();
        let echoed = server.send(id);
        assert!(echoed.is_empty());
    },

    "disconnect clears buffer" => {
        let mut server = EchoServer::new();
        let id = server.accept();
        server.receive(id, b"data");
        server.disconnect(id);
        let echoed = server.send(id);
        assert!(echoed.is_empty());
    },
}

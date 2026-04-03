/// # Echo Server Kata -- Solution
///
/// In-memory echo server simulation demonstrating the socket API pattern.

use kata_harness::run_tests;

struct EchoServer {
    connections: Vec<Vec<u8>>,
}

impl EchoServer {
    fn new() -> EchoServer {
        EchoServer {
            connections: Vec::new(),
        }
    }

    fn accept(&mut self) -> usize {
        let id = self.connections.len();
        self.connections.push(Vec::new());
        id
    }

    fn receive(&mut self, conn_id: usize, data: &[u8]) {
        self.connections[conn_id].extend_from_slice(data);
    }

    fn send(&self, conn_id: usize) -> Vec<u8> {
        self.connections[conn_id].clone()
    }

    fn connection_count(&self) -> usize {
        self.connections.len()
    }

    fn disconnect(&mut self, conn_id: usize) {
        self.connections[conn_id].clear();
    }
}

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

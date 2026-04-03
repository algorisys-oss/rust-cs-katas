# Module 16: Network Socket Programming

## How the Internet Works -- From First Principles

When you type a URL in your browser or run `curl`, what actually happens?
Your computer needs to send a message to another computer, possibly on the
other side of the world. This module explains how, layer by layer.

## The Layered Model (Simplified OSI)

Networks are built in layers. Each layer handles one concern and relies on the
layer below it:

```
  +--------------------------------------------+
  |  Layer 4: Application                      |
  |  HTTP, SMTP, DNS, your custom protocol     |
  |  "What to say"                             |
  +--------------------------------------------+
  |  Layer 3: Transport                        |
  |  TCP (reliable) or UDP (fast)              |
  |  "How to deliver reliably (or not)"        |
  +--------------------------------------------+
  |  Layer 2: Internet                         |
  |  IP (Internet Protocol)                    |
  |  "How to address and route packets"        |
  +--------------------------------------------+
  |  Layer 1: Link                             |
  |  Ethernet, WiFi, physical cables           |
  |  "How to send bits on a wire"              |
  +--------------------------------------------+
```

## IP Addresses and Ports

Every computer on the internet has an **IP address** (like a street address):
- IPv4: `192.168.1.10` (4 numbers, 0-255 each)
- IPv6: `2001:db8::1` (longer, for more addresses)

A **port** is like an apartment number at that address. It identifies which
program on the computer should receive the data:
- Port 80: HTTP (web)
- Port 443: HTTPS (secure web)
- Port 22: SSH
- Ports 1024-65535: available for your programs

A full address is `IP:port`, e.g., `192.168.1.10:8080`.

## TCP vs UDP

**TCP (Transmission Control Protocol)** -- reliable, ordered delivery:
- Three-way handshake to establish connection
- Guarantees every byte arrives, in order
- Retransmits lost packets
- Used for: HTTP, SSH, email, file transfer

**UDP (User Datagram Protocol)** -- fast, no guarantees:
- No handshake, just send
- Packets may be lost, duplicated, or arrive out of order
- Used for: video streaming, games, DNS queries

## TCP Three-Way Handshake

Before TCP can send data, client and server must agree to connect:

```
  Client                          Server
    |                                |
    |  ---- SYN (seq=100) ------->  |   "I want to connect"
    |                                |
    |  <-- SYN-ACK (seq=300,       |   "OK, I acknowledge"
    |       ack=101) ----------     |
    |                                |
    |  ---- ACK (ack=301) ------->  |   "Great, let's talk"
    |                                |
    |  ==== Connection Open ====    |
    |                                |
    |  ---- Data --------------->   |
    |  <--- Data ----------------   |
```

## The Sockets API

A **socket** is the programming interface for network communication.
Think of it as a file descriptor for the network -- you can read from it
and write to it, just like a file.

### Client-Server Socket Flow

```
  Server                            Client
  +------------------+              +------------------+
  | socket()         |              | socket()         |
  | bind(addr, port) |              |                  |
  | listen()         |              |                  |
  | accept() --------|-- waiting ---|--- connect()     |
  |   (blocks)       |              |                  |
  +------------------+              +------------------+
        |                                  |
        |  <---- connection established -->|
        |                                  |
  +------------------+              +------------------+
  | read()           | <-- data --- | write()          |
  | write()          | --- data --> | read()           |
  | close()          |              | close()          |
  +------------------+              +------------------+
```

In Rust, the standard library provides `std::net::TcpListener` and
`std::net::TcpStream` for TCP, and `std::net::UdpSocket` for UDP.

## DNS (Domain Name System)

DNS translates human-readable names to IP addresses:
- `google.com` -> `142.250.80.46`
- Your computer asks a DNS server: "What is the IP for google.com?"
- The DNS server responds with the IP address

This happens before any TCP connection is made.

## Blocking vs Non-Blocking I/O

**Blocking I/O**: The program waits (blocks) until data arrives. Simple but
wastes time if you need to handle many connections.

**Non-blocking I/O**: The program checks if data is available and moves on
if not. More complex but handles many connections efficiently.

**Event-driven I/O** (epoll/kqueue): The OS notifies your program when data
is ready. This is what Tokio (by Carl Lerche) uses under the hood for
async Rust networking.

## Exercises

1. **protocol.rs** -- Design and implement a simple key-value wire protocol
2. **http_parser.rs** -- Parse HTTP request lines, headers, and build responses
3. **echo_server.rs** -- Build an in-memory echo server simulation

## References

- Carl Lerche's Tokio patterns and mio (low-level I/O)
- *The Rust Programming Language*, Chapter 20: Building a Multithreaded Web Server
- Beej's Guide to Network Programming (classic, applies to any language)

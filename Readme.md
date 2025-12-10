# **Rust TCP Chat Server**

A simple multi-client chat server implemented using Rust’s standard library.
This project demonstrates TCP networking, concurrent client handling using threads, and shared state management with `Arc<Mutex<...>>`.

---

## **Overview**

This server allows multiple TCP clients to connect simultaneously.
Each message sent by any client is broadcast to all connected clients.
When a client disconnects, the server automatically removes it from the active list and notifies the remaining clients.

---

## **Key Concepts**

### **1. TCP Listener**

The server binds to:

```
127.0.0.1:9000
```

and listens for incoming connections using `TcpListener`.

### **2. Shared Client List**

All connected clients are stored in:

```rust
Arc<Mutex<Vec<TcpStream>>>
```

- `Arc` enables shared ownership across threads.
- `Mutex` ensures safe, exclusive access to the shared vector.
- This allows multiple threads to read and modify the list without data races.

### **3. Thread per Client**

Each incoming client connection is handled in its own thread (`thread::spawn`).
This enables true multi-client communication without blocking the main thread.

### **4. Message Broadcasting**

Whenever a client sends a message:

1. The message is read line-by-line.
2. It is formatted with the sender’s IP address.
3. It is sent to every connected client by iterating through the shared vector.

### **5. Detecting Client Disconnects**

If `read_line` returns `0` bytes, the server treats it as a disconnect.
The client is then removed using `retain`, and a disconnect notification is broadcast to all remaining clients.

---

## **Running the Server**

Clone this repository and run:

```bash
cargo run
```

The server will start on `127.0.0.1:9000` and wait for clients to join.

---

## **Writing a Client**

Here is a minimal example client that connects and sends a message:

```rust
use std::net::TcpStream;
use std::io::Write;

fn main() {
    let mut stream = TcpStream::connect("127.0.0.1:9000").unwrap();
    stream.write_all(b"Hello Server!\n").unwrap();
}
```

Open multiple terminals running this client to simulate a multi-user chat.

---

## **Project Structure**

```
src/
 └── main.rs
```

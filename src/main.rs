use std::net::{TcpListener, TcpStream};
use std::io::{BufRead,BufReader,Write};
use std::sync::{Mutex,Arc};
use std::thread;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:9000").unwrap();
    println!("{listener:?} connected");

    let clients = Arc::new(Mutex::new(Vec::<TcpStream>::new()));

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("New client: {}", stream.peer_addr().unwrap());
                let clients = Arc::clone(&clients);
                thread::spawn(move || {
                    handle_client(stream, clients);
                });
            },
            Err(err) => {
                println!("Failed to connect client {err:?}")
            }
        }
    }
}

fn handle_client(stream:TcpStream,clients:Arc<Mutex<Vec<TcpStream>>>) {
    clients.lock().unwrap().push(stream.try_clone().unwrap());
    let mut reader = BufReader::new(&stream);
    let mut line = String::new();

    loop {
        line.clear();
        let bytes_read = match reader.read_line(&mut line) {
            Ok(bytes) => bytes,
            Err(_) => 0,
        };
        if bytes_read == 0 {
            broadcast_leave(&stream, &clients);
            break;
        }
        let message = format!("{} says: {}", stream.peer_addr().unwrap(), line.trim_end());
        println!("{}", message);

        let clients_locked = clients.lock().unwrap();
        for client in clients_locked.iter() {
            let mut client = client.try_clone().unwrap();
            let _ = writeln!(client,"{}",message);
        }
    }
}

fn broadcast_leave(leaving_stream: &TcpStream, clients: &Arc<Mutex<Vec<TcpStream>>>) {
    let leaving_ip = leaving_stream.peer_addr().unwrap();
    let mut clients_locked = clients.lock().unwrap();

    clients_locked.retain(|c| c.peer_addr().unwrap() != leaving_ip);

    let message = format!("Client {} has left the chat", leaving_ip);
    println!("{}", message);

    for clients in clients_locked.iter() {
        let mut client_clone = clients.try_clone().unwrap();
        let _ = writeln!(client_clone,"{}",message);
    }
}

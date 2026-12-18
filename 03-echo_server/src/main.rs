use std::net::TcpListener;
use std::net::TcpStream;
use std::io::Write;
use std::io::Read;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        do_stuff(stream);
    }
}

fn do_stuff(mut stream: TcpStream) {
    println!("YUWA FONE LINGINGGG!!!!");
    loop {
        let mut buffer = [0u8; 1024];
        let size = match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) => {
                println!("Read error: {}", e);
                break;
            }
        };
        stream.write_all(&buffer[..size]).unwrap();
    }
}

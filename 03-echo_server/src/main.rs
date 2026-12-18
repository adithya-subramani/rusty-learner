use std::net::TcpListener;
use std::net::TcpStream;
use std::io::Write;
use std::io::Read;
use std::thread;


fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        thread::spawn(|| {
            do_stuff(stream);
        });
    }
}

fn do_stuff(mut stream: TcpStream) {
    println!("YUWA FONE LINGINGGG!!!!");
    let mut buffer = [0u8; 1024];
    loop {
        let size = match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) => {
                println!("Read error: {}", e);
                break;
            }
        };
        match stream.write_all(&buffer[..size]) {
            Ok(_) => continue,
            Err(e) => {
                println!("Hold your end, broski: {}", e);
                break;            
            }
        };
    }
}

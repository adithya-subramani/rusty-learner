use tokio::net::TcpListener;
use tokio::net::TcpStream;
use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
use tokio::spawn;


#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();

    loop {
        let (stream, _addr) = listener.accept().await?;
        spawn(async move {
            do_stuff(stream).await;
        });
    }
}

async fn do_stuff(mut stream: TcpStream) {
    println!("YUWA ASYNC FONE LINGINGGG!!!!");
    let mut buffer = [0u8; 1024];
    loop {
        let size = match stream.read(&mut buffer).await {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) => {
                println!("Read error: {}", e);
                break;
            }
        };
        match stream.write_all(&buffer[..size]).await {
            Ok(_) => continue,
            Err(e) => {
                println!("Hold your end, broski: {}", e);
                break;            
            }
        };
    }
}

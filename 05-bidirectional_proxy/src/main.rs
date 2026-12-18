use tokio::net::TcpListener;
use tokio::net::TcpStream;
use tokio::io::copy_bidirectional;
use tokio::spawn;


#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    loop {
        let (downstream, _addr) = listener.accept().await?;
        spawn(async move {
            do_stuff(downstream).await;
        });
    }
}

async fn do_stuff(mut downstream: TcpStream) {
    println!("YUWA BIDIRECTIONAL FONE LINGINGGG!!!!");
    let target = "127.0.0.1:9090";
    let mut upstream = match TcpStream::connect(target).await {
        Ok(stream) => stream,
        Err(e) => {
            println!("Connection error: {}", e);
            return;
        }
    };
    match copy_bidirectional(&mut downstream, &mut upstream).await {
        Ok((sent, received)) => {
            println!("Sent: {} bytes, Received: {} bytes", sent, received);
        }
        Err(e) => {
            println!("Forwarding error: {}", e);
        }
    }
}

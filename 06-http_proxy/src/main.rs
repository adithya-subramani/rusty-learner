
use tokio::net::TcpListener;
use hyper::{Request, Response};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use http_body_util::Full;
use bytes::Bytes;
use std::convert::Infallible;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;

    println!("Proxy listening on port 8080");

    loop {
        let (stream, _) = listener.accept().await?;

        tokio::spawn(async move {
            let io = TokioIo::new(stream);

            let result = http1::Builder::new()
                .serve_connection(
                    io,
                    service_fn(handle_request)
                )
                .await;

            if let Err(e) = result {
                println!("Connection error: {}", e);
            }
        });
    }
}

async fn handle_request(
    req: Request<Incoming>,
) -> Result<Response<Full<Bytes>>, Infallible> {

    println!("Method: {}", req.method());
    println!("URI: {}", req.uri());
    println!("Version: {:?}", req.version());
    println!("Headers: {:?}", req.headers());

    let response = Response::new(
        Full::new(Bytes::from("Hello from my proxy!"))
    );

    Ok(response)
}

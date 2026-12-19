use netstat2::{
    get_sockets_info,
    AddressFamilyFlags,
    ProtocolFlags,
    ProtocolSocketInfo,
    TcpState,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let port = match args[1].parse::<u16>() {
        Ok(p) => p,
        Err(e) => {
            println!("Yo bro, something went wrong: {}", e);
            return;
        }
    };
    println!("Arg port: {port}");
    let sockets = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP,
    ).unwrap();

    for socket in sockets {
        if let ProtocolSocketInfo::Tcp(tcp) = socket.protocol_socket_info {
            if tcp.state == TcpState::Listen && tcp.local_port == port {
                println!(
                    "Port: {} | PIDs: {:?}",
                    tcp.local_port,
                    socket.associated_pids
                );
            }
        }
    }
}

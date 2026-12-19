use std::collections::HashSet;

use netstat2::{AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState, get_sockets_info};

fn tcp_sockets() -> Result<Vec<netstat2::SocketInfo>, String> {
    get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP,
    )
    .map_err(|error| error.to_string())
}

pub fn listening_pids(port: u16) -> Result<Vec<u32>, String> {
    let mut seen_pids = HashSet::new();
    let mut pids = Vec::new();

    for socket in tcp_sockets()? {
        if let ProtocolSocketInfo::Tcp(tcp) = socket.protocol_socket_info {
            if tcp.state == TcpState::Listen && tcp.local_port == port {
                for pid in socket.associated_pids {
                    if seen_pids.insert(pid) {
                        pids.push(pid);
                    }
                }
            }
        }
    }

    Ok(pids)
}

pub fn is_port_owned_by_pid(port: u16, pid: u32) -> bool {
    let sockets = match tcp_sockets() {
        Ok(sockets) => sockets,
        Err(error) => {
            eprintln!("Unable to verify port ownership: {}", error);
            return false;
        }
    };

    sockets.into_iter().any(|socket| {
        if let ProtocolSocketInfo::Tcp(tcp) = socket.protocol_socket_info {
            tcp.state == TcpState::Listen
                && tcp.local_port == port
                && socket.associated_pids.contains(&pid)
        } else {
            false
        }
    })
}

pub fn is_port_free(port: u16) -> Result<bool, String> {
    for socket in tcp_sockets().map_err(|error| format!("Sum Ting Wong: {}", error))? {
        if let ProtocolSocketInfo::Tcp(tcp) = socket.protocol_socket_info {
            if tcp.state == TcpState::Listen && tcp.local_port == port {
                return Ok(false);
            }
        }
    }

    Ok(true)
}

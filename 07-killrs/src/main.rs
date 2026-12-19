use netstat2::{
    get_sockets_info,
    AddressFamilyFlags,
    ProtocolFlags,
    ProtocolSocketInfo,
    TcpState,
};
use sysinfo::{System, Pid};
use std::io::{self, Write};
use std::collections::HashSet;

fn main() {
    let system = System::new_all().unwrap();
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("Usage: killrs <port>");
        return;
    }
    let port = match args[1].parse::<u16>() {
        Ok(p) => p,
        Err(e) => {
            println!("Yo bro, something went wrong: {}", e);
            return;
        }
    };
    if port==0 {
        println!("You can't kill nothing. Try something other than zero!");
        return;
    }
    println!("Arg port: {port}");
    let sockets = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP,
    ).unwrap();

    let mut seen_pids: HashSet<u32> = HashSet::new();
    let mut found = false;
    for socket in sockets {
        if let ProtocolSocketInfo::Tcp(tcp) = socket.protocol_socket_info {
            if tcp.state == TcpState::Listen && tcp.local_port == port {
                found = true;
                for id in socket.associated_pids {
                    let unseen_pid = seen_pids.insert(id);
                    if !unseen_pid {
                        continue;
                    }
                    let pid = Pid::from_u32(id);
                    if let Some(process) = system.process(pid) {

                        println!("PID: {}", pid);
                        println!("Name: {:?}", process.name());
                        println!("Executable: {:?}", process.exe());
                        let memory_mb = process.memory() as f64 / 1048576.0;
                        println!("Memory: {:.2} MiB", memory_mb);
                        let terminate = confirm_termination();
                        if terminate {
                            let success = process.kill();
                            if success {
                                println!("Done and dusted! Process was killed!");
                            } else {
                                println!("That process is invincible! Termination failed!")
                            }
                        } else {
                            println!("Process is still safe");
                        }
                    } else {
                        println!("Unable to retrieve process details for PID: {}", pid);
                    }
                }
            }
        }
    }

    if !found {
        println!("Our target cannot be found!");
    }

    fn confirm_termination() -> bool {
        print!("Terminate this process (Enter to STOP termination)? [y/N]: ");
        if io::stdout().flush().is_err() {
            return false;
        }
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            return false;
        }
        return input.trim().eq_ignore_ascii_case("y");
    }
}

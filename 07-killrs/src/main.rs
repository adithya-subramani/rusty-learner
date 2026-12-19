use netstat2::{
    get_sockets_info,
    AddressFamilyFlags,
    ProtocolFlags,
    ProtocolSocketInfo,
    TcpState,
};
use sysinfo::{System, Pid, Process};
use std::io::{self, Write};
use std::collections::HashSet;
use std::thread;
use std::time::Duration;
use clap::Parser;

enum TerminationResult {
    Success,
    ProcessNotFound,
    IdentityChanged,
    PortOwnershipLost,
    SystemError,
    KillFailed,
    ProtectedSysProcess,
    ProtectedSelfProcess,
}

enum ProtectedProcess {
    Unprotected,
    ProtectedSysProcess,
    ProtectedSelfProcess,
}

#[derive(Parser, Debug)]
#[command(
    name = "killrs",
    version,
    about = "Free your ports. Eliminate the usual suspects."
)]
struct Cli {
    /// Ports to free
    #[arg(required = true, num_args = 1.., value_parser = clap::value_parser!(u16).range(1..))]
    ports: Vec<u16>,

    /// Skip termination confirmation
    #[arg(short = 'y', long)]
    yes: bool,

    /// Preview targets without terminating them
    #[arg(long)]
    dry_run: bool,
}
fn main() {
    let cli = Cli::parse();

    let mut seen_ports: HashSet<u16> = HashSet::new();

    for port in cli.ports {
        if seen_ports.insert(port) {
            free_port(port, cli.yes, cli.dry_run);
        }
    }
}
fn free_port(port: u16, yes: bool, dry_run: bool) {
    let system = System::new_all().unwrap();
    println!("\nInspecting port {}...", port);

    let sockets = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP,
    ).unwrap();

    let mut seen_pids: HashSet<u32> = HashSet::new();
    let mut found = false;
    let mut termination_succeeded = false;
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
                        print_process_details(pid, process);
                        let original_start_time = process.start_time();
                        let terminate = !dry_run && (yes || confirm_termination());
                        if terminate {
                            match safe_terminate(id, port, original_start_time) {
                                TerminationResult::Success => {
                                    termination_succeeded = true;
                                    println!("Done and dusted! Process was killed!");
                                }
                                TerminationResult::ProcessNotFound => {
                                    println!("Our target is already dead. Mission aborted!");
                                }
                                TerminationResult::IdentityChanged => {
                                    println!("Soneone poached our target already. Try again.");
                                }
                                TerminationResult::PortOwnershipLost => {
                                    println!("The process no longer owns our target port. Aborting mission!");
                                }
                                TerminationResult::SystemError => {
                                    println!("Unable to revalidate process");
                                }
                                TerminationResult::KillFailed => {
                                    println!("That process is invincible! Termination failed!");
                                }
                                TerminationResult::ProtectedSysProcess => {
                                    println!("They're protected, but I do what I do so they can have a better life");
                                }
                                TerminationResult::ProtectedSelfProcess => {
                                    println!("You dare use my own spells against me, Potter?");
                                }
                            }
                        } else if dry_run {
                            println!("[DRY RUN] No termination attempted.");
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
    } else if termination_succeeded {
            println!("Verifying port release...");

            match wait_for_port_release(port) {
                Ok(true) => {
                    println!("Target confirmed dead, chief! Port {} is free!",port);
                }
                Ok(false) => {
                    println!("Port {} is still occupied! Need your help.", port);
                }
                Err(e) => {
                    println!("Unable to verify port release: {}", e);
                }
            }
    }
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

fn is_port_owned_by_pid(port: u16, pid: u32) -> bool {
    let sockets = match get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP,
    ) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Unable to verify port ownership: {}", e);
            return false;
        }
    };

    for socket in sockets {
        if let ProtocolSocketInfo::Tcp(tcp) = socket.protocol_socket_info {
            if tcp.state == TcpState::Listen
                && tcp.local_port == port
                && socket.associated_pids.contains(&pid)
            {
                return true;
            }
        }
    }

    return false;
}

fn safe_terminate(
    id: u32,
    port: u16,
    original_start_time: u64,
) -> TerminationResult {
    match is_protected_process(id) {
        ProtectedProcess::Unprotected => {}
        ProtectedProcess::ProtectedSysProcess => {
            return TerminationResult::ProtectedSysProcess;
        }
        ProtectedProcess::ProtectedSelfProcess => {
            return TerminationResult::ProtectedSelfProcess;
        }
    }
    let pid = Pid::from_u32(id);
    let fresh_system = match System::new_all() {
        Ok(s) => s,
        Err(_e) => {
            return TerminationResult::SystemError;
        }
    };
    if let Some(fresh_process) = fresh_system.process(pid) {
        let jit_start_time = fresh_process.start_time();
        if original_start_time == 0
            || jit_start_time == 0
            || original_start_time != jit_start_time {
            return TerminationResult::IdentityChanged;
        } else if !is_port_owned_by_pid(port, id) {
            return TerminationResult::PortOwnershipLost;
        } else {
            let success = fresh_process.kill();
            if success {
                return TerminationResult::Success;
            }
            return TerminationResult::KillFailed;
        }
    } else {
        return TerminationResult::ProcessNotFound;
    }
                        
}

fn print_process_details(pid: Pid, process: &Process) -> () {
    println!("PID: {}", pid);
    println!("Name: {:?}", process.name());
    println!("Executable: {:?}", process.exe());
    let memory_mb = process.memory() as f64 / 1048576.0;
    println!("Memory: {:.2} MiB", memory_mb);
    println!("Start time: {}", process.start_time());
}

fn is_protected_process(id: u32) -> ProtectedProcess {
    if id == std::process::id() {
        return ProtectedProcess::ProtectedSelfProcess;
    } else if id == 0 || id == 1 {
        return ProtectedProcess::ProtectedSysProcess;
    }
    #[cfg(target_os = "windows")]
    if id == 4 {
        return ProtectedProcess::ProtectedSysProcess;
    }
    return ProtectedProcess::Unprotected;
}

fn is_port_free(port: u16) -> Result<bool, String> {
    let sockets = match get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP,
    ) {
        Ok(s) => s,
        Err(e) => {
                return Err(format!("Sum Ting Wong: {}", e));
        }
    };

    for socket in sockets {
        if let ProtocolSocketInfo::Tcp(tcp) = socket.protocol_socket_info {
            if tcp.state == TcpState::Listen
                && tcp.local_port == port
            {
                return Ok(false);
            }
        }
    }

    return Ok(true);
}

fn wait_for_port_release(port: u16) -> Result<bool, String> {
    for attempt in 0..10 {
        match is_port_free(port) {
            Ok(true) => {
                return Ok(true);
            }
            Ok(false) => {
                if attempt < 9 {
                    thread::sleep(Duration::from_millis(200));
                }
            }
            Err(e) => {
                return Err(e);
            }
        }
    }
    return Ok(false);
}
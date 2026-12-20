mod cli;
mod config;
mod process;
mod sockets;

use std::collections::HashSet;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

use clap::Parser;
use sysinfo::{Pid, System};

use crate::sockets::ListeningProcess;
use cli::{Cli, Commands};
use process::{TerminationResult, safe_terminate};
use crate::config::OutputConfig;

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Inspect { ports }) => {
            let mut seen_ports: HashSet<u16> = HashSet::new();

            for port in ports {
                if seen_ports.insert(port) {
                    inspect_port(port);
                }
            }
        }

        Some(Commands::List) => {
            let output_config = match config::load_config() {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("Sum Ting Wong: {}", e);
                    return;
                }
            };
            list_ports(&output_config.output);
        }

        Some(Commands::Config { command }) => {
            if let Err(e) = config::handle_config_command(command) {
                println!("Sum Ting Wong: {}", e);
            }
        }

        None => {
            let mut seen_ports: HashSet<u16> = HashSet::new();

            for port in cli.ports {
                if seen_ports.insert(port) {
                    free_port(port, cli.yes, cli.dry_run);
                }
            }
        }
    }
}

fn free_port(port: u16, yes: bool, dry_run: bool) {
    println!("\nInspecting port {}...", port);

    let system = match System::new_all() {
        Ok(system) => system,
        Err(_) => {
            println!("Unable to inspect the system.");
            return;
        }
    };

    let pids = match sockets::listening_pids(port) {
        Ok(pids) => pids,
        Err(error) => {
            println!("Unable to inspect port {}: {}", port, error);
            return;
        }
    };

    if pids.is_empty() {
        println!("Our target cannot be found!");
        return;
    }

    let mut termination_succeeded = false;

    let output_config = match config::load_config() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Sum Ting Wong: {}", e);
            return;
        }
    };

    for pid in pids {
        let pid_ref = Pid::from_u32(pid);
        if let Some(process) = system.process(pid_ref) {
            process::print_process_details(pid_ref, process, &output_config.output);
            let original_start_time = process.start_time();
            let terminate = !dry_run && (yes || confirm_termination());

            if terminate {
                termination_succeeded |=
                    report_termination_result(safe_terminate(pid, port, original_start_time));
            } else if dry_run {
                println!("[DRY RUN] No termination attempted.");
            } else {
                println!("Process is still safe");
            }
        } else {
            println!("Unable to retrieve process details for PID: {}", pid_ref);
        }
    }

    if termination_succeeded {
        println!("Verifying port release...");

        match wait_for_port_release(port) {
            Ok(true) => println!("Target confirmed dead, chief! Port {} is free!", port),
            Ok(false) => println!("Port {} is still occupied! Need your help.", port),
            Err(error) => println!("Unable to verify port release: {}", error),
        }
    }
}

fn report_termination_result(result: TerminationResult) -> bool {
    match result {
        TerminationResult::Success => {
            println!("Done and dusted! Process was killed!");
            true
        }
        TerminationResult::ProcessNotFound => {
            println!("Our target is already dead. Mission aborted!");
            false
        }
        TerminationResult::IdentityChanged => {
            println!("Someone poached our target already. Try again.");
            false
        }
        TerminationResult::PortOwnershipLost => {
            println!("The process no longer owns our target port. Aborting mission!");
            false
        }
        TerminationResult::SystemError => {
            println!("Unable to revalidate process");
            false
        }
        TerminationResult::KillFailed => {
            println!("That process is invincible! Termination failed!");
            false
        }
        TerminationResult::ProtectedSysProcess => {
            println!("They're protected, but I do what I do so they can have a better life");
            false
        }
        TerminationResult::ProtectedSelfProcess => {
            println!("You dare use my own spells against me, Potter?");
            false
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

    input.trim().eq_ignore_ascii_case("y")
}

fn wait_for_port_release(port: u16) -> Result<bool, String> {
    for attempt in 0..10 {
        match sockets::is_port_free(port) {
            Ok(true) => return Ok(true),
            Ok(false) => {
                if attempt < 9 {
                    thread::sleep(Duration::from_millis(200));
                }
            }
            Err(error) => return Err(error),
        }
    }

    Ok(false)
}

fn inspect_port(port: u16) {
    println!("\nInspecting port {}...", port);

    let system = match System::new_all() {
        Ok(system) => system,
        Err(_) => {
            println!("Unable to inspect the system.");
            return;
        }
    };

    let pids = match sockets::listening_pids(port) {
        Ok(pids) => pids,
        Err(error) => {
            println!("Unable to inspect port {}: {}", port, error);
            return;
        }
    };

    if pids.is_empty() {
        println!("Our target cannot be found!");
        return;
    }
     
    let output_config = match config::load_config() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Sum Ting Wong: {}", e);
            return;
        }
    };

    for pid in pids {
        let pid_ref = Pid::from_u32(pid);
        if let Some(process) = system.process(pid_ref) {
            process::print_process_details(pid_ref, process, &output_config.output);
        } else {
            println!("Unable to retrieve process details for PID: {}", pid_ref);
        }
    }
}

fn list_ports(output: &OutputConfig) {
    let associations: Vec<ListeningProcess> = match sockets::list_listening_processes() {
        Ok(listeners) => listeners,
        Err(error) => {
            println!("Unable to list listeners: {}", error);
            return;
        }
    };
    let system = match System::new_all() {
        Ok(system) => system,
        Err(_) => {
            println!("Unable to inspect the system.");
            return;
        }
    };
    if associations.is_empty() {
        println!("Nothing to show for!");
        return;
    }
    print!(
        "{:<8} {:<10} {:<40}",
        "PORT", "PID", "PROCESS"
    );
    if output.show_memory {
        print!(" {:>12}","MEMORY");
    }
    println!();
    for proc in &associations {
        let pid_ref = Pid::from_u32(proc.pid);
        if let Some(process) = system.process(pid_ref) {
            let memory = if process.memory() == 0 {
                String::from("<N/A>")
            } else {
                format!("{:.2} MiB", process.memory() as f64 / 1048576.0)
            };
            let name = if process.name().to_string_lossy().len() > 0 {
                process.name().to_string_lossy().to_string()
            } else {
                String::from("<Unknown>")
            };
            print!(
                "{:<8} {:<10} {:<40}",
                proc.port, proc.pid, name
            );
            if output.show_memory {
                print!(" {:>12}",memory);
            }
            println!();
        } else {
            println!("Unable to retrieve process details for PID: {}", pid_ref);
        }
    }
    println!(
        "\nFound {} TCP port/process associations.",
        associations.len()
    );
}

mod cli;
mod config;
mod process;
mod sockets;
mod output;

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
                    output::err_message(
                        &format!("Sum Ting Wong: {}", e),
                        &format!("Something went wrong: {}", e),
                    );
                    return;
                }
            };
            list_ports(&output_config.output);
        }

        Some(Commands::Config { command }) => {
            if let Err(e) = config::handle_config_command(command) {
                let humorous_error = if e.contains("Flag not recognized") {
                    format!("You shall not pass! {}", e)
                } else if e.contains("That's not a boolean") {
                    format!("These aren't the booleans you're looking for. {}", e)
                } else {
                    format!("Sum Ting Wong: {}", e)
                };
                output::err_message(
                    &humorous_error,
                    &format!("Something went wrong: {}", e),
                );
                return;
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
    output::message(
        &format!("On the case: inspecting port {}...", port),
        &format!("Inspecting port {}...", port),
    );

    let system = match System::new_all() {
        Ok(system) => system,
        Err(_) => {
            output::err_message(
                "The system inspector ghosted us.",
                "Unable to inspect the system.",
            );
            return;
        }
    };

    let pids = match sockets::listening_pids(port) {
        Ok(pids) => pids,
        Err(error) => {
            output::err_message(
                &format!("Port {} hid from us: {}", port, error),
                &format!("Unable to inspect port {}: {}", port, error),
            );
            return;
        }
    };

    if pids.is_empty() {
        output::message(
            "These aren't the processes you're looking for.",
            "No process is listening on the specified port.",
        );
        return;
    }

    let mut termination_succeeded = false;

    let output_config = match config::load_config() {
        Ok(c) => c,
        Err(e) => {
            output::err_message(
                &format!("Sum Ting Wong: {}", e),
                &format!("Something went wrong: {}", e),
            );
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
                output::message("[DRY RUN] No termination attempted.", "[DRY RUN] No termination attempted.");
            } else {
                output::message("Process is still safe.", "Process was not terminated.");
            }
        } else {
            output::err_message(
                &format!("We couldn't find the dossier for PID {}.", pid_ref),
                &format!("Unable to retrieve process details for PID: {}", pid_ref),
            );
        }
    }

    if termination_succeeded {
        output::message("Verifying port release...", "Verifying port release...");

        match wait_for_port_release(port) {
            Ok(true) => output::message(
                &format!("The port is free, Neo. Port {} is free!", port),
                &format!("Port {} is free.", port),
            ),
            Ok(false) => output::err_message(
                &format!("Port {} is still occupied! Need your help.", port),
                &format!("Port {} is still occupied.", port),
            ),
            Err(error) => output::err_message(
                &format!("Couldn't verify port release: {}", error),
                &format!("Unable to verify port release: {}", error),
            ),
        }
    }
}

fn report_termination_result(result: TerminationResult) -> bool {
    match result {
        TerminationResult::Success => {
            output::message("Done and dusted! Process was killed!", "Process was terminated successfully.");
            true
        }
        TerminationResult::ProcessNotFound => {
            output::err_message("This is an ex-process! It has ceased to be!", "Process was not found.");
            false
        }
        TerminationResult::IdentityChanged => {
            output::err_message("Someone poached our target already. Try again.", "Process identity changed. Try again.");
            false
        }
        TerminationResult::PortOwnershipLost => {
            output::err_message("The process no longer owns our target port. Aborting mission!", "The process no longer owns the target port.");
            false
        }
        TerminationResult::SystemError => {
            output::err_message("The system wouldn't let us revalidate.", "Unable to revalidate process.");
            false
        }
        TerminationResult::KillFailed => {
            output::err_message("That process is invincible! Termination failed!", "Process termination failed.");
            false
        }
        TerminationResult::ProtectedSysProcess => {
            output::err_message("I'm sorry, Dave. I'm afraid I can't terminate that process.", "The system process is protected.");
            false
        }
        TerminationResult::ProtectedSelfProcess => {
            output::err_message("You dare use my own spells against me, Potter?", "This killrs process cannot terminate itself.");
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
    output::message(
        &format!("On the case: inspecting port {}...", port),
        &format!("Inspecting port {}...", port),
    );

    let system = match System::new_all() {
        Ok(system) => system,
        Err(_) => {
            output::err_message("The system inspector ghosted us.", "Unable to inspect the system.");
            return;
        }
    };

    let pids = match sockets::listening_pids(port) {
        Ok(pids) => pids,
        Err(error) => {
            output::err_message(
                &format!("Port {} hid from us: {}", port, error),
                &format!("Unable to inspect port {}: {}", port, error),
            );
            return;
        }
    };

    if pids.is_empty() {
        output::message(
            "These aren't the processes you're looking for.",
            "No process is listening on the specified port.",
        );
        return;
    }
     
    let output_config = match config::load_config() {
        Ok(c) => c,
        Err(e) => {
            output::err_message(
                &format!("Sum Ting Wong: {}", e),
                &format!("Something went wrong: {}", e),
            );
            return;
        }
    };

    for pid in pids {
        let pid_ref = Pid::from_u32(pid);
        if let Some(process) = system.process(pid_ref) {
            process::print_process_details(pid_ref, process, &output_config.output);
        } else {
            output::err_message(
                &format!("We couldn't find the dossier for PID {}.", pid_ref),
                &format!("Unable to retrieve process details for PID: {}", pid_ref),
            );
        }
    }
}

fn list_ports(output: &OutputConfig) {
    let associations: Vec<ListeningProcess> = match sockets::list_listening_processes() {
        Ok(listeners) => listeners,
        Err(error) => {
            output::err_message(
                &format!("The listener list went rogue: {}", error),
                &format!("Unable to list listeners: {}", error),
            );
            return;
        }
    };
    let system = match System::new_all() {
        Ok(system) => system,
        Err(_) => {
            output::err_message("The system inspector ghosted us.", "Unable to inspect the system.");
            return;
        }
    };
    if associations.is_empty() {
        output::message("Nothing to show for!", "No listening TCP ports found.");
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
            output::err_message(
                &format!("We couldn't find the dossier for PID {}.", pid_ref),
                &format!("Unable to retrieve process details for PID: {}", pid_ref),
            );
        }
    }
    output::message(
        &format!(
            "\nFound {} TCP port/process associations. Case closed.",
            associations.len()
        ),
        &format!(
            "\nFound {} TCP port/process associations.",
            associations.len()
        ),
    );
}

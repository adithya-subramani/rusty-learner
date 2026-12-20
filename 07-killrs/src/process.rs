use sysinfo::{Pid, Process, System};

use crate::sockets;
use crate::config::OutputConfig;

#[derive(Debug)]
pub enum TerminationResult {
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

pub fn safe_terminate(
    id: u32,
    port: u16,
    original_start_time: u64,
    output: &OutputConfig,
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
        Ok(system) => system,
        Err(_) => return TerminationResult::SystemError,
    };

    if let Some(fresh_process) = fresh_system.process(pid) {
        let jit_start_time = fresh_process.start_time();
        if original_start_time == 0 || jit_start_time == 0 || original_start_time != jit_start_time
        {
            TerminationResult::IdentityChanged
        } else if !sockets::is_port_owned_by_pid(port, id, output) {
            TerminationResult::PortOwnershipLost
        } else if fresh_process.kill() {
            TerminationResult::Success
        } else {
            TerminationResult::KillFailed
        }
    } else {
        TerminationResult::ProcessNotFound
    }
}

pub fn print_process_details(pid: Pid, process: &Process, output: &OutputConfig) {
    crate::output::message(
        output,
        crate::output::MessageLevel::Neutral,
        &format!("PID: {}", pid),
        &format!("PID: {}", pid),
    );
    crate::output::message(
        output,
        crate::output::MessageLevel::Neutral,
        &format!("Name: {:?}", process.name()),
        &format!("Name: {:?}", process.name()),
    );
    if output.show_executable {
        crate::output::message(
            output,
            crate::output::MessageLevel::Neutral,
            &format!("Executable: {:?}", process.exe()),
            &format!("Executable: {:?}", process.exe()),
        );
    }
    if output.show_memory {
        let memory_mb = process.memory() as f64 / 1048576.0;
        crate::output::message(
            output,
            crate::output::MessageLevel::Neutral,
            &format!("Memory: {:.2} MiB", memory_mb),
            &format!("Memory: {:.2} MiB", memory_mb),
        );
    }
    if output.show_start_time {
        crate::output::message(
            output,
            crate::output::MessageLevel::Neutral,
            &format!("Start time: {}", process.start_time()),
            &format!("Start time: {}", process.start_time()),
        );
    }
}

fn is_protected_process(id: u32) -> ProtectedProcess {
    if id == std::process::id() {
        ProtectedProcess::ProtectedSelfProcess
    } else if id == 0 || id == 1 {
        ProtectedProcess::ProtectedSysProcess
    } else {
        #[cfg(target_os = "windows")]
        if id == 4 {
            return ProtectedProcess::ProtectedSysProcess;
        }

        ProtectedProcess::Unprotected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protects_current_process() {
        assert!(matches!(
            is_protected_process(std::process::id()),
            ProtectedProcess::ProtectedSelfProcess
        ));
    }

    #[test]
    fn protects_system_pids() {
        assert!(matches!(
            is_protected_process(0),
            ProtectedProcess::ProtectedSysProcess
        ));
        assert!(matches!(
            is_protected_process(1),
            ProtectedProcess::ProtectedSysProcess
        ));
    }

    #[test]
    fn leaves_regular_pids_unprotected() {
        assert!(matches!(
            is_protected_process(12345),
            ProtectedProcess::Unprotected
        ));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn protects_windows_system_process() {
        assert!(matches!(
            is_protected_process(4),
            ProtectedProcess::ProtectedSysProcess
        ));
    }
}

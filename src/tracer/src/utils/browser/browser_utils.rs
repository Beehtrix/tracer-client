use std::process::Command;

/// Opens `url` in the default browser. Returns `false` when no browser could be launched,
/// for example on a headless host where `xdg-open` has no handler installed.
pub fn open_url(url: &str) -> bool {
    launch(&mut browser_command(url))
}

fn launch(command: &mut Command) -> bool {
    match command.spawn() {
        Ok(mut child) => child.wait().is_ok_and(|status| status.success()),
        Err(_) => false,
    }
}

#[cfg(target_os = "macos")]
fn browser_command(url: &str) -> Command {
    let mut command = Command::new("open");
    command.arg(url);
    command
}

#[cfg(target_os = "linux")]
fn browser_command(url: &str) -> Command {
    let mut command = Command::new("xdg-open");
    command.arg(url);
    command
}

#[cfg(target_os = "windows")]
fn browser_command(url: &str) -> Command {
    let mut command = Command::new("cmd");
    command.args(["/C", "start", url]);
    command
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
fn browser_command(_url: &str) -> Command {
    Command::new("false")
}

#[cfg(test)]
mod tests {
    use super::launch;
    use std::process::Command;

    #[test]
    fn launch_reports_failure_when_the_program_is_missing() {
        let mut command = Command::new("tracer-browser-launcher-that-does-not-exist");
        assert!(!launch(&mut command));
    }

    #[cfg(unix)]
    #[test]
    fn launch_reports_success_for_a_zero_exit_status() {
        assert!(launch(&mut Command::new("true")));
    }

    #[cfg(unix)]
    #[test]
    fn launch_reports_failure_for_a_nonzero_exit_status() {
        assert!(!launch(&mut Command::new("false")));
    }
}

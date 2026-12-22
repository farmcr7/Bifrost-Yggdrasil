//! Installs one catalogue app with WinGet. The package ID comes from the local
//! catalogue (never from the UI) and is passed as a single argument, no shell.
use std::sync::atomic::{AtomicBool, Ordering};

static BUSY: AtomicBool = AtomicBool::new(false);

pub fn winget_install(package_id: &str) -> Result<String, String> {
    if !cfg!(windows) {
        return Err("Installing is only available on Windows for now.".into());
    }
    let valid = package_id.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && package_id.chars().all(|c| c.is_ascii_alphanumeric() || "._-+".contains(c));
    if !valid {
        return Err("The catalogue package ID is not valid.".into());
    }
    if BUSY.swap(true, Ordering::SeqCst) {
        return Err("Another installation is still running.".into());
    }
    let mut command = std::process::Command::new("winget");
    command.args(["install", "--id", package_id, "--exact", "--source", "winget",
        "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // no console window
    }
    let result = command.output();
    BUSY.store(false, Ordering::SeqCst);
    let output = result.map_err(|error| format!("Could not start WinGet: {error}"))?;
    match output.status.code() {
        Some(0) => Ok("Installed".into()),
        // WinGet: already installed / no newer version
        Some(-1978335189) | Some(-1978335135) => Ok("Already installed".into()),
        code => {
            let text = String::from_utf8_lossy(&output.stdout);
            let last = text.lines().rev().find(|line| line.trim().len() > 3).unwrap_or("").trim().to_string();
            Err(format!("WinGet failed ({}). {last}", code.unwrap_or(-1)))
        }
    }
}

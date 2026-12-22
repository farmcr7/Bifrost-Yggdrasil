//! Installs one catalogue app with WinGet. The package ID comes from the local
//! catalogue (never from the UI) and is passed as a single argument, no shell.
use std::sync::atomic::{AtomicBool, Ordering};

static BUSY: AtomicBool = AtomicBool::new(false);

pub fn winget_run(action: &str, package_id: &str) -> Result<String, String> {
    if !["install", "upgrade", "uninstall"].contains(&action) {
        return Err("Unknown action.".into());
    }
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
    command.args([action, "--id", package_id, "--exact", "--source", "winget",
        "--accept-source-agreements", "--disable-interactivity"]);
    if action != "uninstall" {
        command.arg("--accept-package-agreements");
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // no console window
    }
    let result = command.output();
    BUSY.store(false, Ordering::SeqCst);
    let output = result.map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => "WinGet was not found. Install “App Installer” from the Microsoft Store, then try again.".to_string(),
        _ => format!("Could not start WinGet: {error}"),
    })?;
    match output.status.code() {
        Some(0) => Ok(match action { "upgrade" => "Updated", "uninstall" => "Removed", _ => "Installed" }.into()),
        // WinGet: already installed / no newer version
        Some(-1978335189) if action == "upgrade" => Ok("Already up to date".into()),
        Some(-1978335189) | Some(-1978335135) if action == "install" => Ok("Already installed".into()),
        code => {
            let text = String::from_utf8_lossy(&output.stdout);
            let last = text.lines().rev().find(|line| line.trim().len() > 3).unwrap_or("").trim().to_string();
            Err(format!("WinGet failed ({}). {last}", code.unwrap_or(-1)))
        }
    }
}

/// WinGet package IDs currently installed, read with a single `winget export`.
pub fn winget_installed() -> Result<Vec<String>, String> {
    if !cfg!(windows) {
        return Ok(Vec::new());
    }
    let file = std::env::temp_dir().join(format!("bifrost-export-{}.json", std::process::id()));
    let mut command = std::process::Command::new("winget");
    command.args(["export", "--source", "winget", "--accept-source-agreements", "--disable-interactivity", "-o"]).arg(&file);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command.output().map_err(|error| format!("Could not start WinGet: {error}"))?;
    let text = std::fs::read_to_string(&file).map_err(|error| format!("WinGet could not list installed apps: {error}"))?;
    let _ = std::fs::remove_file(&file);
    let json: serde_json::Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    Ok(json["Sources"].as_array().into_iter().flatten()
        .flat_map(|source| source["Packages"].as_array().into_iter().flatten())
        .filter_map(|package| package["PackageIdentifier"].as_str().map(str::to_lowercase))
        .collect())
}

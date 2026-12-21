use serde::Serialize;
use std::{env, ffi::OsStr, path::{Path, PathBuf}};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageManagerStatus {
    pub id: String,
    pub name: String,
    pub available: bool,
    pub executable: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageManagerReport {
    pub platform: String,
    pub architecture: String,
    pub managers: Vec<PackageManagerStatus>,
    pub limitations: Vec<String>,
}

#[tauri::command]
pub async fn detect_package_managers() -> Result<PackageManagerReport, String> {
    tauri::async_runtime::spawn_blocking(detect)
        .await
        .map_err(|error| format!("Package manager detection worker failed: {error}"))?
}

fn detect() -> Result<PackageManagerReport, String> {
    let platform = if cfg!(windows) { "windows" } else if cfg!(target_os = "linux") { "linux" } else { "unsupported" };
    let candidates: &[(&str, &str, &str)] = match platform {
        "windows" => &[("winget", "Windows Package Manager", "winget")],
        "linux" => &[
            ("apt", "APT", "apt"),
            ("dnf", "DNF", "dnf"),
            ("pacman", "Pacman", "pacman"),
            ("zypper", "Zypper", "zypper"),
            ("flatpak", "Flatpak", "flatpak"),
            ("snap", "Snap", "snap"),
            ("brew", "Homebrew", "brew"),
        ],
        _ => &[],
    };

    let managers = candidates.iter().map(|(id, name, executable)| {
        let available = find_executable(executable).is_some();
        PackageManagerStatus {
            id: (*id).into(),
            name: (*name).into(),
            available,
            executable: (*executable).into(),
            note: if available {
                "Executable found on PATH. Version and repository configuration have not been checked.".into()
            } else {
                "Executable was not found on PATH.".into()
            },
        }
    }).collect();

    Ok(PackageManagerReport {
        platform: platform.into(),
        architecture: env::consts::ARCH.into(),
        managers,
        limitations: vec![
            "Detection checks executable presence only; it does not run package managers or inspect repositories.".into(),
            "A manager may be installed but unavailable when its executable is not on PATH.".into(),
            "Availability does not guarantee permissions, network access, package availability, or installation success.".into(),
            "No package manager is invoked and no system state is modified.".into(),
        ],
    })
}

fn find_executable(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    find_in_paths(&path, name)
}

fn find_in_paths(path: &OsStr, name: &str) -> Option<PathBuf> {
    for directory in env::split_paths(path) {
        #[cfg(windows)]
        let candidates = {
            let extensions = env::var_os("PATHEXT")
                .map(|value| parse_path_extensions(&value))
                .filter(|extensions| !extensions.is_empty())
                .unwrap_or_else(|| vec![".EXE".into(), ".CMD".into(), ".BAT".into()]);
            let mut values = vec![directory.join(name)];
            values.extend(extensions.iter().map(|extension| {
                let suffix = extension.to_string_lossy();
                directory.join(format!("{name}{suffix}"))
            }));
            values
        };
        #[cfg(not(windows))]
        let candidates = vec![directory.join(name)];

        for candidate in candidates {
            if is_executable_file(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(windows)]
fn parse_path_extensions(value: &OsStr) -> Vec<String> {
    value
        .to_string_lossy()
        .split(';')
        .map(str::trim)
        .filter(|extension| !extension.is_empty())
        .map(|extension| {
            if extension.starts_with('.') {
                extension.to_ascii_lowercase()
            } else {
                format!(".{}", extension.to_ascii_lowercase())
            }
        })
        .collect()
}

#[cfg(windows)]
fn is_executable_file(path: &Path) -> bool {
    path.is_file()
}

#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata().map(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0).unwrap_or(false)
}

#[cfg(not(any(windows, unix)))]
fn is_executable_file(path: &Path) -> bool {
    path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executable_lookup_finds_a_file_in_a_path_directory() {
        let root = env::temp_dir().join(format!("bifrost-manager-detection-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        #[cfg(windows)]
        let executable = root.join("bifrost-test-manager.exe");
        #[cfg(not(windows))]
        let executable = root.join("bifrost-test-manager");
        std::fs::write(&executable, b"test").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut permissions = std::fs::metadata(&executable).unwrap().permissions();
            permissions.set_mode(0o755);
            std::fs::set_permissions(&executable, permissions).unwrap();
        }
        let paths = env::join_paths([root.clone()]).unwrap();
        let found = find_in_paths(&paths, "bifrost-test-manager").is_some();
        let _ = std::fs::remove_dir_all(root);
        assert!(found);
    }

    #[cfg(windows)]
    #[test]
    fn pathext_is_parsed_as_semicolon_separated_extensions() {
        let extensions = parse_path_extensions(OsStr::new(".COM;.EXE; .CMD;;BAT"));
        assert_eq!(extensions, vec![".com", ".exe", ".cmd", ".bat"]);
    }

    #[test]
    fn report_does_not_claim_version_or_repository_verification() {
        let report = detect().unwrap();
        assert!(report.limitations.iter().any(|note| note.contains("does not run package managers")));
        assert!(report.managers.iter().all(|manager| !manager.note.contains("version detected")));
    }

    #[test]
    fn manager_candidates_are_limited_to_catalogue_allowlist() {
        let report = detect().unwrap();
        let allowed = ["winget", "apt", "dnf", "pacman", "zypper", "flatpak", "snap", "brew"];
        assert!(report.managers.iter().all(|manager| allowed.contains(&manager.id.as_str())));
    }
}

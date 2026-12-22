use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageInfo {
    pub name: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub operating_system: String,
    pub os_version: String,
    pub architecture: String,
    pub computer_name: String,
    pub cpu_name: String,
    pub logical_processors: usize,
    pub total_memory_bytes: u64,
    pub gpus: Vec<String>,
    pub storage: Vec<StorageInfo>,
    pub installed_applications_count: Option<usize>,
    pub discovery_notes: Vec<String>,
}

#[tauri::command]
pub async fn discover_system() -> Result<SystemInfo, String> {
    tauri::async_runtime::spawn_blocking(platform::discover)
        .await
        .map_err(|error| format!("System discovery worker failed: {error}"))?
}

#[cfg(windows)]
mod platform {
    use super::*;
    use serde_json::Value;

    pub fn discover() -> Result<SystemInfo, String> {
        // Fixed, read-only inventory queries. No user-provided text is executed.
        let script = r#"
$ErrorActionPreference = 'Stop'
$os = Get-CimInstance Win32_OperatingSystem
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$gpus = @(Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name } | Where-Object { $_ })
$drives = @(Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3' | ForEach-Object {
  [pscustomobject]@{ name = $_.DeviceID; totalBytes = [UInt64]$_.Size; freeBytes = [UInt64]$_.FreeSpace }
})
$uninstallPaths = @(
 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*',
 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
$apps = @(Get-ItemProperty $uninstallPaths -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName })
$result = [pscustomobject]@{
  operatingSystem = $os.Caption
  osVersion = $os.Version
  computerName = $env:COMPUTERNAME
  cpuName = $cpu.Name
  logicalProcessors = [Int32]$cpu.NumberOfLogicalProcessors
  totalMemoryBytes = [UInt64]$os.TotalVisibleMemorySize * 1024
  gpus = @($gpus)
  storage = @($drives)
  installedApplicationsCount = [Int32]$apps.Count
}
$result | ConvertTo-Json -Depth 5 -Compress
"#;
        let output = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
            .output()
            .map_err(|error| format!("Could not start the Windows system inventory query: {error}"))?;
        if !output.status.success() {
            return Err(format!(
                "Windows system inventory query failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        let value: Value = serde_json::from_slice(&output.stdout)
            .map_err(|error| format!("Could not parse Windows inventory response: {error}"))?;
        let storage = value["storage"].as_array().into_iter().flatten().map(|drive| StorageInfo {
            name: drive["name"].as_str().unwrap_or("Unknown").to_string(),
            total_bytes: drive["totalBytes"].as_u64().unwrap_or(0),
            free_bytes: drive["freeBytes"].as_u64().unwrap_or(0),
        }).collect();
        let gpus = value["gpus"].as_array().into_iter().flatten()
            .filter_map(Value::as_str).map(str::to_string).collect();
        Ok(SystemInfo {
            operating_system: value["operatingSystem"].as_str().unwrap_or("Windows").to_string(),
            os_version: value["osVersion"].as_str().unwrap_or("Unknown").to_string(),
            architecture: std::env::consts::ARCH.to_string(),
            computer_name: value["computerName"].as_str().unwrap_or("Unknown").to_string(),
            cpu_name: value["cpuName"].as_str().unwrap_or("Unknown").trim().to_string(),
            logical_processors: value["logicalProcessors"].as_u64().unwrap_or(0) as usize,
            total_memory_bytes: value["totalMemoryBytes"].as_u64().unwrap_or(0),
            gpus,
            storage,
            installed_applications_count: value["installedApplicationsCount"].as_u64().map(|n| n as usize),
            discovery_notes: vec![
                "Installed application count is based on Windows uninstall registry entries; portable apps may not be included.".into(),
                "System discovery is read-only and does not install, update, or modify software.".into(),
            ],
        })
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use std::{fs, path::Path, thread};

    pub fn discover() -> Result<SystemInfo, String> {
        let os_release = fs::read_to_string("/etc/os-release").unwrap_or_default();
        let values = parse_os_release(&os_release);
        let operating_system = values.get("NAME").cloned().unwrap_or_else(|| "Linux".into());
        let os_version = values.get("VERSION").cloned()
            .or_else(|| values.get("VERSION_ID").cloned()).unwrap_or_else(|| "Unknown".into());
        let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        let cpu_name = cpuinfo.lines().find_map(|line| line.strip_prefix("model name\t: ")
            .or_else(|| line.strip_prefix("Hardware\t: "))).unwrap_or("Unknown").trim().to_string();
        let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let total_memory_bytes = parse_mem_total(&meminfo).unwrap_or(0);
        let logical_processors = thread::available_parallelism().map(|count| count.get()).unwrap_or(0);
        let computer_name = fs::read_to_string("/etc/hostname").unwrap_or_else(|_| "Unknown".into()).trim().to_string();
        let storage = read_storage();
        let gpus = read_gpus();
        Ok(SystemInfo {
            operating_system,
            os_version,
            architecture: std::env::consts::ARCH.to_string(),
            computer_name,
            cpu_name,
            logical_processors,
            total_memory_bytes,
            gpus,
            storage,
            installed_applications_count: None,
            discovery_notes: vec![
                "Installed application inventory is not yet implemented for Linux.".into(),
                "GPU names are best-effort and depend on available system device information.".into(),
                "System discovery is read-only and does not install, update, or modify software.".into(),
            ],
        })
    }

    fn read_storage() -> Vec<StorageInfo> {
        let Ok(output) = Command::new("df").args(["-B1", "--output=source,size,avail", "-x", "tmpfs", "-x", "devtmpfs"]).output() else {
            return Vec::new();
        };
        String::from_utf8_lossy(&output.stdout).lines().skip(1).filter_map(|line| {
            let fields = line.split_whitespace().collect::<Vec<_>>();
            if fields.len() < 3 || !fields[1].bytes().all(|b| b.is_ascii_digit()) || !fields[2].bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            Some(StorageInfo {
                name: fields[0].to_string(),
                total_bytes: fields[1].parse().ok()?,
                free_bytes: fields[2].parse().ok()?,
            })
        }).collect()
    }

    fn read_gpus() -> Vec<String> {
        let path = Path::new("/sys/class/drm");
        let Ok(entries) = fs::read_dir(path) else { return Vec::new() };
        let mut names = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.starts_with("card") || !name[4..].bytes().all(|b| b.is_ascii_digit()) { continue; }
            let device = entry.path().join("device");
            let vendor = fs::read_to_string(device.join("vendor")).unwrap_or_default();
            let product = fs::read_to_string(device.join("device")).unwrap_or_default();
            let label = match vendor.trim() {
                "0x10de" => "NVIDIA",
                "0x1002" => "AMD",
                "0x8086" => "Intel",
                _ => "GPU",
            };
            let id = product.trim().trim_start_matches("0x");
            let description = if id.is_empty() { label.to_string() } else { format!("{label} device {id}") };
            if !names.contains(&description) { names.push(description); }
        }
        names
    }

    fn parse_os_release(text: &str) -> std::collections::BTreeMap<String, String> {
        text.lines().filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            let value = value.trim().trim_matches('"').trim_matches('\'').to_string();
            Some((key.to_string(), value))
        }).collect()
    }

    fn parse_mem_total(text: &str) -> Option<u64> {
        let line = text.lines().find(|line| line.starts_with("MemTotal:"))?;
        let kib = line.split_whitespace().nth(1)?.parse::<u64>().ok()?;
        Some(kib.saturating_mul(1024))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn parses_os_release_fields() {
            let values = parse_os_release("NAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\n");
            assert_eq!(values.get("NAME").map(String::as_str), Some("Ubuntu"));
            assert_eq!(values.get("VERSION_ID").map(String::as_str), Some("24.04"));
        }

        #[test]
        fn parses_memory_in_kibibytes() {
            assert_eq!(parse_mem_total("MemTotal:       16384000 kB\n"), Some(16_777_216_000));
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod platform {
    use super::*;
    pub fn discover() -> Result<SystemInfo, String> {
        Err("System discovery is currently supported on Windows and Linux only.".into())
    }
}

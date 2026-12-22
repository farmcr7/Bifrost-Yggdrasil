use serde::Serialize;
use std::{io::Read, process::Command};

const MAX_INVENTORY_BYTES: usize = 2 * 1024 * 1024;
const MAX_INVENTORY_ITEMS: usize = 5_000;
const MAX_FIELD_LENGTH: usize = 512;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledSoftware {
    pub name: String,
    pub version: Option<String>,
    pub publisher: Option<String>,
    pub source: String,
    pub package_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledSoftwareInventory {
    pub items: Vec<InstalledSoftware>,
    pub source: String,
    pub complete: bool,
    pub notes: Vec<String>,
}

#[tauri::command]
pub async fn list_installed_software() -> Result<InstalledSoftwareInventory, String> {
    tauri::async_runtime::spawn_blocking(platform::discover)
        .await
        .map_err(|error| format!("Installed software worker failed: {error}"))?
}

fn clean_field(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > MAX_FIELD_LENGTH
        || value.chars().any(|ch| ch.is_control())
    {
        return None;
    }
    Some(value.to_string())
}

#[cfg(windows)]
mod platform {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct RegistryEntry {
        name: String,
        version: Option<String>,
        publisher: Option<String>,
        package_id: Option<String>,
    }

    pub fn discover() -> Result<InstalledSoftwareInventory, String> {
        // Read-only uninstall registry inventory. This does not invoke installers
        // or query Win32_Product, which can trigger MSI consistency checks.
        let script = r#"
$ErrorActionPreference = 'Stop'
$paths = @(
 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*',
 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
$seen = @{}
$items = @(Get-ItemProperty $paths -ErrorAction SilentlyContinue | Where-Object {
  $_.DisplayName -and -not $_.SystemComponent -and $_.ReleaseType -notin @('Update','Hotfix','Security Update')
} | ForEach-Object {
  $key = $_.PSChildName
  $identity = if ($key -match '^\{[0-9A-Fa-f-]{36}\}$') { $key } else { $null }
  [pscustomobject]@{
    name = [string]$_.DisplayName
    version = if ($_.DisplayVersion) { [string]$_.DisplayVersion } else { $null }
    publisher = if ($_.Publisher) { [string]$_.Publisher } else { $null }
    packageId = $identity
  }
} | Sort-Object name -Unique | Select-Object -First 5000)
[pscustomobject]@{ items = @($items); complete = ($items.Count -lt 5000) } | ConvertTo-Json -Depth 4 -Compress
"#;
        let output = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
            .output()
            .map_err(|error| format!("Could not start Windows installed-software inventory: {error}"))?;
        if !output.status.success() {
            return Err(format!("Windows installed-software inventory failed: {}", String::from_utf8_lossy(&output.stderr).trim()));
        }
        if output.stdout.len() > MAX_INVENTORY_BYTES {
            return Err("Windows installed-software inventory exceeded the response size limit.".into());
        }
        let parsed: serde_json::Value = serde_json::from_slice(&output.stdout)
            .map_err(|error| format!("Could not parse Windows software inventory: {error}"))?;
        let entries: Vec<RegistryEntry> = serde_json::from_value(parsed["items"].clone())
            .map_err(|error| format!("Invalid Windows software inventory response: {error}"))?;
        let items = entries.into_iter().filter_map(|entry| {
            Some(InstalledSoftware {
                name: clean_field(&entry.name)?,
                version: entry.version.as_deref().and_then(clean_field),
                publisher: entry.publisher.as_deref().and_then(clean_field),
                source: "windows-uninstall-registry".into(),
                package_id: entry.package_id.as_deref().and_then(clean_field),
            })
        }).take(MAX_INVENTORY_ITEMS).collect();
        Ok(InstalledSoftwareInventory {
            items,
            source: "Windows uninstall registry (HKLM/HKCU, 64-bit and 32-bit views)".into(),
            complete: parsed["complete"].as_bool().unwrap_or(false),
            notes: vec![
                "Portable applications and apps without uninstall registry entries may be absent.".into(),
                "Registry entries are descriptive inventory, not proof that an application still runs or is safe.".into(),
                "No installer, package manager, or Windows Installer repair operation is invoked.".into(),
            ],
        })
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::*;

    fn query(command: &str, args: &[&str], source: &str, format: &str) -> Option<InstalledSoftwareInventory> {
        let output = Command::new(command).args(args).output().ok()?;
        if !output.status.success() || output.stdout.len() > MAX_INVENTORY_BYTES {
            return None;
        }
        let text = String::from_utf8(output.stdout).ok()?;
        let mut items = Vec::new();
        for line in text.lines().take(MAX_INVENTORY_ITEMS + 1) {
            let fields: Vec<&str> = line.split('\t').collect();
            let (name, version, publisher) = match format {
                "dpkg" if fields.len() >= 2 => (fields[0], Some(fields[1]), None),
                "rpm" if fields.len() >= 2 => (fields[0], Some(fields[1]), fields.get(2).copied()),
                "pacman" if fields.len() >= 2 => (fields[0], Some(fields[1]), None),
                _ => continue,
            };
            let Some(name) = clean_field(name) else { continue };
            items.push(InstalledSoftware {
                name: name.clone(),
                version: version.and_then(clean_field),
                publisher: publisher.and_then(clean_field),
                source: source.into(),
                package_id: Some(name),
            });
        }
        let complete = items.len() <= MAX_INVENTORY_ITEMS;
        items.truncate(MAX_INVENTORY_ITEMS);
        Some(InstalledSoftwareInventory {
            items,
            source: source.into(),
            complete,
            notes: vec![
                "Inventory reflects the selected package database only; portable and manually installed software may be absent.".into(),
                "Package presence does not guarantee that the application is launchable, current, or safe.".into(),
                "The query is read-only and does not refresh repositories or change installed packages.".into(),
            ],
        })
    }

    pub fn discover() -> Result<InstalledSoftwareInventory, String> {
        if let Some(result) = query("dpkg-query", &["-W", "-f=${binary:Package}\t${Version}\n"], "dpkg database", "dpkg") {
            return Ok(result);
        }
        if let Some(result) = query("rpm", &["-qa", "--qf", "%{NAME}\t%{VERSION}-%{RELEASE}\t%{VENDOR}\n"], "RPM database", "rpm") {
            return Ok(result);
        }
        if let Some(result) = query("pacman", &["-Q"], "Pacman local database", "pacman") {
            return Ok(result);
        }
        Err("No supported Linux package database query was available (dpkg, RPM, or Pacman).".into())
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod platform {
    use super::*;
    pub fn discover() -> Result<InstalledSoftwareInventory, String> {
        Err("Installed software inventory is currently supported on Windows and Linux only.".into())
    }
}

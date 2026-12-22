use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_STATE_BYTES: u64 = 1024 * 1024;
const MAX_SELECTED_PACKAGES: usize = 1_000;
const MAX_BACKUPS: usize = 20;
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceBackupSummary {
    pub id: String,
    pub created_at_unix_ms: u64,
    pub selected_package_count: usize,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkspaceBackup {
    schema_version: u32,
    id: String,
    created_at_unix_ms: u64,
    selected_package_ids: Vec<String>,
}

fn now_unix_ms() -> Result<u64, String> {
    let duration = SystemTime::now().duration_since(UNIX_EPOCH)
        .map_err(|error| format!("System clock is before Unix epoch: {error}"))?;
    u64::try_from(duration.as_millis()).map_err(|_| "System timestamp is out of range".into())
}

fn valid_package_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id.split('.').all(|part| {
            !part.is_empty()
                && part.bytes().all(|byte| {
                    byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
                })
        })
}

fn validate_selection(ids: &[String]) -> Result<(), String> {
    if ids.len() > MAX_SELECTED_PACKAGES {
        return Err(format!("A setup can contain at most {MAX_SELECTED_PACKAGES} software selections"));
    }
    let mut unique = std::collections::BTreeSet::new();
    for id in ids {
        if !valid_package_id(id) {
            return Err(format!("Invalid software catalogue identifier: {id}"));
        }
        if !unique.insert(id) {
            return Err(format!("Duplicate software catalogue identifier: {id}"));
        }
    }
    Ok(())
}

fn read_bounded(path: &Path) -> Result<Vec<u8>, String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if !metadata.file_type().is_file() || metadata.file_type().is_symlink() {
        return Err(format!("{} is not a regular file", path.display()));
    }
    if metadata.len() > MAX_STATE_BYTES {
        return Err(format!("{} exceeds the 1 MiB safety limit", path.display()));
    }
    let mut file = fs::File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(MAX_STATE_BYTES + 1).read_to_end(&mut bytes)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if bytes.len() as u64 > MAX_STATE_BYTES {
        return Err(format!("{} exceeds the 1 MiB safety limit", path.display()));
    }
    Ok(bytes)
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if bytes.len() as u64 > MAX_STATE_BYTES {
        return Err("Workspace state exceeds the 1 MiB safety limit".into());
    }
    let parent = path.parent().ok_or_else(|| "Workspace state path has no parent".to_string())?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let name = path.file_name().and_then(|value| value.to_str())
        .ok_or_else(|| "Workspace state path has no valid file name".to_string())?;
    let mut temporary = None;
    for _ in 0..16 {
        let sequence = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(".{name}.{}.{}.tmp", std::process::id(), sequence));
        match OpenOptions::new().write(true).create_new(true).open(&candidate) {
            Ok(file) => { temporary = Some((candidate, file)); break; }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("{}: {error}", candidate.display())),
        }
    }
    let (temporary_path, mut file) = temporary
        .ok_or_else(|| "Could not allocate a unique workspace-state temp file".to_string())?;
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = result {
        let _ = fs::remove_file(&temporary_path);
        return Err(format!("{}: {error}", temporary_path.display()));
    }
    if let Err(error) = fs::rename(&temporary_path, path) {
        let _ = fs::remove_file(&temporary_path);
        return Err(format!("Could not atomically replace {}: {error}", path.display()));
    }
    Ok(())
}

pub fn load_selected_packages(path: &Path) -> Result<Vec<String>, String> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", path.display())),
        Ok(metadata) if !metadata.file_type().is_file() || metadata.file_type().is_symlink() =>
            return Err(format!("{} is not a regular workspace-state file", path.display())),
        Ok(_) => {}
    }
    let bytes = read_bounded(path)?;
    let ids: Vec<String> = serde_json::from_slice(&bytes)
        .map_err(|error| format!("Invalid saved setup state: {error}"))?;
    validate_selection(&ids)?;
    Ok(ids)
}

pub fn save_selected_packages(path: &Path, ids: &[String]) -> Result<(), String> {
    validate_selection(ids)?;
    let bytes = serde_json::to_vec(ids).map_err(|error| error.to_string())?;
    atomic_write(path, &bytes)
}

fn backup_directory(app_data: &Path) -> PathBuf {
    app_data.join("workspace-backups")
}

fn valid_backup_id(id: &str) -> bool {
    id.starts_with("backup-")
        && id.len() <= 96
        && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

pub fn create_backup(app_data: &Path, selected_ids: &[String]) -> Result<WorkspaceBackupSummary, String> {
    validate_selection(selected_ids)?;
    let directory = backup_directory(app_data);
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let timestamp = now_unix_ms()?;
    let sequence = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let id = format!("backup-{timestamp}-{}-{sequence}", std::process::id());
    let backup = WorkspaceBackup {
        schema_version: 1,
        id: id.clone(),
        created_at_unix_ms: timestamp,
        selected_package_ids: selected_ids.to_vec(),
    };
    let bytes = serde_json::to_vec_pretty(&backup).map_err(|error| error.to_string())?;
    atomic_write(&directory.join(format!("{id}.json")), &bytes)?;
    let mut backups = list_backups(app_data)?;
    backups.sort_by(|left, right| right.created_at_unix_ms.cmp(&left.created_at_unix_ms));
    for old in backups.into_iter().skip(MAX_BACKUPS) {
        let path = directory.join(format!("{}.json", old.id));
        if fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_file() && !metadata.file_type().is_symlink()) {
            fs::remove_file(path).map_err(|error| error.to_string())?;
        }
    }
    Ok(WorkspaceBackupSummary { id, created_at_unix_ms: timestamp, selected_package_count: selected_ids.len() })
}

pub fn list_backups(app_data: &Path) -> Result<Vec<WorkspaceBackupSummary>, String> {
    let directory = backup_directory(app_data);
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.to_string()),
    };
    let mut backups = Vec::new();
    for entry in entries.flatten().take(256) {
        let path = entry.path();
        let Some(file_name) = path.file_name().and_then(|value| value.to_str()) else { continue };
        let Some(id) = file_name.strip_suffix(".json") else { continue };
        if !valid_backup_id(id) { continue; }
        let Ok(bytes) = read_bounded(&path) else { continue };
        let Ok(backup) = serde_json::from_slice::<WorkspaceBackup>(&bytes) else { continue };
        if backup.schema_version != 1 || backup.id != id || validate_selection(&backup.selected_package_ids).is_err() { continue; }
        backups.push(WorkspaceBackupSummary {
            id: backup.id,
            created_at_unix_ms: backup.created_at_unix_ms,
            selected_package_count: backup.selected_package_ids.len(),
        });
    }
    backups.sort_by(|left, right| right.created_at_unix_ms.cmp(&left.created_at_unix_ms));
    backups.truncate(MAX_BACKUPS);
    Ok(backups)
}

pub fn restore_backup(app_data: &Path, id: &str) -> Result<Vec<String>, String> {
    if !valid_backup_id(id) {
        return Err("Invalid backup identifier".into());
    }
    let path = backup_directory(app_data).join(format!("{id}.json"));
    let bytes = read_bounded(&path)?;
    let backup: WorkspaceBackup = serde_json::from_slice(&bytes)
        .map_err(|error| format!("Backup file is invalid: {error}"))?;
    if backup.schema_version != 1 || backup.id != id {
        return Err("Backup identity or schema version does not match".into());
    }
    validate_selection(&backup.selected_package_ids)?;
    Ok(backup.selected_package_ids)
}


#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UserPreferences {
    pub schema_version: u32,
    pub theme: String,
    pub reduce_motion: bool,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self { schema_version: 1, theme: "dark".into(), reduce_motion: false }
    }
}

fn validate_preferences(value: &UserPreferences) -> Result<(), String> {
    if value.schema_version != 1 {
        return Err("Unsupported preferences schema version".into());
    }
    if value.theme != "dark" && value.theme != "light" {
        return Err("Theme must be either dark or light".into());
    }
    Ok(())
}

pub fn load_preferences(path: &Path) -> Result<UserPreferences, String> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(UserPreferences::default()),
        Err(error) => return Err(format!("{}: {error}", path.display())),
        Ok(metadata) if !metadata.file_type().is_file() || metadata.file_type().is_symlink() =>
            return Err(format!("{} is not a regular preferences file", path.display())),
        Ok(_) => {}
    }
    let bytes = read_bounded(path)?;
    let value: UserPreferences = serde_json::from_slice(&bytes)
        .map_err(|error| format!("Invalid preferences file: {error}"))?;
    validate_preferences(&value)?;
    Ok(value)
}

pub fn save_preferences(path: &Path, value: &UserPreferences) -> Result<(), String> {
    validate_preferences(value)?;
    let bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    atomic_write(path, &bytes)
}


#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(label: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "bifrost-workspace-{label}-{}-{}",
            std::process::id(),
            NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn saves_and_loads_selected_software_ids() {
        let directory = temp_dir("selection");
        let path = directory.join("workspace-state.json");
        let ids = vec!["developer.git.git".to_string(), "gaming.steam".to_string()];
        save_selected_packages(&path, &ids).unwrap();
        assert_eq!(load_selected_packages(&path).unwrap(), ids);
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn rejects_duplicate_and_invalid_selection_ids() {
        let directory = temp_dir("invalid-selection");
        let path = directory.join("workspace-state.json");
        let duplicate = vec!["developer.git.git".to_string(), "developer.git.git".to_string()];
        assert!(save_selected_packages(&path, &duplicate).is_err());
        assert!(save_selected_packages(&path, &vec!["../outside".to_string()]).is_err());
        assert!(!path.exists());
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn creates_lists_and_restores_a_local_selection_backup() {
        let directory = temp_dir("backup-roundtrip");
        let ids = vec!["developer.git.git".to_string(), "gaming.steam".to_string()];
        let created = create_backup(&directory, &ids).unwrap();
        let listed = list_backups(&directory).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, created.id);
        assert_eq!(listed[0].selected_package_count, 2);
        assert_eq!(restore_backup(&directory, &created.id).unwrap(), ids);
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn refuses_backup_path_traversal_and_unknown_schema() {
        let directory = temp_dir("backup-invalid");
        assert!(restore_backup(&directory, "../outside").is_err());
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn preferences_default_and_round_trip_are_stable() {
        let directory = temp_dir("preferences");
        let path = directory.join("preferences.json");
        assert_eq!(load_preferences(&path).unwrap().theme, "dark");
        let value = UserPreferences { schema_version: 1, theme: "light".into(), reduce_motion: true };
        save_preferences(&path, &value).unwrap();
        let loaded = load_preferences(&path).unwrap();
        assert_eq!(loaded.theme, "light");
        assert!(loaded.reduce_motion);
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn preferences_reject_unknown_schema_and_invalid_theme() {
        let directory = temp_dir("preferences-invalid");
        let path = directory.join("preferences.json");
        let invalid = UserPreferences { schema_version: 1, theme: "system".into(), reduce_motion: false };
        assert!(save_preferences(&path, &invalid).is_err());
        assert!(!path.exists());
        fs::write(&path, br#"{"schemaVersion":2,"theme":"dark","reduceMotion":false}"#).unwrap();
        assert!(load_preferences(&path).is_err());
        let _ = fs::remove_dir_all(directory);
    }

}

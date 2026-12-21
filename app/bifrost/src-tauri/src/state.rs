use std::{
    collections::BTreeSet,
    fs::{self, OpenOptions},
    io::{ErrorKind, Read, Write},
    path::Path,
    sync::{atomic::{AtomicU64, Ordering}, Mutex},
};

const MAX_STATE_FILE_BYTES: u64 = 1024 * 1024;
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);
static STATE_WRITE_LOCK: Mutex<()> = Mutex::new(());

/// IDs of disabled plugins. New plugins are enabled by default.
pub type Disabled = BTreeSet<String>;

pub fn load(path: &Path) -> Result<Disabled, String> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Disabled::new()),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let mut text = String::new();
    file.take(MAX_STATE_FILE_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if text.len() as u64 > MAX_STATE_FILE_BYTES {
        return Err(format!("{}: plugin state file exceeds the 1 MiB safety limit", path.display()));
    }
    let disabled: Disabled = serde_json::from_str(&text)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if disabled.iter().any(|id| !valid_plugin_id(id)) {
        return Err(format!("{}: plugin state contains an invalid plugin ID", path.display()));
    }
    Ok(disabled)
}

fn valid_plugin_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id.split('.').all(|part| {
            !part.is_empty()
                && part.bytes().all(|byte| {
                    byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
                })
        })
}

/// A damaged state file is reported and left untouched.
pub fn set_enabled(path: &Path, id: &str, enabled: bool) -> Result<(), String> {
    let _guard = STATE_WRITE_LOCK.lock()
        .map_err(|_| "Plugin state write lock is poisoned".to_string())?;
    if !valid_plugin_id(id) {
        return Err("Plugin ID must be a dot-separated lowercase ASCII identifier".into());
    }
    let mut disabled = load(path)?;
    if enabled {
        disabled.remove(id);
    } else {
        disabled.insert(id.into());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_vec(&disabled).map_err(|e| e.to_string())?;
    let file_name = path.file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "Plugin state path has no valid file name".to_string())?;
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let mut temporary = None;
    for _ in 0..16 {
        let sequence = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(
            ".{file_name}.{}.{}.tmp",
            std::process::id(),
            sequence
        ));
        match OpenOptions::new().write(true).create_new(true).open(&candidate) {
            Ok(file) => {
                temporary = Some((candidate, file));
                break;
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("{}: {error}", candidate.display())),
        }
    }
    let (temporary_path, mut temporary_file) = temporary
        .ok_or_else(|| "Could not allocate a unique plugin state temp file".to_string())?;
    let write_result = temporary_file.write_all(&text)
        .and_then(|()| temporary_file.sync_all());
    drop(temporary_file);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary_path);
        return Err(format!("{}: {error}", temporary_path.display()));
    }
    if let Err(error) = fs::rename(&temporary_path, path) {
        let _ = fs::remove_file(&temporary_path);
        return Err(format!("Could not atomically replace {}: {error}", path.display()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("bifrost-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("plugin-state.json")
    }

    #[test]
    fn persists_disable_and_enable() {
        let path = temp("toggle");
        assert!(load(&path).unwrap().is_empty());
        set_enabled(&path, "example", false).unwrap();
        assert!(load(&path).unwrap().contains("example"));
        set_enabled(&path, "example", true).unwrap();
        assert!(load(&path).unwrap().is_empty());
    }

    #[test]
    fn repeated_state_updates_replace_existing_file_without_temp_leftovers() {
        let path = temp("replace");
        set_enabled(&path, "first", false).unwrap();
        set_enabled(&path, "second", false).unwrap();
        let disabled = load(&path).unwrap();
        assert!(disabled.contains("first"));
        assert!(disabled.contains("second"));
        let leftovers = fs::read_dir(path.parent().unwrap()).unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
            .count();
        assert_eq!(leftovers, 0);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn rejects_invalid_plugin_ids_without_writing_state() {
        let path = temp("invalid-id");
        assert!(set_enabled(&path, "../outside", false).is_err());
        assert!(set_enabled(&path, "UpperCase", false).is_err());
        assert!(!path.exists());
    }

    #[test]
    fn concurrent_state_updates_do_not_lose_plugin_ids() {
        let path = temp("concurrent");
        let workers = (0..12).map(|index| {
            let path = path.clone();
            std::thread::spawn(move || {
                set_enabled(&path, &format!("plugin-{index}"), false).unwrap();
            })
        }).collect::<Vec<_>>();
        for worker in workers {
            worker.join().unwrap();
        }
        let disabled = load(&path).unwrap();
        assert_eq!(disabled.len(), 12);
        for index in 0..12 {
            assert!(disabled.contains(&format!("plugin-{index}")));
        }
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn rejects_invalid_ids_in_existing_state_file_without_rewriting_it() {
        let path = temp("invalid-existing");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"["../escape"]"#).unwrap();
        assert!(load(&path).unwrap_err().contains("invalid plugin ID"));
        assert!(set_enabled(&path, "valid.plugin", false).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), r#"["../escape"]"#);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn rejects_oversized_plugin_state_files() {
        let path = temp("oversized-state");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, vec![b' '; (MAX_STATE_FILE_BYTES + 1) as usize]).unwrap();
        assert!(load(&path).unwrap_err().contains("1 MiB safety limit"));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn keeps_damaged_file() {
        let path = temp("damaged");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{").unwrap();
        assert!(set_enabled(&path, "example", false).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{");
    }
}

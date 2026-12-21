use std::{collections::BTreeSet, fs, io::ErrorKind, path::Path};

/// IDs of disabled plugins. New plugins are enabled by default.
pub type Disabled = BTreeSet<String>;

pub fn load(path: &Path) -> Result<Disabled, String> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Disabled::new()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// A damaged state file is reported and left untouched.
pub fn set_enabled(path: &Path, id: &str, enabled: bool) -> Result<(), String> {
    let mut disabled = load(path)?;
    if enabled {
        disabled.remove(id);
    } else {
        disabled.insert(id.into());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string(&disabled).map_err(|e| e.to_string())?;
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, text).map_err(|e| e.to_string())?;
    fs::rename(&temporary, path).map_err(|e| e.to_string())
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
    fn keeps_damaged_file() {
        let path = temp("damaged");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{").unwrap();
        assert!(set_enabled(&path, "example", false).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{");
    }
}

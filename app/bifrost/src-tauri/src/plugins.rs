use crate::{
    catalogue::{self, CatalogueEntry},
    state::Disabled,
};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PluginManifest {
    schema_version: u32,
    id: String,
    name: String,
    version: String,
    description: String,
    bifrost_version: String,
    catalogue_files: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginSummary {
    id: String,
    name: String,
    version: String,
    description: String,
    status: String,
    enabled: bool,
    catalogue_file_count: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginList {
    plugins: Vec<PluginSummary>,
    catalogue: Vec<CatalogueEntry>,
    errors: Vec<String>,
}

fn summarize_manifest(
    text: &str,
    app_version: &str,
) -> Result<(PluginSummary, Vec<String>), String> {
    let manifest: PluginManifest = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if manifest.schema_version != 1 {
        return Err(format!(
            "Unsupported manifest schema: {}",
            manifest.schema_version
        ));
    }
    if manifest.id.trim().is_empty() || manifest.name.trim().is_empty() {
        return Err("Plugin ID and name must be provided".into());
    }
    semver::Version::parse(&manifest.version).map_err(|e| e.to_string())?;
    let requirement =
        semver::VersionReq::parse(&manifest.bifrost_version).map_err(|e| e.to_string())?;
    let current = semver::Version::parse(app_version).map_err(|e| e.to_string())?;
    let status = if requirement.matches(&current) {
        "compatible"
    } else {
        "incompatible"
    };
    let summary = PluginSummary {
        id: manifest.id,
        name: manifest.name,
        version: manifest.version,
        description: manifest.description,
        status: status.into(),
        enabled: true,
        catalogue_file_count: manifest.catalogue_files.len(),
    };
    Ok((summary, manifest.catalogue_files))
}

pub fn discover_plugins(
    directory: &Path,
    app_version: &str,
    disabled: &Disabled,
) -> Result<PluginList, String> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(PluginList {
                plugins: vec![],
                catalogue: vec![],
                errors: vec![],
            });
        }
        Err(e) => return Err(e.to_string()),
    };
    let mut list = PluginList {
        plugins: vec![],
        catalogue: vec![],
        errors: vec![],
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                list.errors.push(e.to_string());
                continue;
            }
        };
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => {}
            Ok(_) => continue,
            Err(e) => {
                list.errors.push(e.to_string());
                continue;
            }
        }
        let path = entry.path().join("plugin.json");
        let result = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| summarize_manifest(&text, app_version));
        match result {
            Ok((mut plugin, files)) => {
                plugin.enabled = !disabled.contains(&plugin.id);
                if plugin.enabled && plugin.status == "compatible" {
                    match catalogue::read_plugin_catalogue(&entry.path(), &files, &plugin.id) {
                        Ok(entries) => list.catalogue.extend(entries),
                        Err(e) => list.errors.push(format!("{}: {e}", plugin.id)),
                    }
                }
                list.plugins.push(plugin);
            }
            Err(e) => list.errors.push(format!("{}: {e}", path.display())),
        }
    }
    list.plugins.sort_by(|a, b| a.id.cmp(&b.id));
    catalogue::remove_duplicate_ids(&mut list.catalogue, &mut list.errors);
    list.errors.sort();
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_example_catalogue() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/plugins");
        let list = discover_plugins(&directory, "0.1.0", &Disabled::new()).unwrap();
        assert!(list.errors.is_empty(), "{:?}", list.errors);
        assert_eq!(list.plugins.len(), 1);
        assert_eq!(list.catalogue.len(), 1);
    }

    #[test]
    fn skips_catalogue_for_incompatible_plugin() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/plugins");
        let list = discover_plugins(&directory, "0.2.0", &Disabled::new()).unwrap();
        assert_eq!(list.plugins[0].status, "incompatible");
        assert!(list.catalogue.is_empty());
    }

    #[test]
    fn skips_catalogue_for_disabled_plugin() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/plugins");
        let disabled = Disabled::from(["example".to_string()]);
        let list = discover_plugins(&directory, "0.1.0", &disabled).unwrap();
        assert!(!list.plugins[0].enabled);
        assert!(list.catalogue.is_empty());
    }

    const MANIFEST: &str = r#"{
        "schemaVersion": 1, "id": "example", "name": "Example",
        "version": "1.0.0", "description": "Example catalogue",
        "bifrostVersion": "^0.1.0", "catalogueFiles": ["catalogue/packages/example.json"]
    }"#;

    #[test]
    fn summarizes_compatible_manifest() {
        let (summary, _) = summarize_manifest(MANIFEST, "0.1.0").unwrap();
        assert_eq!(summary.id, "example");
        assert_eq!(summary.status, "compatible");
        assert_eq!(summary.catalogue_file_count, 1);
    }

    #[test]
    fn reports_incompatible_version() {
        assert_eq!(
            summarize_manifest(MANIFEST, "0.2.0").unwrap().0.status,
            "incompatible"
        );
    }

    #[test]
    fn rejects_unknown_schema_and_malformed_json() {
        assert!(
            summarize_manifest(
                &MANIFEST.replace("\"schemaVersion\": 1", "\"schemaVersion\": 2"),
                "0.1.0"
            )
            .is_err()
        );
        assert!(summarize_manifest("{", "0.1.0").is_err());
    }
}

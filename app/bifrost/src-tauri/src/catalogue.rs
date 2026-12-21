use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::Path};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CatalogueFile {
    schema_version: u32,
    packages: Vec<Package>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Package {
    id: String,
    name: String,
    publisher: String,
    summary: String,
    category: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogueEntry {
    id: String,
    name: String,
    publisher: String,
    summary: String,
    category: String,
    plugin_id: String,
}

fn parse_catalogue(text: &str, plugin_id: &str) -> Result<Vec<CatalogueEntry>, String> {
    let catalogue: CatalogueFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if catalogue.schema_version != 1 {
        return Err(format!(
            "Unsupported catalogue schema: {}",
            catalogue.schema_version
        ));
    }
    let mut entries = Vec::new();
    for package in catalogue.packages {
        if package.id.trim().is_empty() || package.name.trim().is_empty() {
            return Err("Package ID and name must be provided".into());
        }
        entries.push(CatalogueEntry {
            id: package.id,
            name: package.name,
            publisher: package.publisher,
            summary: package.summary,
            category: package.category,
            plugin_id: plugin_id.into(),
        });
    }
    Ok(entries)
}

pub fn read_plugin_catalogue(
    directory: &Path,
    files: &[String],
    plugin_id: &str,
) -> Result<Vec<CatalogueEntry>, String> {
    let mut entries = Vec::new();
    for file in files {
        // The initial catalogue format uses one conventional file per plugin.
        if file != "catalogue/packages.json" {
            return Err(format!("Unsupported catalogue file: {file}"));
        }
        let text = fs::read_to_string(directory.join("catalogue").join("packages.json"))
            .map_err(|e| format!("{file}: {e}"))?;
        entries.extend(parse_catalogue(&text, plugin_id).map_err(|e| format!("{file}: {e}"))?);
    }
    Ok(entries)
}

pub fn remove_duplicate_ids(entries: &mut Vec<CatalogueEntry>, errors: &mut Vec<String>) {
    let mut counts = HashMap::new();
    for entry in entries.iter() {
        *counts.entry(entry.id.clone()).or_insert(0usize) += 1;
    }
    let mut duplicates: Vec<_> = counts
        .iter()
        .filter(|(_, count)| **count > 1)
        .map(|(id, _)| id.clone())
        .collect();
    duplicates.sort();
    for id in duplicates {
        errors.push(format!("Duplicate package ID: {id}"));
    }
    entries.retain(|entry| counts[&entry.id] == 1);
    entries.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"{"schemaVersion":1,"packages":[{
        "id":"developer.git.git","name":"Git","publisher":"Git project",
        "summary":"Version control","category":"Developer"
    }]}"#;

    #[test]
    fn reads_package_metadata_and_origin() {
        let entries = parse_catalogue(FILE, "example").unwrap();
        assert_eq!(entries[0].id, "developer.git.git");
        assert_eq!(entries[0].plugin_id, "example");
    }

    #[test]
    fn reports_invalid_catalogue() {
        assert!(parse_catalogue("{", "example").is_err());
        assert!(
            parse_catalogue(
                &FILE.replace("\"schemaVersion\":1", "\"schemaVersion\":2"),
                "example"
            )
            .is_err()
        );
    }

    #[test]
    fn excludes_duplicate_ids() {
        let mut entries = parse_catalogue(FILE, "first").unwrap();
        entries.extend(parse_catalogue(FILE, "second").unwrap());
        let mut errors = vec![];
        remove_duplicate_ids(&mut entries, &mut errors);
        assert!(entries.is_empty());
        assert_eq!(errors.len(), 1);
    }
}

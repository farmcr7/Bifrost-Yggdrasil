use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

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
    #[serde(default)]
    description: String,
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    website: Option<String>,
    #[serde(default)]
    license: Option<String>,
    #[serde(default)]
    platforms: Vec<String>,
    #[serde(default)]
    architectures: Vec<String>,
    #[serde(default)]
    install_methods: Vec<InstallMethod>,
    #[serde(default)]
    dependencies: Vec<PackageDependency>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InstallMethod {
    manager: String,
    package_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackageDependency {
    id: String,
    #[serde(default = "default_version_requirement")]
    version: String,
    #[serde(default)]
    optional: bool,
}

fn default_version_requirement() -> String {
    "*".into()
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
    description: String,
    version: Option<String>,
    website: Option<String>,
    license: Option<String>,
    platforms: Vec<String>,
    architectures: Vec<String>,
    install_methods: Vec<InstallMethodSummary>,
    dependencies: Vec<PackageDependencySummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct InstallMethodSummary {
    manager: String,
    package_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PackageDependencySummary {
    id: String,
    version: String,
    optional: bool,
}

const SUPPORTED_MANAGERS: &[&str] = &[
    "winget", "apt", "dnf", "pacman", "zypper", "flatpak", "snap", "brew",
];
const SUPPORTED_PLATFORMS: &[&str] = &["windows", "linux"];
const SUPPORTED_ARCHITECTURES: &[&str] = &["x86_64", "aarch64"];

fn valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 160
        && value.split('.').all(|part| {
            !part.is_empty()
                && part.bytes().all(|byte| {
                    byte.is_ascii_lowercase()
                        || byte.is_ascii_digit()
                        || byte == b'-'
                        || byte == b'_'
                })
        })
}

fn validate_url(value: &str, field: &str) -> Result<(), String> {
    if !value.starts_with("https://")
        || value.chars().any(char::is_whitespace)
        || value.len() > 2048
    {
        return Err(format!("{field} must be a valid HTTPS URL"));
    }
    Ok(())
}

fn parse_catalogue(text: &str, plugin_id: &str) -> Result<Vec<CatalogueEntry>, String> {
    let catalogue: CatalogueFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if catalogue.schema_version != 1 {
        return Err(format!(
            "Unsupported catalogue schema: {}",
            catalogue.schema_version
        ));
    }

    let mut package_ids = BTreeSet::new();
    let mut entries = Vec::with_capacity(catalogue.packages.len());

    for package in catalogue.packages {
        if !valid_identifier(&package.id) {
            return Err(format!("Invalid package ID: {}", package.id));
        }
        if !package_ids.insert(package.id.clone()) {
            return Err(format!("Duplicate package ID in catalogue: {}", package.id));
        }
        if package.name.trim().is_empty()
            || package.publisher.trim().is_empty()
            || package.summary.trim().is_empty()
            || package.category.trim().is_empty()
        {
            return Err(format!(
                "Package {} must provide name, publisher, summary, and category",
                package.id
            ));
        }
        if package.name.len() > 160
            || package.publisher.len() > 160
            || package.summary.len() > 500
            || package.description.len() > 4000
        {
            return Err(format!("Package {} contains an oversized text field", package.id));
        }
        if let Some(version) = &package.version {
            semver::Version::parse(version)
                .map_err(|e| format!("Invalid version for {}: {e}", package.id))?;
        }
        if let Some(website) = &package.website {
            validate_url(website, "website")?;
        }
        if let Some(license) = &package.license {
            if license.trim().is_empty() || license.len() > 80 {
                return Err(format!("Invalid license identifier for {}", package.id));
            }
        }

        let mut platforms = BTreeSet::new();
        for platform in &package.platforms {
            let normalized = platform.to_ascii_lowercase();
            if !SUPPORTED_PLATFORMS.contains(&normalized.as_str()) {
                return Err(format!("Unsupported platform '{platform}' for {}", package.id));
            }
            if !platforms.insert(normalized) {
                return Err(format!("Duplicate platform for {}", package.id));
            }
        }

        let mut architectures = BTreeSet::new();
        for architecture in &package.architectures {
            let normalized = architecture.to_ascii_lowercase();
            if !SUPPORTED_ARCHITECTURES.contains(&normalized.as_str()) {
                return Err(format!(
                    "Unsupported architecture '{architecture}' for {}",
                    package.id
                ));
            }
            if !architectures.insert(normalized) {
                return Err(format!("Duplicate architecture for {}", package.id));
            }
        }

        let mut install_keys = BTreeSet::new();
        let mut install_methods = Vec::with_capacity(package.install_methods.len());
        for method in package.install_methods {
            let manager = method.manager.to_ascii_lowercase();
            if !SUPPORTED_MANAGERS.contains(&manager.as_str()) {
                return Err(format!("Unsupported package manager: {}", method.manager));
            }
            if method.package_id.trim().is_empty()
                || method.package_id.len() > 256
                || method.package_id.chars().any(|character| character.is_control() || character.is_whitespace())
            {
                return Err(format!("Invalid package-manager identifier for {}", package.id));
            }
            if !install_keys.insert((manager.clone(), method.package_id.clone())) {
                return Err(format!("Duplicate install method for {}", package.id));
            }
            install_methods.push(InstallMethodSummary {
                manager,
                package_id: method.package_id,
            });
        }
        install_methods.sort_by(|a, b| {
            a.manager.cmp(&b.manager).then(a.package_id.cmp(&b.package_id))
        });

        let mut dependency_ids = BTreeSet::new();
        let mut dependencies = Vec::with_capacity(package.dependencies.len());
        for dependency in package.dependencies {
            if !valid_identifier(&dependency.id) {
                return Err(format!(
                    "Invalid dependency package ID '{}' for {}",
                    dependency.id, package.id
                ));
            }
            if dependency.id == package.id {
                return Err(format!("Package {} cannot depend on itself", package.id));
            }
            if !dependency_ids.insert(dependency.id.clone()) {
                return Err(format!(
                    "Duplicate dependency '{}' for {}",
                    dependency.id, package.id
                ));
            }
            semver::VersionReq::parse(&dependency.version).map_err(|e| {
                format!(
                    "Invalid dependency version requirement for {}: {e}",
                    dependency.id
                )
            })?;
            dependencies.push(PackageDependencySummary {
                id: dependency.id,
                version: dependency.version,
                optional: dependency.optional,
            });
        }
        dependencies.sort_by(|a, b| a.id.cmp(&b.id));

        entries.push(CatalogueEntry {
            id: package.id,
            name: package.name,
            publisher: package.publisher,
            summary: package.summary,
            category: package.category,
            plugin_id: plugin_id.into(),
            description: package.description,
            version: package.version,
            website: package.website,
            license: package.license,
            platforms: platforms.into_iter().collect(),
            architectures: architectures.into_iter().collect(),
            install_methods,
            dependencies,
        });
    }

    entries.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
    Ok(entries)
}

pub fn read_plugin_catalogue(
    directory: &Path,
    files: &[String],
    plugin_id: &str,
) -> Result<Vec<CatalogueEntry>, String> {
    let mut entries = Vec::new();
    for file in files {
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
    let mut counts = BTreeMap::new();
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
    fn reads_legacy_package_metadata_and_origin() {
        let entries = parse_catalogue(FILE, "example").unwrap();
        assert_eq!(entries[0].id, "developer.git.git");
        assert_eq!(entries[0].plugin_id, "example");
        assert!(entries[0].install_methods.is_empty());
    }

    #[test]
    fn reads_extended_package_metadata() {
        let extended = r#"{"schemaVersion":1,"packages":[{
            "id":"developer.git.git","name":"Git","publisher":"Git project",
            "summary":"Version control","category":"Developer",
            "description":"Distributed version control","version":"2.50.0",
            "website":"https://git-scm.com","license":"GPL-2.0",
            "platforms":["windows","linux"],"architectures":["x86_64","aarch64"],
            "installMethods":[{"manager":"winget","packageId":"Git.Git"},
                              {"manager":"apt","packageId":"git"}],
            "dependencies":[{"id":"runtime.vc.redist","version":"^1.0.0","optional":true}]
        }]}"#;
        let entries = parse_catalogue(extended, "example").unwrap();
        assert_eq!(entries[0].install_methods.len(), 2);
        assert_eq!(entries[0].dependencies[0].version, "^1.0.0");
        assert_eq!(entries[0].platforms, vec!["linux", "windows"]);
    }

    #[test]
    fn rejects_invalid_json_and_schema() {
        assert!(parse_catalogue("{", "example").is_err());
        assert!(parse_catalogue(
            &FILE.replace("\"schemaVersion\":1", "\"schemaVersion\":2"),
            "example"
        ).is_err());
    }

    #[test]
    fn rejects_invalid_and_duplicate_package_ids() {
        let invalid = FILE.replace("developer.git.git", "Bad ID");
        assert!(parse_catalogue(&invalid, "example").is_err());
        let duplicate = FILE.replace(
            "\"category\":\"Developer\"",
            "\"category\":\"Developer\"},{\"id\":\"developer.git.git\",\"name\":\"Git 2\",\"publisher\":\"Git\",\"summary\":\"Git\",\"category\":\"Developer\""
        );
        assert!(parse_catalogue(&duplicate, "example").is_err());
    }

    #[test]
    fn rejects_unsafe_or_malformed_install_metadata() {
        let invalid_manager = FILE.replace(
            "\"category\":\"Developer\"",
            "\"category\":\"Developer\",\"installMethods\":[{\"manager\":\"shell\",\"packageId\":\"curl bad\"}]"
        );
        assert!(parse_catalogue(&invalid_manager, "example").is_err());
        let invalid_url = FILE.replace(
            "\"category\":\"Developer\"",
            "\"category\":\"Developer\",\"website\":\"http://example.com\""
        );
        assert!(parse_catalogue(&invalid_url, "example").is_err());
    }

    #[test]
    fn rejects_invalid_dependency_graph_metadata() {
        let self_dependency = FILE.replace(
            "\"category\":\"Developer\"",
            "\"category\":\"Developer\",\"dependencies\":[{\"id\":\"developer.git.git\"}]"
        );
        assert!(parse_catalogue(&self_dependency, "example").is_err());
        let invalid_requirement = FILE.replace(
            "\"category\":\"Developer\"",
            "\"category\":\"Developer\",\"dependencies\":[{\"id\":\"runtime.vc.redist\",\"version\":\"not-semver\"}]"
        );
        assert!(parse_catalogue(&invalid_requirement, "example").is_err());
    }

    #[test]
    fn rejects_unsupported_platform_architecture_and_package_manager() {
        for (field, value) in [
            ("platforms", r#"["macos"]"#),
            ("architectures", r#"["riscv64"]"#),
            ("installMethods", r#"[{"manager":"unknown","packageId":"tool"}]"#),
        ] {
            let invalid = FILE.replace(
                "\"category\":\"Developer\"",
                &format!("\"category\":\"Developer\",\"{field}\":{value}")
            );
            assert!(parse_catalogue(&invalid, "example").is_err(), "{field}");
        }
    }

    #[test]
    fn rejects_whitespace_in_package_manager_identifiers() {
        let invalid = FILE.replace(
            "\"category\":\"Developer\"",
            "\"category\":\"Developer\",\"installMethods\":[{\"manager\":\"winget\",\"packageId\":\"Git Git\"}]"
        );
        assert!(parse_catalogue(&invalid, "example").is_err());
    }

    #[test]
    fn excludes_duplicate_ids_across_plugins() {
        let mut entries = parse_catalogue(FILE, "first").unwrap();
        entries.extend(parse_catalogue(FILE, "second").unwrap());
        let mut errors = vec![];
        remove_duplicate_ids(&mut entries, &mut errors);
        assert!(entries.is_empty());
        assert_eq!(errors.len(), 1);
    }
}

use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::Path,
};

const MAX_CATALOGUE_FILE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_PACKAGES_PER_CATALOGUE: usize = 2_000;
const MAX_DEPENDENCIES_PER_PACKAGE: usize = 128;
const MAX_INSTALL_METHODS_PER_PACKAGE: usize = 32;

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
    metadata_source: Option<String>,
    #[serde(default)]
    metadata_reviewed_at: Option<String>,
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
    #[serde(default = "default_mapping_verification")]
    verification_status: String,
}

fn default_mapping_verification() -> String {
    "unverified".into()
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
    metadata_source: Option<String>,
    metadata_reviewed_at: Option<String>,
    platforms: Vec<String>,
    architectures: Vec<String>,
    install_methods: Vec<InstallMethodSummary>,
    dependencies: Vec<PackageDependencySummary>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallMethodSummary {
    pub manager: String,
    pub package_id: String,
    pub verification_status: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PackageDependencySummary {
    id: String,
    version: String,
    optional: bool,
}

impl CatalogueEntry {
    pub fn winget_id(&self, id: &str) -> Option<&str> {
        if self.id != id { return None; }
        self.install_methods.iter().find(|method| method.manager == "winget").map(|method| method.package_id.as_str())
    }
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
    let parsed = url::Url::parse(value)
        .map_err(|_| format!("{field} must be a valid HTTPS URL"))?;
    if parsed.scheme() != "https"
        || parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || value.chars().any(char::is_whitespace)
        || value.len() > 2048
    {
        return Err(format!("{field} must be a valid HTTPS URL without embedded credentials"));
    }
    Ok(())
}

fn valid_review_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes.iter().enumerate().all(|(index, byte)| {
        index == 4 || index == 7 || byte.is_ascii_digit()
    }) {
        return false;
    }
    let year = value[0..4].parse::<u32>().ok();
    let month = value[5..7].parse::<u32>().ok();
    let day = value[8..10].parse::<u32>().ok();
    let (Some(year), Some(month), Some(day)) = (year, month, day) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

fn read_bounded_text(path: &Path, limit: u64) -> Result<String, String> {
    let file = fs::File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut text = String::new();
    file.take(limit + 1)
        .read_to_string(&mut text)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if text.len() as u64 > limit {
        return Err(format!("{}: file exceeds the {} byte safety limit", path.display(), limit));
    }
    Ok(text)
}

fn parse_catalogue(text: &str, plugin_id: &str) -> Result<Vec<CatalogueEntry>, String> {
    let catalogue: CatalogueFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if catalogue.packages.len() > MAX_PACKAGES_PER_CATALOGUE {
        return Err(format!("Catalogue exceeds the {MAX_PACKAGES_PER_CATALOGUE} package safety limit"));
    }
    if catalogue.schema_version != 1 {
        return Err(format!(
            "Unsupported catalogue schema: {}",
            catalogue.schema_version
        ));
    }

    let mut package_ids = BTreeSet::new();
    let mut entries = Vec::with_capacity(catalogue.packages.len());

    for package in catalogue.packages {
        if package.dependencies.len() > MAX_DEPENDENCIES_PER_PACKAGE {
            return Err(format!("Package {} exceeds the {MAX_DEPENDENCIES_PER_PACKAGE} dependency safety limit", package.id));
        }
        if package.install_methods.len() > MAX_INSTALL_METHODS_PER_PACKAGE {
            return Err(format!("Package {} exceeds the {MAX_INSTALL_METHODS_PER_PACKAGE} install-method safety limit", package.id));
        }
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
        match (&package.metadata_source, &package.metadata_reviewed_at) {
            (Some(source), Some(reviewed_at)) => {
                validate_url(source, "metadataSource")?;
                if !valid_review_date(reviewed_at) {
                    return Err(format!("Invalid metadata review date for {}", package.id));
                }
            }
            (None, None) => {}
            _ => return Err(format!("Package {} must provide both metadataSource and metadataReviewedAt", package.id)),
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
            if !matches!(method.verification_status.as_str(), "unverified" | "catalogue-listed" | "upstream-confirmed" | "repository-confirmed") {
                return Err(format!("Invalid package mapping verification status for {}", package.id));
            }
            install_methods.push(InstallMethodSummary {
                manager,
                package_id: method.package_id,
                verification_status: method.verification_status,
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
            metadata_source: package.metadata_source,
            metadata_reviewed_at: package.metadata_reviewed_at,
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
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let catalogue_directory = directory.join("catalogue");
    let directory_metadata = fs::symlink_metadata(&catalogue_directory)
        .map_err(|error| format!("{}: {error}", catalogue_directory.display()))?;
    if directory_metadata.file_type().is_symlink() || !directory_metadata.is_dir() {
        return Err(format!("{}: symbolic links and non-directory catalogue paths are not permitted", catalogue_directory.display()));
    }
    let canonical_root = directory
        .canonicalize()
        .map_err(|error| format!("{}: {error}", directory.display()))?;
    let mut entries = Vec::new();
    for file in files {
        if file != "catalogue/packages.json" {
            return Err(format!("Unsupported catalogue file: {file}"));
        }
        let path = catalogue_directory.join("packages.json");
        let file_metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("{file}: {error}"))?;
        if file_metadata.file_type().is_symlink() || !file_metadata.is_file() {
            return Err(format!("{file}: symbolic links and non-regular catalogue files are not permitted"));
        }
        let canonical_path = path
            .canonicalize()
            .map_err(|error| format!("{file}: {error}"))?;
        if !canonical_path.starts_with(&canonical_root) {
            return Err(format!("{file}: resolved path escapes the plugin directory"));
        }
        let text = read_bounded_text(&canonical_path, MAX_CATALOGUE_FILE_BYTES)
            .map_err(|error| format!("{file}: {error}"))?;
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
mod url_validation_tests {
    use super::*;

    #[test]
    fn accepts_https_urls_with_a_host() {
        assert!(validate_url("https://example.com/downloads", "website").is_ok());
    }

    #[test]
    fn validates_metadata_review_dates_as_real_calendar_dates() {
        assert!(valid_review_date("2026-12-22"));
        assert!(valid_review_date("2024-02-29"));
        assert!(!valid_review_date("2025-02-29"));
        assert!(!valid_review_date("2026-13-01"));
        assert!(!valid_review_date("2026-2-01"));
    }

    #[test]
    fn rejects_malformed_non_https_and_credential_urls() {
        for value in [
            "https://",
            "https://?query=missing-host",
            "http://example.com",
            "javascript:alert(1)",
            "https://user:password@example.com",
            " https://example.com",
            "https://example.com/path with space",
        ] {
            assert!(validate_url(value, "website").is_err(), "accepted {value}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"{"schemaVersion":1,"packages":[{
        "id":"developer.git.git","name":"Git","publisher":"Git project",
        "summary":"Version control","category":"Developer"
    }]}"#;

    #[test]
    fn rejects_oversized_catalogue_files_before_parsing() {
        let root = std::env::temp_dir().join(format!("bifrost-catalogue-limit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("catalogue")).unwrap();
        fs::write(root.join("catalogue/packages.json"), vec![b' '; (MAX_CATALOGUE_FILE_BYTES + 1) as usize]).unwrap();
        let error = read_plugin_catalogue(&root, &["catalogue/packages.json".into()], "example").unwrap_err();
        assert!(error.contains("safety limit"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_catalogues_with_too_many_packages_or_dependencies() {
        let packages = vec![r#"{"id":"pkg.test","name":"Test","publisher":"Test","summary":"Test","category":"Test"}"#; MAX_PACKAGES_PER_CATALOGUE + 1].join(",");
        let catalogue = format!(r#"{{"schemaVersion":1,"packages":[{packages}]}}"#);
        assert!(parse_catalogue(&catalogue, "example").unwrap_err().contains("package safety limit"));

        let dependencies = vec![r#"{"id":"dep.test","version":"*"}"#; MAX_DEPENDENCIES_PER_PACKAGE + 1].join(",");
        let catalogue = format!(r#"{{"schemaVersion":1,"packages":[{{"id":"pkg.test","name":"Test","publisher":"Test","summary":"Test","category":"Test","dependencies":[{dependencies}]}}]}}"#);
        assert!(parse_catalogue(&catalogue, "example").unwrap_err().contains("dependency safety limit"));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_catalogue_file_symlink_even_when_target_is_inside_plugin_directory() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!("bifrost-catalogue-internal-symlink-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let plugin_dir = root.join("plugin");
        let catalogue_dir = plugin_dir.join("catalogue");
        fs::create_dir_all(&catalogue_dir).unwrap();
        fs::write(catalogue_dir.join("real-packages.json"), FILE).unwrap();
        symlink(catalogue_dir.join("real-packages.json"), catalogue_dir.join("packages.json")).unwrap();
        let error = read_plugin_catalogue(
            &plugin_dir,
            &["catalogue/packages.json".into()],
            "example",
        ).unwrap_err();
        assert!(error.contains("symbolic links"), "{error}");
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn rejects_catalogue_symlink_escaping_plugin_directory() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!("bifrost-catalogue-symlink-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let plugin_dir = root.join("plugin");
        let outside = root.join("outside");
        fs::create_dir_all(&plugin_dir).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("packages.json"), FILE).unwrap();
        symlink(&outside, plugin_dir.join("catalogue")).unwrap();
        let error = read_plugin_catalogue(
            &plugin_dir,
            &["catalogue/packages.json".into()],
            "example",
        ).unwrap_err();
        assert!(error.contains("escapes the plugin directory") || error.contains("symbolic links"), "{error}");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn plugins_without_catalogue_files_do_not_require_a_catalogue_directory() {
        let root = std::env::temp_dir().join(format!("bifrost-empty-catalogue-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let entries = read_plugin_catalogue(&root, &[], "example").unwrap();
        assert!(entries.is_empty());
        assert!(!root.join("catalogue").exists());
        let _ = fs::remove_dir_all(root);
    }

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
        assert_eq!(entries[0].install_methods[0].verification_status, "unverified");
        assert_eq!(entries[0].dependencies[0].version, "^1.0.0");
        assert_eq!(entries[0].platforms, vec!["linux", "windows"]);
    }

    #[test]
    fn exposes_valid_catalogue_provenance_without_changing_package_install_claims() {
        let with_provenance = FILE.replace(
            "\"category\":\"Developer\"",
            "\"category\":\"Developer\",\"metadataSource\":\"https://git-scm.com\",\"metadataReviewedAt\":\"2026-12-22\""
        );
        let entries = parse_catalogue(&with_provenance, "example").unwrap();
        assert_eq!(entries[0].metadata_source.as_deref(), Some("https://git-scm.com"));
        assert_eq!(entries[0].metadata_reviewed_at.as_deref(), Some("2026-12-22"));
    }

    #[test]
    fn rejects_partial_or_invalid_catalogue_provenance() {
        let source_only = FILE.replace(
            "\"category\":\"Developer\"",
            "\"category\":\"Developer\",\"metadataSource\":\"https://git-scm.com\""
        );
        assert!(parse_catalogue(&source_only, "example").is_err());

        let invalid_source = FILE.replace(
            "\"category\":\"Developer\"",
            "\"category\":\"Developer\",\"metadataSource\":\"http://git-scm.com\",\"metadataReviewedAt\":\"2026-12-22\""
        );
        assert!(parse_catalogue(&invalid_source, "example").is_err());

        let invalid_date = FILE.replace(
            "\"category\":\"Developer\"",
            "\"category\":\"Developer\",\"metadataSource\":\"https://git-scm.com\",\"metadataReviewedAt\":\"2025-02-29\""
        );
        assert!(parse_catalogue(&invalid_date, "example").is_err());
    }

    #[test]
    fn rejects_unknown_package_mapping_verification_status() {
        let invalid = FILE.replace(
            "\"category\":\"Developer\"",
            "\"category\":\"Developer\",\"installMethods\":[{\"manager\":\"winget\",\"packageId\":\"Git.Git\",\"verificationStatus\":\"trusted\"}]"
        );
        assert!(parse_catalogue(&invalid, "example").unwrap_err().contains("verification status"));
    }

    #[test]
    fn accepts_explicit_package_mapping_verification_status() {
        let valid = FILE.replace(
            "\"category\":\"Developer\"",
            "\"category\":\"Developer\",\"installMethods\":[{\"manager\":\"winget\",\"packageId\":\"Git.Git\",\"verificationStatus\":\"upstream-confirmed\"}]"
        );
        let entries = parse_catalogue(&valid, "example").unwrap();
        assert_eq!(entries[0].install_methods[0].verification_status, "upstream-confirmed");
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


#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagePlanItem {
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub status: String,
    pub reasons: Vec<String>,
    pub install_methods: Vec<InstallMethodSummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagePlan {
    pub target_platform: String,
    pub target_architecture: String,
    pub selected_ids: Vec<String>,
    pub install_order: Vec<String>,
    pub items: Vec<PackagePlanItem>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

/// Resolve selected package IDs and their required transitive dependencies.
/// Optional dependencies are reported but are never silently added to the plan.
pub fn resolve_package_plan(
    entries: &[CatalogueEntry],
    selected_ids: &[String],
    target_platform: &str,
    target_architecture: &str,
) -> Result<PackagePlan, String> {
    let platform = target_platform.to_ascii_lowercase();
    let architecture = target_architecture.to_ascii_lowercase();
    if !SUPPORTED_PLATFORMS.contains(&platform.as_str()) {
        return Err(format!("Unsupported target platform: {target_platform}"));
    }
    if !SUPPORTED_ARCHITECTURES.contains(&architecture.as_str()) {
        return Err(format!("Unsupported target architecture: {target_architecture}"));
    }
    if selected_ids.is_empty() {
        return Err("Select at least one package to create an installation plan".into());
    }

    let mut by_id = BTreeMap::<String, &CatalogueEntry>::new();
    for entry in entries {
        if by_id.insert(entry.id.clone(), entry).is_some() {
            return Err(format!("Catalogue contains duplicate package ID: {}", entry.id));
        }
    }

    let mut selected = selected_ids.to_vec();
    selected.sort();
    selected.dedup();
    let mut errors = Vec::new();
    for id in &selected {
        if !by_id.contains_key(id) {
            errors.push(format!("Selected package does not exist: {id}"));
        }
    }
    if !errors.is_empty() {
        return Ok(PackagePlan {
            target_platform: platform,
            target_architecture: architecture,
            selected_ids: selected,
            install_order: vec![],
            items: vec![],
            warnings: vec![],
            errors,
        });
    }

    let mut included = BTreeSet::<String>::new();
    let mut pending = selected.iter().cloned().collect::<BTreeSet<_>>();
    let mut reasons = BTreeMap::<String, Vec<String>>::new();
    let mut edges = BTreeMap::<String, BTreeSet<String>>::new();
    let mut warnings = BTreeSet::<String>::new();

    while let Some(id) = pending.pop_first() {
        if !included.insert(id.clone()) {
            continue;
        }
        let entry = *by_id.get(&id).expect("included package must exist in catalogue");
        if !entry.platforms.is_empty() && !entry.platforms.contains(&platform) {
            reasons.entry(id.clone()).or_default().push(format!(
                "Package does not support target platform '{platform}'"
            ));
            continue;
        }
        if !entry.architectures.is_empty() && !entry.architectures.contains(&architecture) {
            reasons.entry(id.clone()).or_default().push(format!(
                "Package does not support target architecture '{architecture}'"
            ));
            continue;
        }

        for dependency in &entry.dependencies {
            if dependency.optional {
                match by_id.get(&dependency.id) {
                    None => {
                        warnings.insert(format!(
                            "Optional dependency '{}' for '{}' is not present in the catalogue",
                            dependency.id, id
                        ));
                    }
                    Some(_) => {
                        warnings.insert(format!(
                            "Optional dependency '{}' for '{}' was not added automatically",
                            dependency.id, id
                        ));
                    }
                }
                continue;
            }

            let Some(dependency_entry) = by_id.get(&dependency.id).copied() else {
                reasons.entry(id.clone()).or_default().push(format!(
                    "Required dependency '{}' is missing from the catalogue",
                    dependency.id
                ));
                continue;
            };

            if !dependency_entry.platforms.is_empty()
                && !dependency_entry.platforms.contains(&platform)
            {
                reasons.entry(id.clone()).or_default().push(format!(
                    "Required dependency '{}' does not support target platform '{platform}'",
                    dependency.id
                ));
                continue;
            }
            if !dependency_entry.architectures.is_empty()
                && !dependency_entry.architectures.contains(&architecture)
            {
                reasons.entry(id.clone()).or_default().push(format!(
                    "Required dependency '{}' does not support target architecture '{architecture}'",
                    dependency.id
                ));
                continue;
            }

            let requirement = semver::VersionReq::parse(&dependency.version)
                .map_err(|error| format!("Invalid dependency requirement in validated catalogue: {error}"))?;
            let Some(version_text) = dependency_entry.version.as_deref() else {
                reasons.entry(id.clone()).or_default().push(format!(
                    "Required dependency '{}' has no catalogue version to verify '{}'",
                    dependency.id, dependency.version
                ));
                continue;
            };
            let version = semver::Version::parse(version_text)
                .map_err(|error| format!("Invalid package version in validated catalogue: {error}"))?;
            if !requirement.matches(&version) {
                reasons.entry(id.clone()).or_default().push(format!(
                    "Required dependency '{}' version {} does not satisfy '{}'",
                    dependency.id, version_text, dependency.version
                ));
                continue;
            }

            edges.entry(id.clone()).or_default().insert(dependency.id.clone());
            pending.insert(dependency.id.clone());
        }
    }

    // Only nodes whose complete required dependency closure is valid can be ordered.
    let mut candidates = included.iter()
        .filter(|id| !reasons.contains_key(*id))
        .cloned()
        .collect::<BTreeSet<_>>();
    loop {
        let blocked = candidates.iter()
            .filter(|id| edges.get(*id).into_iter().flatten().any(|dependency| !candidates.contains(dependency)))
            .cloned()
            .collect::<Vec<_>>();
        if blocked.is_empty() { break; }
        for id in blocked {
            candidates.remove(&id);
            reasons.entry(id).or_default().push(
                "A required dependency is itself blocked".into()
            );
        }
    }

    let mut indegree = BTreeMap::<String, usize>::new();
    let mut dependents = BTreeMap::<String, Vec<String>>::new();
    for id in &candidates {
        let dependencies = edges.get(id).cloned().unwrap_or_default()
            .into_iter().filter(|dependency| candidates.contains(dependency)).collect::<Vec<_>>();
        indegree.insert(id.clone(), dependencies.len());
        for dependency in dependencies {
            dependents.entry(dependency).or_default().push(id.clone());
        }
    }
    for values in dependents.values_mut() { values.sort(); }
    let mut ready = indegree.iter()
        .filter(|(_, degree)| **degree == 0)
        .map(|(id, _)| id.clone())
        .collect::<BTreeSet<_>>();
    let mut install_order = Vec::with_capacity(candidates.len());
    while let Some(id) = ready.pop_first() {
        install_order.push(id.clone());
        if let Some(children) = dependents.get(&id) {
            for child in children {
                if let Some(degree) = indegree.get_mut(child) {
                    *degree -= 1;
                    if *degree == 0 { ready.insert(child.clone()); }
                }
            }
        }
    }

    let ordered = install_order.iter().cloned().collect::<BTreeSet<_>>();
    for id in candidates.difference(&ordered) {
        reasons.entry(id.clone()).or_default().push(
            "Cannot be ordered because a required dependency cycle exists in its dependency chain".into()
        );
    }
    // A cycle also blocks every package that depends on a cyclic package.
    loop {
        let newly_blocked = ordered.iter()
            .filter(|id| edges.get(*id).into_iter().flatten().any(|dependency| {
                reasons.contains_key(dependency)
            }))
            .cloned()
            .collect::<Vec<_>>();
        if newly_blocked.is_empty() { break; }
        for id in newly_blocked {
            reasons.entry(id.clone()).or_default().push(
                "A required dependency is part of a blocked dependency chain".into()
            );
        }
    }
    let install_order = install_order.into_iter()
        .filter(|id| !reasons.contains_key(id))
        .collect::<Vec<_>>();

    let mut item_ids = included.into_iter().collect::<Vec<_>>();
    item_ids.sort();
    let items = item_ids.into_iter().map(|id| {
        let entry = *by_id.get(&id).expect("planned package must exist in catalogue");
        let item_reasons = reasons.remove(&id).unwrap_or_default();
        PackagePlanItem {
            id,
            name: entry.name.clone(),
            version: entry.version.clone(),
            status: if item_reasons.is_empty() { "ready" } else { "blocked" }.into(),
            reasons: item_reasons,
            install_methods: entry.install_methods.clone(),
        }
    }).collect();

    Ok(PackagePlan {
        target_platform: platform,
        target_architecture: architecture,
        selected_ids: selected,
        install_order,
        items,
        warnings: warnings.into_iter().collect(),
        errors,
    })
}


#[cfg(test)]
mod resolver_tests {
    use super::*;

    fn entries(packages: &str) -> Vec<CatalogueEntry> {
        let json = format!(r#"{{"schemaVersion":1,"packages":[{packages}]}}"#);
        parse_catalogue(&json, "test").unwrap()
    }

    fn package(id: &str, version: &str, dependencies: &str) -> String {
        format!(
            r#"{{"id":"{id}","name":"{id}","publisher":"Tests","summary":"Test package","category":"Test","version":"{version}","dependencies":[{dependencies}]}}"#
        )
    }

    fn resolve(catalogue: &[CatalogueEntry], selected: &[&str], platform: &str, architecture: &str) -> PackagePlan {
        let ids = selected.iter().map(|id| (*id).to_string()).collect::<Vec<_>>();
        resolve_package_plan(catalogue, &ids, platform, architecture).unwrap()
    }

    #[test]
    fn expands_required_dependencies_transitively_in_deterministic_order() {
        let catalogue = entries(&[
            package("app.main", "1.0.0", r#"{"id":"lib.middle","version":"^1.0.0"}"#),
            package("lib.middle", "1.2.0", r#"{"id":"lib.base","version":"^2.0.0"}"#),
            package("lib.base", "2.4.0", ""),
        ].join(","));
        let plan = resolve(&catalogue, &["app.main"], "windows", "x86_64");
        assert_eq!(plan.install_order, vec!["lib.base", "lib.middle", "app.main"]);
        assert!(plan.items.iter().all(|item| item.status == "ready"));
    }

    #[test]
    fn selected_order_does_not_change_resolved_order() {
        let catalogue = entries(&[
            package("tool.alpha", "1.0.0", ""),
            package("tool.beta", "1.0.0", ""),
        ].join(","));
        let first = resolve(&catalogue, &["tool.beta", "tool.alpha"], "linux", "x86_64");
        let second = resolve(&catalogue, &["tool.alpha", "tool.beta"], "linux", "x86_64");
        assert_eq!(first.install_order, second.install_order);
    }

    #[test]
    fn optional_dependencies_are_warnings_and_not_auto_selected() {
        let catalogue = entries(&format!(
            r#"{{"id":"app.main","name":"App","publisher":"Tests","summary":"Test","category":"Test","version":"1.0.0","dependencies":[{{"id":"optional.tool","version":"*","optional":true}}]}}"#
        ));
        let plan = resolve(&catalogue, &["app.main"], "windows", "x86_64");
        assert_eq!(plan.install_order, vec!["app.main"]);
        assert_eq!(plan.items.len(), 1);
        assert_eq!(plan.warnings.len(), 1);
    }

    #[test]
    fn missing_required_dependency_blocks_package() {
        let catalogue = entries(&package(
            "app.main", "1.0.0", r#"{"id":"lib.missing","version":"*"}"#,
        ));
        let plan = resolve(&catalogue, &["app.main"], "windows", "x86_64");
        assert!(plan.install_order.is_empty());
        assert_eq!(plan.items[0].status, "blocked");
        assert!(plan.items[0].reasons[0].contains("missing"));
    }

    #[test]
    fn version_mismatch_blocks_package_and_dependency_chain() {
        let catalogue = entries(&[
            package("app.main", "1.0.0", r#"{"id":"lib.base","version":"^2.0.0"}"#),
            package("lib.base", "1.5.0", ""),
        ].join(","));
        let plan = resolve(&catalogue, &["app.main"], "linux", "x86_64");
        assert!(plan.install_order.is_empty());
        assert!(plan.items.iter().all(|item| item.status == "blocked"));
    }

    #[test]
    fn rejects_incompatible_target_platform_and_architecture() {
        let catalogue = entries(r#"{"id":"app.main","name":"App","publisher":"Tests","summary":"Test","category":"Test","platforms":["windows"],"architectures":["x86_64"]}"#);
        let linux = resolve(&catalogue, &["app.main"], "linux", "x86_64");
        assert_eq!(linux.items[0].status, "blocked");
        let arm = resolve(&catalogue, &["app.main"], "windows", "aarch64");
        assert_eq!(arm.items[0].status, "blocked");
    }

    #[test]
    fn detects_required_dependency_cycles() {
        let catalogue = entries(&[
            package("lib.alpha", "1.0.0", r#"{"id":"lib.beta","version":"*"}"#),
            package("lib.beta", "1.0.0", r#"{"id":"lib.alpha","version":"*"}"#),
        ].join(","));
        let plan = resolve(&catalogue, &["lib.alpha"], "linux", "x86_64");
        assert!(plan.install_order.is_empty());
        assert!(plan.items.iter().all(|item| item.status == "blocked"));
        assert!(plan.items.iter().all(|item| item.reasons.iter().any(|reason| reason.contains("cycle"))));
    }

    #[test]
    fn package_plan_exposes_sorted_install_source_mappings() {
        let catalogue = entries(r#"{"id":"editor.app","name":"Editor","publisher":"Tests","summary":"Editor","category":"Developer","version":"1.0.0","installMethods":[{"manager":"winget","packageId":"Vendor.Editor"},{"manager":"apt","packageId":"editor"}]}"#);
        let plan = resolve(&catalogue, &["editor.app"], "windows", "x86_64");
        assert_eq!(plan.items.len(), 1);
        assert_eq!(plan.items[0].install_methods.len(), 2);
        assert_eq!(plan.items[0].install_methods[0].manager, "apt");
        assert_eq!(plan.items[0].install_methods[0].package_id, "editor");
        assert_eq!(plan.items[0].install_methods[1].manager, "winget");
        assert_eq!(plan.items[0].install_methods[1].package_id, "Vendor.Editor");
    }

    #[test]
    fn reports_unknown_selection_and_rejects_empty_or_unknown_target() {
        let catalogue = entries(&package("app.main", "1.0.0", ""));
        let unknown = resolve(&catalogue, &["not.found"], "windows", "x86_64");
        assert!(unknown.install_order.is_empty());
        assert_eq!(unknown.errors.len(), 1);
        assert!(resolve_package_plan(&catalogue, &[], "windows", "x86_64").is_err());
        assert!(resolve_package_plan(&catalogue, &["app.main".into()], "macos", "x86_64").is_err());
    }
}

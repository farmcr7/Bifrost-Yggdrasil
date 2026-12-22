use crate::{
    catalogue::{self, CatalogueEntry},
    state::Disabled,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

const MAX_PLUGIN_DIRECTORIES: usize = 256;
const MAX_PLUGIN_MANIFEST_BYTES: u64 = 256 * 1024;
const MAX_PLUGIN_DEPENDENCIES: usize = 128;
const MAX_CATALOGUE_FILES_PER_PLUGIN: usize = 1;

const BUILTIN_EXAMPLE_MANIFEST: &str =
    include_str!("../../../../examples/plugins/example/plugin.json");
const BUILTIN_EXAMPLE_CATALOGUE: &str =
    include_str!("../../../../examples/plugins/example/catalogue/packages.json");

// Exact previous bundled catalogue. It is used only to migrate installations
// that still contain the untouched one-entry starter file; customized data is kept.
const LEGACY_STARTER_CATALOGUE: &str = r###"{
  "schemaVersion": 1,
  "packages": [
    {
      "id": "developer.git.git",
      "name": "Git",
      "publisher": "Git project",
      "summary": "Distributed version control.",
      "category": "Developer",
      "description": "A distributed version control system for tracking source changes.",
      "version": "2.50.0",
      "website": "https://git-scm.com",
      "license": "GPL-2.0",
      "platforms": [
        "windows",
        "linux"
      ],
      "architectures": [
        "x86_64",
        "aarch64"
      ],
      "installMethods": [
        {
          "manager": "winget",
          "packageId": "Git.Git"
        },
        {
          "manager": "apt",
          "packageId": "git"
        },
        {
          "manager": "dnf",
          "packageId": "git"
        },
        {
          "manager": "pacman",
          "packageId": "git"
        }
      ],
      "dependencies": []
    }
  ]
}
"###;

const PREVIOUS_STARTER_CATALOGUE: &str = include_str!("../previous_catalogue.json");

/// Seeds the repository-shipped, data-only example catalogue on first use.
/// Only the exact prior bundled starter catalogue may be migrated; customized
/// plugin manifests and catalogue files are preserved.
pub fn seed_builtin_example_plugin(directory: &Path) -> Result<(), String> {
    if !directory.exists() {
        fs::create_dir_all(directory).map_err(|error| {
            format!("Could not create plugin directory {}: {error}", directory.display())
        })?;
    }
    let metadata = fs::symlink_metadata(directory).map_err(|error| error.to_string())?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err("Plugin root must be a real directory; symbolic links are not permitted".into());
    }

    let plugin_directory = directory.join("example");
    let created = match fs::create_dir(&plugin_directory) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => false,
        Err(error) => return Err(format!("Could not create built-in example plugin: {error}")),
    };

    let plugin_metadata = fs::symlink_metadata(&plugin_directory)
        .map_err(|error| format!("Could not inspect built-in plugin directory: {error}"))?;
    if plugin_metadata.file_type().is_symlink() || !plugin_metadata.is_dir() {
        return Err("Built-in plugin path must be a real directory; symbolic links are not permitted".into());
    }

    let manifest_path = plugin_directory.join("plugin.json");
    if !created {
        // Only repair a directory that can be positively identified as our bundled
        // plugin. Never adopt or overwrite an arbitrary user-owned plugin directory.
        let existing_manifest = match fs::read_to_string(&manifest_path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(format!("Could not inspect existing plugin manifest: {error}")),
        };
        // An untouched old starter list also identifies the bundled plugin, even when
        // its manifest is from an older release.
        let untouched_legacy = fs::read_to_string(plugin_directory.join("catalogue").join("packages.json"))
            .map(|contents| same_text(&contents, LEGACY_STARTER_CATALOGUE))
            .unwrap_or(false);
        if !untouched_legacy && !same_text(&existing_manifest, BUILTIN_EXAMPLE_MANIFEST) {
            return Ok(());
        }
    }

    let catalogue_directory = plugin_directory.join("catalogue");
    match fs::create_dir(&catalogue_directory) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let metadata = fs::symlink_metadata(&catalogue_directory)
                .map_err(|error| format!("Could not inspect built-in catalogue directory: {error}"))?;
            if metadata.file_type().is_symlink() || !metadata.is_dir() {
                return Err("Built-in catalogue path must be a real directory; symbolic links are not permitted".into());
            }
        }
        Err(error) => return Err(format!("Could not create built-in catalogue directory: {error}")),
    }

    if created {
        write_new_file(&manifest_path, BUILTIN_EXAMPLE_MANIFEST)
            .map_err(|error| format!("Could not write built-in plugin manifest: {error}"))?;
    }
    // create_new makes this repair safe: an existing catalogue file, including a
    // user-edited one, is never replaced. It also recovers a seed interrupted after
    // the manifest was written but before the catalogue file was created.
    let catalogue_path = catalogue_directory.join("packages.json");
    match fs::read_to_string(&catalogue_path) {
        Ok(existing) if same_text(&existing, LEGACY_STARTER_CATALOGUE) || same_text(&existing, PREVIOUS_STARTER_CATALOGUE) => {
            // Migrate only the exact, untouched previous bundled starter. Custom edits
            // are never replaced. If writing is interrupted, the missing file is seeded
            // on the next launch from the bundled catalogue.
            fs::remove_file(&catalogue_path)
                .map_err(|error| format!("Could not migrate the built-in starter catalogue: {error}"))?;
            write_new_file(&catalogue_path, BUILTIN_EXAMPLE_CATALOGUE)
                .map_err(|error| format!("Could not write migrated starter catalogue: {error}"))?;
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            write_new_file(&catalogue_path, BUILTIN_EXAMPLE_CATALOGUE)
                .map_err(|error| format!("Could not write built-in example catalogue: {error}"))?;
        }
        Err(error) => return Err(format!("Could not inspect built-in example catalogue: {error}")),
    }

    Ok(())
}

/// Compares file text ignoring Windows/Unix line-ending differences.
fn same_text(left: &str, right: &str) -> bool {
    left.replace("\r\n", "\n").trim_end() == right.replace("\r\n", "\n").trim_end()
}

fn write_new_file(path: &Path, contents: &str) -> std::io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(contents.as_bytes())?;
    file.sync_all()
}

fn read_bounded_plugin_text(root: &Path, path: &Path, limit: u64) -> Result<String, String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!("{}: symbolic links and non-regular manifest files are not permitted", path.display()));
    }
    let canonical_root = root.canonicalize().map_err(|error| format!("{}: {error}", root.display()))?;
    let canonical_path = path.canonicalize().map_err(|error| format!("{}: {error}", path.display()))?;
    if !canonical_path.starts_with(&canonical_root) {
        return Err(format!("{}: resolved path escapes the plugin directory", path.display()));
    }
    let file = fs::File::open(&canonical_path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut text = String::new();
    file.take(limit + 1)
        .read_to_string(&mut text)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if text.len() as u64 > limit {
        return Err(format!("{}: file exceeds the {} byte safety limit", path.display(), limit));
    }
    Ok(text)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PluginDependency {
    id: String,
    version: String,
}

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
    #[serde(default)]
    dependencies: Vec<PluginDependency>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DependencySummary {
    id: String,
    requirement: String,
    status: String,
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
    dependency_status: String,
    dependencies: Vec<DependencySummary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginList {
    plugins: Vec<PluginSummary>,
    pub catalogue: Vec<CatalogueEntry>,
    load_order: Vec<String>,
    errors: Vec<String>,
}

#[derive(Debug)]
struct DiscoveredPlugin {
    summary: PluginSummary,
    catalogue_files: Vec<String>,
    directory: PathBuf,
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

fn parse_manifest(text: &str, app_version: &str) -> Result<DiscoveredPlugin, String> {
    let manifest: PluginManifest = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if manifest.schema_version != 1 {
        return Err(format!("Unsupported manifest schema: {}", manifest.schema_version));
    }
    if manifest.dependencies.len() > MAX_PLUGIN_DEPENDENCIES {
        return Err(format!("Plugin declares more than {MAX_PLUGIN_DEPENDENCIES} dependencies"));
    }
    if manifest.catalogue_files.len() > MAX_CATALOGUE_FILES_PER_PLUGIN {
        return Err(format!("Plugin may declare at most {MAX_CATALOGUE_FILES_PER_PLUGIN} catalogue file"));
    }
    if !valid_plugin_id(&manifest.id) {
        return Err("Plugin ID must be dot-separated lowercase ASCII identifiers".into());
    }
    if manifest.name.trim().is_empty() {
        return Err("Plugin name must be provided".into());
    }
    semver::Version::parse(&manifest.version).map_err(|e| format!("Invalid plugin version: {e}"))?;
    let requirement = semver::VersionReq::parse(&manifest.bifrost_version)
        .map_err(|e| format!("Invalid Bifrost version requirement: {e}"))?;
    let current = semver::Version::parse(app_version).map_err(|e| e.to_string())?;
    let status = if requirement.matches(&current) { "compatible" } else { "incompatible" };

    let mut dependency_ids = BTreeSet::new();
    let mut dependencies = Vec::with_capacity(manifest.dependencies.len());
    for dependency in manifest.dependencies {
        if !valid_plugin_id(&dependency.id) {
            return Err(format!("Invalid dependency plugin ID: {}", dependency.id));
        }
        if dependency.id == manifest.id {
            return Err("A plugin cannot depend on itself".into());
        }
        if !dependency_ids.insert(dependency.id.clone()) {
            return Err(format!("Duplicate dependency declaration: {}", dependency.id));
        }
        semver::VersionReq::parse(&dependency.version)
            .map_err(|e| format!("Invalid version requirement for {}: {e}", dependency.id))?;
        dependencies.push(DependencySummary {
            id: dependency.id,
            requirement: dependency.version,
            status: "pending".into(),
        });
    }
    dependencies.sort_by(|a, b| a.id.cmp(&b.id));

    Ok(DiscoveredPlugin {
        summary: PluginSummary {
            id: manifest.id,
            name: manifest.name,
            version: manifest.version,
            description: manifest.description,
            status: status.into(),
            enabled: true,
            catalogue_file_count: manifest.catalogue_files.len(),
            dependency_status: "pending".into(),
            dependencies,
        },
        catalogue_files: manifest.catalogue_files,
        directory: PathBuf::new(),
    })
}

fn resolve_dependencies(plugins: &mut [DiscoveredPlugin]) -> Vec<String> {
    let mut id_counts = BTreeMap::<String, usize>::new();
    for plugin in plugins.iter() {
        *id_counts.entry(plugin.summary.id.clone()).or_default() += 1;
    }

    let mut unique = BTreeMap::<String, usize>::new();
    for index in 0..plugins.len() {
        let plugin_id = plugins[index].summary.id.clone();
        if id_counts[&plugin_id] == 1 {
            unique.insert(plugin_id, index);
        } else {
            plugins[index].summary.dependency_status = "duplicate".into();
        }
    }

    let snapshots = unique.iter().map(|(id, index)| {
        let summary = &plugins[*index].summary;
        (id.clone(), (summary.enabled, summary.status.clone(), summary.version.clone()))
    }).collect::<BTreeMap<_, _>>();

    let mut eligible = BTreeSet::new();
    for (id, index) in &unique {
        let plugin = &mut plugins[*index];
        if !plugin.summary.enabled || plugin.summary.status != "compatible" {
            plugin.summary.dependency_status = "blocked".into();
            continue;
        }

        let mut valid = true;
        for dependency in &mut plugin.summary.dependencies {
            match snapshots.get(&dependency.id) {
                None => {
                    dependency.status = if id_counts.contains_key(&dependency.id) {
                        "duplicate"
                    } else {
                        "missing"
                    }.into();
                    valid = false;
                }
                Some((enabled, status, target_version)) => {
                    if !enabled {
                        dependency.status = "disabled".into();
                        valid = false;
                    } else if status != "compatible" {
                        dependency.status = "incompatible".into();
                        valid = false;
                    } else {
                        let requirement = semver::VersionReq::parse(&dependency.requirement)
                            .expect("dependency requirements were validated during parsing");
                        let version = semver::Version::parse(target_version)
                            .expect("plugin versions were validated during parsing");
                        if requirement.matches(&version) {
                            dependency.status = "satisfied".into();
                        } else {
                            dependency.status = "version-mismatch".into();
                            valid = false;
                        }
                    }
                }
            }
        }
        if valid {
            eligible.insert(id.clone());
        } else {
            plugin.summary.dependency_status = "blocked".into();
        }
    }

    // Propagate blocked dependencies until the remaining set is closed over its requirements.
    loop {
        let mut remove = Vec::new();
        for id in &eligible {
            let index = unique[id];
            if plugins[index].summary.dependencies.iter().any(|dependency| {
                !eligible.contains(&dependency.id)
            }) {
                remove.push(id.clone());
            }
        }
        if remove.is_empty() {
            break;
        }
        for id in remove {
            eligible.remove(&id);
            let index = unique[&id];
            plugins[index].summary.dependency_status = "blocked".into();
            for dependency in &mut plugins[index].summary.dependencies {
                if dependency.status == "satisfied" && !eligible.contains(&dependency.id) {
                    dependency.status = "blocked".into();
                }
            }
        }
    }

    // Kahn's algorithm gives a deterministic dependency-first load order.
    let mut indegree = BTreeMap::<String, usize>::new();
    let mut dependents = BTreeMap::<String, Vec<String>>::new();
    for id in &eligible {
        let index = unique[id];
        let dependencies = plugins[index].summary.dependencies.iter()
            .filter(|dependency| eligible.contains(&dependency.id))
            .collect::<Vec<_>>();
        indegree.insert(id.clone(), dependencies.len());
        for dependency in dependencies {
            dependents.entry(dependency.id.clone()).or_default().push(id.clone());
        }
    }
    for values in dependents.values_mut() {
        values.sort();
    }

    let mut ready = indegree.iter()
        .filter(|(_, degree)| **degree == 0)
        .map(|(id, _)| id.clone())
        .collect::<BTreeSet<_>>();
    let mut order = Vec::with_capacity(eligible.len());
    while let Some(id) = ready.pop_first() {
        order.push(id.clone());
        if let Some(children) = dependents.get(&id) {
            for child in children {
                if let Some(degree) = indegree.get_mut(child) {
                    *degree -= 1;
                    if *degree == 0 {
                        ready.insert(child.clone());
                    }
                }
            }
        }
    }

    let ordered = order.iter().cloned().collect::<BTreeSet<_>>();
    for id in eligible.difference(&ordered) {
        let index = unique[id];
        plugins[index].summary.dependency_status = "cycle".into();
        for dependency in &mut plugins[index].summary.dependencies {
            if eligible.contains(&dependency.id) && !ordered.contains(&dependency.id) {
                dependency.status = "cycle".into();
            }
        }
    }
    for id in &order {
        let index = unique[id];
        plugins[index].summary.dependency_status = "satisfied".into();
    }
    order
}

pub fn discover_plugins(
    directory: &Path,
    app_version: &str,
    disabled: &Disabled,
) -> Result<PluginList, String> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(PluginList { plugins: vec![], catalogue: vec![], load_order: vec![], errors: vec![] });
        }
        Err(e) => return Err(e.to_string()),
    };
    let mut plugins = Vec::new();
    let mut errors = Vec::new();
    let mut directories = entries.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    if directories.len() > MAX_PLUGIN_DIRECTORIES {
        return Err(format!("Plugin directory exceeds the {MAX_PLUGIN_DIRECTORIES} entry safety limit"));
    }
    directories.sort_by_key(|entry| entry.file_name());

    for entry in directories {
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => {}
            Ok(_) => continue,
            Err(error) => {
                errors.push(format!("{}: {error}", entry.path().display()));
                continue;
            }
        }
        let path = entry.path().join("plugin.json");
        match read_bounded_plugin_text(&entry.path(), &path, MAX_PLUGIN_MANIFEST_BYTES)
            .and_then(|text| parse_manifest(&text, app_version))
        {
            Ok(mut plugin) => {
                plugin.summary.enabled = !disabled.contains(&plugin.summary.id);
                plugin.directory = entry.path();
                plugins.push(plugin);
            }
            Err(error) => errors.push(format!("{}: {error}", path.display())),
        }
    }

    let load_order = resolve_dependencies(&mut plugins);
    let loadable = load_order.iter().cloned().collect::<BTreeSet<_>>();
    let mut catalogue = Vec::new();
    for plugin in &plugins {
        if loadable.contains(&plugin.summary.id) {
            // Duplicate IDs are excluded from load_order, so only unique plugin IDs contribute.
            match catalogue::read_plugin_catalogue(
                &plugin.directory,
                &plugin.catalogue_files,
                &plugin.summary.id,
            ) {
                Ok(entries) => catalogue.extend(entries),
                Err(error) => errors.push(format!("{}: {error}", plugin.summary.id)),
            }
        }
    }

    let mut summaries = plugins.into_iter().map(|plugin| plugin.summary).collect::<Vec<_>>();
    summaries.sort_by(|a, b| a.id.cmp(&b.id));
    catalogue::remove_duplicate_ids(&mut catalogue, &mut errors);
    errors.sort();
    Ok(PluginList { plugins: summaries, catalogue, load_order, errors })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plugin(id: &str, version: &str, dependencies: Vec<(&str, &str)>) -> DiscoveredPlugin {
        DiscoveredPlugin {
            summary: PluginSummary {
                id: id.into(), name: id.into(), version: version.into(), description: String::new(),
                status: "compatible".into(), enabled: true, catalogue_file_count: 0,
                dependency_status: "pending".into(),
                dependencies: dependencies.into_iter().map(|(id, requirement)| DependencySummary {
                    id: id.into(), requirement: requirement.into(), status: "pending".into(),
                }).collect(),
            },
            catalogue_files: vec![],
            directory: PathBuf::new(),
        }
    }

    #[test]
    fn rejects_oversized_plugin_manifests() {
        let root = std::env::temp_dir().join(format!("bifrost-plugin-manifest-limit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("plugin")).unwrap();
        fs::write(root.join("plugin/plugin.json"), vec![b' '; (MAX_PLUGIN_MANIFEST_BYTES + 1) as usize]).unwrap();
        let result = discover_plugins(&root, "0.1.0", &Disabled::new()).unwrap();
        assert!(result.errors.iter().any(|error| error.contains("safety limit")));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_manifests_with_too_many_dependencies_or_catalogue_files() {
        let manifest = format!(r#"{{"schemaVersion":1,"id":"addon","name":"Addon","version":"1.0.0","description":"","bifrostVersion":"^0.1.0","catalogueFiles":[],"dependencies":[{}]}}"#, vec![r#"{"id":"base","version":"*"}"#; MAX_PLUGIN_DEPENDENCIES + 1].join(","));
        assert!(parse_manifest(&manifest, "0.1.0").unwrap_err().contains("dependencies"));
        let manifest = r#"{"schemaVersion":1,"id":"addon","name":"Addon","version":"1.0.0","description":"","bifrostVersion":"^0.1.0","catalogueFiles":["catalogue/packages.json","catalogue/packages.json"]}"#;
        assert!(parse_manifest(manifest, "0.1.0").unwrap_err().contains("catalogue file"));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_plugin_manifest_symlink_even_when_target_is_inside_plugin_directory() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!("bifrost-plugin-internal-symlink-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let plugin_dir = root.join("plugins/addon");
        fs::create_dir_all(&plugin_dir).unwrap();
        fs::write(
            plugin_dir.join("manifest.json"),
            r#"{"schemaVersion":1,"id":"addon","name":"Addon","version":"1.0.0","description":"","bifrostVersion":"^0.1.0","catalogueFiles":[]}"#,
        ).unwrap();
        symlink(plugin_dir.join("manifest.json"), plugin_dir.join("plugin.json")).unwrap();
        let result = discover_plugins(&root.join("plugins"), "0.1.0", &Disabled::new()).unwrap();
        assert!(result.errors.iter().any(|error| error.contains("symbolic links")), "{:?}", result.errors);
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn rejects_plugin_manifest_symlink_escaping_plugin_directory() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!("bifrost-plugin-symlink-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let plugin_dir = root.join("plugins/addon");
        let outside = root.join("outside");
        fs::create_dir_all(&plugin_dir).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(
            outside.join("plugin.json"),
            r#"{"schemaVersion":1,"id":"addon","name":"Addon","version":"1.0.0","description":"","bifrostVersion":"^0.1.0","catalogueFiles":[]}"#,
        ).unwrap();
        symlink(outside.join("plugin.json"), plugin_dir.join("plugin.json")).unwrap();
        let result = discover_plugins(&root.join("plugins"), "0.1.0", &Disabled::new()).unwrap();
        assert!(result.errors.iter().any(|error| error.contains("escapes the plugin directory") || error.contains("symbolic links")));
        assert!(result.plugins.is_empty());
        let _ = fs::remove_dir_all(root);
    }


    #[test]
    fn seeds_builtin_example_catalogue_without_overwriting_existing_plugin() {
        let root = std::env::temp_dir().join(format!("bifrost-builtin-seed-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        seed_builtin_example_plugin(&root).unwrap();
        let manifest = fs::read_to_string(root.join("example/plugin.json")).unwrap();
        assert!(manifest.contains("\"id\"") && manifest.contains("\"example\""));
        let catalogue = fs::read_to_string(root.join("example/catalogue/packages.json")).unwrap();
        assert!(catalogue.contains("developer.git.git"));

        fs::write(root.join("example/plugin.json"), "user-owned").unwrap();
        seed_builtin_example_plugin(&root).unwrap();
        assert_eq!(
            fs::read_to_string(root.join("example/plugin.json")).unwrap(),
            "user-owned"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn migrates_only_the_untouched_legacy_starter_catalogue() {
        let root = std::env::temp_dir().join(format!("bifrost-starter-migration-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let plugin_directory = root.join("example");
        let catalogue_directory = plugin_directory.join("catalogue");
        fs::create_dir_all(&catalogue_directory).unwrap();
        fs::write(plugin_directory.join("plugin.json"), BUILTIN_EXAMPLE_MANIFEST).unwrap();
        fs::write(catalogue_directory.join("packages.json"), LEGACY_STARTER_CATALOGUE).unwrap();

        seed_builtin_example_plugin(&root).unwrap();
        let migrated = fs::read_to_string(catalogue_directory.join("packages.json")).unwrap();
        assert!(migrated.contains("developer.github.desktop"));
        assert!(migrated.contains("gaming.platform.steam"));

        fs::write(catalogue_directory.join("packages.json"), "customized catalogue").unwrap();
        seed_builtin_example_plugin(&root).unwrap();
        assert_eq!(
            fs::read_to_string(catalogue_directory.join("packages.json")).unwrap(),
            "customized catalogue"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn repairs_an_interrupted_builtin_seed_without_overwriting_existing_catalogue_data() {
        let root = std::env::temp_dir().join(format!("bifrost-builtin-repair-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let plugin_directory = root.join("example");
        let catalogue_directory = plugin_directory.join("catalogue");
        fs::create_dir_all(&catalogue_directory).unwrap();
        fs::write(plugin_directory.join("plugin.json"), BUILTIN_EXAMPLE_MANIFEST).unwrap();

        seed_builtin_example_plugin(&root).unwrap();
        let catalogue_path = catalogue_directory.join("packages.json");
        let seeded = fs::read_to_string(&catalogue_path).unwrap();
        assert!(seeded.contains("developer.git.git"));

        fs::write(&catalogue_path, "user catalogue").unwrap();
        seed_builtin_example_plugin(&root).unwrap();
        assert_eq!(fs::read_to_string(&catalogue_path).unwrap(), "user catalogue");
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn refuses_to_seed_through_a_symlinked_plugin_root() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!("bifrost-builtin-root-{}", std::process::id()));
        let outside = root.with_extension("outside");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
        fs::create_dir_all(&outside).unwrap();
        symlink(&outside, &root).unwrap();
        assert!(seed_builtin_example_plugin(&root).is_err());
        assert!(!outside.join("example").exists());
        let _ = fs::remove_file(&root);
        let _ = fs::remove_dir_all(outside);
    }

    #[test]
    fn discovers_example_catalogue_without_dependencies() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples/plugins");
        let list = discover_plugins(&directory, "0.1.0", &Disabled::new()).unwrap();
        assert!(list.errors.is_empty(), "{:?}", list.errors);
        assert_eq!(list.plugins.len(), 1);
        assert_eq!(list.catalogue.len(), 15);
        assert!(list.catalogue.iter().any(|entry| entry.id == "developer.github.desktop"));
        assert!(list.catalogue.iter().any(|entry| entry.id == "developer.github.cli"));
        assert_eq!(list.load_order, vec!["example"]);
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
        assert!(list.load_order.is_empty());
    }

    #[test]
    fn resolves_dependencies_in_dependency_first_order() {
        let mut plugins = vec![
            plugin("addon", "1.0.0", vec![("base", "^1.0")]),
            plugin("base", "1.2.0", vec![]),
        ];
        let order = resolve_dependencies(&mut plugins);
        assert_eq!(order, vec!["base", "addon"]);
        assert!(plugins.iter().all(|item| item.summary.dependency_status == "satisfied"));
    }

    #[test]
    fn blocks_missing_disabled_and_incompatible_dependencies() {
        let mut missing = vec![plugin("addon", "1.0.0", vec![("absent", "^1")])];
        assert!(resolve_dependencies(&mut missing).is_empty());
        assert_eq!(missing[0].summary.dependencies[0].status, "missing");

        let mut disabled = vec![plugin("base", "1.0.0", vec![]), plugin("addon", "1.0.0", vec![("base", "^1")])];
        disabled[0].summary.enabled = false;
        assert!(resolve_dependencies(&mut disabled).is_empty());
        assert_eq!(disabled[1].summary.dependencies[0].status, "disabled");

        let mut incompatible = vec![plugin("base", "1.0.0", vec![]), plugin("addon", "1.0.0", vec![("base", "^1")])];
        incompatible[0].summary.status = "incompatible".into();
        assert!(resolve_dependencies(&mut incompatible).is_empty());
        assert_eq!(incompatible[1].summary.dependencies[0].status, "incompatible");
    }

    #[test]
    fn blocks_version_mismatches_and_transitive_failures() {
        let mut plugins = vec![
            plugin("base", "2.0.0", vec![]),
            plugin("middle", "1.0.0", vec![("base", "^1")]),
            plugin("top", "1.0.0", vec![("middle", "^1")]),
        ];
        // The independent base plugin remains loadable; only the plugins whose
        // dependency chain is unsatisfied must be excluded.
        assert_eq!(resolve_dependencies(&mut plugins), vec!["base"]);
        assert_eq!(plugins[1].summary.dependencies[0].status, "version-mismatch");
        assert_eq!(plugins[1].summary.dependency_status, "blocked");
        assert_eq!(plugins[2].summary.dependency_status, "blocked");
    }

    #[test]
    fn detects_dependency_cycles() {
        let mut plugins = vec![
            plugin("alpha", "1.0.0", vec![("beta", "^1")]),
            plugin("beta", "1.0.0", vec![("alpha", "^1")]),
        ];
        assert!(resolve_dependencies(&mut plugins).is_empty());
        assert!(plugins.iter().all(|item| item.summary.dependency_status == "cycle"));
    }

    #[test]
    fn rejects_invalid_and_duplicate_dependency_declarations() {
        let manifest = r#"{"schemaVersion":1,"id":"addon","name":"Addon","version":"1.0.0","description":"","bifrostVersion":"^0.1.0","catalogueFiles":[],"dependencies":[{"id":"base","version":"^1"},{"id":"base","version":"^2"}]}"#;
        assert!(parse_manifest(manifest, "0.1.0").unwrap_err().contains("Duplicate dependency"));
        let invalid = manifest.replace("\"base\"", "\"Bad ID\"");
        assert!(parse_manifest(&invalid, "0.1.0").is_err());
    }

    #[test]
    fn reports_incompatible_bifrost_version() {
        let manifest = r#"{"schemaVersion":1,"id":"example","name":"Example","version":"1.0.0","description":"","bifrostVersion":"^0.1.0","catalogueFiles":[]}"#;
        assert_eq!(parse_manifest(manifest, "0.2.0").unwrap().summary.status, "incompatible");
    }
}

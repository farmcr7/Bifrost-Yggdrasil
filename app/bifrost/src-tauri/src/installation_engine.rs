use crate::{catalogue, package_managers, plugins, state};
use serde::{Deserialize, Serialize};
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationStepPreview {
    pub package_id: String,
    pub package_name: String,
    pub package_version: Option<String>,
    pub manager: String,
    #[serde(default = "default_mapping_verification_status")]
    pub mapping_verification_status: String,
    pub executable: String,
    pub arguments: Vec<String>,
    pub command_preview: String,
    pub status: String,
    pub note: String,
    pub reasons: Vec<String>,
}

fn default_mapping_verification_status() -> String { "unverified".into() }

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationPreview {
    pub target_platform: String,
    pub target_architecture: String,
    pub install_order: Vec<String>,
    pub steps: Vec<InstallationStepPreview>,
    pub blocked_packages: Vec<String>,
    pub warnings: Vec<String>,
    pub limitations: Vec<String>,
    pub execution_enabled: bool,
}

#[tauri::command]
pub async fn preview_installation(
    app: tauri::AppHandle,
    selected_ids: Vec<String>,
    target_platform: String,
    target_architecture: String,
) -> Result<InstallationPreview, String> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?
        .join("plugins");
    let state_file = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?
        .join("plugin-state.json");
    plugins::seed_builtin_example_plugin(&directory)?;
    let disabled = state::load(&state_file)?;
    let discovered = plugins::discover_plugins(
        &directory,
        env!("CARGO_PKG_VERSION"),
        &disabled,
    )?;
    let plan = catalogue::resolve_package_plan(
        &discovered.catalogue,
        &selected_ids,
        &target_platform,
        &target_architecture,
    )?;
    if !plan.errors.is_empty() {
        return Err(plan.errors.join("; "));
    }

    let report = package_managers::detect_package_managers().await?;
    if plan.target_platform != report.platform || plan.target_architecture != report.architecture {
        return Err(format!(
            "Installation previews are restricted to the current host ({} / {}), not {} / {}",
            report.platform, report.architecture, plan.target_platform, plan.target_architecture
        ));
    }
    let mut steps = Vec::new();
    let mut blocked_packages = Vec::new();

    for package_id in &plan.install_order {
        let item = plan.items.iter().find(|item| &item.id == package_id)
            .ok_or_else(|| format!("Resolved package disappeared from plan: {package_id}"))?;
        if item.status != "ready" {
            blocked_packages.push(item.id.clone());
            steps.push(InstallationStepPreview {
                package_id: item.id.clone(),
                package_name: item.name.clone(),
                package_version: item.version.clone(),
                manager: String::new(),
                mapping_verification_status: "unverified".into(),
                executable: String::new(),
                arguments: Vec::new(),
                command_preview: String::new(),
                status: "blocked_by_plan".into(),
                note: "The package resolver did not mark this package ready.".into(),
                reasons: item.reasons.clone(),
            });
            continue;
        }

        let mut selected_method = None;
        let mut available_unsupported_method = None;
        for method in &item.install_methods {
            let Some(manager) = report.managers.iter().find(|manager| {
                manager.id == method.manager && manager.available
            }) else {
                continue;
            };
            match adapter_arguments(&method.manager, &method.package_id) {
                Ok(arguments) => {
                    selected_method = Some((method, manager, arguments));
                    break;
                }
                Err(reason) => {
                    if available_unsupported_method.is_none() {
                        available_unsupported_method = Some((method, manager, reason));
                    }
                }
            }
        }

        if let Some((method, manager, arguments)) = selected_method {
            let command_preview = std::iter::once(manager.executable.clone())
                .chain(arguments.iter().map(|argument| display_argument(argument)))
                .collect::<Vec<_>>()
                .join(" ");
            steps.push(InstallationStepPreview {
                package_id: item.id.clone(),
                package_name: item.name.clone(),
                package_version: item.version.clone(),
                manager: method.manager.clone(),
                mapping_verification_status: method.verification_status.clone(),
                executable: manager.executable.clone(),
                arguments,
                command_preview,
                status: "preview_ready".into(),
                note: "Preview only. This command has not been executed.".into(),
                reasons: item.reasons.clone(),
            });
        } else if let Some((method, manager, reason)) = available_unsupported_method {
            blocked_packages.push(item.id.clone());
            steps.push(InstallationStepPreview {
                package_id: item.id.clone(),
                package_name: item.name.clone(),
                package_version: item.version.clone(),
                manager: method.manager.clone(),
                mapping_verification_status: method.verification_status.clone(),
                executable: manager.executable.clone(),
                arguments: Vec::new(),
                command_preview: String::new(),
                status: "blocked_unsupported_adapter".into(),
                note: reason,
                reasons: item.reasons.clone(),
            });
        } else {
            blocked_packages.push(item.id.clone());
            steps.push(InstallationStepPreview {
                package_id: item.id.clone(),
                package_name: item.name.clone(),
                package_version: item.version.clone(),
                manager: String::new(),
                mapping_verification_status: "unverified".into(),
                executable: String::new(),
                arguments: Vec::new(),
                command_preview: String::new(),
                status: "blocked_no_available_manager".into(),
                note: "No declared installation method has an executable detected on this system.".into(),
                reasons: item.reasons.clone(),
            });
        }
    }

    Ok(InstallationPreview {
        target_platform: plan.target_platform,
        target_architecture: plan.target_architecture,
        install_order: plan.install_order,
        steps,
        blocked_packages,
        warnings: plan.warnings,
        limitations: vec![
            "This is a non-executing preview. No process is spawned and no software is installed.".into(),
            "Executable presence does not verify package availability, repository trust, permissions, or publisher identity.".into(),
            "Declared catalogue versions are descriptive metadata; generated package-manager arguments do not pin an exact version yet.".into(),
            "Commands are represented as an executable plus argument vector; no shell command string is ever executed.".into(),
            "Execution, elevation, cancellation, logging, rollback policy, and explicit per-plan approval are not implemented yet.".into(),
        ],
        execution_enabled: false,
    })
}

fn adapter_arguments(manager: &str, package_id: &str) -> Result<Vec<String>, String> {
    if package_id.is_empty()
        || package_id.chars().any(|character| character.is_whitespace() || character.is_control())
    {
        return Err("Package identifier contains unsupported characters".into());
    }
    let arguments = match manager {
        "winget" => vec!["install", "--id", package_id, "--exact", "--accept-source-agreements", "--accept-package-agreements"],
        "apt" => vec!["install", "--", package_id],
        "dnf" => vec!["install", "--", package_id],
        "pacman" => vec!["-S", "--", package_id],
        "zypper" => vec!["install", "--", package_id],
        "snap" => vec!["install", package_id],
        "brew" => vec!["install", package_id],
        "flatpak" => return Err("Flatpak installation requires an explicit trusted remote policy and is not previewed yet".into()),
        _ => return Err(format!("Unsupported package manager adapter: {manager}")),
    };
    Ok(arguments.into_iter().map(str::to_owned).collect())
}

fn display_argument(argument: &str) -> String {
    if argument.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"-_./".contains(&byte)) {
        argument.to_owned()
    } else {
        format!("{:?}", argument)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_preview_steps_default_mapping_confidence_to_unverified() {
        let legacy = serde_json::json!({
            "packageId": "developer.git.git",
            "packageName": "Git",
            "packageVersion": null,
            "manager": "winget",
            "executable": "winget.exe",
            "arguments": ["install", "--id", "Git.Git"],
            "commandPreview": "winget.exe install --id Git.Git",
            "status": "preview_ready",
            "note": "Preview only",
            "reasons": []
        });
        let step: InstallationStepPreview = serde_json::from_value(legacy).unwrap();
        assert_eq!(step.mapping_verification_status, "unverified");
    }

    #[test]
    fn preview_step_preserves_explicit_mapping_confidence() {
        let step = InstallationStepPreview {
            package_id: "developer.git.git".into(),
            package_name: "Git".into(),
            package_version: None,
            manager: "winget".into(),
            mapping_verification_status: "catalogue-listed".into(),
            executable: "winget.exe".into(),
            arguments: vec!["install".into(), "--id".into(), "Git.Git".into()],
            command_preview: "winget.exe install --id Git.Git".into(),
            status: "preview_ready".into(),
            note: "Preview only".into(),
            reasons: Vec::new(),
        };
        let encoded = serde_json::to_value(step).unwrap();
        assert_eq!(encoded["mappingVerificationStatus"], "catalogue-listed");
    }

    #[test]
    fn adapters_produce_argument_vectors_without_shell_interpolation() {
        let arguments = adapter_arguments("winget", "Git.Git").unwrap();
        assert_eq!(arguments, vec![
            "install", "--id", "Git.Git", "--exact",
            "--accept-source-agreements", "--accept-package-agreements"
        ]);
        assert_eq!(adapter_arguments("apt", "git").unwrap(), vec!["install", "--", "git"]);
    }

    #[test]
    fn skips_available_but_unsupported_method_when_a_later_adapter_is_supported() {
        let methods = vec![
            catalogue::InstallMethodSummary {
                manager: "flatpak".into(),
                package_id: "org.example.App".into(),
                verification_status: "unverified".into(),
            },
            catalogue::InstallMethodSummary {
                manager: "pacman".into(),
                package_id: "example-app".into(),
                verification_status: "repository-confirmed".into(),
            },
        ];
        let managers = vec![
            package_managers::PackageManagerStatus {
                id: "flatpak".into(),
                name: "Flatpak".into(),
                available: true,
                executable: "/usr/bin/flatpak".into(),
                note: String::new(),
            },
            package_managers::PackageManagerStatus {
                id: "pacman".into(),
                name: "Pacman".into(),
                available: true,
                executable: "/usr/bin/pacman".into(),
                note: String::new(),
            },
        ];

        let mut selected = None;
        for method in &methods {
            let Some(manager) = managers.iter().find(|manager| {
                manager.id == method.manager && manager.available
            }) else {
                continue;
            };
            if let Ok(arguments) = adapter_arguments(&method.manager, &method.package_id) {
                selected = Some((method.manager.as_str(), manager.executable.as_str(), arguments));
                break;
            }
        }

        let (manager, executable, arguments) = selected.expect("pacman adapter should be selected");
        assert_eq!(manager, "pacman");
        assert_eq!(executable, "/usr/bin/pacman");
        assert_eq!(arguments, vec!["-S", "--", "example-app"]);
    }

    #[test]
    fn package_ids_with_whitespace_or_control_characters_are_rejected() {
        assert!(adapter_arguments("apt", "bad package").is_err());
        assert!(adapter_arguments("apt", "bad\npackage").is_err());
    }

    #[test]
    fn unsupported_and_untrusted_flatpak_paths_are_not_generated() {
        assert!(adapter_arguments("flatpak", "org.example.App").is_err());
        assert!(adapter_arguments("unknown", "package").is_err());
    }

    #[test]
    fn shell_metacharacters_are_not_interpreted_as_commands() {
        let arguments = adapter_arguments("apt", "git;echo-owned").unwrap();
        assert_eq!(arguments.last().unwrap(), "git;echo-owned");
        assert_eq!(arguments.len(), 3);
    }
}

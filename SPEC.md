# Bifrost Yggdrasil — Project Specification

> **Product name:** Bifrost Yggdrasil  
> **Short name:** Bifrost  
> **Developer identity:** Hugin  
> **Tagline:** One System. Every Possibility.

This document is the single source of truth for the project's approved decisions, scope, architecture, safety requirements, and implementation status. Read it before making significant changes. Update it whenever the user approves a meaningful decision or a feature is implemented. Testing is intentionally deferred until the first-release validation phase; implementation documentation must not imply that unrun tests have passed.

---

## 1. Project Vision

Bifrost Yggdrasil is a free, open-source desktop application that helps users prepare a computer after installing Windows or Linux. It detects the operating system and hardware, identifies useful applications and development tools, and helps users install a suitable software environment.

The project aims to serve ordinary users, developers, and gamers through one extensible application.

Bifrost is intended to make system setup easier, not to promise that every possible configuration or tool can be installed automatically.

## 2. Platforms and User Interface

### Target platforms
- Windows 10 and Windows 11.
- Linux distributions, subject to supported packaging and package-manager availability.

### Interface
- Desktop graphical user interface (GUI).
- Command-line interface (CLI) / terminal mode.
- The GUI and CLI should use the same underlying core logic where practical.

### Operating-system detection
Bifrost should detect:
- Operating system and version.
- Linux distribution and available package manager, where applicable.
- Hardware information relevant to recommendations.
- Installed applications and tools where reliable detection is possible.

Package-management mechanisms should be selected according to the host system:
- Windows: WinGet and appropriate native Windows mechanisms.
- Linux: APT, DNF, Pacman, Zypper, or other explicitly supported managers.

Do not assume every package manager or distribution is supported until implementation and testing confirm it.

## 3. Main Capabilities

### 3.1 System analysis and installation planning
- Scan relevant hardware and operating-system information.
- Detect installed applications and development tools where possible.
- Identify missing or outdated supported tools.
- Recommend software based on the user's selected profile and system.
- Present a proposed installation plan before making changes.
- Let the user customize the plan.

### 3.2 User approval and execution
- Ask for explicit user approval before installing, updating, or changing system components.
- Request elevated permissions only when required.
- Show progress and the current operation.
- Record errors and useful diagnostic information.
- Verify whether each installation succeeded when verification is available.
- Continue with independent items after an individual item fails.
- Never silently perform destructive operations.

### 3.3 Updates
- Support updating catalogue applications when the relevant package source and mechanism support it.
- Explain when an update cannot be performed through Bifrost.

### 3.4 Backup and restore
Backup/restore scope includes Bifrost's own settings, selected software lists, and profile/configuration data.
- Do not claim that Bifrost can back up or restore every setting belonging to every external application.
- Clearly communicate what is included in a backup.
- Validate backup data before restoring it.

### 3.5 Software catalogue and plugins
- Maintain an expandable software catalogue.
- Provide a plugin system so new software definitions or supported integrations can be added without rewriting the core engine.
- Plugin metadata and installation sources must be validated.
- Do not execute arbitrary scripts or commands supplied by untrusted sources.

## 4. Application Sections

### 4.1 Essential Applications
Provide categories such as:
- Web browsers.
- Compression and archive tools.
- Media players.
- Communication.
- Documents and PDF tools.
- Utilities.
- File management.
- Security tools.

Users should be able to:
- Select applications individually.
- Choose a predefined essential-applications bundle.
- Review and customize the selection before installation.

The general convenience goal is similar to Ninite, while Bifrost will have its own interface and architecture.

### 4.2 Developer Environment
Support curated development environments across:
- Web development.
- Mobile development.
- Desktop development.
- Backend development.
- AI / machine learning.
- Databases.
- Game development.
- DevOps.

Suggested profiles:
- Full Stack Developer.
- Flutter Developer.
- Python Developer.
- AI Engineer.
- Backend Developer.
- Frontend Developer.
- Game Developer.
- Desktop Developer.
- DevOps Engineer.

Profiles are recommendations and selectable bundles, not mandatory fixed installations. Users must be able to customize them.

### 4.3 Gaming Environment
Potential software and components include:

**Official GPU companion software**
- NVIDIA App.
- AMD Software: Adrenalin Edition.
- Intel Graphics Software.

**Gaming runtimes and components**
- DirectX components.
- Microsoft Visual C++ Redistributables.
- .NET Desktop Runtime.
- XNA components for applicable legacy games.
- Vulkan components where applicable and normally supplied through the relevant graphics driver/vendor installation.

**Gaming platforms**
- Steam.
- Epic Games.
- GOG.
- Ubisoft Connect.
- EA app.
- Xbox app.

**Gaming utilities**
- MSI Afterburner.
- RivaTuner Statistics Server (RTSS).
- Discord.
- OBS Studio.

**Approved GPU-driver policy**
- Bifrost does not directly install GPU drivers.
- It detects the GPU vendor/model when possible and may recommend the relevant official vendor application.
- The user decides whether to open or install the official vendor software.
- Bifrost must not independently download and install NVIDIA, AMD, or Intel GPU drivers.

### 4.4 Advanced Tools
Provide an extensible area for additional utilities and advanced software. Each item must have a clear description, compatibility information, source, and installation method.

## 5. Installation Modes

Offer three starting modes:
- **Basic**
- **Advanced**
- **Complete**

All modes must remain customizable before execution.

The Complete mode must not blindly install unrelated, incompatible, or unnecessary software. It should select only items relevant to the detected system and the user's choices, then show the final plan for approval.

## 6. Safety, Trust, and Permissions

These requirements are mandatory:
1. Do not execute arbitrary untrusted scripts or commands from the internet.
2. Prefer official vendor sources and trusted operating-system repositories/package managers.
3. Validate catalogue and plugin metadata.
4. Explain what an operation will change before asking for approval.
5. Obtain explicit user approval before system modifications.
6. Request administrator/root privileges only when needed.
7. Do not perform destructive actions silently.
8. Do not claim an installation succeeded without a suitable verification result.
9. Keep logs useful for troubleshooting while avoiding unnecessary collection of personal data.
10. Make compatibility limitations and failed operations clear to the user.

## 7. Approved Technology Architecture

The following technology choices have been approved conceptually. They are architectural decisions, not claims that the application has already been implemented or tested.

| Layer | Approved technology |
|---|---|
| Core engine | Rust |
| Desktop framework | Tauri 2 |
| Frontend framework | React |
| Frontend language | TypeScript |
| UI foundations | HTML and CSS |
| Local database | SQLite |
| Configuration | JSON and/or TOML |
| CLI | Rust |

### Distribution goals
- Windows installer/executable packages, such as supported installer formats.
- Linux packages such as DEB, RPM, or AppImage where supported by the build and distribution environment.
- End users should not need to install Rust, Node.js, or development tools merely to run the packaged Bifrost application.

Actual packaging formats and supported Linux distributions must be confirmed through implementation and testing.

## 8. Data and Local Storage

- Use SQLite for structured local application data.
- Use JSON and/or TOML for suitable configuration files.
- Keep user settings and software selections local unless a future, explicitly approved feature requires otherwise.
- Define backup and restore behavior clearly.
- Avoid storing secrets in plain-text configuration.

## 9. Development and Collaboration Rules

This project may be developed with assistance from multiple AI tools, including ChatGPT and Claude. No assistant should assume it can see another assistant's conversation, working directory, or uncommitted changes.

`SPEC.md` is the shared source of truth for approved project decisions.

### Mandatory workflow for every assistant/developer
1. Read the latest `SPEC.md` before significant work.
2. Inspect the current repository state and relevant files before editing.
3. Preserve approved decisions unless the user explicitly approves a change.
4. Do not assume another assistant's changes are visible.
5. Do not overwrite or discard another contributor's changes without reviewing them.
6. Documentation is mandatory: update SPEC.md immediately after every approved decision, architecture change, scope change, or meaningful implementation. Do not consider the task complete until the relevant documentation is updated.
7. Report which files were changed, what was implemented, what was tested, test results, and remaining issues.
8. Never describe a feature as implemented unless the code exists.
9. Never describe a feature as working unless it has been tested appropriately.
10. Use Git commits as checkpoints.
11. Do not use force-push or destructive Git operations without the user's explicit approval.

### Suggested handoff workflow
1. Contributor A reads the latest repository state and makes a focused change.
2. Contributor A runs appropriate checks and reports the results.
3. Contributor A commits the change and pushes it to the shared remote when authorized.
4. Contributor B fetches/pulls the latest changes before starting.
5. Contributor B checks `git status` and recent commits, then reviews the changed files.
6. Avoid simultaneous edits to the same files. Use branches and pull requests when useful.

GitHub is the intended shared remote, but a remote repository must not be assumed to exist until it has actually been created and configured.

## 10. Current Project Status

### Approved project identity
- Project name: **Bifrost Yggdrasil**.
- Short product name: **Bifrost**.
- Developer identity: **Hugin**.
- Tagline: **One System. Every Possibility.**

### Project foundation
- Initial Tauri 2 desktop application scaffold created under `app/bifrost`.
- React + TypeScript frontend scaffold created.
- Rust backend scaffold created.
- Initial Tauri desktop development window launched successfully.
- Frontend production build (`npm run build`) completed successfully.
- Rust backend compilation check (`cargo check`) completed successfully.
- Root `.gitignore` created.
- GitHub repository configured with `main` connected to `origin/main`.

### Implementation status
- Current application is an initial development scaffold, not a completed product.
- Initial read-only system discovery for Windows and Linux has been implemented on the current feature branch; local compilation and runtime verification are pending. Broader system analysis and recommendations are not implemented yet.
- Software catalogue and installation engine are not implemented yet.
- CLI is not implemented yet.
- Declarative plugin discovery, metadata catalogue contributions, enable/disable state, and plugin-to-plugin dependency resolution have an initial implementation; see Section 16 for exact scope and verification status.
- SQLite data layer is not implemented yet.
- Backup and restore are not implemented yet.
- Production release packaging has not been tested yet.
- No open-source licence has been selected.
## 11. Decisions Still Open

The following items require future discussion and explicit approval:
- Open-source licence.
- Detailed application catalogue and package identifiers.
- Plugin API, permissions, signing, and compatibility policy.
- Exact supported Linux distributions and package formats.
- Detailed UI/UX design and accessibility requirements.
- Update scheduling and notification behavior.
- Logging, telemetry, and privacy policy (default should avoid unnecessary telemetry).
- Release and versioning strategy.
- Automated testing and CI/CD design.

## 12. Official Reference Links

- Rust: https://www.rust-lang.org/
- Tauri 2: https://v2.tauri.app/
- Tauri prerequisites: https://v2.tauri.app/start/prerequisites/
- Ninite (general product inspiration): https://ninite.com/
- WinGet documentation: https://learn.microsoft.com/en-us/windows/package-manager/winget/
- NVIDIA App: https://www.nvidia.com/en-us/software/nvidia-app/
- AMD Software: Adrenalin Edition: https://www.amd.com/en/products/software/adrenalin.html
- Intel Graphics Software: https://www.intel.com/content/www/us/en/products/docs/discrete-gpus/arc/software/graphics-software.html

---

**Maintenance note:** Keep this file accurate and concise. Record approved decisions and verified implementation status; do not turn assumptions or suggestions into approved requirements.

## 13. Approved Architecture and Localization Decisions

### Modular Architecture
- Bifrost will use a Modular Architecture.
- The application will be organized into clearly separated modules with defined responsibilities.
- Modules will work together as one integrated application.
- The initial Rust Core will use a modular structure.
- Individual modules may be separated into independent Rust crates in the future when technically justified.
- Avoid unnecessary fragmentation into many small projects.

### Application Language and Localization
- English is the default and primary application language.
- Arabic is an optional language that users can select.
- Arabic interface support must include right-to-left (RTL) layout.
- All user-facing interface elements should support localization.
- The localization architecture should allow additional languages in the future.

### Documentation Synchronization
- SPEC.md is the authoritative source of truth for approved project decisions.
- Every approved decision must be documented before implementation begins.
- Every meaningful implementation must update its implementation status.
- Changed or superseded decisions must be documented accurately.
- ChatGPT, Claude, and all other contributors must follow these rules.
- Before completing a task, contributors must verify that relevant documentation is up to date.
- Never mark an unimplemented feature as implemented.
- Documentation updates must be included in the relevant Git commit.


## 14. Application Experience and System Architecture

This section records the approved high-level product experience, application organization, and platform architecture. These are approved design directions, not claims of completed implementation. Detailed specifications may evolve through documented decisions.

### 14.1 Main Application Navigation

The application is planned to include the following main sections:

1. Dashboard.
2. Essential Apps.
3. Developer Environment.
4. Gaming Environment.
5. Advanced Tools.
6. Software Catalogue.
7. Installation Manager.
8. Backup & Restore.
9. Plugins.
10. Settings.

The navigation should provide a consistent experience and allow users to access the main capabilities without unnecessary complexity.

### 14.2 Dashboard

The Dashboard should provide an overview of the computer and the application's current state.

Planned components:

- **System Overview:** Operating system, CPU, RAM, GPU, and storage information.
- **System Health:** Relevant system updates, missing supported components, last scan information, and useful alerts.
- **Quick Actions:** Shortcuts for system scanning, setting up development or gaming environments, accessing essential applications, and restoring backups.
- **Recent Activity:** Recent installations, updates, scans, and other relevant operations.
- **Recommendations:** Context-aware recommendations based on detected hardware, operating system, installed software, and user preferences.

Recommendations must remain transparent and must not trigger system modifications without user approval.

### 14.3 First-Run Experience and User Journey

The initial setup experience should follow these stages:

1. **Welcome:** Introduce Bifrost and present the available language selection. English is the default language; Arabic is optional.
2. **System Discovery:** Perform a read-only scan of relevant operating-system, hardware, installed-software, and package-manager information.
3. **System Analysis:** Present detected applications, missing supported components, available updates, compatibility concerns, and recommendations.
4. **Setup Preferences:** Let users select the application sections, software bundles, and individual applications they want.
5. **Installation Plan:** Present the proposed operations, requirements, compatibility information, estimated storage requirements where available, and required permissions.
6. **Execution:** Run only approved operations, display progress and logs, handle failures, and allow safe cancellation where possible.
7. **Setup Report:** Summarize successful, failed, and skipped operations, including relevant explanations and manual next steps.

The first-run experience should be optional after initial setup is completed. On subsequent launches, Bifrost should open the Dashboard directly while keeping setup and configuration features accessible.

**Approval boundary:** System discovery and analysis are read-only. Bifrost must present its proposed changes and obtain explicit user approval before executing installations, updates, or other system modifications.

### 14.4 Visual Identity and User Experience

The approved visual direction is a premium, modern desktop experience.

Design principles:

- Provide complete Dark Mode and Light Mode experiences.
- Use an elegant visual identity inspired by the Bifrost concept without excessive decorative effects.
- Maintain consistent typography, spacing, icons, and component behavior.
- Use subtle visual effects and animations where they improve clarity and feedback.
- Keep animations smooth and lightweight, avoiding unnecessary performance overhead.
- Support responsive layouts appropriate for desktop window sizes.
- Follow accessibility principles, including readable contrast, keyboard navigation, and reduced-motion preferences.
- Preserve correct right-to-left layout when Arabic is selected.

Detailed UI layouts, colors, animation specifications, and accessibility behavior remain subject to further design work.

### 14.5 Layered Modular Architecture

Bifrost will follow a Layered Modular Architecture with clearly defined responsibilities and boundaries.

The high-level architecture consists of:

1. **User Interface Layer:** React and TypeScript application responsible for presentation, navigation, user interaction, and localization.
2. **Application Core Layer:** Rust-based application logic responsible for coordinating operations, applying business rules, and managing workflows.
3. **Platform Layer:** Operating-system-specific functionality and adapters for system discovery, permissions, native operations, and package-manager integration.
4. **Software Catalogue Layer:** Structured software definitions, metadata, compatibility information, dependencies, sources, and installation methods.
5. **Plugin System Layer:** Extensible integrations with defined validation, permissions, and security boundaries.
6. **Data Layer:** Local persistence, SQLite database operations, configuration, and application state.

The layers should communicate through explicit interfaces. Platform-specific implementation details should not unnecessarily leak into the user interface or general application logic.

### 14.6 Rust Core Module Responsibilities

The Rust Core is expected to be organized into modules with distinct responsibilities, including:

- `system`: Operating-system information and system-level operations.
- `hardware`: Hardware discovery and relevant device information.
- `detection`: Detection of installed applications, tools, and components.
- `platform`: Platform abstraction and operating-system adapters.
- `package_manager`: Package-manager discovery and integration.
- `installation`: Installation planning, execution coordination, and verification.
- `updates`: Supported application and component update operations.
- `catalogue`: Software catalogue access and metadata handling.
- `backup`: Backup and restore operations.
- `plugins`: Plugin discovery, lifecycle, and integration.
- `security`: Validation, permission boundaries, and security controls.
- `database`: SQLite access and data persistence.
- `logging`: Application and operation logging.
- `configuration`: Application configuration and preferences.
- `compatibility`: Operating-system, architecture, and dependency compatibility checks.
- `recommendations`: Context-aware recommendations.

This is the approved initial logical organization. Exact module boundaries, interfaces, and crate separation may be refined during implementation when technically justified.

### 14.7 Platform Layer and Package Manager Adapters

The Platform Layer must isolate operating-system-specific behavior from the general application logic.

**Windows support direction:**
- Windows 10 and Windows 11.
- Detect the operating-system version, build, and architecture, including x64 and ARM64 where supported.
- Integrate with WinGet and appropriate native Windows mechanisms.

**Linux support direction:**
- Detect the distribution, version, architecture, and relevant desktop-environment information when needed.
- Detect available package managers and their capabilities.
- Initial package-manager targets include APT, DNF, Pacman, and Zypper.
- Keep the design extensible to additional distributions and package managers.

**Adapter responsibilities:**
- The Core defines the intended operation without depending on a specific package manager.
- Platform Adapters provide operating-system-specific functionality.
- Package Manager Adapters implement interactions with supported package-management tools.
- Compatibility and capability checks must happen before presenting an operation as available.
- Unsupported or unverified platforms and package managers must be clearly identified.

Listing a platform or package manager as a target does not mean that integration is already implemented or tested.

### 14.8 Architecture and Implementation Status

The decisions in this section establish the approved high-level direction for future development.

Unless explicitly confirmed elsewhere in this document:
- The navigation and Dashboard are design specifications, not implemented features.
- The first-run journey is a planned workflow, not an implemented workflow.
- The layered architecture and Rust module responsibilities are architectural decisions, not completed modules.
- Platform and package-manager adapters are planned integrations, not verified support.
- Detailed UI/UX specifications and individual module interfaces remain future implementation and design work.

## 15. Software Catalogue Architecture

### 15.1 Purpose and Design Principles

The Software Catalogue is the central, extensible source of structured software definitions used throughout Bifrost.

It must:
- Maintain a consistent identity and metadata model for every supported software package.
- Support multiple operating systems, distributions, architectures, versions, and installation methods.
- Separate software definitions from installation logic.
- Support individual software selection and reusable installation bundles.
- Provide trustworthy source information and software provenance.
- Evolve through versioned schemas without unnecessarily breaking existing definitions.
- Allow catalogue expansion without requiring changes to the general installation engine for every new package.

The catalogue is a data-driven component. It must not be treated as an arbitrary command execution system.

### 15.2 Core Architectural Components

The software management architecture consists of three distinct components.

**A. Software Catalogue**
- Stores structured software definitions, categories, metadata, compatibility information, and bundles.
- Identifies each package using a stable, globally unique identifier.
- Describes supported installation methods and their requirements.
- Does not execute installation commands.

**B. Software Resolver**
- Evaluates the target operating system, distribution, architecture, and available capabilities.
- Selects an appropriate supported installation method.
- Resolves dependencies and identifies conflicts.
- Evaluates package availability, version constraints, and required privileges.
- Produces an installation plan for user review.
- Must identify unresolved requirements rather than silently selecting an unsafe alternative.

**C. Installation Engine**
- Executes approved installation plans through known Rust Platform and Package Manager Adapters.
- Tracks operation progress and produces structured logs.
- Handles failures, cancellation, retries, and independent operations where safe.
- Verifies installation results using defined verification procedures.
- Reports accurate outcomes and does not assume that a successful process exit always means successful installation.

These components must have clear responsibilities and interfaces. Catalogue definitions must remain independent of the internal implementation of the Installation Engine.

### 15.3 Software Identity and Metadata

Every software package must have a stable and unique identifier that does not depend on its display name.

Example identifiers:
- developer.microsoft.vscode
- developer.git.git
- developer.python.python
- essential.7zip.7zip

A software definition should support the following metadata groups:

- Identity: unique ID, display name, publisher, and alternative names.
- Description: summary, detailed description, official website, and icon reference.
- Classification: category, subcategory, and searchable tags.
- Licensing: license type and relevant license information.
- Compatibility: supported operating systems, distributions, versions, and architectures.
- Versions: available versions, release channels, and version constraints.
- Installation Methods: supported package managers, package identifiers, and verified installation sources.
- Dependencies: required packages, optional dependencies, and version constraints.
- Detection: structured checks used to determine whether software is already installed.
- Verification: structured checks used to verify installation results.
- Security and Provenance: source identity, trust classification, and integrity-verification requirements.
- Maintenance: definition version, last review date, and maintenance status.

Not every metadata field must be mandatory for every package. The schema must distinguish required fields from optional and platform-specific fields.

### 15.4 Installation Methods and Platform Compatibility

A single software definition may provide multiple installation methods.

The available methods may differ according to:
- Operating system and version.
- Linux distribution and release.
- CPU architecture.
- Available package managers.
- Package-manager capabilities.
- Software publisher support.
- Required privileges and external prerequisites.

Examples include:
- Windows: WinGet and verified official installer packages.
- Debian and Ubuntu: APT repositories and packages.
- Fedora and compatible distributions: DNF repositories and packages.
- Arch Linux: Pacman and separately classified community sources.
- openSUSE: Zypper repositories and packages.
- Other supported distribution-specific mechanisms as the architecture evolves.

The Resolver must select only methods whose compatibility and prerequisites have been evaluated.

A package available through a community-maintained repository must not be represented as an official publisher-provided package.

Listing an installation method in a definition does not establish that it has been implemented or tested.

### 15.5 Declarative Detection and Verification

Detection and verification definitions must use structured, typed operations.

Examples of supported check concepts include:
- Package-manager installed-package queries.
- Application registration and metadata checks.
- Known executable or installation-path checks.
- Application version checks.
- Publisher and digital-signature checks.
- File-integrity checks where applicable.

These checks must be interpreted by trusted application code and supported adapters.

Catalogue definitions must not contain arbitrary PowerShell, Bash, shell scripts, or unrestricted executable commands for detection, verification, or installation.

Any future extension to the check model must preserve explicit validation, restricted capabilities, and safe execution boundaries.

### 15.6 Dependencies, Conflicts, and Bundles

The Resolver must support:
- Required and optional dependencies.
- Minimum and maximum version constraints where applicable.
- Dependency relationships between packages.
- Package conflicts and incompatible combinations.
- Circular dependency detection.
- Missing prerequisites and required manual actions.

Bundles are reusable collections of software package identifiers and selection rules.

Examples include:
- Full Stack Developer.
- Flutter Developer.
- Python Developer.
- AI Engineer.
- Gaming Environment.
- Essential Applications.

Bundles must reference catalogue package IDs rather than duplicate complete package definitions.

The Resolver must expand bundles into a validated installation plan and clearly identify unavailable or incompatible items.

### 15.7 Trust, Security, and Software Sources

Software sources must have explicit provenance and trust classifications.

Potential source classes include:
- Official publisher sources.
- Official operating-system or distribution repositories.
- Verified package-manager repositories.
- Reviewed community-maintained sources.
- Other sources requiring additional review.

The system must not treat all sources as equally trustworthy.

Security requirements:
- Prefer official publisher sources and trusted operating-system repositories.
- Validate source identity and package metadata.
- Verify digital signatures where supported.
- Verify cryptographic hashes for direct downloads when reliable expected hashes are available.
- Never trust a download solely because its URL appears legitimate.
- Do not silently downgrade to a less trustworthy source.
- Clearly communicate elevated privileges and security-relevant operations.
- Never execute arbitrary scripts or commands supplied by untrusted catalogue definitions.

Source trust and verification capabilities must be evaluated before an installation method is offered as available.

### 15.8 Catalogue Data Format and Schema Evolution

Software definitions will initially use JSON.

Each definition must include a schema version so that Bifrost can validate, migrate, and interpret catalogue data consistently.

The schema must support:
- Validation of required fields and data types.
- Explicit operating-system and architecture constraints.
- Structured installation-method definitions.
- Typed detection and verification rules.
- Dependency and conflict declarations.
- Source provenance and trust information.
- Backward-compatible evolution where practical.

Invalid or unsupported definitions must be rejected or clearly marked unavailable. They must not be interpreted permissively in ways that bypass security checks.

The exact JSON schema and its validation rules will be defined and tested during implementation.

### 15.9 Proposed Catalogue Organization

The initial logical organization is:

    catalogue/
    ├── categories/
    │   ├── essential/
    │   ├── developer/
    │   ├── gaming/
    │   └── advanced/
    ├── packages/
    │   ├── vscode/
    │   │   └── package.json
    │   ├── git/
    │   │   └── package.json
    │   ├── python/
    │   │   └── package.json
    │   └── 7zip/
    │       └── package.json
    ├── bundles/
    │   ├── full-stack.json
    │   ├── flutter-developer.json
    │   └── gaming.json
    └── catalogue-index.json

This is a proposed logical organization. The final physical storage and distribution strategy may evolve as implementation requirements become clearer.

The architecture should support catalogue updates independently from the core application where practical, with appropriate validation, integrity checks, and compatibility controls.

### 15.10 Implementation Status

The Catalogue, Resolver, and Installation Engine separation is an approved architectural direction.

The metadata model, JSON schema, catalogue organization, source trust model, and package definitions described here establish design requirements.

Unless explicitly confirmed elsewhere in this document:
- The catalogue infrastructure is not yet implemented.
- The Resolver is not yet implemented.
- The complete Installation Engine is not yet implemented.
- The listed package definitions and installation methods are examples or targets, not verified integrations.
- Security checks and source verification must be implemented and tested before being considered operational.

## 16. Plugin System Architecture

### 16.1 Purpose and Status

This section records the initial plugin architecture and the first implemented portion. The design builds on the modular Rust Core and Software Catalogue described above.

### 16.2 Plugin Types

The proposed first version supports declarative catalogue extensions. A plugin supplies software definitions, categories, or bundles that the existing catalogue understands. The Core remains responsible for resolving selections and coordinating installation workflows.

Future integrations may provide additional behavior through explicitly defined Rust interfaces. Their execution model and API are outside the first version and remain open for a separate decision.

### 16.3 Package Layout

An illustrative declarative plugin directory contains:

    example-plugin/
        plugin.json
        catalogue/
            packages/
            bundles/
            categories/
        README.md

The manifest identifies the plugin and its version, describes its purpose, declares the manifest schema version and compatible Bifrost versions, and lists the included catalogue files. The exact manifest schema and version syntax remain to be defined.

Catalogue entries use the catalogue schema from section 15. Bundles reference package IDs. The plugin should not duplicate the catalogue's installation planning logic.

### 16.4 Core Integration

The proposed `plugins` Rust module owns plugin discovery, registration, and lifecycle state. The `catalogue` module reads the registered definitions through an explicit interface. The application Core coordinates user actions and exposes the information needed by the interface.

The React interface displays plugin names, versions, descriptions, status, and contributed entries. It does not interpret plugin files directly.

### 16.5 Lifecycle

1. Discover candidate plugin directories in the configured plugin location.
2. Read the manifest and determine whether its format and declared versions are supported.
3. Register supported catalogue contributions and report any loading errors.
4. Make registered contributions available to catalogue browsing and planning.
5. When a plugin is disabled, remove its contributions from new selections and explain any affected saved selections.

Plugin updates and removal should be reflected in the next catalogue refresh. The exact refresh timing and persistence format remain open.

### 16.6 Initial Scope and Open Decisions

The proposed first milestone covers declarative catalogue plugins and a read-only plugin list in the interface. Runtime code plugins, a public SDK, and a plugin marketplace are deferred pending separate design decisions.

The first implementation reads schema version 1 manifests from the application's local data directory under `plugins/<plugin-directory>/plugin.json`. It uses semantic version requirements for `bifrostVersion`. The manifest fields are `schemaVersion`, `id`, `name`, `version`, `description`, `bifrostVersion`, and `catalogueFiles`.

The Rust module returns manifest summaries and read errors to a read-only React view. The view shows version compatibility and the number of declared catalogue files. A missing plugins directory produces an empty list.

An example manifest is available at `examples/plugins/example/plugin.json` for trying the list view. Copy its parent directory into the application's local `plugins` directory and refresh the view.

Compatible plugins can now contribute package metadata through the initial `catalogue/packages.json` format. The file contains `schemaVersion: 1` and a `packages` array with `id`, `name`, `publisher`, `summary`, and `category` fields. The read-only view displays the originating plugin ID. Duplicate package IDs are reported and omitted from the combined list.

This is a metadata-only catalogue subset. Installation methods, bundles, and the full catalogue schema remain future work. Updating remains future work.

Users can enable or disable a plugin. Disabled plugin IDs are stored in `plugin-state.json` in the application data directory; new plugins are enabled by default. A disabled plugin stays listed but contributes no catalogue entries. A damaged state file is reported and not overwritten. Explaining the effect on saved selections remains future work, because saved selections do not exist yet. Existing project requirements for plugin metadata and software sources continue to apply.

### 16.7 Verification

Tests cover manifest parsing, version compatibility, catalogue metadata, duplicate package IDs, and discovery of the example plugin. The frontend production build and Rust tests have passed on the development machine. The desktop view has not yet been verified interactively.


### 16.8 Plugin Dependency Declarations and Resolution

Manifest schema version 1 now accepts an optional `dependencies` array. Each dependency contains a plugin `id` and a semantic-version `version` requirement. Omitting the field is equivalent to an empty dependency list, preserving compatibility with existing manifests.

The discovery and resolution implementation validates plugin identifiers, rejects self-dependencies and duplicate dependency declarations, and parses dependency version requirements before resolution. Dependency evaluation reports missing, duplicate, disabled, incompatible, and version-mismatched dependencies. Plugins whose dependency chain cannot be satisfied are excluded from catalogue contribution.

A deterministic dependency-first load order is produced for eligible plugins. Cycles are detected when nodes remain after topological sorting and are reported in plugin dependency status. The React plugin view displays dependency state, individual dependency outcomes, and the resolved load order.

This is an initial plugin-to-plugin dependency layer. It does not yet implement package-level dependency resolution from Section 15.6, optional dependency semantics, conflict declarations, plugin installation/update, runtime code plugins, or persisted dependency graphs. Those remain future work.

Verification status: unit tests have been added for dependency-free compatibility, dependency ordering, missing/disabled/incompatible dependencies, version mismatches, transitive blocking, cycles, and invalid/duplicate declarations. These tests have not yet been executed in this environment. The frontend build has not yet been executed for this change. Do not treat either as verified until run successfully.

The first local Tauri development launch reached Rust compilation and exposed two compile errors in `plugins.rs`: a mutable/immutable borrow conflict in duplicate-ID handling and a `PluginList` value returned where `Result<PluginList, String>` was required. Both source issues have been corrected in commit `0b733ae`. Compilation and the unit tests must be rerun locally; the fix is not yet verified.


## 17. Main Application Interface

### 17.1 Navigation and Workspace

The initial Bifrost application shell uses a persistent navigation sidebar with these destinations:
- Dashboard.
- Essential Apps.
- Developer Environment.
- Gaming Environment.
- Advanced Tools.
- Software Catalogue.
- Installation Manager.
- Backup & Restore.
- Plugins.
- Settings.

The Dashboard is the default landing page. Navigation destinations are distinct views within one desktop application, not separate applications.

### 17.2 Dashboard Experience

The first dashboard presentation includes:
- Bifrost identity and product tagline.
- A primary introduction panel linking users to the environment sections.
- Quick-access cards for Essential Apps, Developer, Gaming, and Advanced Tools.
- A system-status area that explicitly indicates system discovery is not connected.
- Quick links to the catalogue, installation manager, and backup area.
- A visible statement that proposed system changes require user review and approval.

The dashboard must not invent hardware details, installed application counts, scan results, or installation progress. Until real discovery and management services are connected, it must clearly show preview or not-yet-connected states.

### 17.3 Section Presentation

Each main destination has its own view and explanatory content. The first UI milestone provides presentation scaffolding for Essential Apps, Developer Environment, Gaming Environment, Advanced Tools, Software Catalogue, Installation Manager, Backup & Restore, and Settings.

These views communicate the intended product structure and planned capabilities. They are not evidence that the underlying catalogue, package resolver, installation engine, system discovery, backup service, or settings persistence is operational.

The Plugins view is different: it is connected to the existing Rust plugin commands and displays locally discovered plugin manifests, plugin dependency outcomes, catalogue metadata, and plugin enable/disable controls when the backend is available.

### 17.4 Visual and Accessibility Direction

The initial shell uses a dark desktop workspace, compact sidebar navigation, responsive layouts, consistent cards and status labels, visible keyboard focus, and reduced-motion support. The design should continue to support a complete light theme, localization, and right-to-left layout as those capabilities are implemented.

### 17.5 Implementation and Verification Status

Implemented in the current frontend branch:
- Main application shell and sidebar navigation for all ten destinations.
- Dashboard presentation with environment shortcuts and an honest, non-live system-status placeholder.
- Separate presentation views for the planned product sections.
- Existing live plugin view retained and integrated into the new navigation.
- Responsive layout rules, visible focus styles, and reduced-motion handling.
- Bifrost document title and page metadata.

Not yet implemented or connected:
- Broader system analysis and recommendations beyond the initial read-only inventory.
- Populated first-party software catalogue and search/filter experience.
- Package-level software dependency resolver.
- Installation planning, approval workflow, and execution engine.
- Live installation progress and operation history.
- Backup and restore operations.
- Persistent user settings, full theme switching, and complete localization/RTL behavior.

Verification: the initial UI milestone was written to the feature branch through GitHub. Its local TypeScript build, Rust compilation, automated test run, and interactive desktop verification were pending at that milestone. The later system-discovery integration also remains unverified until the updated checks and local Windows run complete.

 
## 18. Read-Only System Discovery

### 18.1 Purpose and Safety Boundary

The first system-discovery milestone provides a read-only inventory for the Dashboard. Discovery must not install, update, remove, or reconfigure software, and must not request elevation for ordinary inventory queries. The frontend must show an explicit loading or error state rather than inventing system data.

### 18.2 Initial Platform Coverage

The initial Rust discovery command is designed for Windows and Linux.

**Windows inventory fields**
- Windows product caption and version.
- Computer name and CPU model.
- Logical processor count and visible physical memory.
- Display adapter names from Windows system inventory.
- Fixed local drive capacity and free space.
- Installed application count from uninstall registry entries.

The Windows application count is an estimate of registry-listed applications. Portable applications and software without uninstall registry entries may not be represented.

**Linux inventory fields**
- Distribution name and version from `/etc/os-release`.
- Computer name, CPU model, logical processor count, and memory from standard system files/APIs.
- Best-effort graphics device vendor/device identifiers from DRM sysfs.
- Mounted filesystem capacity and available space through the standard `df` utility.
- Installed application count is not yet provided.

Fields that cannot be discovered reliably must be returned as unavailable or accompanied by a diagnostic note. macOS discovery is not implemented in this milestone.

### 18.3 Interface Integration

The Dashboard requests a fresh inventory from the Rust command when opened and offers a manual refresh action. It displays the operating system, CPU, memory, graphics adapters, available storage, and application count when supported. Discovery errors are visible and do not prevent access to other Dashboard sections.

### 18.4 Display Formatting Correction

The first interactive Windows Dashboard run confirmed that the read-only discovery command returned the expected operating-system, CPU, GPU, and installed-application information. It also exposed an interface formatting defect: the byte formatter omitted the KB and MB unit labels, causing memory and drive capacities to be displayed at an incorrect scale (for example, PB instead of GB). The formatter now includes the complete binary unit sequence B, KB, MB, GB, TB, and PB. The raw discovery values are byte counts; this correction is presentation-only and does not change the discovery data or perform any system modification.

### 18.5 Implementation Status and Verification

Implemented on the current feature branch:
- Rust read-only system discovery module with Windows and Linux platform-specific implementations.
- Tauri command registration for system discovery.
- Dashboard automatic discovery request, refresh action, loading/error states, and display of returned inventory.
- Linux parsing unit tests for distribution metadata and memory totals.

Verification update from the user's Windows machine:
- Frontend TypeScript/Vite production build passed.
- `cargo check` passed with one unused-import warning, which has now been corrected.
- `cargo test` initially exposed a test-compilation issue (`DiscoveredPlugin` lacked `Debug` for `unwrap_err`), which was fixed. A subsequent run executed 14 tests and exposed an incorrect expectation in the dependency-chain test; that expectation was corrected. The user's latest rerun passed all 14 tests (0 failed), including library tests, with no doc-test failures.
- The user's latest `cargo check` completed successfully with no warnings.
- Tauri development launch reached and started `bifrost.exe`; interactive confirmation that the live inventory values render correctly is still pending.
- Windows PowerShell inventory accuracy remains to be reviewed.
- Linux runtime behavior on supported distributions.
- Accuracy of hardware and installed-application inventory across different device configurations.

This milestone must not be described as verified until the frontend build, Rust tests, and local Windows desktop run complete successfully.


## 19. Read-Only System Analysis Engine

### 19.1 Responsibility Boundary
System Discovery collects platform facts. System Analysis consumes that inventory and produces explainable findings; it performs no installation, settings changes, or arbitrary command execution. It remains separate from the future package resolver and installation engine.

### 19.2 Initial Baseline Rules
The first implementation evaluates platform family and architecture, memory availability (advisory review below 8 GiB), CPU inventory completeness, storage inventory and low-space indicators (below 20 GiB free or below 10%), graphics inventory completeness, and installed-application inventory availability. Findings have stable identifiers, severity, category, explanation, recommendation, confidence, and evidence. These checks do not certify application compatibility.

### 19.3 Output and Interface
The Tauri `analyze_system` command accepts the latest `SystemInfo` inventory and returns readiness, findings, discovery limitations, and an analysis timestamp. The Dashboard will invoke it after discovery and display recommendations alongside raw inventory.

### 19.4 Safety and Limitations
Analysis is read-only. An application count is not used to infer which packages are installed. Missing inventory is reported as incomplete, not as an empty system. No findings means only that current baseline rules raised no flags. Package-specific requirements remain authoritative.

### 19.5 Verification Status
Nine Rust unit tests cover baseline readiness, memory, storage thresholds, platform and architecture, missing GPU/application inventory, and incomplete CPU/storage inventory. Tests and interactive verification are pending. GitHub source updates are not evidence of compilation or runtime success.

### 18.6 Non-Blocking Startup and Scan Lifecycle

The discovery Tauri command now runs the platform inventory operation on Tauri's blocking worker pool instead of performing synchronous PowerShell/CIM work on the application command thread. The Dashboard can therefore render and remain navigable while the read-only inventory is collected.

The Dashboard reports scanning progress locally in the System Status panel. If the scan exceeds eight seconds, the panel changes to a slower-scan explanation; this is informational and does not cancel the underlying operation. Discovery results are cached in the frontend for the lifetime of the application process. Returning to the Dashboard reuses the latest successful snapshot rather than automatically repeating discovery. Concurrent requests share the in-flight scan. A failed scan is retained as an error state to avoid automatic retry loops; the user can explicitly retry with Refresh scan. Analysis failures are reported separately and do not discard a successfully discovered inventory.

Verification: the user reports `cargo test` passed 23 tests and `cargo check` passed after System Analysis integration. `cargo fmt --check` reported formatting differences in existing Rust files; formatting has not yet been applied. The asynchronous startup changes have been committed to the feature branch but still require a fresh local frontend build, Rust tests/check, and interactive Windows startup verification. Do not claim that the new startup behavior is runtime-verified until those checks are completed.

#### 18.7 Local verification of startup responsiveness

The user completed the prescribed local verification after applying `cargo fmt`: `cargo fmt --check`, `cargo test` (23 passed, 0 failed), `cargo check`, `npm.cmd run build`, and `npm.cmd run tauri dev` all completed successfully. The user also confirmed the overall startup experience and checks were satisfactory. This is a user-reported Windows development-machine verification; it is not a CI matrix or cross-platform runtime certification.


## 20. Software Catalogue Metadata Foundation

The catalogue is the declarative source of software identity and supported installation options. Schema version 1 remains backward-compatible with the original required fields: `id`, `name`, `publisher`, `summary`, and `category`. Optional metadata now includes description, semantic version, official HTTPS website, license identifier, supported platforms, supported architectures, package-manager mappings, and package dependencies with semantic-version requirements and optionality.

Supported platform values currently include Windows and Linux. Supported architectures currently include x86_64 and aarch64. Package-manager mappings are declarative identifiers only; the catalogue parser does not execute commands or scripts. The initial allowlist includes WinGet, APT, DNF, Pacman, Zypper, Flatpak, Snap, and Homebrew. Package IDs are data passed to future adapters, never shell fragments.

Validation rejects malformed or duplicate package IDs, missing required display metadata, oversized text fields, invalid semantic versions and dependency requirements, non-HTTPS websites, unsupported platform/architecture/package-manager values, duplicate declarations, self-dependencies, and invalid package-manager IDs. Duplicate package IDs across plugin catalogues continue to be excluded rather than arbitrarily selecting one provider. Entries and their nested mappings are sorted deterministically.

The example Git package demonstrates the extended metadata. This work establishes a validated metadata foundation only: package dependency graph resolution, installed-software detection, source authenticity/signature verification, catalogue search/filter UI, and installation execution are separate future work. No package is installed by this change.

Verification status: catalogue unit tests were added, but the new Rust code has not yet been compiled or executed locally. The user must run the prescribed Rust and frontend verification before this stage is marked verified.


## 21. Package Dependency Resolver — first planning milestone

The package resolver consumes the validated, duplicate-filtered catalogue and a user-selected set of package IDs. It expands required dependencies transitively, checks semantic-version requirements and target platform/architecture compatibility, and creates a deterministic dependency-first plan. It does not execute package managers, inspect installed packages, elevate privileges, or modify the system.

Optional dependencies are deliberately not auto-selected. They are surfaced as warnings so a future UI can let the user opt in. Missing required dependencies, unavailable dependency versions, incompatible target constraints, and dependency cycles block affected packages. A blocked dependency also blocks packages that require it. The resolver returns per-package status/reasons, selected IDs, target information, warnings, and an install order containing only packages whose required dependency closure is valid.

The Tauri command accepts an explicit target platform and architecture so planning can be tested independently of the current host and can later support cross-target previews. The caller must not treat a generated plan as permission to execute it; the future installation workflow must still show the complete plan and obtain explicit user approval.

Verification: unit tests are added for transitive expansion, deterministic ordering, optional dependency handling, missing and incompatible dependencies, version mismatches, unsupported targets, cycles, and invalid selections. Local compilation, tests, and interactive integration remain pending.


### 21.1 Catalogue Interface Integration

The Software Catalogue destination now reads the active, enabled-plugin catalogue through the Rust plugin discovery service. Users can select catalogue entries and choose a planning target (Windows/Linux and x86_64/aarch64). The interface calls the package resolver and presents the dependency-first order, per-package ready/blocked state, reasons, and optional-dependency warnings. Refreshing the catalogue clears any stale plan. This screen is a preview only: it does not download or install packages and does not imply that a compatible package-manager adapter is available or installed.


## 22. Read-Only Package Manager Detection

Bifrost now has a dedicated package-manager detection module and Tauri command. Detection is intentionally conservative and non-invasive: it searches the current process PATH for known executable files and reports availability without launching package managers, running version commands, refreshing repositories, checking package indexes, or modifying the host.

The initial platform candidate sets are aligned with the catalogue allowlist: Windows checks WinGet and Homebrew; Linux checks APT, DNF, Pacman, Zypper, Flatpak, Snap, and Homebrew. Unsupported platforms return an empty candidate list with the platform identified as unsupported. The report includes target platform and architecture, each manager's availability, and explicit limitations. Presence on PATH is not proof that the manager is fully configured or usable.

The Dashboard displays the detected managers and allows a manual recheck. This data is informational only and does not yet select or execute installation adapters. Adapter selection, package-manager version checks, repository state, privileges, and actual install operations remain future work.

Three unit tests cover PATH lookup, conservative reporting, and allowlist boundaries. Local Rust compilation/tests and frontend build/runtime verification are pending.


## 22.1 System Analysis presentation refinement

System Analysis findings are presented in a dedicated collapsible details region within the Dashboard System Status panel. The collapsed state keeps the at-a-glance inventory concise; expanding it reveals each finding with a clear severity label, explanation, recommendation, evidence, and confidence. Discovery limitations are grouped separately from findings so informational scope notes are not visually confused with actionable warnings. This is a presentation-only refinement and does not change analysis rules, severity, readiness, or system behavior.


## 22.2 Dashboard status hierarchy

The Dashboard now separates concise system readiness from detailed diagnostic evidence. The System Analysis summary exposes counts for critical findings, warnings, and informational findings plus the baseline readiness state. Individual findings and discovery limitations remain available in an expandable details region. Package-manager discovery is presented as a separate full-width Dashboard panel rather than being buried at the bottom of the system inventory card. The panel reports the detected count, target platform/architecture, executable name, availability, and expandable detection limitations. Detection remains read-only and does not imply package-manager health or repository readiness.

Verification status: frontend build and interactive Windows runtime validation are pending after this UI update.

## 22.3 Rust formatting in CI

The Bifrost CI workflow runs `cargo fmt --all` in its isolated checkout before Rust tests and compilation. This ensures formatting differences do not prevent the test and build stages from running, but it does not write formatted files back to the development branch and is not a source-formatting gate. The developer's local working tree must still be formatted with `cargo fmt` before changes are considered clean. CI test/build results remain authoritative for the exact commit tested.


The Dashboard responsive layout now switches its system-status and quick-access panels to a single-column layout at compact desktop widths. Inventory labels, diagnostic notes, and quick-access controls use larger minimum text sizing at those widths to avoid the compressed two-column presentation observed during manual review.

## 22.4 Searchable software catalogue browser

The Software Catalogue view now supports case-insensitive search across package name, identifier, publisher, summary, and description; category filtering; visible-result selection; and clearing the current selection. The interface displays the number of matching packages and the total catalogue size. The dependency-plan preview includes evaluated, ready, blocked, and warning counts. Changing selection or target platform/architecture invalidates the previous plan so the displayed plan cannot be mistaken for a preview of newer inputs. This remains a planning-only feature: it does not download, install, update, or modify software.

Verification status: frontend production build and interactive runtime checks are pending for this change.


## 22.5 Tauri Content Security Policy

The Tauri application now defines separate production and development Content Security Policies instead of leaving CSP disabled. Both policies default to same-origin resources, allow only the Tauri IPC endpoints required by the frontend, constrain image/font/style sources, and disallow objects and external form actions. The development policy additionally allows the local Vite HTTP and WebSocket endpoint for hot-module reload. No remote script or CDN source is permitted. The policy must be exercised in both development and packaged builds; runtime compatibility is not considered verified until local Windows testing confirms the UI and Tauri IPC continue to work.


## 22.6 Installation source visibility in dependency plans

Each resolved package-plan item now includes the validated installation-source mappings declared by its catalogue entry. The preview displays package-manager identifiers and package IDs, or explicitly states when no mapping is declared. This makes source metadata reviewable before an execution adapter is introduced. A mapping is declarative catalogue data only: it is not proof that the manager is installed, that a repository is configured, or that the package is installable. No process is launched and no installation is performed by this change.


## 22.7 Package-plan source contract and CI efficiency

The package-plan response now exposes installation-method summaries as a public Rust data type and includes a regression test confirming that validated source mappings are returned in deterministic order. The frontend package-plan type mirrors the new response field and renders the mappings in each plan item. CI triggers on pushes to main and on pull-request changes, avoiding duplicate full verification runs for every feature-branch push while a pull request is already validating that branch. Windows/Linux verification for the final pull-request head remains pending.


## 22.8 Dashboard JSX build regression correction

The Windows/Linux CI run exposed a missing closing JSX fragment in the Dashboard System Status panel. The frontend build therefore failed with TypeScript JSX parse errors even though Linux Rust tests and compilation had passed. The Dashboard fragment boundary has been corrected by explicitly closing the inventory fragment before the System Status section ends. This is a structural JSX correction only; it does not change Dashboard behavior or system discovery. The corrected frontend build and the complete cross-platform CI run are pending re-execution.


## 22.9 Package-manager detection platform correction

Windows executable discovery now parses PATHEXT as a semicolon-delimited list of filename extensions, rather than incorrectly treating it as a PATH-style list of directories. Extensions are trimmed, normalized to lowercase, and accept values with or without a leading dot; empty entries are ignored and a conservative default list is used when PATHEXT is absent or empty. A Windows-specific regression test covers mixed whitespace, empty entries, and extension normalization. The Windows candidate list is limited to WinGet; Homebrew remains a supported catalogue manager for Linux but is not advertised as a native Windows package manager. This remains read-only executable-presence detection, not a manager health check. CI verification is pending.


## 22.10 Safe installation preview foundation

A first non-executing installation-preview command is now registered in the Rust backend. It resolves the selected catalogue packages and required dependencies, preserves dependency-first ordering, checks the current host's detected package-manager executables, and produces per-package preview steps containing a fixed executable plus a separate argument vector. It does not invoke a shell, spawn a package-manager process, download files, request elevation, or modify the system. Preview generation is restricted to the current host platform and architecture to prevent presenting cross-platform package-manager commands as locally executable. Packages with no available declared manager or an unsupported adapter are explicitly blocked; Flatpak is intentionally blocked until a trusted-remote/source policy exists. The response sets executionEnabled=false and lists limitations. Actual execution, explicit approval UX, privilege handling, cancellation, process supervision, logs, verification, and rollback policy remain unimplemented. This is a preview foundation, not an installer release. Automated CI and local runtime verification are pending.


## 22.11 Installation Manager preview UI

The Installation Manager navigation now opens a live UI connected to the Rust `preview_installation` command. It loads the enabled plugin catalogue, allows package selection, requests a current-host installation preview, and displays dependency-first order, generated argument-safe command previews, per-package readiness/block reasons, and safety limitations. The UI explicitly reports whether execution is enabled; the current backend always returns false. This page does not offer an install/execute action. Target fields are sent to the backend, which rejects targets that do not match the detected host. Frontend typecheck/build and Windows runtime interaction remain pending CI/user verification.


## 22.12 Installation preview diagnostics and host targeting

The Installation Manager now obtains its initial platform and architecture from the read-only package-manager host report rather than assuming Windows x86_64. The preview response now preserves resolver warnings and per-package reasons. Packages blocked by the resolver are represented as explicit blocked steps instead of silently disappearing from the step list. The UI displays resolver warnings and package-specific block reasons alongside manager availability and adapter status. This remains a non-executing preview; no installation process is started. Cross-platform CI and local runtime verification are pending.


The Installation Manager host target controls are read-only and populated from host detection. Preview generation is disabled in the UI when the detected platform or architecture is outside the currently supported Windows/Linux and x86_64/aarch64 set; catalogue browsing remains available.


## 22.13 Persistent installation job lifecycle foundation

A new Rust installation-job model records a validated preview as a local job in the application's data directory. Each record stores a unique ID, timestamps, host target, selected package IDs, exact serialized preview snapshot (including package versions, manager, executable, and argument preview), stable plan fingerprint, lifecycle status, retry attempt number, and bounded event history. The JSON store uses schema version 1, retains at most 100 jobs, limits each preview snapshot to 64 KiB and each job event list to 200 entries, and serializes in-process store access. Damaged or unsupported store data is reported without silently replacing it.

The lifecycle model defines Draft, AwaitingApproval, Approved, Running, Succeeded, Failed, Cancelled, and Blocked states with explicit legal transitions. Approval requires the exact stored plan digest; failed jobs must return to AwaitingApproval before a later attempt can run; terminal states cannot be reopened. The digest is a stable non-cryptographic FNV-1a fingerprint for stale-plan detection, not a security signature. The current UI exposes only preview saving and history viewing; it does not expose approval, execution, or transition controls. Saving a preview re-generates the host preview on the backend, persists its exact JSON snapshot, and marks jobs with blocked packages as Blocked. No process is spawned and no software is installed. SQLite migration, process supervision, live progress, cancellation, log streaming, verification, rollback, and real execution remain future work. Cross-platform CI and local runtime verification are pending.


Before a preview is saved as a job, the backend regenerates it for the current host and compares the complete serialized preview with the exact preview submitted by the UI. A changed package-manager availability, catalogue result, or command plan rejects the save and requires the user to review a fresh preview. Failure to load history does not prevent catalogue browsing or host detection.


### 22.14 Installation job-store integrity hardening

The persistent job store now validates records both when creating and when loading them. A saved snapshot must deserialize as the current `InstallationPreview` schema, match the job's target platform and architecture, and keep `executionEnabled=false`. The stored digest is recomputed from the exact snapshot and canonical sorted package selection; a mismatch is treated as tampering or corruption and the store is rejected without overwrite. The last event status must match the current job status, job IDs must be unique, package IDs must be unique and canonical, and record/event/snapshot limits are enforced. The store file's metadata size is checked against a 16 MiB ceiling before reading it into memory. Preview snapshots over 64 KiB are rejected before parsing. Added focused unit tests for invalid preview targets/safety flags, snapshot tampering, retention bounds, legal transitions, approval digest checks, retry gating, terminal states, and corrupt-store preservation. CI remains pending; these tests have been authored but not yet executed in this environment.


The history-list command returns a compact summary DTO and omits the potentially large serialized preview snapshot. Full snapshots remain stored locally and are used internally for integrity checks; the UI receives only the metadata and bounded event timeline needed to render history.


Windows CI caught a platform-specific compile error in PATH extension formatting: the parsed PATHEXT entries are String values, not OsStr, so the implementation now uses their string slice when constructing candidate executable paths. The failing Windows test job was not successful; the fix is committed and awaits a fresh Windows/Linux CI run. Linux and frontend results from the interrupted run are not treated as verified.


## CI verification — Rust success and frontend syntax correction

- On commit `354d00402eceec206caa1f047182c90d7908b890`, Windows Rust tests passed (60 passed, 0 failed), Windows `cargo check` passed, Linux Rust tests passed (61 passed, 0 failed), and Linux `cargo check` passed.
- Both frontend builds failed at TypeScript parsing with `src/App.tsx(246,7): TS1005 '}' expected`.
- Root cause: the Dashboard System Status conditional JSX expression was missing its closing brace after the fallback fragment. Corrected in commit `cfc1aa9d712bf2afdc78bad0bfc0e2a61570a857`.
- A fresh pull-request CI run must verify the correction on Windows and Linux; frontend build is not yet claimed successful.
- PR remains draft and must not be merged until both platform jobs pass and Windows runtime UI is manually rechecked.


## CI verification — TypeScript catalogue and installer fixes

- On commit `232ecd15cdcbf0db7c5636bd6a4129c619ab72ba`, Linux Rust tests passed, Linux `cargo check` passed, and `npm ci` completed with zero reported vulnerabilities. The Linux frontend build exposed three TypeScript issues: stale host-status JSX referenced identifiers that do not exist in the Catalogue component, and installer status formatting used `String.replaceAll` while the project targets ES2020.
- Removed the unrelated stale host-status fragment from Catalogue and replaced `replaceAll` with ES2020-compatible regular-expression replacement in the installer UI.
- Windows job was still running when the Linux failure was inspected; no Windows result is inferred from that run.
- The frontend correction is committed in `94e1765a3c2ebc77ceeff14fbdd019683dfd766c`. Fresh CI must verify both operating systems before the frontend is considered validated.


### 22.15 Cross-platform CI verification — successful

- GitHub Actions run `50912091706` completed with overall conclusion `success` on commit `311285f2f4059f4a29d8b5aa0ebe182a3546ac66`.
- Both `ubuntu-latest` and `windows-latest` jobs completed successfully.
- On both platforms, the workflow completed Rust formatting, Rust tests, `cargo check`, frontend dependency installation (`npm ci`), and frontend production build.
- This confirms CI compilation/tests/build for this exact commit on the two hosted runner environments. It does not replace manual Windows application runtime verification, Linux runtime testing on real distributions, or broader hardware coverage.
- Pull request #1 remains draft and unmerged; do not merge until the remaining runtime and code-review gates are satisfied.


### 22.16 Package-manager executable path resolution

Package-manager discovery now retains the canonicalized filesystem path of each executable found through PATH instead of returning only the bare command name. Unavailable managers retain their display command name but remain marked unavailable. Discovery remains read-only and does not execute the manager. A resolved path is not a trust verdict: any future process runner must revalidate the executable immediately before launch and apply an explicit trust/publisher policy. A regression test verifies that successful discovery returns an absolute canonical path. CI validation for this change is pending.


### 22.15 Installation job-store persistence hardening
- Replaced the shared fixed temporary filename with a uniquely created sibling temporary file using exclusive creation, preventing stale-file truncation and cross-process temp-name collisions.
- Write the complete serialized store and sync the temporary file before attempting the same-directory rename; clean up the temporary file after write/rename failures.
- The existing destination is never deleted before the replacement is ready. The replacement relies on the platform's same-volume rename semantics; Windows and Linux CI must verify repeated replacement behavior.
- Added a regression test that persists twice to an existing store, reloads both jobs, and checks for leftover temporary files.
- Commit: `a810e125628597cbce526d2bbdceeba3767930f6`. CI validation is pending; this is not yet a claim of runtime durability under power loss or multi-process application use.


### 22.16 Installation history ordering and retry semantics
- The Installation Manager now returns saved plans newest-first, with a deterministic job-ID tie-breaker when timestamps match.
- The history UI labels the persisted `attempt` field as a retry count. A newly saved draft correctly shows zero retries; the counter advances only when a failed job is returned to the approval queue.
- These are presentation and ordering corrections only; they do not enable approval or process execution.
- Commits: backend `6b61cb5d029dcd630510b81106ce90b0c115a71b`; frontend `0712939357766f211671cbdfb28373e648fb0d20`. CI validation pending.


### 22.17 Plugin-state persistence hardening
- Applied the same safe replacement pattern to the plugin enable/disable state file: unique sibling temporary file created exclusively, full write and file sync before same-directory rename, and temporary cleanup on failure.
- The existing plugin-state file is never deleted before the replacement is ready. Corrupt state continues to be reported without overwrite.
- Added a repeated-update regression test that writes two disabled plugin IDs, reloads both, and checks for temporary-file leftovers.
- Commit: `11e269851951a6e1cf05a0985bddda822deac9f8`. Windows/Linux CI is pending; runtime durability remains unverified.


### 22.18 Plugin state write concurrency and identifier validation
- Serialized plugin enable/disable read-modify-write operations with an in-process mutex so simultaneous UI commands cannot silently overwrite one another's updates.
- Validate plugin IDs at the state-command boundary using the same dot-separated lowercase ASCII identifier rules as plugin manifest discovery, preventing arbitrary path-like or malformed IDs from entering the disabled set.
- Added tests for invalid IDs and 12 concurrent updates preserving every distinct disabled plugin ID.
- Commit: `c8753e877d5c86f25215bb4351dace46d062978a`. CI validation pending.
- The lock coordinates writers within one process only. Cross-process coordination is not claimed; application single-instance enforcement remains a separate future decision.


### 22.19 Plugin state input bounds and persisted-data validation
- Plugin state reads are now bounded to 1 MiB using a limited reader; oversized state files are rejected before JSON parsing can consume unbounded input.
- Every persisted disabled-plugin ID is revalidated against the manifest identifier policy. Invalid existing state is reported and left untouched rather than silently normalized or overwritten.
- Added regression tests for oversized state files and malformed IDs in existing state data.
- Commit: `1dfdeb442b47d8f2dd1fd4b84b5582a6d2cfa4c1`. CI validation pending.


### 22.20 Cross-platform CI verification — Run #108
- GitHub Actions Run #108 completed successfully on commit `bf891bac91b1e99dfedd11eab679618d8f242a59`.
- Both `ubuntu-latest` and `windows-latest` completed the workflow successfully: Rust formatting command, `cargo test --locked`, `cargo check --locked`, `npm ci`, and `npm run build`.
- This verifies compilation, Rust tests, and frontend production build on the CI runner images for that exact commit. It does not replace an interactive Windows runtime test on the target device or real Linux distribution testing.
- Workflow currently runs `cargo fmt --all` in the CI checkout (formatting step), not `cargo fmt --check`; therefore this run is not claimed as a formatting-diff gate.
- Run: https://github.com/farmcr7/Bifrost-Yggdrasil/actions/runs/50914609077


### 22.21 Process Supervisor — security design gate (design only; no runner)
**Status: approved architectural constraints; implementation intentionally not started.** The current installer remains preview/history-only and `executionEnabled=false`.

#### Trust and plan integrity
- The frontend never supplies an executable path or argument vector as authority to run. The backend loads the saved job, regenerates the plan from the currently enabled catalogue and current host, and compares the complete normalized plan with the saved snapshot immediately before approval and again immediately before process creation.
- FNV plan fingerprints remain stale-plan consistency hints only. They are not authentication, tamper-proofing, or authorization. A future runner must rely on backend-owned state and revalidation, not on a client-provided digest alone.
- Catalogue publisher text and HTTPS website metadata are descriptive claims, not verified signatures. A future execution policy must establish trusted catalogue provenance and package-source identity before enabling an install method. Package IDs alone do not prove publisher or source.
- Package-manager executable discovery is not a trust verdict. Before execution, the backend must re-resolve and canonicalize the executable, reject unexpected file types or unsafe path changes, and apply platform-specific binary trust checks. If publisher/file identity cannot be verified to the configured policy, fail closed. No PATH lookup or earlier preview result is sufficient authorization.

#### Process boundary
- Launch only a fixed, reviewed package-manager adapter with `std::process::Command` (or an equivalent direct process API), an absolute validated executable path, and a separately stored argument vector. Never invoke a shell, command interpreter, script engine, or concatenate a command string.
- Construct a minimal documented environment allowlist needed by each manager; do not inherit arbitrary plugin-controlled environment variables. Use a controlled working directory and never execute plugin-provided binaries or scripts.
- Serialize package-manager activity initially: one active installation job at a time. Reject duplicate starts and enforce a bounded per-step and whole-job timeout.
- Initial release performs no automatic elevation and no privileged helper launch. If the operation requires administrator/root privileges, mark it blocked with instructions rather than prompting through an implicit elevation path. Any later elevation mechanism requires a separate threat model and explicit consent.
- Cancellation must terminate the complete process tree (Windows Job Object; Unix process group/session), wait for termination, and record whether the package manager may have made partial changes. Killing only the immediate child is insufficient.

#### Approval, observability, and recovery
- Require a clear user confirmation that summarizes exact packages, versions, package manager/source, executable identity, privileges, and material side effects. Approval is bound to the exact backend-regenerated plan and expires whenever catalogue, host, executable identity, or plan changes.
- Capture stdout/stderr with strict byte limits, bounded event history, safe UI rendering, and secret redaction. Do not persist unbounded output or expose environment secrets. Record exit status and timestamps, but never treat exit code zero as proof of installation.
- Verify each result with a manager-specific read-only inventory/query. If verification is unavailable or ambiguous, report `verification_unknown`, not success.
- Do not promise rollback. Cancellation, timeout, or process failure may leave partial package-manager changes; record an explicit uncertain/partial state. Retry requires a fresh plan, fresh validation, and new user approval.
- Keep execution disabled until threat-model review, trusted catalogue/source policy, executable identity verification, process-tree cancellation, bounded logging, timeout handling, verification adapters, and adversarial tests are all implemented and reviewed.

#### Explicit non-goals for the first runner
- No arbitrary plugin scripts, remote script downloads, shell commands, silent elevation, automatic rollback, parallel installs, or implicit repository/source changes.
- Flatpak remains blocked until an explicit trusted remote/source selection and verification policy exists.

This section records design constraints only. It does not claim that any process supervisor or package installation capability exists.

### 22.22 CI verification — Run #109
- GitHub Actions Run #109 completed successfully on exact commit `602f700d5aca0e440f5ba48c482011b52dc73da2`.
- Ubuntu and Windows jobs both passed Rust formatting invocation, `cargo test --locked`, `cargo check --locked`, `npm ci`, and `npm run build`.
- The workflow currently runs `cargo fmt --all` in the CI checkout; it does not enforce a strict `cargo fmt --check` gate.
- CI success verifies these checks on hosted runners for this commit only. It does not replace interactive Windows runtime validation or real Linux distribution testing.
- Run: https://github.com/farmcr7/Bifrost-Yggdrasil/actions/runs/50914988696


### 22.23 Installation history bounded-read hardening
- Installation job-store loading now opens the file once, checks metadata on that opened handle, and reads through a `MAX_STORE_FILE_BYTES + 1` limited reader.
- The post-read byte-count check closes the allocation gap where a file could grow after the metadata pre-check. Oversized content is rejected before JSON parsing.
- Added a regression test for a store larger than the 16 MiB limit.
- Commit: `7c6348e35c8a59b4066d8ad8f050b9935f74c7fa`. Latest-head CI pending; no runtime claim.


### 22.24 Windows package-manager discovery excludes command scripts
- Windows package-manager discovery now searches only for `.exe` binaries and rejects `.cmd`/`.bat` script candidates. The current native Windows manager is WinGet, whose executable is `winget.exe`.
- This avoids treating command-interpreter scripts found earlier on PATH as eligible native executables and reinforces the no-shell/no-script execution boundary for any future runner.
- Added a Windows regression test proving `winget.cmd` and `winget.bat` are not discovered as the manager executable.
- Commits: `6ac838d18cce2c2a14c38adde56a3bd73623cabc`, `72bcca6037f33e61adbcc0b717e44245beabcf45`. CI pending.


### 22.25 Bounded plugin and catalogue input hardening
- Plugin discovery reads each `plugin.json` through a bounded reader (256 KiB) and rejects oversized input before JSON parsing.
- Plugin directory enumeration is capped at 256 entries. A manifest may declare at most 128 dependencies and one catalogue file; the existing allowlist still requires the exact supported catalogue path.
- Catalogue files are read through a bounded reader (4 MiB), with a maximum of 2,000 package records per catalogue, 128 dependencies per package, and 32 install methods per package.
- The bounded reader caps actual bytes read to limit + 1 rather than trusting a prior metadata size check.
- Added regression tests for oversized manifests/catalogues and excessive dependency/package declarations.
- Commits: `400f575ca1f893764da0e8057d2957888939871f`, `8d33e0b166263ca176b75b379859fcf863dadc40`. CI pending.


### 22.26 CI regression and test-import correction
- CI Run #118 on commit `6c9f503d50872c46618b31cd586c2a7c76078cb5` failed on both Ubuntu and Windows during `cargo test --locked`.
- The compiler identified a test-only unresolved `env` module in the oversized-plugin-manifest test. Production compilation had not yet been reached because the test command stopped first.
- Corrected the test to call `std::env::temp_dir()` explicitly in commit `09585634a274df88cea00373409cecc9a4faaf58`.
- The correction is awaiting a fresh CI run. Do not treat Run #118 as passing or infer that the full suite is currently green.
- Run #118: https://github.com/farmcr7/Bifrost-Yggdrasil/actions/runs/50916142847


### 22.27 CI verification — Run #121
- GitHub Actions Run #121 completed successfully for exact PR head `33eca06fd0be966b3c901f6107d109fe9e281051`.
- Both `ubuntu-latest` and `windows-latest` jobs completed successfully.
- On both runners, the Rust formatting invocation, `cargo test --locked`, `cargo check --locked`, `npm ci`, and `npm run build` completed successfully.
- The formatting step is `cargo fmt --all` in the isolated CI checkout; it is not a strict source formatting gate equivalent to `cargo fmt --check`.
- This result verifies CI for this exact commit only. It does not replace Windows interactive runtime testing or Linux runtime testing on a real distribution.
- Run: https://github.com/farmcr7/Bifrost-Yggdrasil/actions/runs/50916895857


### 22.28 CI verification — Run #122
- Run #122 completed successfully on both `windows-latest` and `ubuntu-latest` for documentation commit `d2f68cce5711699db5e16c9edf64018d42a625c3`.
- Both jobs completed Rust tests, Rust compilation checks, npm dependency installation, and frontend production builds successfully; the CI formatting invocation also completed.
- The workflow uses `cargo fmt --all` in the CI checkout and does not enforce a strict `cargo fmt --check` source gate.
- This hosted result does not verify interactive Windows runtime behavior or Linux runtime on an installed distribution.
- Run: https://github.com/farmcr7/Bifrost-Yggdrasil/actions/runs/50917430852

### 22.29 Plugin file path containment
- Plugin manifest reads now canonicalize both the plugin root and the manifest path and reject a resolved manifest path outside that plugin root before reading.
- Catalogue reads apply the same canonical containment check to the resolved `catalogue/packages.json` path. This rejects symlinked catalogue directories/files that resolve outside the plugin directory.
- Added Unix regression tests for an external manifest symlink and an external catalogue-directory symlink.
- This is a path-containment check for the current read operation, not a complete defense against a concurrent filesystem replacement race between canonicalization and opening. A future hardened plugin installation/activation model should use platform-specific no-follow/handle-based validation and immutable plugin directories.
- Code commits: `215513f0ac6a7b8571f5af1b704782752daa8579`, `6ff97bce68e44a5474d216a2be97a13b8cca0d34`; regression tests: `a8488dad672dbd7ff12834036636025f64ace274`, `644c758f77340ed0ec81064c0dbca85ec7de2cdf`. CI for these new commits is pending.


## Plugin filesystem symlink policy hardening
- After CI Run #127 passed, manifest loading now rejects symbolic-link manifest files and non-regular files before canonical path containment checks.
- Catalogue loading now rejects a symbolic-link catalogue directory, symbolic-link package file, and unexpected filesystem object types; canonical containment remains as a second boundary.
- Added Unix regression tests for symlinks whose targets remain inside the plugin directory, closing the gap where containment alone permitted internal symlink targets.
- This remains defense-in-depth, not a race-free no-follow open: filesystem replacement between metadata validation, canonicalization, and opening can still create a TOCTOU window. Immutable plugin directories and platform-specific handle-based validation remain future hardening.
- CI Run #127 passed on Windows and Ubuntu for the previously committed path-containment baseline. This new stricter policy and its added tests require a new CI run.


## CI Run #129 — test expectation correction
- Run #129 passed on Windows but failed on Ubuntu in two pre-existing external-symlink regression assertions.
- The stricter checks now reject symlinks earlier via `symlink_metadata`, so the correct error is the new symbolic-link policy message rather than the older canonical-path escape message. The security behavior is stricter; the tests were asserting the previous error wording.
- Updated both regression tests to accept either the explicit symlink rejection or canonical escape message, preserving coverage of both validation paths. Fresh CI is required.


## Empty plugin catalogue handling
- Review identified that plugins are allowed to declare zero catalogue files, but the path-hardening code previously required a `catalogue/` directory even when the manifest declared none.
- `read_plugin_catalogue` now returns an empty catalogue immediately for an empty declaration list, without requiring a directory that the plugin never declared.
- Added a regression test confirming a plugin with no catalogue files loads an empty catalogue without a spurious filesystem error.
- This is a compatibility correction; symlink rejection remains enforced whenever a catalogue path is declared. Fresh CI required.


## 22.30 CI Run #131 — Current PR Head Verification

- Commit under test: `5580abd2e6d4da4e4737c8144724403341b78a2b`.
- GitHub Actions Run #131 completed successfully on both `windows-latest` and `ubuntu-latest`.
- On both platforms, the workflow completed Rust tests, Rust compilation check, frontend dependency installation, and frontend production build successfully.
- The workflow formats Rust sources in its isolated CI checkout with `cargo fmt --all`; this is not a strict `cargo fmt --check` gate.
- Run: https://github.com/farmcr7/Bifrost-Yggdrasil/actions/runs/50919536414
- This CI result verifies compilation/tests/build on hosted runners, not interactive desktop runtime behavior on the user's Windows device or on a real Linux distribution.
- The PR remains Draft and unmerged pending final diff review and manual runtime validation.


## 22.31 Structural HTTPS URL validation

- Catalogue website metadata is parsed with the Rust `url` crate rather than accepted by a string-prefix check.
- Validation requires the parsed `https` scheme, a host, no embedded username/password credentials, no whitespace in the original value, and a bounded original input length. Regression cases include leading and embedded whitespace.
- Regression tests cover a valid HTTPS URL and reject missing-host/malformed URLs, non-HTTPS schemes, and credential-bearing URLs.
- This validates URL structure only; it does not establish that a website is official, reachable, or trusted. Catalogue provenance and publisher authenticity remain separate future trust requirements.
- The dependency was added to the application manifest and lockfile.


## Installation job event-history validation

- Persisted installation job histories now validate event messages, chronological timestamps, job-lifetime bounds, transition continuity, and legal state-machine edges when loading the store.
- Retained histories after the bounded 200-event truncation may begin with a legal transition from a prior state; complete histories must begin at Draft.
- Added a regression test that corrupts a persisted event chain with a disconnected/illegal transition and verifies that the store rejects it.
- This is integrity validation, not cryptographic tamper resistance; the FNV digest remains a stale-snapshot check only.
- Latest-head CI is required before this change is considered verified.


### Installation job timestamp consistency

- Persisted job validation now requires `updatedAtUnixMs` to be no earlier than creation and to equal the timestamp of the latest retained event.
- This matches the write path, which updates the job timestamp whenever it appends an event, and prevents internally inconsistent histories from being accepted.
- Added regression tests for mismatched latest-event timestamps and update times preceding creation.
- Validation is structural integrity checking only; local JSON remains editable by the local account and the FNV digest is not a cryptographic integrity mechanism.


### Monotonic installation event timestamps

- Job transition events now use the greater of the current system timestamp and the previous retained event timestamp.
- This prevents a local wall-clock adjustment backwards from causing a valid transition to make the persisted event history fail chronological validation.
- Added a deterministic unit test for forward, equal/backward clock cases.
- This is ordering protection, not a trusted time source.


### Installation adapter fallback correction

- Installation preview selection now skips an available package manager when its adapter is intentionally unsupported, and continues checking later declared methods.
- If at least one later available method has a supported adapter, that method is previewed instead of incorrectly blocking the package.
- If no supported adapter exists but an available unsupported manager does, the package remains blocked with the explicit adapter limitation.
- Added a regression test covering an available Flatpak method followed by an available Pacman method.
- Preview remains non-executing; this change does not add process spawning or installation capability.


## Built-in starter catalogue and first-run preview experience

- The application now seeds the repository-shipped, data-only example plugin into the user's application-data plugin directory when application catalogue commands first run.
- The seed operation refuses a symlink/non-directory plugin root, creates the sample only when its plugin directory does not already exist, and never overwrites an existing user-owned plugin directory.
- Generic plugin discovery remains side-effect free; seeding is called only by application-facing list, resolver, and installation-preview commands.
- The starter catalogue currently contains one Git package definition. It exists to let a fresh checkout exercise catalogue browsing, dependency planning, package-manager detection, command preview, and local plan history without manual plugin installation.
- The UI now explicitly identifies this as a preview-only build. No process is spawned, no download occurs, and no software is installed. execution_enabled remains false.
- The preview now discloses that catalogue version metadata is descriptive and is not pinned in generated package-manager arguments.
- Added regression coverage for first-run seeding, preserving existing plugin data, and refusing a symlinked plugin root.
- This is a local data bootstrap only; it does not establish publisher authenticity or enable plugin code execution.


## First-run desktop smoke-test readiness

- The desktop window now opens with the product name “Bifrost — One System. Every Possibility.” and a 1280×820 default size, with minimum dimensions to keep the navigation and management panels usable.
- A fresh app profile now receives the bundled Git starter catalogue automatically when catalogue/plugin commands are first used. Existing plugin directories are preserved and are not overwritten.
- Manual smoke-test path on Windows: open Software Catalogue, select Git, build a dependency plan; then open Installation Manager, select Git, prepare the host-specific preview, inspect the detected manager and command, and save the preview to local history.
- Expected current behavior: the catalogue and plan preview work, but the app does not download or install Git. The install runner is intentionally disabled pending the documented trust, approval, process-supervision, cancellation, and verification safeguards.
- Local development launch: from app/bifrost run npm.cmd run tauri dev after pulling the latest feature branch. This requires the existing Rust/Node development toolchain and is not a distributable installer.

- Starter manifest and catalogue files are created with exclusive create-new semantics and synced before use, so a pre-existing file or symlink is not overwritten.
- The first-run bootstrap is invoked only by app-facing catalogue/plugin/preview commands; the generic discovery routine remains a pure reader.


## UX direction — beginner-first experience (approved 2026-12-22)

The current interface is a functional engineering prototype, not an acceptable final user experience. Feature completeness does not compensate for confusing navigation or technical language. The product must be understandable without a user needing to know package managers, architectures, dependency resolvers, manifests, or command-line syntax.

### UX principles
- Lead with user goals and familiar language; keep internal implementation terminology secondary.
- Use progressive disclosure: ordinary users see the next useful decision, while technical metadata and host overrides remain available under clearly labelled advanced details.
- Use one consistent selection model across Browse Software and My Setup. A user's chosen applications must remain selected when navigating between those sections.
- Make the primary next action explicit and describe what will happen before it is activated.
- Use clear empty, loading, error, success, and preview-only states. Never imply that a preview is an installation.
- Keep package-manager commands, package IDs, architecture, dependency order, and resolver diagnostics out of the default browsing path; expose them as technical details.
- Prefer task-oriented navigation labels such as Home, Everyday Apps, Browse Software, and My Setup over implementation-oriented labels.
- Maintain keyboard accessibility, readable text, visible focus, adequate control sizes, and reduced-motion support.
- Do not use decorative polish to conceal incomplete functionality. Capability limits must remain clear and plain-language.

### Current implementation milestone
- Navigation labels are more user-oriented.
- Browse Software uses "Add to my setup" selection language and hides platform/architecture overrides behind an advanced disclosure.
- Per-package install mappings and platform metadata are hidden under Technical details.
- Selection state is shared between Browse Software and My Setup, so choices survive navigation.
- The catalogue review step links directly to My Setup.
- The preview-only boundary is stated in plain language.
- This is an initial usability correction, not completion of the full UX redesign. Dashboard onboarding, category discovery, accessibility review, and user testing remain open.


## Dashboard onboarding UX milestone

- The Dashboard primary action now leads to the currently functional Browse Software flow instead of an unfinished environment page.
- Added a plain-language three-step introduction: choose apps, review choices, save a setup plan. It explicitly states that installation is not enabled.
- Renamed overview cards to familiar user goals and added descriptions that do not assume technical knowledge.
- Grouped detailed hardware, storage, and analysis data under a technical-details disclosure while retaining a concise system overview.
- This improves first-use guidance but does not claim the full product is ready for novice users; further usability and accessibility review remains required.


## Software discovery UX — category and selection controls

- Added visible category chips with live item counts instead of a technical dropdown.
- Reworded search to a user-goal prompt ("What app are you looking for?").
- Added a persistent selected-app summary with names and a clear action.
- Reworded bulk selection and count controls in familiar language.
- Replaced plugin-centric empty catalogue copy with transparent starter-catalogue guidance; do not imply a broad catalogue exists when only a small starter set is bundled.
- Category filters remain data-driven from catalogue metadata; no synthetic packages or unsupported categories are fabricated.


## CI Run #162 — frontend JSX correction
- CI for head `9b37aa52a4273040f3b87e13e8049a357e1ee41b` exposed a TypeScript JSX parse error in the Dashboard system-status nested conditional. Rust tests and Rust compilation passed on both hosted platforms; frontend build failed on both at `App.tsx` lines 256–257.
- The nested fragment wrappers in the system-status/analysis branch were replaced with named `div` wrappers to make the JSX structure explicit. This is a source correction only; it is not considered verified until a new current-head CI run passes.
- PR remains Draft and unmerged. Windows desktop walkthrough and Linux runtime testing remain outstanding.


## CI Run #163 — Dashboard technical-details JSX nesting fix
- Current-head CI run #163 (50928092462) completed with failure on both Windows and Ubuntu.
- Rust validation passed: Windows reported 81 tests and Ubuntu reported 87 tests; both cargo check --locked steps succeeded. Frontend compilation failed on both platforms at App.tsx lines 201, 224, 257–258, and 273.
- Root cause: the Dashboard technical-details details closing tag appeared after its containing system-status conditional had already closed. The closing tag has now been moved before the system-status container closes, preserving the intended nesting.
- This source correction is not considered verified until a new CI run against the corrected code head passes.
- PR remains Draft and unmerged. Windows desktop walkthrough and Linux runtime testing remain outstanding.


## Built-in starter catalogue recovery behavior

- The first-run bundled example plugin is seeded into the user data directory without replacing an existing plugin directory.
- If the existing `example` directory contains the exact bundled manifest, startup may safely repair a missing catalogue directory or missing `packages.json` using exclusive-create semantics.
- Existing catalogue files are never overwritten, including user-edited data. A directory with a different manifest, or an existing directory without a manifest, is treated as user-owned and is not adopted or modified.
- Symlinked or non-directory plugin/catalogue paths are rejected.
- This specifically closes the interrupted-first-run case where the plugin directory could be created but the catalogue file was not, causing the starter Git entry to remain absent on later launches.


## Catalogue source recovery and host-aware defaults

- Software Catalogue initializes its target platform and architecture from read-only package-manager host detection instead of assuming Windows x86_64.
- When no catalogue entries are available, the empty state distinguishes disabled sources, source-reading diagnostics, enabled sources with no entries, and a missing starter source.
- The empty state offers a direct route to Plugins when a source may need attention.
- Catalogue refresh loads the plugin catalogue and host target together; failure to detect the host does not prevent browsing.


## Starter software catalogue expansion

- Expanded the bundled, data-only starter catalogue from Git-only to 15 concrete entries across four user-facing collections:
  - Everyday: Firefox, Chrome, 7-Zip, VLC.
  - Developer: Git, GitHub Desktop, GitHub CLI, Visual Studio Code, Python, Node.js.
  - Gaming: Steam, OBS Studio, Discord.
  - Advanced: Microsoft PowerToys, Notepad++.
- GitHub Desktop and GitHub CLI are separate applications with distinct workflows. Git remains the version-control engine; GitHub Desktop is a graphical client, and GitHub CLI is the terminal client.
- GitHub Desktop is currently declared Windows-only. Its upstream project states that Linux is not officially supported; community forks/installers are not silently treated as official support.
- Package identifiers and WinGet mappings are declarative metadata. The WinGet community manifest repository is the source of package identity, while the actual configured source and repository availability still need runtime verification.
- Linux package names are distribution-repository mappings, not proof that a package exists in every enabled repository. Some distributions require optional repositories to be enabled. Current package-manager detection checks executable presence only and does not inspect repositories, package candidates, signatures, or readiness.
- Platform/architecture metadata is intentionally conservative for entries whose native architecture support has not been confirmed.
- The bundled starter catalogue is version-migrated only when the installed catalogue exactly matches the previous untouched one-entry starter file. Customized catalogue contents are preserved.
- The four collection pages now load live catalogue entries and share selection state with Browse Software and My Setup. Backup and Settings remain planned/preview-only.
- No install execution, downloading, elevation, or system mutation was introduced.


## 16. Catalogue metadata provenance and review freshness

- Catalogue package definitions may include the paired fields `metadataSource` and `metadataReviewedAt`.
- `metadataSource` is an HTTPS publisher reference used by the metadata reviewer; `metadataReviewedAt` is a real calendar date in ISO `YYYY-MM-DD` form.
- The fields are optional for backwards compatibility, but must either both be present or both be absent. Invalid URLs, malformed dates, and impossible calendar dates reject the package definition.
- The UI exposes the review date and a clearly labelled publisher reference inside the progressive-disclosure technical details, not as a claim that the package manager repository is currently available.
- A publisher reference does not prove a package-manager identifier, repository state, signature, or installability. Those require separate source-specific verification before execution is enabled.
- The bundled starter catalogue records its current review date as 2026-12-22 and uses each publisher's official website as the reference. This is a review checkpoint, not a guarantee of current upstream state.


## 17. Package mapping verification status

- Each package-manager mapping may declare `verificationStatus`: `unverified`, `upstream-confirmed`, or `repository-confirmed`.
- Missing status is interpreted as `unverified` for backwards compatibility. Unknown status values reject the catalogue entry.
- `upstream-confirmed` means the package identifier was checked against an authoritative upstream package definition or publisher source. `repository-confirmed` means availability was additionally checked against the relevant distribution/repository context. These states must never be assigned from package-name similarity alone.
- The current starter mappings are explicitly `unverified`; previous metadata review dates refer to general publisher metadata and do not imply package ID verification.
- The UI discloses mapping confidence. Unverified mappings must not be represented as install-ready or trusted. Before installation execution is enabled, a separate policy must decide whether to block, warn, or require confirmation for each status.


## 18. Development and first-release validation policy

- During active feature development, do not run automated tests, builds, formatting checks, or CI workflows after individual changes, batches, or milestones.
- Keep development focused on implementation, code review, security reasoning, source-level inspection, and mandatory documentation updates.
- Do not trigger or request CI as a routine development step. Existing historical CI results remain historical evidence for their exact commit only and must not be presented as validation of later changes.
- Defer the comprehensive test/build/CI campaign until the first-release readiness phase, immediately before the first public release candidate.
- At that phase, run the full supported validation matrix, resolve release-blocking findings, and record exact commit SHAs, environments, results, and remaining limitations in HANDOFF.md.
- A narrowly scoped diagnostic check may be proposed only when an exceptional, concrete technical risk threatens data integrity, security, or the ability to continue implementation. Do not use this exception for routine confidence checks.
- Source review and static reasoning during development are not tests and must never be reported as test results.


### WinGet mapping evidence review — 2026-12-22

- A source-level spot review found exact package identifiers in the Microsoft community WinGet manifest repository for 7zip.7zip, OBSProject.OBSStudio, Discord.Discord, and GitHub.cli.
- Evidence pages: https://github.com/microsoft/winget-pkgs/tree/master/manifests/7/7zip/7zip ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/o/OBSProject/OBSStudio ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/d/Discord/Discord ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/g/GitHub/cli
- This confirms that those identifiers appear in the community WinGet source at review time. It does not establish publisher ownership, package authenticity, current availability on a user's machine, or successful installation.
- No current verification status was upgraded: the existing upstream-confirmed label is reserved for an authoritative upstream package definition or publisher source, while repository-confirmed refers to a relevant distribution/repository context. A distinct status for package-manager-catalogue presence should be designed before representing this narrower evidence in the UI.
- All other WinGet mappings and all APT/DNF/Pacman mappings remain unverified pending exact-source and distribution-context review.


## 19. Package-manager catalogue listing evidence

- Added the distinct mapping status `catalogue-listed` for evidence that an exact package identifier appears in a package-manager catalogue or manifest repository, without implying publisher-side confirmation or availability in the user's configured repositories.
- This status is intentionally weaker than `upstream-confirmed` and `repository-confirmed`. It must not be interpreted as install readiness, authenticity, successful installation, or local availability.
- Four WinGet mappings are labelled `catalogue-listed` based on exact manifest paths in the Microsoft community WinGet repository: `7zip.7zip`, `OBSProject.OBSStudio`, `Discord.Discord`, and `GitHub.cli`. Their source evidence is recorded in the preceding review entry.
- All other starter mappings remain `unverified`. No APT, DNF, or Pacman mapping is upgraded by this change.


## 20. Read-only installed software inventory

- Added a separate asynchronous `list_installed_software` command so the installed-software inventory is not conflated with the system summary count.
- Windows reads uninstall registry entries from machine/user and 64-bit/32-bit registry locations. It deliberately avoids `Win32_Product`, which can trigger Windows Installer consistency checks. System components and entries labelled as updates/hotfixes are filtered.
- Linux queries the first available local package database in this order: dpkg, RPM, Pacman. It does not refresh repositories or invoke install/update operations.
- Responses are bounded to 2 MiB and 5,000 entries; fields are length/control-character checked. The response includes source, completeness, and explicit coverage limitations.
- Inventory records are evidence of package/registry registration only, not proof that an application is executable, current, publisher-authentic, or safe. Portable/manual installs may be missing. Do not match software by display name alone; exact manager-specific identifiers and conservative confidence rules are required before suppressing installation recommendations.
- This is backend inventory groundwork only. Catalogue reconciliation and user-facing installed-state badges remain future work.
- No automated tests, formatting, builds, or CI were run; first-release validation remains the agreed gate.


## 21. Installed software inventory presentation

- Added an Installed Apps destination to the main navigation and connected it to the asynchronous list_installed_software Tauri command.
- The view displays source, inventory count, completeness, name, optional version/publisher, and source-specific identifier; it supports refresh and local search.
- Loading, error, empty, filtered-empty, and incomplete-inventory states are presented explicitly. The UI explains that the scan is read-only and documents source coverage limitations.
- Entries are labelled “In inventory”, not “Installed and verified”. No automatic matching against catalogue entries or installed-state suppression is performed. Display-name similarity and Windows uninstall product GUIDs are not treated as package-manager IDs.
- The screen provides a direct route back to Browse Software. It does not expose uninstall/update actions.
- No tests, builds, formatting checks, or CI were run, consistent with the first-release validation policy.


## 22. Conservative installed-software catalogue association

- The Installed Apps screen now also reads the enabled plugin catalogue and associates inventory rows only when the package database source identifies the manager unambiguously and the package identifier exactly equals a catalogue install-method identifier.
- Currently eligible source-to-manager mappings are dpkg database → APT and Pacman local database → Pacman. Matching is exact and case-sensitive; no fuzzy name, publisher, or version matching is used.
- Windows uninstall-registry product GUIDs are not interpreted as WinGet package IDs. RPM inventory is not auto-associated because the RPM database alone does not distinguish DNF from Zypper.
- Exact associations are labelled “Exact package match” and display the catalogue entry and manager. Other rows remain “In inventory”; absence of a match is not evidence that the software is absent from the catalogue.
- Search also includes exact-match catalogue names. Inventory retrieval and catalogue lookup fail independently: if catalogue loading fails, the inventory remains visible with a comparison-unavailable notice. The association is informational only and does not change installation selection, hide catalogue entries, or initiate updates/uninstalls.
- No tests, builds, formatting checks, or CI were run under the first-release validation policy.


## 23. Installed version context — update-awareness groundwork

- Exact package-identity matches now display the installed version beside the catalogue-declared package version, where either value exists.
- The catalogue metadata review date and publisher reference are displayed with the version context when available.
- Catalogue version is descriptive metadata; its provenance/review timestamp does not establish that it is the newest upstream or repository release. The UI therefore calls it “Catalogue reference” and explicitly states that no update status has been determined.
- No version ordering, “update available” badge, update command, remote release polling, or package-manager repository refresh is performed.
- Inventory and catalogue remain read-only. This milestone is a transparent version-context foundation, not a software update checker.
- No tests, builds, formatting checks, or CI were run under the first-release validation policy.


## 24. Persistent setup selection and local backup/restore

- The selected software catalogue IDs are now persisted in the application data directory and restored when Bifrost starts.
- Selection persistence uses a bounded JSON file, strict canonical ID validation, duplicate rejection, and atomic sibling-temp replacement.
- Backup snapshots are stored locally under the Bifrost application data directory. Each snapshot contains schema version, unique backup ID, creation timestamp, and selected software catalogue IDs.
- The backup store is bounded to 20 retained snapshots; each file is limited to 1 MiB and each selection to 1,000 unique IDs. Backup discovery rejects symlink/non-regular files and skips malformed or unsupported snapshots.
- Restore validates the snapshot identity, schema, bounds, and every package ID before replacing the saved selection. The UI asks for confirmation and clearly states that restore replaces only Bifrost's software selection.
- These backups do not include installed applications, personal files, operating-system settings, credentials, plugin files, or installation history. They do not execute package managers or modify the host.
- This is the first operational Backup & Restore milestone, not a full-system backup utility.
- No tests, builds, formatting checks, or CI were run during development, per the first-release validation policy.


### Backup/restore safety follow-up

- Loading a missing workspace selection file yields an empty first-run selection. An existing malformed, oversized, symlink, or non-regular file is reported rather than silently replaced.
- Automatic selection persistence is serialized in the UI so rapid selection changes are written in order.
- If the saved selection cannot be read, automatic writes remain paused to preserve the original file for recovery.
- Restore first loads the current catalogue and excludes backup IDs that are no longer available; it never silently resurrects unavailable package definitions.
- Focused Rust tests have been authored for selection persistence, invalid/duplicate IDs, backup round-trip, and path traversal rejection. They have not been executed.


## 24. Persistent appearance and motion preferences

- Settings is now a functional page for Dark/Light appearance and a Reduce motion preference.
- Preferences are stored in the application data directory as `preferences.json`, independently from selected software and backup snapshots.
- The preference document has schema version 1, rejects unknown fields, unsupported schema versions and unknown theme values, and uses the existing bounded read and atomic-write safeguards.
- Missing preferences use the safe defaults: Dark theme and motion enabled.
- If an existing preferences file cannot be read or validated, the UI keeps controls read-only and does not overwrite the unreadable file automatically.
- Theme selection applies to the Bifrost interface only, including dashboard diagnostics, catalogue, installer, backup and settings surfaces. Preference UI reports loading, saving, saved, failed and unavailable states. Reduce motion suppresses decorative CSS animation and transition effects; it does not alter operating-system accessibility settings or operational behavior.
- English remains the only currently supported UI language. Arabic/RTL is explicitly identified as planned and is not exposed as a misleading selectable option.
- Preference persistence tests were authored but not executed, in accordance with the development validation policy.


## 25. Installed version reference comparison

- When an installed inventory item has an exact package identity match and both installed and catalogue reference versions are present, the UI compares their trimmed text values for exact equality.
- Results are deliberately worded as "Text matches catalogue reference" or "Text differs from catalogue reference". Missing values are shown as comparison unavailable.
- This is not semantic version ordering, does not determine which version is newer, and does not indicate that an update is available or that software is current.
- The existing warning remains visible: Bifrost has not checked the latest upstream release or repository version.
- This comparison does not change installed software, catalogue metadata, package plans, or installation jobs.


## 26. Installed Apps comparison clarity

- Exact textual version comparisons are explicitly differentiated from semantic version ordering and update detection.
- The Settings page distinguishes preference loading from a failed/unavailable preference store. It no longer describes the initial loading state as a read-only failure.
- If a preference save fails, the page displays a warning that the visible choice may not persist after restart and permits another change/save attempt.


## 27. Catalogue-backed environment quick-start profiles

- Developer Environment includes optional "Core developer toolkit" and "GitHub workflow" selection profiles.
- Gaming Environment includes optional "PC gaming essentials" and "Gaming creator toolkit" selection profiles.
- Profiles reference only existing concrete catalogue IDs from the bundled catalogue. No profile invents package definitions or adds placeholders.
- Profile application merges available IDs into the existing selection without duplicates and preserves all other selected software.
- UI reports how many profile entries are present in the enabled catalogue and how many are already selected. Missing entries are omitted; a profile with no available entries cannot be applied.
- Applying a profile only changes the saved software selection. It does not resolve, download, approve or install packages. The normal resolver and installation preview remain the next review step.


## 28. Package mapping verification in installation previews

- Installation preview steps now carry the selected package mapping's `verificationStatus` from catalogue metadata.
- The Installer displays one of four explicit confidence labels: repository confirmed, upstream confirmed, listed in package catalogue, or not independently verified.
- This status describes evidence for the package identifier mapping only. It is not a security/trust verdict, source authenticity guarantee, package availability check, or permission to execute.
- Steps without a selected manager/mapping do not display a mapping-confidence badge.
- Legacy serialized preview steps without this field deserialize as `unverified`, preventing older snapshots from receiving an optimistic status.
- No execution behavior is enabled or changed; previews remain non-executing.
- Compatibility and serialization tests were added but not executed during development.


## 29. Catalogue metadata review-age awareness

- Installed Apps computes a conservative age label from the catalogue metadata review date using UTC calendar days.
- Review age labels: recently reviewed (0–180 days), aging (181–365 days), stale (over 365 days), or unknown (missing, malformed, invalid-calendar, or future date).
- The label describes only the age of the catalogue metadata review. It does not establish that an installed version is current, that a package is available, or that a source is safe/authentic.
- Exact installed-version text comparison remains unchanged and is not promoted to semantic version or update detection.
- The UI explains the distinction next to the review-age label.


## 30. Installed-software catalogue filters

- Installed Apps provides three filters: all inventory entries, exact catalogue identity matches, and entries without an exact catalogue match.
- Counts are based on the same conservative identity rule already defined: exact package ID plus an unambiguous supported manager/database source only.
- Search text is applied together with the selected filter; sorting remains alphabetical.
- If catalogue loading fails, catalogue-dependent filters are disabled and the view returns to All. The UI does not mislabel every installed app as unmatched when comparison data is unavailable.
- Filtering is read-only and does not change installed software or setup selections.


## 31. Installed-software package mapping evidence

- Exact installed-software catalogue associations now carry the matched install method's `verificationStatus` into the Installed Apps view.
- The UI labels the evidence level as Repository confirmed, Upstream confirmed, Listed in package catalogue, or Not independently verified. Missing legacy values default to `unverified`.
- Evidence describes the degree of support for the package-ID mapping only. It is not a package authenticity verdict, publisher trust decision, repository availability check, latest-version check, or permission to execute an installation.
- The evidence label is shown only when the existing exact identity association succeeds. No fuzzy matching or additional association rules are introduced.
- Dark and light themes have distinct readable treatments for each evidence level.
- This is display-only. Installed inventory remains read-only; no install, update, or uninstall action is added.
- Validation remains deferred to the first-release gate; no tests, builds, formatting checks, or CI are run during development.

## UX redesign (supersedes earlier navigation and dashboard layout)

### Audit findings
- Eleven navigation entries, several overlapping (Essential, Developer, Gaming, Advanced, Catalogue).
- Home competed for attention: two hero areas, repeated calls to action, decoration, diagnostics.
- “My Setup” listed the whole catalogue again instead of the user's choices.
- Developer wording (dependency resolution, command preview, target architecture) sits in core flows.
- Real installation is absent; screens must keep saying so plainly.

### Direction
- Journey: choose apps → check my list → save it.
- Navigation: Home, Get apps, My list, On this computer, Saved lists; More: App sources, Settings.
- One primary action per screen; technical detail behind disclosure; no decorative headers.

### Remaining
1. Merge goal collections into Get apps as filters.
2. Rewrite My list and preview results in plain language.
3. Loading, empty and error states per page, with a retry action.
4. Keyboard and contrast review in both themes.

### Decisions and batch 2
- Approved: project name stays Bifrost Yggdrasil; technology stays Rust, Tauri 2, React and TypeScript.
- Approved order: finish the UI, then real installation on Windows (WinGet) with confirmation, progress and errors, then Linux, then restore after reinstall. Installation is not implemented yet.
- Implemented (not built or tested): goal collections are category filters inside Get apps; My list shows check results in plain language with technical details collapsed.

### Approved sidebar (supersedes the navigation list above)
Sidebar: Essential Apps, Developer Environment, Gaming Environment, Advanced Tools, Installed Apps (more may be added later). My list, Saved lists, App sources and Settings sit in the top bar. Home opens from the logo.

### Approved: My list removed; direct install
The My list page is removed. Users choose apps in any section and press Install, confirm, and see per-app results. Windows uses WinGet (one install at a time, catalogue package IDs only). Linux installation is not implemented. Not built or tested.

### Update, remove and installed status (Windows)
Cards mark catalogue apps that WinGet reports as installed (from `winget export`). Installed Apps offers Update and Remove (with confirmation) for those apps. Not built or tested.

### App tiles and wider catalogue
Sections show apps as icon tiles (brand icons from the simple-icons package, initials when none). Added Windows entries for apps in the early project proposal; WinGet IDs were checked against microsoft/winget-pkgs on 2026-12-22. Drivers are not included.


## 32. Bifrost AI Platform Architecture

### 32.1 Approved Product Direction and Scope

Bifrost AI is an approved first-class platform inside Bifrost. The approved long-term vision is a comprehensive AI platform that can progressively expand into an independent development and automation environment while remaining integrated with Bifrost's system-management capabilities.

The service-access policy is provider-neutral and inclusive:
- Support available AI services whether they are free, free-tier, usage-based, credit-based, subscription-based, or enterprise-paid, provided the provider exposes a supported and legitimate integration path.
- Support local models and local inference runtimes.
- Allow users to bring their own provider accounts and credentials.
- Do not require Bifrost itself to bundle, resell, subsidize, or pay for third-party AI usage.
- Clearly disclose provider pricing, quotas, model limitations, regional restrictions, and account requirements when that information is available.
- Never imply that a service's free website interface automatically grants free API access.
- Do not bypass provider authentication, access controls, rate limits, terms, or intended API interfaces.

This is a broad compatibility goal, not a claim that every AI service can or will be integrated. A provider is supported only through a documented API, SDK, local runtime, command-line integration, or other explicitly approved interface.

### 32.2 Product Principles

Bifrost AI must follow these principles:

1. **Provider neutrality:** Users can choose providers and models without making the application dependent on one vendor.
2. **Capability-aware design:** Features are enabled according to the actual capabilities of each model and endpoint, not merely its name.
3. **Local-first option:** Users can use local models where practical, with clear hardware requirements and no mandatory cloud dependency for supported local workflows.
4. **User control:** Users choose which provider receives a request, which model is used, what context is shared, and whether tools may act.
5. **Transparent cost:** Show available pricing and usage information, warn about potentially billable operations, and provide configurable limits where provider data allows.
6. **Secure by default:** Credentials, files, conversations, tool permissions, and local execution must be protected.
7. **Composable modules:** Chat, model management, agents, retrieval, generation, and automation share common services but remain independently evolvable.
8. **Graceful capability fallback:** Explain unsupported features and offer alternatives without silently changing the user's selected provider or model.
9. **Open extension model:** New providers, models, tools, and workflow integrations should be addable through validated adapters and extension contracts.
10. **Honest status:** Planned integrations must not be presented as implemented, verified, or supported until they exist and pass the relevant checks.

### 32.3 Bifrost AI Functional Areas

The long-term Bifrost AI workspace is organized into the following functional areas:

**A. AI Chat Hub**
- Multi-provider conversations in one consistent interface.
- Conversation history, search, rename, archive, pin, export, and delete.
- Streaming responses where supported.
- Markdown, code blocks, tables, structured output, and supported rich content.
- Attachments and multimodal inputs according to provider/model capabilities.
- Per-conversation provider, model, system instructions, parameters, and context settings.
- Regenerate, edit/resubmit, branch conversation, and compare responses where supported.
- Clear indication of the active provider, model, local/cloud execution, and relevant usage/cost data.

**B. Model Centre**
- Discover and browse models from configured providers and local runtimes.
- Search and filter by provider, modality, capability, context size, availability, license, price, and local/cloud execution.
- Display model metadata, supported input/output modalities, tool calling, structured output, context limits, and known constraints.
- Distinguish provider model identifiers from Bifrost's internal model records.
- Refresh provider model lists without assuming all providers expose a complete catalogue.
- Track local model downloads, installed versions, storage usage, and runtime availability.

**C. Provider Centre**
- Add, configure, test, disable, and remove provider connections.
- Support official provider APIs and documented compatible endpoints.
- Support multiple accounts or profiles per provider where permitted and useful.
- Support API-key authentication and provider-supported OAuth or other secure authentication flows.
- Support custom OpenAI-compatible endpoints only when the endpoint's compatibility is explicitly configured and tested.
- Show connection state, account identity where safely available, rate-limit information, and provider-specific settings.
- Never store credentials in plain-text application configuration or logs.

**D. Local AI**
- Detect and connect to supported local inference services, initially including Ollama and LM Studio.
- Discover local endpoints and installed models through documented local APIs.
- Start, stop, and monitor local runtimes only through supported and permission-aware mechanisms.
- Download, update, remove, and inspect local models when the runtime exposes a supported operation.
- Display model size, quantization where known, storage requirements, RAM/VRAM estimates, context settings, and runtime status.
- Allow users to configure model storage locations and preserve existing user data by default.
- Never delete or relocate model files without explicit user approval.
- Local runtime adapters must remain independent from cloud provider adapters.

**E. Model Arena**
- Send the same prompt and selected context to multiple chosen models.
- Present responses side by side with provider/model attribution.
- Allow users to compare quality, latency, usage, and cost when reliable measurements are available.
- Support sequential and parallel execution where safe and supported.
- Make it clear that sending a prompt to multiple providers shares that prompt with each selected provider.
- Require confirmation before a comparison that may incur material cost or disclose sensitive context to additional providers.
- Do not present subjective model rankings as objective facts.

**F. AI Studio**
- Provide a unified workspace for supported image, audio, video, transcription, speech, and other generative capabilities.
- Organize workflows by task and capability rather than assuming every model supports every modality.
- Display input/output constraints, resolution or duration limits, supported formats, generation cost, and provider restrictions where available.
- Allow users to save generated assets and associate them with projects.
- Use provider-specific adapters for modalities and generation endpoints.
- Do not promise a modality until at least one supported provider integration exists.

**G. Agent Workspace**
- Create, configure, run, pause, resume, inspect, and manage AI agents.
- Agents may use approved models, tools, knowledge sources, and workflows.
- Provide reusable agent profiles and task templates.
- Show the agent's current task, planned actions, tool requests, execution status, and final report.
- Support bounded multi-step execution with time, token, cost, iteration, and tool-call limits.
- Require explicit approval for sensitive, destructive, externally visible, financial, or system-changing actions.
- Provide cancellation and recovery controls wherever technically possible.
- Keep model reasoning separate from trusted application-side policy enforcement.

**H. Knowledge Workspace**
- Import user-selected documents and supported data sources.
- Index content locally by default where practical.
- Provide retrieval-augmented generation (RAG) with source references and document-level access controls.
- Allow users to create separate knowledge collections for projects or tasks.
- Show which sources were used in an answer and allow users to inspect them.
- Respect file permissions and user-selected inclusion/exclusion rules.
- Do not upload documents to cloud providers unless the user has selected a workflow that requires it and has been informed.

**I. Automation and Workflow Studio**
- Create reusable workflows that connect triggers, AI steps, tools, conditions, and outputs.
- Support manual execution first, then approved scheduled or event-based triggers.
- Provide visible workflow graphs, inputs, outputs, run history, error states, and retry behavior.
- Support human approval checkpoints.
- Keep workflow definitions declarative and versioned.
- Prevent untrusted workflow definitions from invoking arbitrary commands or bypassing permission checks.

**J. Developer Environment**
- Progressively provide AI-assisted coding, repository understanding, code explanation, debugging assistance, code review, documentation generation, and controlled development workflows.
- Integrate with local workspaces and repositories only after the user selects and authorizes them.
- Support IDE/editor and Git integrations through explicit adapters.
- Separate read-only code analysis from file modifications, command execution, commits, pushes, and deployment.
- Require explicit approval before modifying files or running commands with side effects.
- Provide change summaries and preserve recoverable work where practical.
- This area is a long-term expansion, not a claim that Bifrost initially replaces a full IDE.

### 32.4 AI Core and Internal Service Boundaries

Bifrost AI will be implemented as a modular subsystem of the Rust Application Core. It must not be implemented as a collection of unrelated UI components that each call provider APIs directly.

The initial logical service boundaries are:

- `ai::provider_registry`: provider definitions, registration, connection profiles, and provider lifecycle.
- `ai::model_registry`: model identities, metadata, capability declarations, and availability.
- `ai::capability`: normalized capability descriptions and feature negotiation.
- `ai::inference`: request validation, model invocation, streaming, cancellation, and normalized responses.
- `ai::routing`: explicit model selection and optional user-configured routing policies.
- `ai::conversation`: conversations, messages, attachments, branches, and history operations.
- `ai::credentials`: secure credential references and authentication lifecycle.
- `ai::local_runtime`: local runtime discovery and management.
- `ai::arena`: multi-model comparison orchestration.
- `ai::studio`: modality-specific generation and media job coordination.
- `ai::agent`: agent definitions, run state, bounded execution, and approvals.
- `ai::tools`: tool registry, schemas, invocation dispatch, and permission checks.
- `ai::mcp`: Model Context Protocol client/server integration, subject to transport and security review.
- `ai::knowledge`: document ingestion, parsing, indexing, retrieval, and source references.
- `ai::workflow`: workflow definitions, scheduling interfaces, execution state, and approvals.
- `ai::usage`: token/credit/usage observations, cost estimates, quotas, and user budgets.
- `ai::policy`: data-sharing rules, safety checks, permission enforcement, and audit decisions.
- `ai::telemetry`: privacy-preserving local diagnostics and performance measurements; no default behavioral telemetry.
- `ai::storage`: AI-specific persistence interfaces backed by the shared data layer.

These are logical boundaries, not a requirement to create a separate Rust crate for every module. Keep the initial implementation cohesive and split crates only when justified by dependency, security, or maintenance boundaries.

### 32.5 Provider Adapter Architecture

All external and local model integrations must use a common provider-adapter contract.

A provider adapter is responsible for:
- Provider identity and supported endpoint types.
- Authentication requirements and credential references.
- Model discovery where supported.
- Capability discovery or explicit capability declarations.
- Request/response translation.
- Streaming translation where supported.
- Error normalization and retry classification.
- Rate-limit and quota information where exposed.
- Usage metadata and pricing metadata where exposed.
- Provider-specific configuration and documented limitations.

The common internal request model must not assume that all providers have identical APIs. Adapters may expose provider-specific features through typed extensions while preserving a portable baseline.

Initial adapter families:
1. Official first-party provider adapters, each using its documented API.
2. OpenAI-compatible API adapter for explicitly configured compatible endpoints.
3. Local runtime adapters, initially Ollama and LM Studio.
4. Future adapters for additional hosted inference platforms and specialized generation services.

Examples of potential providers include OpenAI, Anthropic, Google Gemini, Microsoft/Azure AI services, Mistral, Cohere, xAI, DeepSeek, and other providers that expose a supported integration path. This list is illustrative, not a promise of implementation or endorsement. Provider availability, model identifiers, pricing, regions, and API features change over time and must be maintained as provider metadata rather than hard-coded assumptions.

Provider-specific features must not be falsely normalized. For example, tool calling, image input, audio input/output, structured outputs, reasoning controls, caching, and long-context support must be represented as capability flags or typed feature metadata with known limitations.

### 32.6 Model Identity and Capability Registry

Bifrost must distinguish:
- Provider: the service or runtime that exposes an endpoint.
- Provider account/profile: the user's configured access identity.
- Model: the provider's actual model identifier.
- Model capability profile: the capabilities verified or declared for that model and endpoint.
- Deployment/endpoint: the concrete API or local runtime target.
- Model alias: an optional user-defined friendly name.

A model record should support:
- Stable Bifrost model record ID.
- Provider ID and provider model identifier.
- Display name and publisher.
- Model family and version where known.
- Context window and output limits where exposed.
- Input and output modalities.
- Tool/function calling support.
- Structured-output support.
- Streaming support.
- Image/audio/video capabilities where applicable.
- Embedding or reranking capability where applicable.
- Reasoning/configuration controls where exposed.
- Local/cloud classification.
- License and availability metadata where known.
- Pricing and usage units where published.
- Region and account restrictions where relevant.
- Last-discovered or last-verified timestamp.
- Capability provenance: provider-reported, adapter-declared, or locally verified.

Unknown capabilities must remain unknown, not silently treated as supported. A capability may differ by model version, API endpoint, account tier, region, or provider rollout.

### 32.7 Model Selection and Routing

The default behavior is explicit user selection of provider and model.

Optional routing policies may later select among user-approved models according to:
- Required task capability.
- User-defined preferred providers and models.
- Local-only or cloud-allowed policy.
- Quality, latency, context, and availability constraints.
- User-defined cost ceiling or free-tier preference.
- Provider health and rate-limit state.

Routing must:
- Explain why a model was selected.
- Respect the user's provider allowlist and data-sharing policy.
- Never silently send private content to a different provider as a fallback.
- Never silently change a local-only request into a cloud request.
- Require opt-in before automatic paid fallback or cross-provider retry.
- Allow users to disable automatic routing entirely.
- Keep the selected model visible throughout the operation.

### 32.8 Conversation and Content Data Model

The AI data model should support:
- Conversations and conversation branches.
- Messages with role, content blocks, timestamps, and status.
- Provider/model selection per conversation or message.
- Text, image, audio, video, file, and structured content references where supported.
- Tool calls and tool outputs as distinct typed records.
- Usage and cost observations linked to requests.
- Attachments stored as managed local assets or secure references.
- Source citations and knowledge references.
- User-editable conversation metadata and retention settings.

Conversation history should be stored locally by default. Cloud-side conversation storage must be an explicit provider-specific feature, clearly identified and separately controlled. The user must be able to delete local conversation data and manage locally stored attachments. Deleting local data does not imply deletion of data already transmitted to a provider; provider retention policies must be explained where known.

Do not store API secrets inside conversation records, prompts, logs, exports, or ordinary settings files.

### 32.9 Credential and Account Security

Credentials must be stored using the strongest appropriate operating-system credential store available, such as Windows Credential Manager/DPAPI-backed facilities and supported Linux secret services.

Requirements:
- Store secret values separately from ordinary SQLite records and JSON configuration.
- Persist only opaque credential references and non-secret account metadata in the database.
- Never log API keys, OAuth tokens, authorization headers, or secret request fields.
- Mask secrets in the interface and clipboard-sensitive flows.
- Support credential replacement and revocation guidance.
- Apply least privilege to OAuth scopes.
- Do not transmit credentials to models, plugins, MCP servers, or unrelated providers.
- Treat custom endpoints and certificates as security-sensitive configuration.
- Provide a clear way to remove a provider connection and its local credentials.
- If a secure credential store is unavailable, do not silently fall back to plaintext storage; explain the limitation and require an explicitly approved safer alternative.

### 32.10 Local AI Runtime and Hardware Awareness

The local AI subsystem must work through documented runtime interfaces and must not assume that every model can run on every computer.

It should:
- Detect supported local runtimes and their versions.
- Discover configured endpoints and locally available models.
- Read runtime-reported model metadata where available.
- Estimate storage, RAM, and VRAM requirements using model metadata and documented heuristics.
- Display estimates as estimates, not guarantees.
- Consider GPU vendor, VRAM, system RAM, CPU architecture, available disk space, quantization, context length, and concurrent workloads.
- Warn when a model is likely to exceed available resources.
- Allow CPU fallback only when the runtime and model support it and the user accepts expected performance trade-offs.
- Avoid downloading or loading large models automatically.
- Provide controls for model storage location, download progress, cancellation, and cleanup.
- Preserve user-managed model files unless removal is explicitly requested.

Initial local-runtime targets are Ollama and LM Studio. Additional runtimes may be added through the same adapter contract. Bifrost must not claim to implement inference itself merely because it can manage an external runtime.

### 32.11 Tool Registry, MCP, and External Integrations

AI tools are application capabilities exposed to models through controlled, typed interfaces. A model may request a tool call, but the model must never directly execute arbitrary operating-system commands.

The tool architecture must:
- Register tools with stable IDs, descriptions, typed input schemas, output schemas, and permission requirements.
- Validate every tool request against its schema.
- Check user permissions and policy before invocation.
- Record tool execution results and errors.
- Apply timeouts, output-size limits, and cancellation where practical.
- Separate read-only tools from tools with side effects.
- Require explicit approval for sensitive or destructive actions.
- Restrict tools available to each agent, conversation, or workflow.

MCP support may be added as a standardized integration mechanism for local and remote tools. MCP servers are third-party trust boundaries and must be treated as potentially untrusted. Users must review server identity, requested capabilities, permissions, and data shared. Remote servers must not receive conversation content or files by default without a clear user-approved action.

### 32.12 Agent Execution and Automation Safety

The agent runtime is an orchestrator controlled by Bifrost's trusted application code. The model proposes actions; the application validates and decides whether they may execute.

Mandatory controls:
- User-defined task scope and explicit completion criteria.
- Maximum steps, time, tokens, cost, and tool calls.
- Per-tool allowlists and permission levels.
- Human approval checkpoints.
- Cancellation and safe-stop behavior.
- Isolation for code execution and file operations where feasible.
- Workspace scoping and path validation.
- No unrestricted shell, administrator, or network access by default.
- No hidden persistence, background activity, or autonomous system changes.
- No automatic commits, pushes, deployments, purchases, account changes, or destructive file operations without explicit approval.
- Clear action previews before side effects.
- Structured run history and audit events.
- Prompt-injection defenses for untrusted web pages, documents, repository files, tool outputs, and MCP responses.

Permission levels should distinguish at least:
1. Read-only access to user-selected resources.
2. Reversible workspace changes.
3. External network or service actions.
4. System-level or destructive actions.

Higher-risk actions require stronger confirmation. Approval to perform one action must not be interpreted as blanket approval for unrelated future actions.

### 32.13 Knowledge, Retrieval, and Privacy

The Knowledge Workspace should use a pluggable ingestion and retrieval pipeline:
1. User selects files or sources.
2. Bifrost validates file type, size, and access scope.
3. Parsers extract text and metadata.
4. Optional chunking and embedding are performed using a selected local or cloud embedding model.
5. Indexes are stored locally by default.
6. Retrieval returns relevant chunks with source identifiers and page/section metadata where available.
7. The assistant receives only the retrieved context required for the selected task.

Users must be able to inspect, refresh, exclude, and delete indexed sources. The system must track source provenance and avoid presenting generated summaries as original source text. Cloud embeddings or remote retrieval services require explicit disclosure and user approval before document content is transmitted.

### 32.14 Usage, Cost, and Budget Management

Bifrost should provide a unified usage view across configured providers when provider data makes this possible.

Potential metrics:
- Input and output tokens.
- Cached tokens where reported.
- Image/audio/video usage units where reported.
- Provider-reported charges or estimates.
- Local inference duration and resource usage.
- Request counts, errors, and rate-limit events.
- Daily/monthly user-defined budgets.

Requirements:
- Distinguish actual provider-reported charges from estimates.
- Show the currency, pricing source, and last update when available.
- Do not invent pricing or assume that a free tier is permanent.
- Warn when pricing cannot be determined.
- Allow configurable spending limits and confirmation thresholds where supported.
- Do not claim that a local model has zero cost; explain local hardware and electricity trade-offs where relevant.
- Never initiate a paid request without the user's configured authorization and applicable confirmation policy.

### 32.15 AI Plugins and Extension Ecosystem

Bifrost AI will reuse the general plugin architecture where appropriate but must distinguish plugin types and trust levels.

Future extension categories may include:
- Provider adapters.
- Local runtime adapters.
- Model metadata/catalogue sources.
- Tools and MCP integrations.
- Agent templates and skills.
- Knowledge connectors and parsers.
- Studio modality providers.
- Workflow nodes and triggers.

Initial AI integrations should use built-in, reviewed adapters. Third-party executable plugins, if introduced, require a separate sandboxing, signing, permission, update, and compatibility design. Declarative metadata plugins must not gain executable privileges. A plugin marketplace is a future possibility, not part of the initial implementation commitment.

### 32.16 AI User Experience and Navigation

Bifrost AI must be approachable to ordinary users while exposing advanced controls progressively.

The AI workspace should include:
- A clear primary Chat experience.
- Persistent provider/model selection with visible local/cloud status.
- A discoverable Model Centre and Provider Centre.
- A Local AI page with runtime and model status.
- Separate Arena, Studio, Agents, Knowledge, and Automation workspaces as their capabilities become available.
- Useful empty, loading, offline, quota-exceeded, authentication-failed, and provider-error states.
- Clear confirmation dialogs for external data sharing and billable operations.
- Keyboard accessibility and consistent navigation.
- Dark and Light modes and full localization support, including Arabic RTL.
- Advanced model parameters and diagnostics in secondary controls rather than overwhelming the default chat experience.

Bifrost AI should visually and functionally integrate with the main Bifrost application. It must not create a second disconnected settings, credential, or notification system.

### 32.17 Integration with Existing Bifrost Architecture

Bifrost AI must integrate with, but remain separated from, the existing system-management modules.

Shared infrastructure:
- Application Core and command boundary.
- SQLite data layer and migration system.
- Secure credential abstraction.
- Logging and diagnostics.
- Plugin registry and compatibility validation.
- Localization and design system.
- Permission and confirmation framework.
- File selection and managed asset storage.
- Update and notification infrastructure.

Strict boundaries:
- AI providers do not gain direct access to system installation adapters.
- AI agents cannot bypass the Software Resolver or Installation Engine.
- AI-generated software definitions must pass the same catalogue schema, provenance, compatibility, and trust validation as all other definitions.
- AI may propose a system operation, but the existing approval and execution workflow remains authoritative.
- AI tools must call narrow, explicitly registered application commands rather than invoke arbitrary Rust internals.
- The system-management product remains usable when no AI provider is configured.
- Core setup and installation features must not depend on a cloud AI service.

### 32.18 Proposed Data and Storage Organization

The AI subsystem will use the shared SQLite database with versioned migrations for structured metadata. Large attachments, model files, indexes, and generated media should be stored as managed files rather than large database blobs where appropriate.

Proposed logical entities include:
- `ai_providers`
- `ai_provider_accounts`
- `ai_credentials_refs`
- `ai_models`
- `ai_model_capabilities`
- `ai_conversations`
- `ai_messages`
- `ai_message_parts`
- `ai_attachments`
- `ai_tool_definitions`
- `ai_tool_invocations`
- `ai_agents`
- `ai_agent_runs`
- `ai_approvals`
- `ai_knowledge_collections`
- `ai_knowledge_sources`
- `ai_index_records`
- `ai_workflows`
- `ai_workflow_runs`
- `ai_usage_records`
- `ai_audit_events`

These are logical entities, not a finalized SQL schema. Exact table relationships, retention rules, migrations, indexes, and encryption strategy must be designed before implementation.

Suggested managed storage areas:
- `ai/attachments/`
- `ai/generated/`
- `ai/indexes/`
- `ai/cache/`
- `ai/workspaces/`

Model weights must remain under the user's configured runtime/model storage location and should not be copied into Bifrost's managed data directory by default.

### 32.19 Proposed Internal Request Lifecycle

A standard AI request should follow a controlled pipeline:

1. UI submits a typed request to the Rust Core.
2. Core validates the request, selected provider/model, attachments, and user policy.
3. Capability service checks whether the selected model supports the requested input and output features.
4. Credential service resolves the selected provider credential securely.
5. Usage service estimates or retrieves cost information when available.
6. Policy service checks local/cloud restrictions, data-sharing choices, and confirmation requirements.
7. Router dispatches the request to the selected provider adapter or local runtime adapter.
8. Adapter translates the normalized request and streams or returns provider output.
9. Core normalizes supported response parts, usage metadata, and errors.
10. Conversation storage records the result according to user retention settings.
11. UI displays the result with provider/model attribution, status, and usage information.

Any retry, fallback, or rerouting must re-run the relevant policy and cost checks. Sensitive data must not be silently forwarded to a different endpoint.

### 32.20 Delivery Strategy and Implementation Gates

The approved long-term scope is comprehensive, but implementation must be staged to keep the application maintainable and usable.

**Foundation milestone**
- AI navigation shell and shared AI settings.
- Provider adapter contract and capability model.
- Secure credential storage abstraction.
- SQLite AI data model and migrations.
- Basic error, logging, cancellation, and usage abstractions.

**Core AI milestone**
- First official cloud provider adapters.
- OpenAI-compatible endpoint adapter with explicit configuration.
- AI Chat Hub with streaming where supported.
- Provider Centre and Model Centre.
- Conversation history and local persistence.
- Initial Ollama and LM Studio connections.

**Local and comparison milestone**
- Local model discovery and management.
- Hardware-aware model guidance.
- Model Arena with cost/data-sharing confirmations.
- Provider health and usage dashboard.

**Creation and knowledge milestone**
- AI Studio modality adapters.
- Document ingestion and Knowledge Workspace.
- Source-aware retrieval and citations.

**Agent and automation milestone**
- Typed tool registry and permission system.
- Bounded agent runtime and approval UX.
- MCP integrations after security review.
- Workflow Studio and scheduled triggers only after reliable execution controls exist.

**Developer platform milestone**
- Workspace and repository integrations.
- Code understanding and review workflows.
- Controlled file edits and command execution.
- Advanced development and automation environment.

Milestones describe implementation order, not a reduction of the approved long-term vision. Each milestone must have its own implementation plan, documentation update, and appropriate verification before being marked complete.

### 32.21 Initial Hardware-Awareness Baseline

Bifrost AI must not assume high-end hardware. Local model recommendations should be generated from detected system capabilities rather than fixed universal model lists.

The development machine's previously recorded configuration (approximately 16 GB system RAM and an NVIDIA laptop GPU with 4 GB VRAM) is a useful development constraint, not a product-wide minimum requirement. The application must detect the actual machine at runtime and must not hard-code this configuration.

The initial local AI experience should prioritize:
- Small and quantized models when compatible.
- Runtime-provided memory estimates where available.
- Conservative RAM/VRAM warnings.
- Configurable model storage paths.
- Avoiding concurrent model loads that exceed available resources.
- Cloud options as an explicit alternative, not an automatic fallback.

### 32.22 Implementation Status and Open Decisions

The Bifrost AI platform vision and architecture are approved. This section documents intended architecture and requirements; it does not claim that the AI platform is implemented.

Unless confirmed in a later implementation record:
- AI Chat Hub is not yet implemented as a multi-provider system.
- Provider and model registries are not yet implemented.
- Secure provider credential storage is not yet implemented.
- Ollama and LM Studio integration must be inspected and verified before being described as supported by Bifrost.
- Model Arena, AI Studio, Knowledge Workspace, Agents, MCP, Automation Studio, and Developer Environment are planned capabilities.
- No provider integration, pricing catalogue, model catalogue, or capability matrix should be considered complete without source-backed maintenance and verification.
- No third-party service is included in Bifrost's price or guaranteed to offer a free API tier.

Detailed decisions still required before their respective implementation milestones include:
- Exact first-wave providers and provider API versions.
- Credential-store implementation per supported operating system.
- Exact AI SQLite schema and migration strategy.
- Local runtime API compatibility and minimum supported versions.
- Attachment size/type limits and storage lifecycle.
- Model metadata refresh strategy and provenance.
- Cost-estimation sources and update policy.
- Sandboxing approach for agent code execution.
- MCP transport, authentication, and trust policy.
- Plugin executable isolation and signing policy.
- AI data retention, export, and deletion behavior.
- Supported Studio modalities and first-wave providers.

### 32.23 Official Technical References

The following references inform the integration direction. Provider documentation and protocol specifications must be rechecked during implementation because APIs and capabilities change.

- OpenAI API documentation: https://developers.openai.com/api/docs/
- OpenAI Responses API migration and agentic capabilities: https://developers.openai.com/api/docs/guides/migrate-to-responses
- OpenAI function calling: https://developers.openai.com/api/docs/guides/function-calling
- OpenAI MCP integration and security considerations: https://developers.openai.com/api/docs/guides/tools-connectors-mcp
- Anthropic API documentation: https://docs.anthropic.com/
- Google Gemini API documentation: https://ai.google.dev/gemini-api/docs
- Ollama API documentation: https://docs.ollama.com/api
- LM Studio developer/API documentation: https://lmstudio.ai/docs/developer
- Model Context Protocol specification: https://modelcontextprotocol.io/specification
- OWASP Top 10 for LLM Applications: https://genai.owasp.org/llm-top-10/

### 32.24 Approval Record

**2026-12-23 — Bifrost AI platform direction approved**
- Approved a comprehensive AI platform within Bifrost, designed to expand into development and automation.
- Approved support for eligible free, free-tier, usage-based, subscription, and paid AI services, as well as local models.
- Approved a provider-neutral architecture with explicit adapters, capability-aware model records, secure credentials, local runtime support, controlled agents, and staged delivery.
- Recorded the architecture before implementation; no AI feature is marked implemented by this approval.

## 33. Change Log

### 2026-12-23 — Bifrost AI platform architecture approved
- Expanded the project vision to include a first-class AI platform alongside system setup and software management.
- Added Bifrost AI to the planned application navigation.
- Documented the provider-neutral architecture, cloud and local service policy, model/provider registries, adapter contracts, capability model, chat, arena, studio, local AI, knowledge, agents, tools/MCP, automation, developer workflows, security, data storage, usage/cost controls, integration boundaries, staged delivery, and implementation status.
- Recorded that third-party AI usage may incur separate costs and that website free tiers do not imply free API access.
- No AI implementation or verification was performed as part of this documentation change.


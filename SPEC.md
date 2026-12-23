# Bifrost Yggdrasil — Project Specification

> **Product name:** Bifrost Yggdrasil  
> **Short name:** Bifrost  
> **Developer identity:** Hugin  
> **Tagline:** One System. Every Possibility.

This document is the single source of truth for the project's approved decisions, scope, architecture, safety requirements, and implementation status. Read it before making significant changes. Update it whenever the user approves a meaningful decision or a feature is implemented and tested.

---

## 1. Project Vision

Bifrost Yggdrasil is a free, open-source, modular desktop platform that combines computer setup and software management with a comprehensive, extensible AI environment. It helps users prepare and manage Windows or Linux systems, discover and install software, connect cloud AI providers, run supported local models, create and use AI assistants, and progressively build development and automation workflows.

The project aims to serve ordinary users, developers, gamers, creators, and technical users through one integrated application. Its AI capabilities are designed as a first-class platform within Bifrost, not as a simple chat screen or an unrelated external application.

Bifrost itself is intended to remain free and open source. Third-party AI services may require separate accounts, API credentials, subscriptions, usage credits, or payment. Bifrost does not promise that every provider, model, feature, or system configuration is universally available.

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
- Core system detection and analysis are not implemented yet.
- Software catalogue and installation engine are not implemented yet.
- CLI is not implemented yet.
- Plugin system is not implemented yet.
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
11. Bifrost AI.

Bifrost AI is a major first-class application area with its own internal navigation for Chat, Models, Providers, Local AI, Arena, Studio, Agents, Knowledge, and Automation as capabilities become available. Its detailed architecture is defined in Section 17.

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


## 17. Bifrost AI Platform Architecture

### 17.1 Approved Product Direction and Scope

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

### 17.2 Product Principles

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

### 17.3 Bifrost AI Functional Areas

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

### 17.4 AI Core and Internal Service Boundaries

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

### 17.5 Provider Adapter Architecture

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

### 17.6 Model Identity and Capability Registry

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

### 17.7 Model Selection and Routing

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

### 17.8 Conversation and Content Data Model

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

### 17.9 Credential and Account Security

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

### 17.10 Local AI Runtime and Hardware Awareness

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

### 17.11 Tool Registry, MCP, and External Integrations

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

### 17.12 Agent Execution and Automation Safety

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

### 17.13 Knowledge, Retrieval, and Privacy

The Knowledge Workspace should use a pluggable ingestion and retrieval pipeline:
1. User selects files or sources.
2. Bifrost validates file type, size, and access scope.
3. Parsers extract text and metadata.
4. Optional chunking and embedding are performed using a selected local or cloud embedding model.
5. Indexes are stored locally by default.
6. Retrieval returns relevant chunks with source identifiers and page/section metadata where available.
7. The assistant receives only the retrieved context required for the selected task.

Users must be able to inspect, refresh, exclude, and delete indexed sources. The system must track source provenance and avoid presenting generated summaries as original source text. Cloud embeddings or remote retrieval services require explicit disclosure and user approval before document content is transmitted.

### 17.14 Usage, Cost, and Budget Management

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

### 17.15 AI Plugins and Extension Ecosystem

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

### 17.16 AI User Experience and Navigation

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

### 17.17 Integration with Existing Bifrost Architecture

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

### 17.18 Proposed Data and Storage Organization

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

### 17.19 Proposed Internal Request Lifecycle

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

### 17.20 Delivery Strategy and Implementation Gates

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

### 17.21 Initial Hardware-Awareness Baseline

Bifrost AI must not assume high-end hardware. Local model recommendations should be generated from detected system capabilities rather than fixed universal model lists.

The development machine's previously recorded configuration (approximately 16 GB system RAM and an NVIDIA laptop GPU with 4 GB VRAM) is a useful development constraint, not a product-wide minimum requirement. The application must detect the actual machine at runtime and must not hard-code this configuration.

The initial local AI experience should prioritize:
- Small and quantized models when compatible.
- Runtime-provided memory estimates where available.
- Conservative RAM/VRAM warnings.
- Configurable model storage paths.
- Avoiding concurrent model loads that exceed available resources.
- Cloud options as an explicit alternative, not an automatic fallback.

### 17.22 Implementation Status and Open Decisions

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

### 17.23 Official Technical References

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

### 17.24 Approval Record

**2026-12-23 — Bifrost AI platform direction approved**
- Approved a comprehensive AI platform within Bifrost, designed to expand into development and automation.
- Approved support for eligible free, free-tier, usage-based, subscription, and paid AI services, as well as local models.
- Approved a provider-neutral architecture with explicit adapters, capability-aware model records, secure credentials, local runtime support, controlled agents, and staged delivery.
- Recorded the architecture before implementation; no AI feature is marked implemented by this approval.



## 18. Change Log

### 2026-12-23 — Bifrost AI platform architecture approved
- Expanded the project vision to include a first-class AI platform alongside system setup and software management.
- Added Bifrost AI to the planned application navigation.
- Documented the provider-neutral architecture, cloud and local service policy, model/provider registries, adapter contracts, capability model, chat, arena, studio, local AI, knowledge, agents, tools/MCP, automation, developer workflows, security, data storage, usage/cost controls, integration boundaries, staged delivery, and implementation status.
- Recorded that third-party AI usage may incur separate costs and that website free tiers do not imply free API access.
- No AI implementation or verification was performed as part of this documentation change.

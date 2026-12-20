# Bifrost Yggdrasil — Project Specification

> **Product name:** Bifrost Yggdrasil  
> **Short name:** Bifrost  
> **Developer identity:** Hugin  
> **Tagline:** One System. Every Possibility.

This document is the single source of truth for the project's approved decisions, scope, architecture, safety requirements, and implementation status. Read it before making significant changes. Update it whenever the user approves a meaningful decision or a feature is implemented and tested.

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

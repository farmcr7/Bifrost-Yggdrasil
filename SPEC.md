# DevForge — Project Specification

**Version:** 0.1.0  
**Status:** Initial planning  
**Last updated:** 2026-12-20

> This file is the shared source of truth for ChatGPT and Claude. Read it before making significant changes. Update it after approved decisions or implementation work. Do not assume either assistant can see the other assistant's chat or local changes automatically.

## 1. Project vision

DevForge is a free, open-source, cross-platform desktop application that helps users prepare a computer for everyday use, software development, and gaming after installing Windows or Linux.

It will provide both:
- A graphical desktop interface (GUI) for beginners.
- A command-line interface (CLI) for advanced users.

The goal is to detect the operating system and installed tools, recommend missing components, and help users install and maintain a selected setup.

## 2. Supported platforms

- Windows 10/11.
- Linux distributions.

The application must detect the host operating system and use the appropriate installation mechanism. Linux package-manager support is planned for APT, DNF, Pacman, and Zypper, subject to distribution compatibility.

## 3. Approved technology stack

- Core engine: Rust.
- Desktop framework: Tauri 2.
- Frontend: React.
- Frontend language: TypeScript.
- UI technologies: HTML and CSS.
- Local database: SQLite.
- Software catalogue/configuration: JSON and/or TOML.
- CLI: Rust.

The end-user should not need to install Rust, Node.js, or the development toolchain merely to run a packaged DevForge release.

## 4. Main categories

### 4.1 Essential Applications

Common applications users may want after installing Windows or Linux, such as:
- Web browsers.
- Compression utilities.
- Media players.
- Communication applications.
- Document and PDF tools.
- System utilities.
- File-management tools.

The user can select individual applications or use a curated essentials selection.

### 4.2 Developer Environment

Profiles and tools for:
- Web development.
- Mobile development.
- Desktop development.
- Backend development.
- AI development.
- Database development.
- Game development.
- DevOps.

Planned profiles include Full Stack, Flutter, Python, AI Engineer, Backend, Frontend, Game Developer, Desktop Developer, and DevOps.

### 4.3 Gaming Environment

May include:
- Official GPU vendor applications.
- Gaming dependencies and runtimes.
- Gaming platforms.
- Gaming utilities and recording/monitoring tools.

**GPU driver policy:** DevForge must not directly install GPU drivers. It may detect the GPU vendor and offer the appropriate official vendor application, such as NVIDIA App, AMD Software: Adrenalin Edition, or Intel Graphics Software. The user decides whether to install it.

### 4.4 Advanced Tools

Additional tools for advanced users and specialized workflows.

## 5. Installation modes

Planned modes:
- Basic.
- Advanced.
- Complete.

Users must be able to review and customize the selected applications before installation. “Complete” must not silently install incompatible or irrelevant tools.

## 6. Core capabilities

Planned capabilities:
- Automatic operating-system and distribution detection.
- Hardware and system-information detection.
- Detection of installed applications and development tools.
- Missing dependency detection.
- Installation plan preview.
- User confirmation before system changes.
- Installation progress and logs.
- Per-item error handling; one failed installation should not unnecessarily stop unrelated tasks.
- Post-installation verification.
- Software update support where appropriate.
- Backup/export and restore/import of DevForge configuration and software selections.
- Extensible software catalogue and plugin architecture.
- GUI and CLI interfaces.

## 7. Security and reliability requirements

- Prefer official vendor sources and trusted operating-system package repositories.
- Do not execute arbitrary, untrusted installation scripts.
- Validate package identifiers, download sources, and integrity where feasible.
- Request elevated permissions only when required.
- Explain privileged actions and show the installation plan before execution.
- Never perform destructive actions silently.
- Do not directly install GPU drivers.
- Log actions and errors without unnecessarily collecting personal information.
- Handle unsupported operating systems and failed installations clearly.

## 8. Architecture principles

- Modular architecture with a clear separation between UI, core logic, platform integrations, and software catalogue.
- Shared application behaviour where possible, with platform-specific installation adapters.
- Testable and maintainable code.
- Windows and Linux considered from the beginning.
- Avoid hard-coding software installation logic into UI components.
- Catalogue entries should declare supported platforms, detection method, installation method/source, and verification method.

## 9. Collaboration rules for ChatGPT and Claude

1. Read this file before significant planning or code changes.
2. Treat decisions in **Approved decisions** as fixed unless the user explicitly approves a change.
3. Do not assume the other assistant can see your chat, local files, or uncommitted changes.
4. Before editing, inspect the current repository state and relevant files.
5. Do not overwrite another assistant's work without reviewing it.
6. After an approved decision or meaningful implementation, update this file and the progress log.
7. Report exactly which files changed, what was tested, and any remaining issues.
8. Do not claim a feature is implemented unless it exists in the repository and has been verified.
9. Use Git commits as checkpoints. Avoid force-pushing or destructive Git operations unless the user explicitly approves them.
10. If this specification conflicts with the current code, report the discrepancy rather than silently rewriting either one.

**Recommended handoff:** Before switching assistants, save the current changes, commit or otherwise clearly preserve them, and ensure the latest `SPEC.md` is included in the shared repository. The next assistant should inspect `git status` and the recent commits before continuing.

## 10. Approved decisions

- Project name: DevForge (working name).
- Product: free, open-source, cross-platform setup application.
- Platforms: Windows and Linux.
- Interfaces: GUI plus CLI.
- Core: Rust.
- Desktop framework: Tauri 2.
- Frontend: React + TypeScript.
- Local database: SQLite.
- Main categories: Essential Applications, Developer Environment, Gaming Environment, Advanced Tools.
- Installation modes: Basic, Advanced, Complete.
- GPU drivers: never installed directly by DevForge; offer official vendor applications instead.

## 11. Current progress

**Current phase:** Initial planning and development-environment preparation.

**Agreed, not yet implemented:**
- Project concept and platform direction.
- Technology stack.
- Main application categories.
- Installation modes.
- GPU driver policy.
- Cross-assistant collaboration rules.

**Not yet implemented:**
- Repository/project initialization.
- Tauri application skeleton.
- Rust core architecture.
- Software catalogue schema.
- Windows installation adapter.
- Linux installation adapters.
- GUI.
- CLI.
- Detection and verification engine.
- Backup/restore.

## 12. Change log

### 2026-12-20 — Initial specification
- Recorded the project vision, approved stack, categories, installation modes, security principles, and collaboration rules.
- No application code implemented yet.

---

## How to update this file

When a decision changes, update **Approved decisions** and add a dated entry to **Change log**.

When implementation progresses, update **Current progress** with:
- Feature completed or changed.
- Files affected.
- Tests/commands run and their results.
- Known limitations or next steps.

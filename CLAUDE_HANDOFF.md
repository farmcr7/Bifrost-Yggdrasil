# Claude Handoff — Bifrost Yggdrasil

> This file is the practical transfer brief for continuing the project with Claude. **Read `SPEC.md` first** for the authoritative product and architecture decisions. This handoff supplements it; it does not override the specification.

## Repository and working state

- Repository: https://github.com/farmcr7/Bifrost-Yggdrasil
- Active development branch: `feat/plugin-dependency-management`
- Base branch: `main`
- Open pull request: https://github.com/farmcr7/Bifrost-Yggdrasil/pull/1
- PR #1 is Draft and must remain unmerged until the release verification gates are satisfied.
- Last confirmed branch commit at handoff preparation: `d0c3f0d53f6a1c898ec39e8d247732996d0408b5`
- Local Windows checkout: `C:\Users\Abdullah GeForce\Documents\Bifrost-Yggdrasil`
- Desktop app: `app/bifrost`
- Product specification: `SPEC.md`
- Existing engineering log: `HANDOFF.md`

Before changing anything, fetch the branch and inspect its actual current HEAD. Do not assume the SHA above is still current if newer commits exist.

## Product identity and goal

- Product: **Bifrost Yggdrasil**; short name **Bifrost**.
- Developer identity: **Hugin**.
- Tagline: **One System. Every Possibility.**
- Free, open-source desktop application to help ordinary users, developers, and gamers prepare and manage Windows/Linux environments.
- Main UI language: English. Arabic/RTL is planned, not currently available.
- Supported direction: Windows 10/11 and Linux distributions using appropriate package managers.
- Technology: Rust core + Tauri 2 + React + TypeScript.
- Architecture must remain modular and keep UI, catalogue/data, resolution, and platform operations separated.

## Critical user feedback — highest priority

The user has now tried the app and described the experience as **extremely bad**. Treat this as a product-level failure, not a request for minor styling.

**Stop expanding features until the existing experience has been audited and redesigned.** The current UI has been judged difficult to use and visually weak. Prioritize a substantial UX redesign for a non-technical first-time user:

1. Make the first screen immediately explain what Bifrost does and what the user can safely do next.
2. Replace developer-centric wording and unexplained technical terms with plain language.
3. Establish clear navigation, page hierarchy, primary actions, and consistent interaction patterns.
4. Reduce cognitive load; keep package IDs, manager names, command previews, architecture details, and diagnostic internals secondary or behind disclosure.
5. Give every page purposeful empty, loading, error, partial-data, and success states.
6. Make selection, review, backup, and installation-preview flows coherent end-to-end.
7. Make visual design polished and consistent, but do not mistake gradients, animations, or cards for usability.
8. Remove or defer confusing/nonfunctional controls rather than presenting scaffolding as completed capability.
9. Preserve real data and safety boundaries. Never fabricate catalogue entries or pretend an operation is implemented.

Start with a short audit of every current screen and map the most serious user problems. Then define a coherent user journey and redesign system before implementing the redesign in substantial, connected batches. Record accepted architecture/product decisions in `SPEC.md` and update `HANDOFF.md`.

Do not ask the user to approve every small decision. Use sound product judgment and proceed autonomously. Ask only when a genuinely consequential decision cannot be safely resolved. The user prefers substantial batches rather than repeated tiny changes.

## Current implementation — treat as code to inspect, not proof of quality

The branch has accumulated the following foundations. Inspect the current source before relying on any detail:

- System discovery: read-only Windows PowerShell/CIM and Linux system-file/command discovery; Dashboard displays detected OS, CPU, memory, graphics, storage, and inventory information.
- System analysis: baseline read-only findings and recommendations.
- Package-manager detection: checks executable presence in PATH; it does not verify repositories, trust, permissions, or readiness.
- Software catalogue: metadata validation, starter catalogue, platform/architecture/install-method metadata, provenance/review dates, and package mapping evidence labels.
- Dependency resolver: transitive dependencies, version constraints, cycles, deterministic dependency-first plans, and blocked reasons.
- Catalogue UI: search, category filters, selection, and plan preview.
- Installation preview: creates fixed executable + argument-vector previews; no shell invocation.
- Installation jobs: local plan-history lifecycle and persistence; FNV-1a is only a stale-plan fingerprint, not cryptographic authentication.
- Installed Apps: local read-only inventory on Windows/Linux, conservative exact package identity matching, and careful version-reference/evidence wording.
- Backup & Restore: currently backs up Bifrost's selected catalogue package IDs only. It is not a full-system or personal-file backup.
- Settings: persistent dark/light theme and reduce-motion preference. English is currently the only available language.
- Developer/Gaming quick-start profiles select existing catalogue entries; they do not install them.
- Plugin system: declarative plugin metadata and dependency handling; plugin-provided code is not executed.

Important: Some sections/screens may still be scaffolding or incomplete. Verify each claim against the current source and UI. Do not infer completion from navigation labels.

## Safety and truthfulness boundaries

- Actual package installation is **not enabled**. The app can browse/select software, resolve dependencies, preview commands, and save plan history; it must not claim to install packages.
- No silent system changes, shell execution of untrusted scripts, destructive actions, or privilege escalation.
- Bifrost should inspect and recommend; the user reviews and approves before any future system-changing operation.
- Do not claim a package is safe, authentic, available, current, or up to date based only on metadata or package-ID mapping evidence.
- Do not claim version comparison is an update check. Current comparisons are exact text/reference comparisons only.
- Installed-software inventory is incomplete by nature; portable/manual installs may be absent.
- Package-manager detection currently means executable found in PATH, not that the manager is ready.
- Preserve user data and malformed existing state files; never silently overwrite unreadable state.
- Keep platform-specific operations behind adapters and maintain Windows/Linux distinctions.

## Development workflow and user preferences

- `SPEC.md` is the single source of truth for approved requirements and architecture.
- Update `SPEC.md` after every meaningful decision or implementation. Update `HANDOFF.md` so another session/agent can continue.
- The user explicitly requested **no tests, builds, formatting checks, or CI during normal development**. Defer the comprehensive verification suite to the first-release gate. Only consider a narrowly scoped check early if an exceptional, concrete technical risk makes it unavoidable.
- Do not claim tests/builds/CI passed unless they were actually run and the exact commit SHA was verified.
- Do not merge PR #1 until the release verification requirements are met, including current-head CI and real Windows runtime review; Linux runtime limitations must be stated honestly.
- Prefer meaningful, cohesive implementation batches. Avoid spending the user's time with repetitive status messages.
- The user uses Windows PowerShell 5.1. Use `npm.cmd` rather than `npm` when PowerShell execution policy blocks npm scripts.
- The user may run the app locally with:
  ```powershell
  cd "C:\Users\Abdullah GeForce\Documents\Bifrost-Yggdrasil"
  git fetch origin
  git switch feat/plugin-dependency-management
  git pull origin feat/plugin-dependency-management
  cd app\bifrost
  npm.cmd install
  npm.cmd run tauri dev
  ```
  These commands are for local interactive review, not a substitute for release validation.

## Suggested immediate continuation

1. Inspect current branch HEAD, `SPEC.md`, `HANDOFF.md`, `app/bifrost/src/App.tsx`, and `app/bifrost/src/App.css`.
2. Run a screen-by-screen UX audit against the actual implementation; identify confusing, redundant, misleading, and nonfunctional elements.
3. Write a redesign proposal into `SPEC.md`: target user journeys, information architecture, page responsibilities, design tokens, interaction rules, and states.
4. Implement the redesigned shell and core journeys before adding more catalogue breadth or backend features.
5. Keep existing safe backend capabilities where useful, but do not force the current UI structure to survive if it harms usability.
6. Update this handoff and `HANDOFF.md` as the work progresses.

The goal is not to preserve the existing interface at all costs. The goal is to deliver the product described by `SPEC.md` in a way a normal person can understand and use confidently.

# Bifrost Yggdrasil — Handoff

Read `SPEC.md` first for the approved project decisions, architecture, and current implementation status.

## Current state

- Tauri 2 desktop scaffold with Rust, React and TypeScript.
- The frontend now has a main Bifrost workspace shell with sidebar navigation for Dashboard, Essential Apps, Developer Environment, Gaming Environment, Advanced Tools, Software Catalogue, Installation Manager, Backup & Restore, Plugins, and Settings.
- Dashboard includes product introduction, environment shortcuts, quick access, and a system-status panel connected to the initial read-only system discovery command. It requests inventory on opening and supports manual refresh.
- The non-plugin section views are presentation scaffolding that communicate the intended product structure. They do not yet perform scans, resolve software packages, install applications, back up data, or persist settings.
- The Plugins view remains connected to the existing Rust plugin commands and shows discovered declarative plugin manifests, dependency outcomes, catalogue metadata, and enable/disable controls when the backend is available.
- Plugin manifests can declare plugin-to-plugin dependencies. The resolver reports missing, duplicate, disabled, incompatible, and version-mismatched dependencies; blocks unsatisfied dependency chains; detects cycles; and produces deterministic dependency-first load order.
- Plugin definitions remain metadata-only; no plugin-provided code is executed.
- Package-level software dependency resolution from SPEC Section 15.6 remains unimplemented.

## Verification status

- UI changes were written to the feature branch using GitHub file updates.
- User verification before the startup refactor: `npm.cmd run build` passed; latest `cargo test` passed all 23 tests (0 failed); latest `cargo check` passed. `cargo fmt --check` reported formatting differences, so `cargo fmt` remains to be run.
- `npm.cmd run tauri dev` reached and started `bifrost.exe`. The user confirmed that the Dashboard displays live Windows inventory, including Windows 11 Pro, Intel Core i7-11800H, 16 logical processors, Intel UHD and NVIDIA RTX 3050 Ti graphics, and 300 registry-listed applications. The user also identified incorrect PB labels for RAM and storage. The root cause was a missing KB/MB step in the frontend byte formatter; the formatter has been corrected to use B, KB, MB, GB, TB, and PB. A fresh frontend build and interactive confirmation of the corrected values are still required.
- Dependency-focused Rust tests were added in the earlier plugin work but their execution remains unverified in this environment.
- The first local Tauri launch reached Rust compilation and exposed two errors in `plugins.rs` (duplicate-ID borrow conflict and missing `Ok(...)` around the `PluginList` return). Both have been fixed in commit `0b733ae`; a fresh local compile/test run is still required.
- Do not interpret successful GitHub file updates as evidence that the project compiles or passes tests.

## Recommended next steps

1. Confirm that the Dashboard displays real Windows system inventory and that manual refresh works; review the reported values for accuracy.
2. Review the UI and accessibility interactively, then fix any issues found.
3. Expand and validate system discovery coverage across supported Windows/Linux configurations.
4. Build the first-party catalogue and package resolver before implementing the installation planning and execution workflow.
5. Keep SPEC.md synchronized with every meaningful implementation and verification result.

## Active development branch

`feat/plugin-dependency-management`

The main branch has not been changed by this UI milestone.


## System Analysis Engine — current development
- Added a separate Rust analysis module consuming discovered `SystemInfo` and producing explainable baseline findings.
- Added platform, architecture, memory, CPU, storage, graphics, and application-inventory checks.
- Findings include stable IDs, severity, category, explanation, recommendation, confidence, and evidence.
- Analysis is read-only and does not claim package-specific compatibility.
- Nine Rust unit tests were added; they have not yet been executed locally. Frontend integration and interactive verification remain pending.

## Startup responsiveness — current development
- Changed `discover_system` to an async Tauri command that delegates PowerShell/CIM and platform discovery to Tauri's blocking worker pool, so the inventory query does not occupy the UI command thread.
- Dashboard scan status stays inside the System Status panel; after eight seconds it explains that the scan is taking longer while leaving the rest of the app available.
- Successful inventory and analysis are cached for the application process lifetime; revisiting Dashboard reuses the snapshot. Concurrent requests share one in-flight scan. Failed discovery is shown and is not automatically repeated; Refresh scan explicitly retries. Analysis failure is separated from discovery failure.
- These changes are committed to the feature branch. Fresh local build/tests/check and interactive Windows verification are pending.

## Latest user verification
- User confirmed the complete local verification sequence finished successfully, including `cargo fmt --check`, `cargo test` (23 passed, 0 failed), `cargo check`, `npm.cmd run build`, and `npm.cmd run tauri dev`.
- User also confirmed the startup behavior is satisfactory. This verifies the current Windows development-machine workflow only; Linux runtime and broader hardware coverage remain unverified.


## Software Catalogue Engine — metadata foundation
- Expanded the existing plugin catalogue parser while preserving schema version 1 compatibility for existing minimal package entries.
- Added optional package description/version/official HTTPS website/license/platform/architecture/install-method/dependency metadata.
- Added validation for IDs, required text, field lengths, semantic versions, HTTPS-only website values, supported platform and architecture identifiers, package-manager allowlist, duplicate mappings/dependencies, and self-dependencies.
- Added deterministic ordering and unit tests covering legacy and extended records, malformed schemas, duplicate IDs, unsafe metadata, and dependency metadata.
- Updated the example Git package to demonstrate WinGet, APT, DNF, and Pacman mappings. These are metadata only; no command execution or installation path is implemented.
- Local Rust/frontend verification for this catalogue change is pending.


## Package Dependency Resolver — current development
- Added a pure catalogue resolver that expands required dependencies transitively and produces a deterministic dependency-first installation plan.
- Validates target platform/architecture, semantic-version constraints, missing required dependencies, and dependency cycles.
- Optional dependencies are warnings and are never silently auto-selected.
- Blocked dependencies propagate to dependent packages; each item reports ready/blocked status and explanatory reasons.
- Added a Tauri command that resolves against the active plugin catalogue and disabled-plugin state.
- The resolver is planning-only: it does not inspect installed software, invoke package managers, request elevation, or modify the host.
- Local Rust/frontend verification remains pending; do not describe the new resolver as compiled or tested until the user runs the checks.

- The Software Catalogue screen is now connected to live catalogue metadata. It supports package selection, target platform/architecture selection, dependency-plan generation, and visible ready/blocked reasons and warnings. It remains a non-executing preview.


## Package Manager Detection — first read-only milestone
- Added a dedicated Rust module and async Tauri command to detect supported package-manager executables by searching PATH.
- Candidate sets align with catalogue identifiers: WinGet/Homebrew on Windows; APT, DNF, Pacman, Zypper, Flatpak, Snap, and Homebrew on Linux.
- Detection does not execute managers or version commands, inspect repositories, refresh indexes, elevate privileges, or modify the system.
- Dashboard now shows availability and limitations and supports a manual recheck.
- Three unit tests cover executable lookup, conservative reporting, and the manager allowlist.
- Adapter selection and installation execution are not implemented. Local tests/build and interactive verification are pending.


## Dashboard System Analysis presentation refinement

- Reorganized analysis output into a collapsed-by-default details region so the System Status panel remains scannable.
- Each finding now has a distinct card with severity, explanation, recommendation, evidence, and confidence.
- Discovery limitations are grouped under a separate scope section rather than appearing as an uninterrupted block of text.
- This is a frontend presentation change only; analysis behavior and its read-only guarantees are unchanged.
- Pending verification: run `npm.cmd run build` and inspect the expanded/collapsed analysis section in the Windows Tauri app.


## Dashboard hierarchy and CI automation — latest work

- Added a visible System Analysis summary row with separate critical, warning, and information counts plus the baseline readiness state.
- Kept detailed finding cards and discovery limitations in an expandable region to reduce the default Dashboard density.
- Moved Package Managers into a dedicated full-width Dashboard panel so it is not hidden below the system inventory. It displays the detected count, platform/architecture, executable names, availability, and expandable limitations.
- Updated Bifrost CI to run `cargo fmt --all` in its isolated checkout before `cargo test --locked`, `cargo check --locked`, and `npm ci && npm run build` on Windows and Linux.
- CI formatting does not update the remote branch; run `cargo fmt` locally to persist formatting in the working tree.
- Current verification is pending: the formatting and CI runs have been queued, not yet confirmed successful. The Windows UI must still be rebuilt and inspected locally after pulling these changes.

- Refined the Dashboard layout for compact desktop windows: System Status and Quick Access stack into one column, and inventory/diagnostic typography is enlarged for readability.
- Package-manager rows now include the exact executable name and the detection note; unsupported platforms receive an explicit empty-state explanation.


## Searchable catalogue browser

- Added case-insensitive search across package name, ID, publisher, summary, and description.
- Added category filtering, visible-result selection, clear-selection control, and result counts.
- Added dependency-plan summary counts for evaluated, ready, blocked, and warning items.
- Existing plan is cleared when selected packages or target platform/architecture change.
- This remains a plan-only interface; no package installation or system modification is performed.
- Frontend build and local GUI verification are pending after this commit.


## Tauri security hardening

- Replaced the disabled Tauri CSP with a restrictive production policy and a separate development policy.
- Both policies restrict default resources to the app origin, explicitly allow Tauri IPC, constrain images/fonts/styles, and block object embedding and external form submissions.
- Development CSP additionally permits the local Vite HMR HTTP/WebSocket endpoint.
- Runtime verification is pending: confirm the Dashboard renders, Tauri invoke calls work, and Vite HMR remains functional after pulling the change.


## Installation source metadata in plans

- Package-plan items now return the validated installation-method mappings declared by their catalogue entries.
- The plan preview displays each manager/package ID mapping, or an explicit no-mapping state.
- This remains declarative metadata only. Manager availability, repository readiness, and real installation are not implied or executed.
- CI and local frontend/runtime verification are pending for this latest change.


## Latest installation-plan and CI refinement

- Package-plan items include validated install-method mappings.
- Install-method summary is public in the Rust response contract; deterministic mapping-order regression test added.
- Frontend PackagePlan type now includes installMethods and displays source manager/package IDs.
- CI now runs for main pushes and pull-request changes, avoiding redundant feature-branch push runs during PR verification.
- Latest branch commits have not yet completed CI or local GUI verification.


## CI-discovered Dashboard JSX correction

- Inspected the Linux CI job logs: Rust tests passed, `cargo check` passed, and `npm ci` completed with zero reported vulnerabilities.
- The frontend build failed because the Dashboard System Status panel's outer JSX fragment was missing its closing tag.
- Added the missing fragment close in `app/bifrost/src/App.tsx`; this is a syntax-only correction and does not alter runtime behavior.
- Recorded the failure and correction in SPEC.md Section 22.8.
- The next PR CI run must confirm the frontend build and Windows/Linux jobs. No local Windows GUI verification has been performed by the remote GitHub workflow.


## Package-manager detection portability fix

- Corrected Windows PATHEXT parsing: PATHEXT is a semicolon-separated extension list, not a PATH-style directory list.
- Added normalization for whitespace, optional leading dots, empty entries, and lowercase comparisons in the generated candidate suffixes.
- Added a Windows-only regression test for mixed extension formatting.
- Removed Homebrew from the native Windows candidate list; it remains a Linux candidate and a catalogue-supported manager where applicable.
- No package manager is executed and no system state is modified. CI must validate this commit on Windows and Linux.


## Safe installation preview foundation

- Added `installation_engine.rs` with a Tauri `preview_installation` command, registered in `lib.rs`.
- Resolves the catalogue dependency plan and creates deterministic package steps in dependency-first order.
- Each step contains a fixed executable and a distinct argument vector; no shell is used or invoked.
- Uses current-host manager detection and rejects target platform/architecture combinations that do not match the host.
- Explicitly blocks missing manager mappings and unsupported adapters; Flatpak is held until trusted remote/source selection is designed.
- Response explicitly reports `executionEnabled=false`; no subprocess, download, elevation, or system mutation exists in this milestone.
- Tests added for adapter argument vectors, hostile shell metacharacters remaining a single argument, whitespace/control rejection, and unsupported adapters.
- CI and local Windows runtime verification are pending. Do not describe this as an operational installer.


## Installation Manager preview UI

- Connected the Installation Manager navigation item to a new live `Installer` component in `App.tsx`.
- Loads package definitions from `list_plugins`, allows package selection, and calls `preview_installation`.
- Displays host target, dependency-first order, per-package command preview/status/note, blocked count, and safety limitations.
- Does not expose an execution button; backend response remains `executionEnabled=false`.
- Added compact command-preview styling in `App.css`.
- UI build and runtime verification pending latest CI.


## Installation preview diagnostics and host targeting

- Installer initial target is now populated from `detect_package_managers`, avoiding a hard-coded Windows x86_64 default.
- Preview response now includes resolver warnings and per-package resolver reasons.
- Packages rejected by the resolver now appear as explicit `blocked_by_plan` steps rather than disappearing from the step list.
- UI renders resolver warnings and package-specific block reasons for diagnosis.
- No execution capability was added. CI and local runtime verification are pending.


- Host target selectors are read-only; unsupported platform/architecture combinations disable preview generation while leaving catalogue browsing available.


## Persistent installation job lifecycle foundation

- Added `installation_jobs.rs` with a typed job state machine and explicit legal transition rules.
- States: Draft, AwaitingApproval, Approved, Running, Succeeded, Failed, Cancelled, Blocked.
- Approval requires the exact preview digest; failed jobs require a new approval phase before another run; terminal jobs cannot be reopened.
- JSON persistence under app data stores the full serialized preview snapshot (including package versions and generated argument previews), target, package IDs, digest, timestamps, retry attempt, and event history.
- Storage bounds: 100 retained jobs, 64 KiB per preview snapshot, 200 events per job. Store operations are serialized in-process; damaged files are reported without overwrite.
- Added Tauri commands to list jobs and save a newly regenerated host-specific preview. Blocked previews are recorded as Blocked.
- Installation Manager now saves previews to local history and displays each job's state and recent events.
- The digest uses stable FNV-1a for stale-plan detection only; it is not cryptographic authentication.
- No approval/execution UI, subprocess runner, installation, or system mutation was added. CI and local Windows runtime verification are pending.


- Saving a plan now submits the displayed preview; the backend regenerates the current-host preview and rejects the save if any serialized field differs, preventing silent stale-plan recording.
- History-load failures are isolated from catalogue loading so the installer can remain usable even when its local history file is damaged.
- Preview steps and persisted snapshots include the catalogue package version.


## Installation job-store integrity hardening

- Validate preview JSON against the typed `InstallationPreview` structure both at job creation and when loading history.
- Require matching target platform/architecture and `executionEnabled=false`.
- Recompute and verify the snapshot digest on every load; reject modified snapshots and inconsistent event/status history.
- Validate unique job IDs, unique/canonical package IDs, event limits, snapshot limits, and 100-record retention.
- Check the 16 MiB store-file size from metadata before allocating/reading the file; reject snapshots above 64 KiB before parsing.
- Expanded the Rust unit-test suite for invalid snapshots, stale/tampered digests, retention, approval, retries, terminal states, and damaged-file preservation.
- Tests are pending CI; no test result is claimed until GitHub Actions completes.


- Added a compact history summary DTO; the UI no longer downloads up to 100 full preview snapshots on every history refresh. Full snapshots remain local to the Rust store for integrity checks.


- CI surfaced a Windows-only compile error in PATHEXT candidate construction (String has no to_string_lossy); corrected the conversion to use as_str().
- The affected Windows run failed at Rust compilation, so no Windows tests/build are claimed. A new CI run for the fix is pending; Linux/frontend results from the interrupted run are not yet claimed.


## Latest CI result and correction
- Windows: Rust tests passed (60/60) and `cargo check` passed; frontend build failed at TypeScript parse line 246.
- Linux: Rust tests passed (61/61) and `cargo check` passed; frontend build failed at the same TypeScript parse error.
- Both frontend failures had the same cause: missing closing brace for the Dashboard System Status JSX conditional. Fixed in commit `cfc1aa9d712bf2afdc78bad0bfc0e2a61570a857`.
- New CI run is required. Do not treat frontend as verified until both builds pass.


## CI follow-up — TypeScript build corrections

- Linux CI on `232ecd15cdcbf0db7c5636bd6a4129c619ab72ba`: Rust tests and `cargo check` passed; frontend `npm ci` passed with zero reported vulnerabilities; frontend build failed on stale undefined `platform`/`supportedHost`/`architecture` identifiers in Catalogue and ES2020-incompatible `replaceAll` calls.
- Removed the stale conditional and changed underscore formatting to `replace(/_/g, " ")`.
- Commit: `94e1765a3c2ebc77ceeff14fbdd019683dfd766c`.
- Windows job had not completed at inspection time. Fresh CI is required; do not claim cross-platform frontend success yet.


## Cross-platform CI verification — complete

- GitHub Actions run #95 / `50912091706` completed successfully for commit `311285f2f4059f4a29d8b5aa0ebe182a3546ac66`.
- Both Ubuntu and Windows jobs passed every configured step: Rust formatting, Rust tests, `cargo check`, `npm ci`, and frontend production build.
- The workflow's cleanup steps also completed successfully; overall run conclusion is `success`.
- This is CI verification only. Windows interactive runtime and Linux runtime on supported distributions still require separate validation.
- PR #1 remains draft/open and has not been merged.


## Package-manager executable path resolution

- Discovery now returns a canonicalized absolute filesystem path for each executable found on PATH; unavailable entries remain unavailable and retain the command name for display.
- Added a regression test that checks the returned path is absolute and equals the canonical file path.
- No package manager is invoked. A resolved path is not proof of publisher identity or trust; a future runner must revalidate it and apply trust policy immediately before process creation.
- The change is committed as `0a6df374ae59183bc05c4477b524907e0cf6d7ed`; CI validation is pending.


## Installation job-store atomic persistence follow-up
- Commit `a810e125628597cbce526d2bbdceeba3767930f6` replaces the fixed `.json.tmp` path with an exclusive-create unique sibling temp file, writes and syncs it before rename, and removes temp files on failure.
- The previous store is not deleted before the replacement is ready.
- Added a repeated-replacement regression test (two saves, reload both jobs, assert no temp-file leftovers).
- CI for this commit is pending. Validate Windows replacement semantics and Linux behavior from the new run before considering the persistence path verified.
- This does not claim crash-proof durability, cross-process transaction locking, or cryptographic tamper resistance.


## Installation history UX correction
- Backend history listing sorts records newest-first, with deterministic ID tie-breaking for equal timestamps (commit `6b61cb5d029dcd630510b81106ce90b0c115a71b`).
- UI now labels `attempt` as `Retries`; new drafts show zero, and the counter only increments when a failed job is re-queued for approval (commit `0712939357766f211671cbdfb28373e648fb0d20`).
- No installation lifecycle transition or execution capability was added. CI for the updated head is pending.


## Plugin state file persistence hardening
- Commit `11e269851951a6e1cf05a0985bddda822deac9f8` replaces the fixed `.tmp` file with a unique exclusively created sibling temp file, syncs its contents, then renames it over the existing state file.
- Added repeated state-update coverage and temporary-file cleanup assertion.
- Corrupt state is still left untouched. CI must validate Windows and Linux replacement behavior before this is considered verified.


## Plugin state concurrency and input validation
- Commit `c8753e877d5c86f25215bb4351dace46d062978a` serializes state-file read/modify/write operations with an in-process mutex to avoid lost updates from concurrent commands.
- The state command now validates IDs with the same lowercase dot-separated identifier policy as plugin manifests; invalid IDs are rejected before disk writes.
- Added malformed-ID and 12-thread concurrent-update tests. CI for the new head is pending.
- Mutex is process-local; no cross-process locking guarantee is made.


## Plugin state file bounds and validation
- Commit `1dfdeb442b47d8f2dd1fd4b84b5582a6d2cfa4c1` caps plugin-state JSON reads at 1 MiB and validates all stored plugin IDs before returning state.
- Oversized or malformed state is rejected without rewriting the existing file. Added tests for both cases; latest-head CI is pending.


## Cross-platform CI result — Run #108
- Run #108 passed on both Windows and Ubuntu for exact commit `bf891bac91b1e99dfedd11eab679618d8f242a59`: Rust formatting command, Rust tests, Rust compile check, npm dependency install, and frontend production build all completed successfully.
- This is CI validation only; it does not verify interactive Windows runtime behavior or real-world Linux distribution behavior.
- Note: the current workflow invokes `cargo fmt --all` rather than a strict `cargo fmt --check` gate.
- Run URL: https://github.com/farmcr7/Bifrost-Yggdrasil/actions/runs/50914609077


## Process Supervisor security design gate (design only)
- Recorded in SPEC Section 22.21. No process runner or package installation command has been implemented; `executionEnabled=false` remains mandatory.
- Future execution must regenerate plans on the backend, distrust client-supplied executable/arguments/digests, establish catalogue and source provenance, and verify executable identity immediately before spawn.
- Direct process launch only: fixed reviewed adapters, absolute executable path, argument vector, no shell, constrained environment, controlled working directory.
- Initial policy: one active job, bounded timeouts/output, explicit plan-bound user approval, no automatic elevation, process-tree cancellation, manager-specific post-install verification, and honest partial/unknown states. No rollback guarantee.
- Flatpak remains blocked until a trusted remote policy exists. Runner implementation is gated on all security controls and adversarial tests.

## CI result — Run #109
- Run #109 passed on Ubuntu and Windows for exact commit `602f700d5aca0e440f5ba48c482011b52dc73da2`: Rust formatting invocation, Rust tests, Rust compile check, npm install, and frontend production build.
- Workflow uses `cargo fmt --all`, not strict `cargo fmt --check`; this distinction is recorded in SPEC.
- Hosted CI does not verify interactive Windows runtime or real Linux distribution behavior.
- https://github.com/farmcr7/Bifrost-Yggdrasil/actions/runs/50914988696


## Installation history bounded-read hardening
- Commit `7c6348e35c8a59b4066d8ad8f050b9935f74c7fa` reads the job store from one opened file handle, performs a metadata pre-check, then enforces the 16 MiB cap again while reading at most limit + 1 bytes.
- This closes the metadata/read growth gap and rejects oversized input before JSON parsing. Added an oversized-store regression test. Latest-head CI pending.


## Windows package-manager executable policy
- Windows detection now resolves only `<manager>.exe`; it no longer searches PATHEXT entries or marks `.cmd`/`.bat` scripts as available.
- Added a Windows-only regression test for rejecting command and batch wrappers. This preserves a native executable-only boundary for the future process runner.
- Commits: `6ac838d18cce2c2a14c38adde56a3bd73623cabc`, `72bcca6037f33e61adbcc0b717e44245beabcf45`. Latest CI pending.


## Bounded plugin and catalogue input hardening
- Plugin manifest input is capped at 256 KiB; plugin directory enumeration at 256 entries; dependencies at 128; catalogue file declarations at one supported file.
- Catalogue input is capped at 4 MiB, 2,000 packages, 128 dependencies per package, and 32 install methods per package.
- Files are read with a strict limit + 1 reader, so actual allocation is bounded even if file size changes during access.
- Added tests for oversized inputs and excessive declarations. Commits: `400f575ca1f893764da0e8057d2957888939871f`, `8d33e0b166263ca176b75b379859fcf863dadc40`. Latest CI pending.


## CI Run #118 failure and correction
- Run #118 (`6c9f503d50872c46618b31cd586c2a7c76078cb5`) failed on both hosted platforms in `cargo test --locked`.
- Root cause: a test referenced `env::temp_dir()` without importing `std::env`; the production module itself was not the reported failure.
- Fixed by using `std::env::temp_dir()` explicitly. Fix commit: `09585634a274df88cea00373409cecc9a4faaf58`.
- SPEC Section 22.26 records the failure and correction. A new CI run must verify the fix; Run #118 remains failed.
- https://github.com/farmcr7/Bifrost-Yggdrasil/actions/runs/50916142847


## CI Run #121 — current PR head verified
- Run #121 passed on both Ubuntu and Windows for exact commit `33eca06fd0be966b3c901f6107d109fe9e281051`.
- Both jobs completed Rust tests, Rust compilation check, npm dependency installation, and frontend production build successfully; the workflow's Rust formatting invocation also completed.
- The CI workflow still runs `cargo fmt --all` in its temporary checkout, not a strict `cargo fmt --check` gate.
- The PR description now records this result accurately. PR #1 remains Draft and unmerged.
- Hosted CI does not verify the interactive Windows Tauri app or a real Linux distribution runtime.
- https://github.com/farmcr7/Bifrost-Yggdrasil/actions/runs/50916895857


## CI Run #122 — verified
- Run #122 passed on both Ubuntu and Windows for exact commit `d2f68cce5711699db5e16c9edf64018d42a625c3`.
- Rust tests, Rust compilation checks, npm install, and frontend build succeeded on both runners.
- This validates the state before the subsequent symlink-containment code changes; the new security commits still require a fresh CI run.
- Formatting remains a non-strict `cargo fmt --all` CI step, not `cargo fmt --check`.
- https://github.com/farmcr7/Bifrost-Yggdrasil/actions/runs/50917430852

## Plugin manifest and catalogue path containment
- Plugin manifest and catalogue reads now canonicalize their resolved paths and reject targets outside the owning plugin directory.
- Added Unix regression tests covering a manifest symlink to an external file and a catalogue directory symlink to an external directory.
- This reduces accidental/malicious path escape but is not race-free against concurrent filesystem replacement between canonicalization and open. A stronger future activation model should use platform-specific no-follow/handle-based validation and immutable plugin directories.
- Commits: `215513f0ac6a7b8571f5af1b704782752daa8579`, `6ff97bce68e44a5474d216a2be97a13b8cca0d34`, `a8488dad672dbd7ff12834036636025f64ace274`, `644c758f77340ed0ec81064c0dbca85ec7de2cdf`. Latest CI pending.


## Plugin filesystem symlink policy hardening
- Following successful CI Run #127, plugin manifest and catalogue entry points now reject symbolic links even when their targets remain inside the plugin directory, and reject non-regular filesystem objects.
- Canonical path containment is retained as an additional boundary. Unix regression tests cover internal-target manifest and catalogue-file symlinks.
- This is not a race-free no-follow open; TOCTOU remains documented pending immutable plugin directories and platform-specific handle-based validation.
- New hardening commit requires fresh CI.


## CI Run #129 — test expectation correction
- Run #129: Windows succeeded; Ubuntu reported two test failures because older external-symlink tests expected the canonical-escape wording, while the new earlier symlink check correctly returns the symbolic-link rejection wording.
- Updated those assertions to accept either safe rejection path. No production behavior was weakened. Fresh CI required.


## Empty plugin catalogue handling
- Corrected a compatibility edge case: plugins with an empty `catalogueFiles` list no longer need a physical `catalogue/` directory and produce an empty catalogue without an error.
- Added a regression test. Declared catalogue paths still pass through symlink and containment checks. Fresh CI required.


## Latest verification — 2026-12-22

- PR #1 head: `5580abd2e6d4da4e4737c8144724403341b78a2b`.
- CI Run #131 passed on both Windows and Ubuntu. Rust tests, Rust check, npm dependency installation, and frontend build all completed successfully on both runners.
- Run details: https://github.com/farmcr7/Bifrost-Yggdrasil/actions/runs/50919536414
- The workflow runs `cargo fmt --all` in its disposable checkout; do not describe this as strict formatting enforcement.
- PR #1 remains Draft, open, and not merged. The main branch has not received this feature branch's changes.
- Remaining release gates: complete final review of the 18-file PR diff, user-side Windows desktop runtime verification on the current head, and Linux runtime validation or an explicit initial-support limitation. CI does not substitute for those checks.
- Installation remains preview-only: no package process runner, approval UI/command, elevation, cancellation, rollback, or post-install verification is implemented; `execution_enabled` remains false.


## Catalogue URL validation hardening

- Replaced the weak `https://` prefix check for catalogue website fields with structural parsing via the Rust `url` crate.
- Enforces HTTPS, a host, no embedded credentials, no original-value whitespace, and a 2048-character bound. Regression tests include leading and embedded whitespace.
- Added regression tests for valid HTTPS and malformed/missing-host, HTTP, non-HTTP, and credential-bearing URLs.
- This is syntax validation only, not proof of official ownership or trusted publisher provenance.
- New code is pending CI validation; do not claim the new tests pass until the latest head workflow completes.


## Latest installation history integrity follow-up

- Added validation for persisted event message bounds, chronological timestamps, timestamps within the job lifetime, continuity between adjacent events, and legal state-machine transitions.
- Preserved compatibility with bounded event-history retention: a truncated first event may reference its prior state, but it must itself be a legal transition.
- Added a regression test for a disconnected and illegal persisted transition.
- Code commit: `6bd87193ba92127ab43c3dfbddf9f798e509873d`.
- Follow-up CI is pending; do not claim the new test has passed until both Windows and Ubuntu jobs finish.


- Event-history validation follow-up is now on the branch at code commit `62cfc53ad791322ef91569148f8078e880b6e6a7`; a fresh CI run must validate this exact code head. Run #138 was created against the preceding documentation commit and is not sufficient evidence for the final code commit.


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


## UX correction milestone — beginner-first flow

- User feedback identified that the existing visual prototype was difficult to understand and likely to confuse ordinary users. The interface is not considered UX-complete.
- Approved direction: goal-oriented labels, progressive disclosure of technical details, persistent app selection across Browse Software and My Setup, explicit next-step guidance, and honest preview-only messaging.
- Implemented in this milestone: renamed key navigation items; simplified Browse Software and My Setup headings and action labels; moved target overrides and package metadata into disclosure panels; shared selected package IDs at the application root; added a direct continue-to-review action after plan resolution; improved spacing, control sizing, and text hierarchy.
- No installation execution capability was added. This remains a usability milestone, not a release-ready redesign.
- Next UX work: redesign first-run Dashboard around user goals, make empty states actionable, add proper app category/filter discovery, review keyboard/focus behavior, and conduct a novice-user walkthrough.


## Dashboard onboarding UX milestone

- Added a three-step beginner explanation and routed the main Dashboard action directly to Browse Software, the currently functional flow.
- Clarified that the current build supports planning and saving only, not installation.
- Reduced first-screen technical density by grouping detailed system inventory and analysis data into a disclosure.
- Updated collection card names and descriptions to user-goal language.
- Remaining: real user walkthrough, accessibility/focus audit, full app catalogue, and future installer execution safety design.


## Software discovery UX follow-up

- Category filters are now visible chips with live counts, search uses ordinary language, and the chosen-app summary shows selected names.
- Bulk selection wording is clarified, and empty states explain that the starter collection is currently small instead of directing ordinary users to plugin internals.
- The actual catalogue remains limited to verified bundled/plugin definitions; additional software entries require reviewed metadata and trustworthy package identifiers.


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


## Built-in catalogue first-run recovery fix

- Commit `4f4a494d4577fa8c6551d0a97c46bddd0f9e7a7c` updates the bundled example-plugin seeding path.
- Previously, any pre-existing `plugins/example` directory caused seeding to return immediately. If first-run creation had been interrupted after creating that directory, the Git catalogue could remain missing permanently.
- Seeding now recognizes only the exact bundled manifest as owned by the built-in seed and repairs a missing catalogue directory or missing `packages.json`.
- Existing custom manifests and existing catalogue files are preserved; catalogue creation uses exclusive-create semantics. Symlinked/non-directory paths are rejected.
- Added regression coverage for recovery after a partial seed and preservation of a user-edited catalogue file. Tests have deliberately not been run as part of this development batch.
- If Git still does not appear after updating and launching this build, inspect the app's local application-data plugin directory and the Plugins page for a disabled starter plugin or a catalogue diagnostic; do not delete user plugin data as a workaround.


## Catalogue discoverability and host-target correction

- Commit `a712ef16c622c4d4ce04e0bf348a76eeb74a34b5` updates Browse Software.
- The target platform/architecture now default to the detected host rather than always starting at Windows x86_64.
- Empty catalogue messaging now checks plugin source state: disabled source, catalogue diagnostics, enabled source with no entries, or missing starter source. Where useful, users can jump directly to Plugins instead of being told Git is present when it is not.
- Host detection failure does not block catalogue browsing; it only leaves the prior target values in place.
- This is a source/UI change. No tests or builds have been run in this development batch.


## Starter catalogue expansion and live collection pages

- Added 14 curated software entries to the existing Git entry (15 total) across Everyday, Developer, Gaming and Advanced categories.
- Added both GitHub Desktop and GitHub CLI so the GitHub ecosystem is discoverable in the catalogue. Git, GitHub Desktop and GitHub CLI are separate tools; GitHub Desktop is Windows-only because upstream does not officially support Linux.
- Added real catalogue-backed collection pages for Everyday Apps, For Developers, For Gaming and Advanced Tools. Their app cards share selection state with Browse Software and My Setup; empty collections explain that only reviewed catalogue data is shown.
- Updated the starter catalogue test expectation and added assertions that GitHub Desktop and GitHub CLI are discoverable.
- Tightened platform/architecture claims; removed the Fedora DNF mapping for VLC and OBS rather than implying those packages are available from every default DNF repository.
- Removed the stale fixed Git version. Node.js is now described generically because Linux distribution repositories do not guarantee the upstream LTS channel.
- Added a safe one-time migration: only an exact match of the previous bundled Git-only catalogue is replaced with the expanded bundled catalogue. Existing customized catalogue contents are retained.
- Source references used for package identity review: Microsoft WinGet community manifests (https://github.com/microsoft/winget-pkgs), GitHub CLI's official Windows installation guidance (https://github.com/cli/cli/blob/trunk/docs/install_windows.md), and GitHub Desktop's upstream platform support statement (https://github.com/desktop/desktop).
- Runtime package/repository availability is not asserted. Linux repository availability, signatures, package readiness and install behavior still require dedicated verification.
- Tests/build/CI have not been run for this development batch.


## Catalogue provenance and review freshness — current development
- Added optional paired `metadataSource` (HTTPS) and `metadataReviewedAt` (valid ISO calendar date) fields to package metadata while retaining compatibility with older schema-v1 entries that omit both.
- Parser rejects partial pairs, non-HTTPS/invalid references, and impossible dates; a regression test covers valid leap dates and invalid calendar dates.
- The starter catalogue records 2026-12-22 as its review checkpoint and uses the official publisher website as a metadata reference. This is not represented as proof of package ID correctness or repository availability.
- Browse Software exposes the review date and publisher reference under Technical details, with keyboard-visible focus styling.
- No tests, builds, or CI have been run for this batch yet.


## Package mapping verification confidence — current development
- Added per-install-method `verificationStatus` with strict allowed values: `unverified`, `upstream-confirmed`, and `repository-confirmed`. Legacy manifests default to `unverified`; unknown values are rejected.
- The 15 starter package mappings are explicitly marked `unverified`. This intentionally avoids upgrading confidence based only on package-name resemblance or a general publisher website.
- Browse Software and category cards now disclose mapping confidence alongside manager/package identifiers. This is informational only; no install action was enabled.
- Added regression coverage for legacy default, explicit supported status, and rejection of unknown status.
- No tests/build/CI have been run for this batch yet.


## Development validation policy — effective 2026-12-22

- The project owner has explicitly chosen to defer all routine tests, builds, formatting checks, and CI until the first-release validation phase.
- Do not run or trigger CI during normal feature development, including after a large implementation batch. Continue implementation, source review, security review, and documentation without executing the test suite.
- Historical CI records above describe only the exact commits and runs they identify. They are not evidence that the current branch head has passed.
- Before the first release candidate, perform one comprehensive release-validation campaign across the supported Windows and Linux environments, document exact SHAs and results, and resolve release blockers.
- Exception: only a concrete exceptional risk to security, data integrity, or continued implementation can justify asking for a narrowly scoped diagnostic check. Routine reassurance is not sufficient.
- Source inspection is not test execution. Never report tests/builds/CI as passed unless they were actually run and passed.
- This policy supersedes earlier HANDOFF notes that suggested a fresh CI run after each development batch.


### WinGet mapping evidence review — 2026-12-22

- A source-level spot review found exact package identifiers in the Microsoft community WinGet manifest repository for 7zip.7zip, OBSProject.OBSStudio, Discord.Discord, and GitHub.cli.
- Evidence pages: https://github.com/microsoft/winget-pkgs/tree/master/manifests/7/7zip/7zip ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/o/OBSProject/OBSStudio ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/d/Discord/Discord ; https://github.com/microsoft/winget-pkgs/tree/master/manifests/g/GitHub/cli
- This confirms that those identifiers appear in the community WinGet source at review time. It does not establish publisher ownership, package authenticity, current availability on a user's machine, or successful installation.
- No current verification status was upgraded: the existing upstream-confirmed label is reserved for an authoritative upstream package definition or publisher source, while repository-confirmed refers to a relevant distribution/repository context. A distinct status for package-manager-catalogue presence should be designed before representing this narrower evidence in the UI.
- All other WinGet mappings and all APT/DNF/Pacman mappings remain unverified pending exact-source and distribution-context review.


## Package catalogue evidence status — 2026-12-22

- Added `catalogue-listed` as a separate mapping evidence state. It means an exact package identifier was found in a package-manager catalogue/manifest repository; it does not mean publisher-confirmed, available in the configured local repository, trusted, or install-ready.
- Applied this state only to the four WinGet mappings with exact Microsoft community manifest paths: 7zip.7zip, OBSProject.OBSStudio, Discord.Discord, and GitHub.cli.
- The catalogue parser accepts the new status, and both Browse Software and collection technical details render it as “listed in package catalogue”.
- All remaining mappings stay unverified. No installation execution behavior changed.
- Automated tests, formatting, builds, and CI were intentionally not run under the first-release validation policy.


## Installed software inventory — development

- Added `installed_software.rs` with a separate async Tauri command, `list_installed_software`.
- Windows source: uninstall registry entries across HKLM/HKCU and 64/32-bit paths. Filters obvious system components/update entries and avoids `Win32_Product` side effects.
- Linux source: first available local dpkg, RPM, or Pacman database. No repository refresh or package mutation.
- Inventory has bounded output (2 MiB / 5,000 entries), sanitized fields, source labels, completeness flag, and coverage caveats.
- Not yet connected to the frontend or catalogue reconciliation. Do not use display-name-only matching to infer installed state.
- No tests, builds, formatting, or CI run, per first-release validation policy.


## Installed Apps user interface — current development

- Added the Installed Apps navigation destination and connected the frontend to the read-only list_installed_software command.
- The view supports refresh, case-insensitive search across name/version/publisher/source identifier, inventory count/source/completeness summary, and explicit loading/error/empty/partial states.
- Each row is labelled “In inventory”; the UI does not claim that registry/package database records prove an application is executable, current, authentic, or safe.
- No catalogue reconciliation, display-name matching, uninstall action, or update action is implemented.
- Added responsive styling and progressive disclosure for inventory coverage notes.
- No tests, builds, formatting checks, or CI were run, per the agreed first-release validation policy.


## Conservative catalogue association — current development

- Installed Apps now loads the plugin catalogue alongside the local inventory.
- Added exact identity association for dpkg/APT and Pacman only, using the inventory's package identifier and the exact manager/packageId tuple from catalogue install methods.
- Exact associations show the catalogue entry name and manager. Non-matches remain explicitly labelled “In inventory”.
- No fuzzy matching by display name, publisher, or version. Windows registry GUIDs are not treated as WinGet IDs. RPM inventory is not mapped to DNF/Zypper because its source does not identify which manager owns the package.
- Association is read-only and informational; no catalogue entries are hidden and no installation/update/uninstall state is changed. Inventory and catalogue reads are isolated so a catalogue lookup failure does not hide a successfully retrieved inventory; the UI explains when comparison is unavailable.
- No tests, builds, formatting checks, or CI were run.


## Installed version context — current development

- Exact dpkg/APT and Pacman inventory matches now show installed version next to the catalogue-declared reference version.
- When present, catalogue metadata review date and publisher metadata reference are shown beside the reference version.
- UI deliberately avoids asserting that catalogue version is latest or that an update exists. It states that no update status has been determined because the catalogue currently lacks an authoritative latest-version feed/check result.
- No remote polling, repository refresh, update action, or version-order comparison was introduced.
- No tests, builds, formatting checks, or CI were run.


## Persistent setup selection and local backup/restore — current development

- Root workspace selection now loads from and saves to the local Bifrost app-data state file.
- Added Rust workspace state module with strict package-ID validation, duplicate/size bounds, bounded reads, and atomic writes.
- Added local backup create/list/restore commands. Snapshots are versioned, bounded, validated, and retained to the latest 20 entries.
- Backup UI is now operational for software selections: create snapshots, list history, confirm restore, and replace the current selected catalogue IDs. Restore does not install/uninstall software or modify system settings.
- Scope is intentionally explicit: no personal files, credentials, installed binaries, OS settings, plugin files, or installation jobs are included.
- New module: `app/bifrost/src-tauri/src/workspace_state.rs`.
- Commands registered in `lib.rs`: `load_selected_packages`, `save_selected_packages`, `create_workspace_backup`, `list_workspace_backups`, `restore_workspace_backup`.
- No tests, builds, formatting checks, or CI were run.


### Backup/restore integrity follow-up

- Setup writes are serialized from the UI; unreadable existing state pauses automatic persistence rather than overwriting potentially recoverable data.
- Restore reconciles backup IDs against the currently enabled catalogue before updating the active selection. Unavailable entries are skipped and reported.
- Added focused Rust test cases in `workspace_state.rs`; intentionally not run during development.
- The backup remains selection-only and local. No full-system or arbitrary-file backup is claimed.


## Persistent Settings — current development

- Added local preference persistence for Dark/Light theme and Reduce motion.
- Rust backend stores versioned `preferences.json` using bounded reads, schema/field validation, and atomic writes.
- Missing settings fall back to Dark + motion enabled. Invalid/unreadable existing settings cause the frontend to keep preference controls read-only rather than overwrite the file.
- Settings now has a real UI instead of the generic planned-capability placeholder. The light theme covers the main workspace and diagnostic/catalogue/installer surfaces; preference saving exposes loading/saving/saved/error states.
- English is accurately shown as the only supported UI language; Arabic/RTL remains planned.
- Added Rust tests for preference defaults, round-trip persistence, invalid theme and unknown schema. Not executed.
- No build, test, formatter, or CI command was run.


## Installed version reference comparison

- Installed Apps now shows a conservative exact-text comparison when an exact package identity match and both version strings exist.
- UI states whether the text matches or differs from the catalogue reference; absent versions are not comparable.
- This is explicitly not semantic version comparison and never labels software as outdated, up to date, or update available.
- Latest change is frontend-only plus CSS; no package manager or network query is performed.
- No tests/build/formatter/CI were run.


## Follow-up UX correction

- Settings now shows a dedicated loading state while preferences are being read. The read-only warning appears only when the preference store is actually unavailable.
- A failed save is surfaced separately and clarifies that the current displayed value may not survive restart.
- Installed Apps version comparison remains exact-text only and is not an update signal.


## Environment quick-start profiles

- Developer Environment now offers Core developer toolkit (Git, VS Code, Python, Node.js) and GitHub workflow (Git, VS Code, GitHub CLI).
- Gaming Environment now offers PC gaming essentials (Steam, Discord) and Gaming creator toolkit (Steam, OBS Studio, Discord).
- Profile cards are derived only from actual catalogue IDs. Missing definitions are not fabricated; UI reports availability and selected counts.
- Applying a profile adds only available IDs, deduplicates the user's existing selection, and does not install anything.
- Updated responsive styling for dark and light themes.
- No tests/build/formatter/CI were run.


## Installer mapping-confidence visibility

- Selected install methods now carry their catalogue `verificationStatus` into each generated installation preview step.
- Installer preview UI shows the mapping evidence level alongside the selected manager and command preview. The label is explicitly about package-ID mapping evidence, not trust/safety or current package availability.
- Missing fields in legacy preview records default to `unverified`.
- Steps with no selected manager do not display a mapping badge.
- Added serialization compatibility tests. Not executed. No build, tests, formatter, or CI run.


## Catalogue metadata review-age awareness

- Installed Apps now shows review recency beside exact catalogue identity matches: recently reviewed (up to 180 days), aging (181–365 days), stale (over 365 days), or unknown for missing/invalid/future dates.
- Calendar validation and age calculations use UTC dates. This is only metadata-review recency, not an update signal or package-trust assessment.
- Exact text version comparison remains unchanged; no latest-version lookup or update status is claimed.
- Not built or tested during development.


## Installed-software inventory filters

- Added All, Catalogue matches and Other installed apps filters with counts, composable with text search.
- Counts use exact package identity matches only; no fuzzy matching was added.
- Catalogue-dependent filters are disabled when catalogue data cannot be loaded, preventing a false "unmatched" classification.
- No install, update or uninstall operations are exposed. No tests/build/CI run.


## Installed Apps: package mapping evidence

- Exact catalogue matches now expose the matched install method's evidence status: repository-confirmed, upstream-confirmed, catalogue-listed, or unverified.
- Missing status values on older catalogue records are displayed as unverified.
- The label describes mapping evidence only; it is not a security/trust verdict, availability check, update check, or install authorization.
- No fuzzy matching or system-changing action was added. Dark and light theme styles are included.
- SPEC Section 31 records the behavior and safety boundary. No tests, builds, formatter, or CI were run during this development batch.

## Redesign batch 1
New navigation, Home, My list shows only chosen apps, CSS redesign layer (see SPEC “UX redesign”). Not built or tested, per user instruction. Old CSS and unused section copy still need cleanup.

## Redesign batch 2
Removed SectionPage and sectionCopy; ready-made sets moved into Get apps; My list simplified. Not built or tested.

## Starter catalogue migration fix
Old one-app starter lists were not upgraded when the manifest or line endings differed. Seeding now compares text ignoring line endings. Not built or tested.

## Sidebar per user request
Four category sections plus Installed Apps; secondary pages moved to the top bar. Not built or tested.

## Direct install (Windows)
Added installer.rs, install_app command and InstallBar; removed Installer page. Untested. installation_engine commands remain unused by the UI.

## Manage installed apps
manage_app and installed_app_ids commands, ManageApps panel, card badge. Untested.

## Icon tiles and catalogue growth
simple-icons dependency added (run npm install). Starter catalogue migration covers the previous bundled list. Not built or tested.

## Install progress and visual refresh
Progress bar, stop, retry, missing-WinGet message, new colour tokens. Untested.

## Settings and App sources simplified
Plain-language rewrite of both pages. Old unused CSS remains. Untested.

## Parse error fix
Fixed a broken JSX line and leftover setter calls in App.tsx. TypeScript check and Vite build of the frontend passed; Rust behaviour and installs not tested.

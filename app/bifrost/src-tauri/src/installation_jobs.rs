use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs::{self, OpenOptions},
    io::{ErrorKind, Read, Write},
    path::PathBuf,
    sync::{atomic::{AtomicU64, Ordering}, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

const STORE_SCHEMA_VERSION: u32 = 1;
const MAX_STORED_JOBS: usize = 100;
const MAX_EVENTS_PER_JOB: usize = 200;
const MAX_PREVIEW_SNAPSHOT_BYTES: usize = 64 * 1024;
const MAX_STORE_FILE_BYTES: u64 = 16 * 1024 * 1024;
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static STORE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Draft,
    AwaitingApproval,
    Approved,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    Blocked,
}

impl JobStatus {
    fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Draft, Self::AwaitingApproval)
                | (Self::Draft, Self::Blocked)
                | (Self::Draft, Self::Cancelled)
                | (Self::AwaitingApproval, Self::Approved)
                | (Self::AwaitingApproval, Self::Blocked)
                | (Self::AwaitingApproval, Self::Cancelled)
                | (Self::Approved, Self::Running)
                | (Self::Approved, Self::Blocked)
                | (Self::Approved, Self::Cancelled)
                | (Self::Running, Self::Succeeded)
                | (Self::Running, Self::Failed)
                | (Self::Running, Self::Cancelled)
                | (Self::Running, Self::Blocked)
                | (Self::Failed, Self::AwaitingApproval)
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobEvent {
    pub timestamp_unix_ms: u128,
    pub from: Option<JobStatus>,
    pub to: JobStatus,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationJob {
    pub id: String,
    pub created_at_unix_ms: u128,
    pub updated_at_unix_ms: u128,
    pub target_platform: String,
    pub target_architecture: String,
    pub selected_package_ids: Vec<String>,
    pub plan_digest: String,
    pub preview_snapshot: String,
    pub status: JobStatus,
    pub attempt: u32,
    pub events: Vec<JobEvent>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallationJobSummary {
    pub id: String,
    pub created_at_unix_ms: u128,
    pub updated_at_unix_ms: u128,
    pub target_platform: String,
    pub target_architecture: String,
    pub selected_package_ids: Vec<String>,
    pub status: JobStatus,
    pub attempt: u32,
    pub events: Vec<JobEvent>,
}

impl From<&InstallationJob> for InstallationJobSummary {
    fn from(job: &InstallationJob) -> Self {
        Self {
            id: job.id.clone(),
            created_at_unix_ms: job.created_at_unix_ms,
            updated_at_unix_ms: job.updated_at_unix_ms,
            target_platform: job.target_platform.clone(),
            target_architecture: job.target_architecture.clone(),
            selected_package_ids: job.selected_package_ids.clone(),
            status: job.status,
            attempt: job.attempt,
            events: job.events.clone(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct JobStoreFile {
    schema_version: u32,
    jobs: Vec<InstallationJob>,
}

#[derive(Debug)]
pub struct JobStore {
    path: PathBuf,
}

impl JobStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn list(&self) -> Result<Vec<InstallationJob>, String> {
        let _guard = STORE_LOCK.lock().map_err(|_| "Installation job store lock is poisoned".to_string())?;
        Ok(self.load()?.jobs)
    }

    pub fn create_draft(
        &self,
        target_platform: &str,
        target_architecture: &str,
        selected_package_ids: &[String],
        preview_snapshot: &str,
    ) -> Result<InstallationJob, String> {
        let _guard = STORE_LOCK.lock().map_err(|_| "Installation job store lock is poisoned".to_string())?;
        validate_text(target_platform, "target platform")?;
        validate_text(target_architecture, "target architecture")?;
        if selected_package_ids.is_empty() {
            return Err("An installation job must contain at least one selected package".into());
        }
        let mut unique = BTreeSet::new();
        for id in selected_package_ids {
            validate_text(id, "package ID")?;
            if !unique.insert(id) {
                return Err(format!("Duplicate package ID in job: {id}"));
            }
        }

        if preview_snapshot.len() > MAX_PREVIEW_SNAPSHOT_BYTES {
            return Err("Installation preview snapshot exceeds the 64 KiB storage limit".into());
        }
        let preview: crate::installation_engine::InstallationPreview = serde_json::from_str(preview_snapshot)
            .map_err(|error| format!("Invalid installation preview snapshot: {error}"))?;
        if preview.target_platform != target_platform
            || preview.target_architecture != target_architecture
            || preview.execution_enabled
        {
            return Err("Installation preview snapshot target or execution safety flag is invalid".into());
        }

        let now = now_ms()?;
        let sequence = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let id = format!("job-{now}-{}-{sequence}", std::process::id());
        let mut packages = selected_package_ids.to_vec();
        packages.sort();
        let preview_fingerprint = fingerprint_snapshot(preview_snapshot.as_bytes());
        let digest = plan_digest(target_platform, target_architecture, &packages, &preview_fingerprint);
        let event = JobEvent {
            timestamp_unix_ms: now,
            from: None,
            to: JobStatus::Draft,
            message: "Installation plan snapshot created; no command has been executed.".into(),
        };
        let job = InstallationJob {
            id,
            created_at_unix_ms: now,
            updated_at_unix_ms: now,
            target_platform: target_platform.into(),
            target_architecture: target_architecture.into(),
            selected_package_ids: packages,
            plan_digest: digest,
            preview_snapshot: preview_snapshot.into(),
            status: JobStatus::Draft,
            attempt: 0,
            events: vec![event],
        };

        let mut store = self.load()?;
        store.jobs.push(job.clone());
        let excess_jobs = store.jobs.len().saturating_sub(MAX_STORED_JOBS);
        if excess_jobs > 0 {
            store.jobs.drain(0..excess_jobs);
        }
        self.persist(&store)?;
        Ok(job)
    }

    pub fn transition(
        &self,
        job_id: &str,
        next: JobStatus,
        expected_plan_digest: Option<&str>,
        message: &str,
    ) -> Result<InstallationJob, String> {
        let _guard = STORE_LOCK.lock().map_err(|_| "Installation job store lock is poisoned".to_string())?;
        validate_text(message, "event message")?;
        let mut store = self.load()?;
        let job = store.jobs.iter_mut().find(|job| job.id == job_id)
            .ok_or_else(|| format!("Installation job not found: {job_id}"))?;

        if !job.status.can_transition_to(next) {
            return Err(format!("Illegal installation job transition: {:?} -> {:?}", job.status, next));
        }
        if next == JobStatus::Approved {
            let expected = expected_plan_digest.ok_or_else(|| "Approval requires the exact preview plan digest".to_string())?;
            if expected != job.plan_digest {
                return Err("Approval rejected because the installation plan has changed".into());
            }
        }
        if next == JobStatus::AwaitingApproval && job.status == JobStatus::Failed {
            job.attempt = job.attempt.saturating_add(1);
        }

        let now = next_event_timestamp(now_ms()?, job.events.last().map(|event| event.timestamp_unix_ms));
        let previous = job.status;
        job.status = next;
        job.updated_at_unix_ms = now;
        job.events.push(JobEvent {
            timestamp_unix_ms: now,
            from: Some(previous),
            to: next,
            message: message.chars().take(500).collect(),
        });
        if job.events.len() > MAX_EVENTS_PER_JOB {
            job.events.drain(0..job.events.len() - MAX_EVENTS_PER_JOB);
        }
        let updated = job.clone();
        self.persist(&store)?;
        Ok(updated)
    }

    fn load(&self) -> Result<JobStoreFile, String> {
        let file = match fs::File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(JobStoreFile { schema_version: STORE_SCHEMA_VERSION, jobs: Vec::new() });
            }
            Err(error) => return Err(format!("{}: {error}", self.path.display())),
        };
        let metadata = file.metadata()
            .map_err(|error| format!("{}: {error}", self.path.display()))?;
        if metadata.len() > MAX_STORE_FILE_BYTES {
            return Err(format!("{}: installation job store exceeds the 16 MiB safety limit", self.path.display()));
        }

        // Bound the actual read as well as the metadata pre-check. This prevents a
        // file that grows after metadata inspection from causing an unbounded allocation.
        let mut text = String::new();
        file.take(MAX_STORE_FILE_BYTES + 1)
            .read_to_string(&mut text)
            .map_err(|error| format!("{}: {error}", self.path.display()))?;
        if text.len() as u64 > MAX_STORE_FILE_BYTES {
            return Err(format!("{}: installation job store exceeds the 16 MiB safety limit", self.path.display()));
        }
        let store: JobStoreFile = serde_json::from_str(&text)
            .map_err(|error| format!("{}: invalid installation job store: {error}", self.path.display()))?;
        if store.schema_version != STORE_SCHEMA_VERSION {
            return Err(format!("Unsupported installation job store schema: {}", store.schema_version));
        }
        validate_store(&store)?;
        Ok(store)
    }

    fn persist(&self, store: &JobStoreFile) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let serialized = serde_json::to_vec_pretty(store).map_err(|error| error.to_string())?;
        let file_name = self.path.file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| "Installation job store path has no valid file name".to_string())?;
        let parent = self.path.parent().unwrap_or_else(|| std::path::Path::new("."));

        // Create a unique sibling file so concurrent processes or a stale temp file
        // cannot truncate one another's data. The final rename stays on the same volume.
        let mut temporary = None;
        for _ in 0..16 {
            let sequence = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let candidate = parent.join(format!(
                ".{file_name}.{}.{}.tmp",
                std::process::id(),
                sequence
            ));
            match OpenOptions::new().write(true).create_new(true).open(&candidate) {
                Ok(file) => {
                    temporary = Some((candidate, file));
                    break;
                }
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(format!("{}: {error}", candidate.display())),
            }
        }
        let (temporary_path, mut temporary_file) = temporary
            .ok_or_else(|| "Could not allocate a unique installation job store temp file".to_string())?;

        let write_result = temporary_file.write_all(&serialized)
            .and_then(|()| temporary_file.sync_all());
        drop(temporary_file);
        if let Err(error) = write_result {
            let _ = fs::remove_file(&temporary_path);
            return Err(format!("{}: {error}", temporary_path.display()));
        }

        if let Err(error) = fs::rename(&temporary_path, &self.path) {
            let _ = fs::remove_file(&temporary_path);
            return Err(format!("Could not atomically replace {}: {error}", self.path.display()));
        }
        Ok(())
    }
}

fn validate_store(store: &JobStoreFile) -> Result<(), String> {
    if store.jobs.len() > MAX_STORED_JOBS {
        return Err("Installation job store contains more than 100 jobs".into());
    }
    let mut ids = BTreeSet::new();
    for job in &store.jobs {
        validate_text(&job.id, "job ID")?;
        validate_text(&job.target_platform, "target platform")?;
        validate_text(&job.target_architecture, "target architecture")?;
        if !ids.insert(job.id.as_str()) {
            return Err(format!("Duplicate installation job ID: {}", job.id));
        }
        if job.selected_package_ids.is_empty() {
            return Err(format!("Installation job {} has no selected packages", job.id));
        }
        let mut packages = BTreeSet::new();
        for package in &job.selected_package_ids {
            validate_text(package, "package ID")?;
            if !packages.insert(package) {
                return Err(format!("Installation job {} contains duplicate packages", job.id));
            }
        }
        if job.selected_package_ids.windows(2).any(|pair| pair[0] > pair[1]) {
            return Err(format!("Installation job {} package IDs are not canonical", job.id));
        }
        if job.preview_snapshot.len() > MAX_PREVIEW_SNAPSHOT_BYTES {
            return Err(format!("Installation job {} preview snapshot exceeds 64 KiB", job.id));
        }
        if job.events.is_empty() || job.events.len() > MAX_EVENTS_PER_JOB {
            return Err(format!("Installation job {} has an invalid event count", job.id));
        }
        let preview: crate::installation_engine::InstallationPreview = serde_json::from_str(&job.preview_snapshot)
            .map_err(|error| format!("Installation job {} has an invalid preview snapshot: {error}", job.id))?;
        if preview.target_platform != job.target_platform
            || preview.target_architecture != job.target_architecture
            || preview.execution_enabled
        {
            return Err(format!("Installation job {} preview target or execution safety flag is invalid", job.id));
        }
        let fingerprint = fingerprint_snapshot(job.preview_snapshot.as_bytes());
        let expected = plan_digest(&job.target_platform, &job.target_architecture, &job.selected_package_ids, &fingerprint);
        if expected != job.plan_digest {
            return Err(format!("Installation job {} preview digest does not match its stored snapshot", job.id));
        }
        validate_event_history(job)?;
    }
    Ok(())
}

fn validate_event_history(job: &InstallationJob) -> Result<(), String> {
    if job.updated_at_unix_ms < job.created_at_unix_ms {
        return Err(format!("Installation job {} update time predates its creation", job.id));
    }
    if job.events.last().map(|event| event.timestamp_unix_ms) != Some(job.updated_at_unix_ms) {
        return Err(format!("Installation job {} update time does not match its latest event", job.id));
    }

    let mut previous_status = None;
    let mut previous_timestamp = None;

    for event in &job.events {
        validate_text(&event.message, "installation event message")?;
        if previous_timestamp.is_some_and(|timestamp| event.timestamp_unix_ms < timestamp) {
            return Err(format!("Installation job {} event timestamps are not chronological", job.id));
        }
        if event.timestamp_unix_ms < job.created_at_unix_ms
            || event.timestamp_unix_ms > job.updated_at_unix_ms
        {
            return Err(format!("Installation job {} has an event outside its lifetime", job.id));
        }

        match previous_status {
            None if event.from.is_none() => {
                if event.to != JobStatus::Draft {
                    return Err(format!("Installation job {} does not begin in Draft", job.id));
                }
            }
            None => {
                let from = event.from.expect("checked above");
                if !from.can_transition_to(event.to) {
                    return Err(format!("Installation job {} begins with an illegal retained transition", job.id));
                }
            }
            Some(previous) => {
                if event.from != Some(previous) || !previous.can_transition_to(event.to) {
                    return Err(format!("Installation job {} contains an illegal or disconnected event transition", job.id));
                }
            }
        }

        previous_status = Some(event.to);
        previous_timestamp = Some(event.timestamp_unix_ms);
    }

    if previous_status != Some(job.status) {
        return Err(format!("Installation job {} status does not match its event history", job.id));
    }
    Ok(())
}

fn validate_text(value: &str, field: &str) -> Result<(), String> {
    if value.trim().is_empty() || value.len() > 512 || value.chars().any(char::is_control) {
        return Err(format!("Invalid {field}"));
    }
    Ok(())
}

fn next_event_timestamp(now: u128, previous: Option<u128>) -> u128 {
    previous.map_or(now, |timestamp| now.max(timestamp))
}

fn now_ms() -> Result<u128, String> {
    SystemTime::now().duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .map_err(|error| error.to_string())
}

pub fn fingerprint_snapshot(snapshot: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in snapshot {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn plan_digest(platform: &str, architecture: &str, packages: &[String], preview_fingerprint: &str) -> String {
    // Stable FNV-1a digest for accidental/stale-plan detection, not a cryptographic signature.
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in platform.bytes()
        .chain([0])
        .chain(architecture.bytes())
        .chain([0])
        .chain(packages.iter().flat_map(|package| package.bytes().chain([0])))
        .chain(preview_fingerprint.bytes())
    {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn store(name: &str) -> (PathBuf, JobStore) {
        let path = std::env::temp_dir()
            .join(format!("bifrost-jobs-{}-{name}", std::process::id()))
            .join("installation-jobs.json");
        let _ = fs::remove_dir_all(path.parent().unwrap());
        (path.clone(), JobStore::new(path))
    }

    fn snapshot(note: &str) -> String {
        serde_json::to_string(&crate::installation_engine::InstallationPreview {
            target_platform: "windows".into(),
            target_architecture: "x86_64".into(),
            install_order: vec!["git".into(), "node".into()],
            steps: Vec::new(),
            blocked_packages: Vec::new(),
            warnings: vec![note.into()],
            limitations: Vec::new(),
            execution_enabled: false,
        }).unwrap()
    }

    fn create(store: &JobStore) -> InstallationJob {
        store.create_draft("windows", "x86_64", &["git".into(), "node".into()], &snapshot("baseline")).unwrap()
    }

    #[test]
    fn event_timestamps_never_move_backwards_when_system_clock_moves_backwards() {
        assert_eq!(next_event_timestamp(100, Some(101)), 101);
        assert_eq!(next_event_timestamp(102, Some(101)), 102);
        assert_eq!(next_event_timestamp(100, None), 100);
    }

    #[test]
    fn rejects_job_update_time_that_does_not_match_latest_event() {
        let (path, store) = store("event-update-time");
        create(&store);
        let mut data: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        let updated_at = data["jobs"][0]["updatedAtUnixMs"].as_u64().unwrap() + 1;
        data["jobs"][0]["updatedAtUnixMs"] = serde_json::json!(updated_at);
        fs::write(&path, serde_json::to_vec(&data).unwrap()).unwrap();

        assert!(JobStore::new(path).list().is_err());
    }

    #[test]
    fn rejects_update_time_before_creation_time() {
        let (path, store) = store("update-before-create");
        create(&store);
        let mut data: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        data["jobs"][0]["updatedAtUnixMs"] = serde_json::json!(0);
        fs::write(&path, serde_json::to_vec(&data).unwrap()).unwrap();

        assert!(JobStore::new(path).list().is_err());
    }

    #[test]
    fn rejects_disconnected_or_illegal_event_history() {
        let (path, store) = store("invalid-event-chain");
        create(&store);
        let mut data: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        let timestamp = data["jobs"][0]["updatedAtUnixMs"].as_u64().unwrap() + 1;
        {
            let events = data["jobs"][0]["events"].as_array_mut().unwrap();
            events.push(serde_json::json!({
                "timestampUnixMs": timestamp,
                "from": "draft",
                "to": "succeeded",
                "message": "forged transition"
            }));
        }
        data["jobs"][0]["status"] = serde_json::json!("succeeded");
        data["jobs"][0]["updatedAtUnixMs"] = serde_json::json!(timestamp);
        fs::write(&path, serde_json::to_vec(&data).unwrap()).unwrap();

        assert!(JobStore::new(path).list().is_err());
    }

    #[test]
    fn creates_and_persists_a_valid_preview_snapshot() {
        let (path, store) = store("persist");
        let job = create(&store);
        let loaded = JobStore::new(path).list().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, job.id);
        assert_eq!(loaded[0].status, JobStatus::Draft);
        assert_eq!(loaded[0].selected_package_ids, vec!["git", "node"]);
        assert_eq!(loaded[0].preview_snapshot, snapshot("baseline"));
    }

    #[test]
    fn repeated_persistence_replaces_the_store_and_cleans_temporary_files() {
        let (path, store) = store("replace-existing");
        create(&store);
        create(&store);

        let loaded = JobStore::new(path.clone()).list().unwrap();
        assert_eq!(loaded.len(), 2);

        let parent = path.parent().unwrap();
        let leftovers = fs::read_dir(parent).unwrap().filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
            .count();
        assert_eq!(leftovers, 0);
    }

    #[test]
    fn rejects_empty_and_duplicate_package_selections() {
        let (_, store) = store("selection");
        assert!(store.create_draft("windows", "x86_64", &[], &snapshot("baseline")).is_err());
        assert!(store.create_draft("windows", "x86_64", &["git".into(), "git".into()], &snapshot("baseline")).is_err());
    }

    #[test]
    fn rejects_preview_snapshots_with_mismatched_target_or_execution_enabled() {
        let (_, store) = store("unsafe-preview");
        let mut preview: crate::installation_engine::InstallationPreview =
            serde_json::from_str(&snapshot("baseline")).unwrap();
        preview.execution_enabled = true;
        let unsafe_snapshot = serde_json::to_string(&preview).unwrap();
        assert!(store.create_draft("windows", "x86_64", &["git".into()], &unsafe_snapshot).is_err());
        assert!(store.create_draft("linux", "x86_64", &["git".into()], &snapshot("baseline")).is_err());
    }

    #[test]
    fn only_legal_state_transitions_are_accepted() {
        let (_, store) = store("transitions");
        let job = create(&store);
        assert!(store.transition(&job.id, JobStatus::Running, None, "skip approval").is_err());
        assert!(store.transition(&job.id, JobStatus::AwaitingApproval, None, "request approval").is_ok());
    }

    #[test]
    fn approval_requires_the_exact_preview_digest() {
        let (_, store) = store("digest");
        let job = create(&store);
        store.transition(&job.id, JobStatus::AwaitingApproval, None, "request approval").unwrap();
        assert!(store.transition(&job.id, JobStatus::Approved, Some("stale-digest"), "approve").is_err());
        assert!(store.transition(&job.id, JobStatus::Approved, Some(&job.plan_digest), "approve").is_ok());
    }

    #[test]
    fn failed_jobs_require_a_new_approval_attempt_before_running_again() {
        let (_, store) = store("retry");
        let job = create(&store);
        store.transition(&job.id, JobStatus::AwaitingApproval, None, "request approval").unwrap();
        store.transition(&job.id, JobStatus::Approved, Some(&job.plan_digest), "approve").unwrap();
        store.transition(&job.id, JobStatus::Running, None, "runner start").unwrap();
        let failed = store.transition(&job.id, JobStatus::Failed, None, "process failed").unwrap();
        assert!(store.transition(&job.id, JobStatus::Running, None, "unsafe retry").is_err());
        let retry = store.transition(&job.id, JobStatus::AwaitingApproval, None, "retry review").unwrap();
        assert_eq!(retry.attempt, failed.attempt + 1);
    }

    #[test]
    fn terminal_jobs_cannot_be_reopened() {
        let (_, store) = store("terminal");
        let job = create(&store);
        store.transition(&job.id, JobStatus::Cancelled, None, "cancel draft").unwrap();
        assert!(store.transition(&job.id, JobStatus::AwaitingApproval, None, "reopen").is_err());
    }

    #[test]
    fn damaged_store_is_reported_without_overwriting_it() {
        let (path, store) = store("damaged");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{").unwrap();
        assert!(store.list().is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "{");
    }

    #[test]
    fn rejects_oversized_job_store_before_json_parsing() {
        let (path, store) = store("oversized-store");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, vec![b' '; (MAX_STORE_FILE_BYTES + 1) as usize]).unwrap();
        assert!(store.list().unwrap_err().contains("16 MiB safety limit"));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn oversized_preview_snapshots_are_rejected() {
        let (_, store) = store("oversized");
        assert!(store.create_draft("windows", "x86_64", &["git".into()], &"x".repeat(MAX_PREVIEW_SNAPSHOT_BYTES + 1)).is_err());
    }

    #[test]
    fn plan_digest_is_order_independent_for_package_selection() {
        let (_, store) = store("digest-order");
        let first = store.create_draft("windows", "x86_64", &["git".into(), "node".into()], &snapshot("baseline")).unwrap();
        let second = store.create_draft("windows", "x86_64", &["node".into(), "git".into()], &snapshot("baseline")).unwrap();
        assert_eq!(first.plan_digest, second.plan_digest);
    }

    #[test]
    fn changed_preview_snapshot_produces_a_different_plan_digest() {
        let (_, store) = store("digest-snapshot");
        let first = store.create_draft("windows", "x86_64", &["git".into()], &snapshot("git plan")).unwrap();
        let second = store.create_draft("windows", "x86_64", &["git".into()], &snapshot("other plan")).unwrap();
        assert_ne!(first.plan_digest, second.plan_digest);
    }

    #[test]
    fn blocked_jobs_are_terminal_and_cannot_be_approved() {
        let (_, store) = store("blocked");
        let job = create(&store);
        let blocked = store.transition(&job.id, JobStatus::Blocked, None, "blocked by preview").unwrap();
        assert_eq!(blocked.status, JobStatus::Blocked);
        assert!(store.transition(&job.id, JobStatus::AwaitingApproval, None, "approve blocked").is_err());
    }

    #[test]
    fn modified_snapshot_with_old_digest_is_rejected() {
        let (path, store) = store("tampered");
        create(&store);
        let mut file: JobStoreFile = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        file.jobs[0].preview_snapshot = snapshot("tampered");
        fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
        assert!(store.list().unwrap_err().contains("digest does not match"));
    }

    #[test]
    fn job_history_retention_is_bounded_to_one_hundred_records() {
        let (_, store) = store("retention");
        for _ in 0..=MAX_STORED_JOBS {
            create(&store);
        }
        assert_eq!(store.list().unwrap().len(), MAX_STORED_JOBS);
    }
}

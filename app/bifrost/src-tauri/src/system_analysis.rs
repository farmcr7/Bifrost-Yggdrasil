use serde::{Deserialize, Serialize};
use super::system_discovery::SystemInfo;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FindingSeverity { Critical, Warning, Info }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisFinding {
    pub id: String, pub severity: FindingSeverity, pub category: String,
    pub title: String, pub message: String, pub recommendation: String,
    pub confidence: String, pub evidence: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemAnalysis {
    pub readiness: String, pub findings: Vec<AnalysisFinding>,
    pub discovery_limitations: Vec<String>, pub analyzed_at_unix_ms: u128,
}
#[tauri::command]
pub async fn analyze_system(info: SystemInfo) -> SystemAnalysis {
    analyze(&info)
}

fn finding(id: &str, severity: FindingSeverity, category: &str, title: &str,
 message: &str, recommendation: &str, confidence: &str, evidence: String) -> AnalysisFinding {
 AnalysisFinding { id:id.into(), severity, category:category.into(), title:title.into(),
 message:message.into(), recommendation:recommendation.into(), confidence:confidence.into(), evidence }
}
pub fn analyze(info: &SystemInfo) -> SystemAnalysis {
 let mut findings=Vec::new();
 let os=info.operating_system.to_ascii_lowercase();
 if !(os.contains("windows") || os.contains("linux")) {
  findings.push(finding("platform.unsupported",FindingSeverity::Warning,"compatibility","Platform support is uncertain",
   "This platform is outside the currently implemented discovery targets.","Check the Bifrost support matrix before planning changes.","high",info.operating_system.clone()));
 }
 let arch=info.architecture.to_ascii_lowercase();
 if !(arch=="x86_64" || arch=="aarch64") {
  findings.push(finding("architecture.review",FindingSeverity::Warning,"compatibility","Architecture needs review",
   "Some software may not publish builds for this architecture.","Prefer packages that explicitly support this architecture.","high",info.architecture.clone()));
 }
 if info.total_memory_bytes==0 {
  findings.push(finding("memory.unavailable",FindingSeverity::Info,"hardware","Memory information unavailable",
   "A usable physical-memory value was not returned.","Review memory requirements manually.","high","Reported memory is zero or unavailable.".into()));
 } else if info.total_memory_bytes < 8*1024*1024*1024 {
  findings.push(finding("memory.low",FindingSeverity::Warning,"hardware","Limited installed memory",
   "Detected memory is below 8 GiB; some demanding workloads may be constrained.","Check each application's memory requirements before installation.","high",format!("{} bytes detected.",info.total_memory_bytes)));
 } else {
  findings.push(finding("memory.ok",FindingSeverity::Info,"hardware","Memory inventory available",
   "Detected memory is at least 8 GiB; this does not guarantee every workload will fit.","Compare demanding workloads against their individual requirements.","high",format!("{} bytes detected.",info.total_memory_bytes)));
 }
 if info.logical_processors==0 {
  findings.push(finding("cpu.unavailable",FindingSeverity::Info,"hardware","Processor information incomplete",
   "Logical processor count was not available.","Review CPU requirements for parallel workloads.","high","Logical processor count is zero.".into()));
 }
 if info.storage.is_empty() {
  findings.push(finding("storage.unavailable",FindingSeverity::Info,"storage","Storage inventory unavailable",
   "No usable storage volumes were returned.","Check disk space manually before large installations.","high","No storage records were returned.".into()));
 }
 for drive in &info.storage {
  if drive.total_bytes==0 { continue; }
  let pct=drive.free_bytes as f64/drive.total_bytes as f64*100.0;
  if drive.free_bytes<20*1024*1024*1024 || pct<10.0 {
   findings.push(finding(&format!("storage.low.{}",drive.name.to_ascii_lowercase().replace(':',"")),
    FindingSeverity::Warning,"storage","Low free storage",
    "This volume has less than 20 GiB free or less than 10% of reported capacity.",
    "Check target path plus download, temporary, and installed sizes before proceeding.","high",
    format!("{}: {} bytes free of {} ({:.1}% free).",drive.name,drive.free_bytes,drive.total_bytes,pct)));
  }
 }
 if info.gpus.is_empty() {
  findings.push(finding("gpu.unavailable",FindingSeverity::Info,"hardware","Graphics adapter not identified",
   "Discovery returned no graphics adapter name.","Verify graphics compatibility manually for games and GPU workloads.","medium","Graphics list is empty.".into()));
 }
 if info.installed_applications_count.is_none() {
  findings.push(finding("apps.inventory.partial",FindingSeverity::Info,"inventory","Application inventory is incomplete",
   "This platform does not currently provide an installed-application count.","Treat software-presence checks as incomplete until a platform inventory adapter exists.","high","Application count is unavailable.".into()));
 }
 if findings.is_empty() {
  findings.push(finding("system.no_obvious_issues",FindingSeverity::Info,"overview","No baseline flags raised",
   "Current baseline checks did not raise a flag. This is not a compatibility certification.",
   "Review individual package requirements during software selection.","medium","Only baseline inventory checks were evaluated.".into()));
 }
 let warnings=findings.iter().filter(|f| f.severity!=FindingSeverity::Info).count();
 let readiness=if warnings>0 {"review_required"} else {"baseline_clear"}.to_string();
 let mut limitations=info.discovery_notes.clone();
 limitations.push("Baseline rules only; no package catalogue or package-level compatibility resolver is connected.".into());
 limitations.push("Analysis is read-only and performs no system modifications.".into());
 SystemAnalysis { readiness, findings, discovery_limitations:limitations,
  analyzed_at_unix_ms:std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() }
}
#[cfg(test)]
mod tests {
 use super::*;
 use crate::system_discovery::{StorageInfo,SystemInfo};
 fn sample()->SystemInfo { SystemInfo { operating_system:"Windows 11".into(),os_version:"11".into(),
 architecture:"x86_64".into(),computer_name:"test".into(),cpu_name:"CPU".into(),logical_processors:8,
 total_memory_bytes:16*1024*1024*1024,gpus:vec!["GPU".into()],
 storage:vec![StorageInfo{name:"C:".into(),total_bytes:500*1024*1024*1024,free_bytes:100*1024*1024*1024}],
 installed_applications_count:Some(20),discovery_notes:vec![] } }
 #[test] fn healthy_baseline_is_not_full_compatibility(){let a=analyze(&sample());assert_eq!(a.readiness,"baseline_clear");assert!(a.discovery_limitations.iter().any(|x|x.contains("package-level")));}
 #[test] fn low_memory_flagged(){let mut x=sample();x.total_memory_bytes=4*1024*1024*1024;assert!(analyze(&x).findings.iter().any(|f|f.id=="memory.low"));}
 #[test] fn missing_memory_flagged(){let mut x=sample();x.total_memory_bytes=0;assert!(analyze(&x).findings.iter().any(|f|f.id=="memory.unavailable"));}
 #[test] fn low_free_storage_flagged(){let mut x=sample();x.storage[0].free_bytes=10*1024*1024*1024;assert!(analyze(&x).findings.iter().any(|f|f.id=="storage.low.c"));}
 #[test] fn low_storage_percentage_flagged(){let mut x=sample();x.storage[0].free_bytes=30*1024*1024*1024;assert!(analyze(&x).findings.iter().any(|f|f.id=="storage.low.c"));}
 #[test] fn unsupported_architecture_flagged(){let mut x=sample();x.architecture="riscv64".into();assert!(analyze(&x).findings.iter().any(|f|f.id=="architecture.review"));}
 #[test] fn unsupported_platform_flagged(){let mut x=sample();x.operating_system="FreeBSD".into();assert!(analyze(&x).findings.iter().any(|f|f.id=="platform.unsupported"));}
 #[test] fn missing_gpu_and_app_inventory_flagged(){let mut x=sample();x.gpus.clear();x.installed_applications_count=None;let a=analyze(&x);assert!(a.findings.iter().any(|f|f.id=="gpu.unavailable"));assert!(a.findings.iter().any(|f|f.id=="apps.inventory.partial"));}
 #[test] fn missing_cpu_and_storage_flagged(){let mut x=sample();x.logical_processors=0;x.storage.clear();let a=analyze(&x);assert!(a.findings.iter().any(|f|f.id=="cpu.unavailable"));assert!(a.findings.iter().any(|f|f.id=="storage.unavailable"));}
}
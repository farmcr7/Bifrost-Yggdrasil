import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { Dispatch, SetStateAction } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type UserPreferences = { schemaVersion: 1; theme: "dark" | "light"; reduceMotion: boolean };
type SectionId = "dashboard" | "essential" | "developer" | "gaming" | "advanced" | "catalogue" | "installed" | "installer" | "backup" | "plugins" | "settings";
type PluginSummary = { id: string; name: string; version: string; description: string; status: "compatible" | "incompatible"; catalogueFileCount: number; enabled: boolean; dependencyStatus: "pending" | "satisfied" | "blocked" | "cycle" | "duplicate"; dependencies: { id: string; requirement: string; status: string }[] };
type CatalogueEntry = { id: string; name: string; publisher: string; summary: string; category: string; pluginId: string; description?: string; version?: string | null; metadataSource?: string | null; metadataReviewedAt?: string | null; platforms?: string[]; architectures?: string[]; installMethods?: { manager: string; packageId: string; verificationStatus?: "unverified" | "catalogue-listed" | "upstream-confirmed" | "repository-confirmed" }[]; dependencies?: { id: string; version: string; optional: boolean }[] };
type PluginList = { plugins: PluginSummary[]; catalogue: CatalogueEntry[]; loadOrder: string[]; errors: string[] };
type StorageInfo = { name: string; totalBytes: number; freeBytes: number };
type SystemInfo = {
  operatingSystem: string; osVersion: string; architecture: string; computerName: string;
  cpuName: string; logicalProcessors: number; totalMemoryBytes: number; gpus: string[];
  storage: StorageInfo[]; installedApplicationsCount: number | null; discoveryNotes: string[];
};
function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "Unavailable";
  const units = ["B", "KB", "MB", "GB", "TB", "PB"];
  let value = bytes; let unit = 0;
  while (value >= 1024 && unit < units.length - 1) { value /= 1024; unit++; }
  return `${value.toFixed(unit === 0 ? 0 : 1)} ${units[unit]}`;
}

const nav: { id: SectionId; label: string; icon: string; group: string }[] = [
  { id: "dashboard", label: "Home", icon: "⌂", group: "WORKSPACE" },
  { id: "essential", label: "Everyday Apps", icon: "✦", group: "ENVIRONMENTS" },
  { id: "developer", label: "For Developers", icon: "⌘", group: "ENVIRONMENTS" },
  { id: "gaming", label: "For Gaming", icon: "◈", group: "ENVIRONMENTS" },
  { id: "advanced", label: "Advanced Tools", icon: "⚙", group: "ENVIRONMENTS" },
  { id: "catalogue", label: "Browse Software", icon: "▦", group: "MANAGEMENT" },
  { id: "installed", label: "Installed Apps", icon: "✓", group: "MANAGEMENT" },
  { id: "installer", label: "My Setup", icon: "⇩", group: "MANAGEMENT" },
  { id: "backup", label: "Backup", icon: "◫", group: "MANAGEMENT" },
  { id: "plugins", label: "Plugins", icon: "⌬", group: "MANAGEMENT" },
  { id: "settings", label: "Settings", icon: "☷", group: "PREFERENCES" },
];

const sectionCopy: Record<Exclude<SectionId, "dashboard" | "plugins" | "installed">, { title: string; description: string; status: string; groups: { title: string; description: string; items: string[] }[] }> = {
  essential: { title: "Essential Applications", description: "The everyday tools that make a fresh system feel like yours.", status: "Catalogue integration in progress", groups: [
    { title: "Web & Communication", description: "Browse, connect and collaborate.", items: ["Web browsers", "Messaging & meetings", "Email clients"] },
    { title: "Productivity", description: "Get work done with a clean toolkit.", items: ["Documents & PDF", "Notes & knowledge", "File management"] },
    { title: "Utilities", description: "Small tools that make a big difference.", items: ["Archive managers", "Media players", "System utilities"] },
  ]},
  developer: { title: "Developer Environment", description: "Build the development setup that matches the way you work.", status: "Profiles and package resolver planned", groups: [
    { title: "Development profiles", description: "Curated starting points. Every selection will remain customizable.", items: ["Full Stack Developer", "Flutter Developer", "Python Developer", "AI Engineer"] },
    { title: "Build & ship", description: "Tools for the complete development lifecycle.", items: ["Frontend & Web", "Backend & APIs", "Databases", "DevOps & Cloud"] },
    { title: "More disciplines", description: "Specialized toolchains for different projects.", items: ["Desktop Development", "Game Development", "Mobile Development", "Machine Learning"] },
  ]},
  gaming: { title: "Gaming Environment", description: "Gaming platforms, runtimes and useful companion tools.", status: "Hardware-aware recommendations planned", groups: [
    { title: "Gaming platforms", description: "Your libraries and launchers in one place.", items: ["Steam", "Epic Games", "GOG", "Xbox app"] },
    { title: "Runtimes & components", description: "Common components used by games.", items: ["Visual C++ Redistributables", ".NET Desktop Runtime", "DirectX components", "Vulkan components"] },
    { title: "Gaming utilities", description: "Capture, communicate and monitor.", items: ["Discord", "OBS Studio", "MSI Afterburner", "RivaTuner Statistics Server"] },
  ]},
  advanced: { title: "Advanced Tools", description: "A carefully curated toolbox for users who want more control.", status: "Tool catalogue planned", groups: [
    { title: "System & diagnostics", description: "Understand and maintain your system.", items: ["Hardware information", "System monitoring", "Disk analysis"] },
    { title: "Network", description: "Inspect and troubleshoot connectivity.", items: ["Network diagnostics", "Connection tools", "DNS utilities"] },
    { title: "Power tools", description: "More capable tools for advanced workflows.", items: ["Backup utilities", "Virtualization tools", "Security utilities"] },
  ]},
  catalogue: { title: "Software Catalogue", description: "Explore software definitions from trusted publishers and package sources.", status: "Metadata catalogue foundation in progress", groups: [
    { title: "Browse categories", description: "Software will be organized into clear, searchable collections.", items: ["Essential", "Development", "Gaming", "Advanced"] },
    { title: "Trust comes first", description: "Every supported package needs clear provenance and compatibility.", items: ["Official publisher sources", "Operating-system repositories", "Compatibility details", "Verification rules"] },
  ]},
  installer: { title: "Installation Manager", description: "Review planned changes and follow every operation from start to finish.", status: "Installation engine not connected", groups: [
    { title: "Your operations", description: "This area will show live activity once the engine is implemented.", items: ["Installation queue", "Progress and logs", "Retry and safe cancellation", "Completed history"] },
    { title: "User control", description: "Nothing should modify your system without your approval.", items: ["Review before execution", "Permission explanations", "Clear success and failure results"] },
  ]},
  backup: { title: "Backup & Restore", description: "Keep your Bifrost setup portable and recoverable.", status: "Backup engine planned", groups: [
    { title: "Create a backup", description: "Choose what Bifrost should preserve.", items: ["Bifrost preferences", "Selected software lists", "Environment profiles", "Plugin state"] },
    { title: "Restore safely", description: "Review backup contents before restoring.", items: ["Inspect backup", "Validate data", "Choose what to restore"] },
  ]},
  settings: { title: "Settings", description: "Shape Bifrost around your workflow.", status: "Settings panel planned", groups: [
    { title: "Appearance", description: "Make the workspace comfortable.", items: ["Dark and light themes", "Language: English / العربية", "Motion preferences"] },
    { title: "Application", description: "Manage how Bifrost behaves.", items: ["Startup preferences", "Storage locations", "Privacy & diagnostics"] },
  ]},
};

type AnalysisFinding = { id: string; severity: string; title: string; message: string; recommendation: string; evidence: string; confidence: string };
type SystemAnalysis = { readiness: string; findings: AnalysisFinding[]; discoveryLimitations: string[] };
type SystemSnapshot = { inventory: SystemInfo; analysis: SystemAnalysis | null; analysisError: string };
type PackagePlan = { targetPlatform: string; targetArchitecture: string; selectedIds: string[]; installOrder: string[]; items: { id: string; name: string; version: string | null; status: string; reasons: string[]; installMethods: { manager: string; packageId: string }[] }[]; warnings: string[]; errors: string[] };
type PackageManagerReport = { platform: string; architecture: string; managers: { id: string; name: string; available: boolean; executable: string; note: string }[]; limitations: string[] };
type InstalledSoftwareItem = { name: string; version: string | null; publisher: string | null; source: string; packageId: string | null };
type InstalledSoftwareInventory = { items: InstalledSoftwareItem[]; source: string; complete: boolean; notes: string[] };
type CatalogueIdentityMatch = { id: string; name: string; manager: string; packageId: string; catalogueVersion?: string | null; metadataSource?: string | null; metadataReviewedAt?: string | null; verificationStatus: "unverified" | "catalogue-listed" | "upstream-confirmed" | "repository-confirmed" };

function metadataReviewAge(reviewedAt?: string | null): { label: string; tone: string } {
  if (!reviewedAt || !/^\d{4}-\d{2}-\d{2}$/.test(reviewedAt)) return { label: "Review date unavailable", tone: "unknown" };
  const [year, month, day] = reviewedAt.split("-").map(Number);
  const reviewed = new Date(Date.UTC(year, month - 1, day));
  if (reviewed.getUTCFullYear() !== year || reviewed.getUTCMonth() !== month - 1 || reviewed.getUTCDate() !== day) return { label: "Review date invalid", tone: "unknown" };
  const today = new Date();
  const todayUtc = Date.UTC(today.getUTCFullYear(), today.getUTCMonth(), today.getUTCDate());
  const ageDays = Math.floor((todayUtc - reviewed.getTime()) / 86_400_000);
  if (ageDays < 0) return { label: "Review date is in the future", tone: "unknown" };
  if (ageDays <= 180) return { label: "Metadata recently reviewed", tone: "recent" };
  if (ageDays <= 365) return { label: "Metadata review is aging", tone: "aging" };
  return { label: "Metadata review is stale", tone: "stale" };
}
let cachedSystemSnapshot: SystemSnapshot | null = null;
let cachedSystemScanError: string | null = null;
let systemScanInFlight: Promise<SystemSnapshot> | null = null;

async function loadSystemSnapshot(): Promise<SystemSnapshot> {
  if (systemScanInFlight) return systemScanInFlight;
  systemScanInFlight = (async () => {
    const inventory = await invoke<SystemInfo>("discover_system");
    let analysis: SystemAnalysis | null = null;
    let analysisError = "";
    try { analysis = await invoke<SystemAnalysis>("analyze_system", { info: inventory }); }
    catch (reason) { analysisError = String(reason); }
    const snapshot = { inventory, analysis, analysisError };
    cachedSystemSnapshot = snapshot;
    cachedSystemScanError = null;
    return snapshot;
  })();
  try { return await systemScanInFlight; }
  finally { systemScanInFlight = null; }
}


function App() {
  const [active, setActive] = useState<SectionId>("dashboard");
  const [pluginList, setPluginList] = useState<PluginList | null>(null);
  const [pluginError, setPluginError] = useState("");
  const [loading, setLoading] = useState(false);
  const [notice, setNotice] = useState("");
  const [selectedPackageIds, setSelectedPackageIds] = useState<string[]>([]);
  const [selectionReady, setSelectionReady] = useState(false);
  const [preferences, setPreferences] = useState<UserPreferences>({ schemaVersion: 1, theme: "dark", reduceMotion: false });
  const [preferencesReady, setPreferencesReady] = useState(false);
  const [preferencesStatus, setPreferencesStatus] = useState<"loading" | "saved" | "saving" | "error" | "unavailable">("loading");
  const preferencesSaveQueue = useRef(Promise.resolve());
  const selectionSaveQueue = useRef(Promise.resolve());

  useEffect(() => {
    let active = true;
    invoke<UserPreferences>("load_user_preferences")
      .then((value) => {
        if (!active) return;
        setPreferences(value);
        setPreferencesReady(true);
        setPreferencesStatus("saved");
      })
      .catch((reason) => {
        if (active) setPreferencesStatus("unavailable");
        if (active) setNotice("Preferences could not be loaded. Saving is paused to protect the existing settings file: " + String(reason));
      });
    return () => { active = false; };
  }, []);

  const updatePreferences = useCallback((next: UserPreferences) => {
    if (!preferencesReady) return;
    setPreferences(next);
    setPreferencesStatus("saving");
    preferencesSaveQueue.current = preferencesSaveQueue.current
      .catch(() => undefined)
      .then(async () => { await invoke("save_user_preferences", { preferences: next }); setPreferencesStatus("saved"); })
      .catch((reason) => { setPreferencesStatus("error"); setNotice("Your preference change could not be saved: " + String(reason)); });
  }, [preferencesReady]);

  useEffect(() => {
    let active = true;
    invoke<string[]>("load_selected_packages")
      .then((ids) => {
        if (!active) return;
        setSelectedPackageIds(ids);
        setSelectionReady(true);
      })
      .catch((reason) => {
        if (active) setNotice("Saved setup could not be loaded. Automatic saving is paused to protect the existing file: " + String(reason));
      });
    return () => { active = false; };
  }, []);

  useEffect(() => {
    if (!selectionReady) return;
    selectionSaveQueue.current = selectionSaveQueue.current
      .catch(() => undefined)
      .then(async () => { await invoke("save_selected_packages", { selectedIds: selectedPackageIds }); })
      .catch((reason) => setNotice("Your latest setup selection could not be saved: " + String(reason)));
  }, [selectedPackageIds, selectionReady]);

  const refreshPlugins = useCallback(async () => {
    setLoading(true); setPluginError("");
    try { setPluginList(await invoke<PluginList>("list_plugins")); }
    catch (reason) { setPluginError(String(reason)); }
    finally { setLoading(false); }
  }, []);

  useEffect(() => { if (active === "plugins") void refreshPlugins(); }, [active, refreshPlugins]);

  const togglePlugin = async (plugin: PluginSummary) => {
    setLoading(true); setPluginError("");
    try { await invoke("set_plugin_enabled", { id: plugin.id, enabled: !plugin.enabled }); await refreshPlugins(); }
    catch (reason) { setPluginError(String(reason)); setLoading(false); }
  };

  const title = useMemo(() => nav.find((item) => item.id === active)?.label ?? "Dashboard", [active]);
  const groups = [...new Set(nav.map((item) => item.group))];

  return <div className="app-shell" data-theme={preferences.theme} data-reduced-motion={preferences.reduceMotion ? "true" : "false"}>
    <aside className="sidebar">
      <button className="brand" onClick={() => setActive("dashboard")} aria-label="Bifrost dashboard">
        <span className="brand-mark">B<span>✦</span></span><span className="brand-copy"><strong>BIFROST</strong><small>YGGDRASIL</small></span>
      </button>
      <div className="sidebar-caption">YOUR WORKSPACE</div>
      <nav className="main-nav" aria-label="Main navigation">
        {groups.map((group) => <div className="nav-group" key={group}>
          <div className="nav-group-title">{group}</div>
          {nav.filter((item) => item.group === group).map((item) => <button key={item.id} className={active === item.id ? "nav-item active" : "nav-item"} onClick={() => { setActive(item.id); setNotice(""); }}>
            <span className="nav-icon">{item.icon}</span><span>{item.label}</span>{item.id === "plugins" && <span className="nav-dot" />}
          </button>)}
        </div>)}
      </nav>
      <div className="sidebar-bottom"><div className="hugin-mark">H</div><div><strong>Hugin</strong><small>One System. Every Possibility.</small></div><span className="version-tag">0.1.0</span></div>
    </aside>

    <main className="main-area">
      <header className="topbar"><div className="breadcrumbs"><span>Workspace</span><b>/</b><strong>{title}</strong></div><div className="topbar-right"><span className="system-pill"><i /> Local workspace</span><div className="avatar">H</div></div></header>
      <div className="page-content">
        {active === "dashboard" ? <Dashboard onNavigate={setActive} /> : active === "installed" ? <InstalledSoftware onNavigate={setActive} /> : active === "backup" ? <Backup selected={selectedPackageIds} setSelected={setSelectedPackageIds} /> : active === "settings" ? <Settings preferences={preferences} ready={preferencesReady} status={preferencesStatus} onChange={updatePreferences} /> : active === "plugins" ? <Plugins list={pluginList} error={pluginError} loading={loading} onRefresh={() => void refreshPlugins()} onToggle={togglePlugin} /> : active === "catalogue" ? <Catalogue selected={selectedPackageIds} setSelected={setSelectedPackageIds} onNavigate={setActive} /> : active === "installer" ? <Installer selected={selectedPackageIds} setSelected={setSelectedPackageIds} /> : <SectionPage section={active} selected={selectedPackageIds} setSelected={setSelectedPackageIds} onNavigate={setActive} onAction={(message) => setNotice(message)} />}
        {notice && <div className="notice" role="status">{notice}</div>}
        <footer className="page-footer"><span>BIFROST YGGDRASIL</span><span>Built for your next possibility <b>✦</b></span></footer>
      </div>
    </main>
  </div>;
}

function Dashboard({ onNavigate }: { onNavigate: (id: SectionId) => void }) {
  const [system, setSystem] = useState<SystemInfo | null>(cachedSystemSnapshot?.inventory ?? null);
  const [analysis, setAnalysis] = useState<SystemAnalysis | null>(cachedSystemSnapshot?.analysis ?? null);
  const [analysisError, setAnalysisError] = useState(cachedSystemSnapshot?.analysisError ?? "");
  const [systemError, setSystemError] = useState("");
  const [scanning, setScanning] = useState(false);
  const [scanSlow, setScanSlow] = useState(false);
  const [managerReport, setManagerReport] = useState<PackageManagerReport | null>(null);
  const [managerError, setManagerError] = useState("");
  const [managerLoading, setManagerLoading] = useState(false);
  const detectManagers = useCallback(async () => {
    setManagerLoading(true); setManagerError("");
    try { setManagerReport(await invoke<PackageManagerReport>("detect_package_managers")); }
    catch (reason) { setManagerError(String(reason)); }
    finally { setManagerLoading(false); }
  }, []);
  useEffect(() => { void detectManagers(); }, [detectManagers]);
  const scanSystem = useCallback(async (force = false) => {
    if (systemScanInFlight) {
      setScanning(true);
      try {
        const snapshot = await systemScanInFlight;
        setSystem(snapshot.inventory); setAnalysis(snapshot.analysis); setAnalysisError(snapshot.analysisError);
      } catch (reason) { setSystemError(String(reason)); }
      finally { setScanning(false); }
      return;
    }
    if (!force && cachedSystemScanError) {
      setSystemError(cachedSystemScanError);
      return;
    }
    if (!force && cachedSystemSnapshot) {
      setSystem(cachedSystemSnapshot.inventory); setAnalysis(cachedSystemSnapshot.analysis); setAnalysisError(cachedSystemSnapshot.analysisError);
      return;
    }
    setScanning(true); setScanSlow(false); setSystemError("");
    const slowTimer = window.setTimeout(() => setScanSlow(true), 8000);
    try {
      const snapshot = await loadSystemSnapshot();
      setSystem(snapshot.inventory); setAnalysis(snapshot.analysis); setAnalysisError(snapshot.analysisError); setSystemError("");
    } catch (reason) { const message = String(reason); cachedSystemScanError = message; setSystemError(message); setAnalysis(null); setAnalysisError(""); }
    finally { window.clearTimeout(slowTimer); setScanSlow(false); setScanning(false); }
  }, []);
  useEffect(() => { void scanSystem(); }, [scanSystem]);
  return <div className="dashboard-page">
    <div className="welcome-row"><div><div className="eyebrow"><span className="eyebrow-line" /> YOUR SYSTEM, YOUR WAY</div><h1>Welcome to <span>Bifrost.</span></h1><p className="lead">One place to prepare, personalize and power up your system.</p></div><div className="welcome-orb"><div className="orb-core">B</div><span className="orb-ring ring-one" /><span className="orb-ring ring-two" /><span className="orb-spark">✦</span></div></div>
    <section className="hero-panel"><div className="hero-copy"><span className="hero-kicker">THE SETUP EXPERIENCE</span><h2>Make this system<br />feel like <em>yours.</em></h2><p>Choose your environment. Discover the tools you need. Build a setup that works for you — without losing control.</p><button className="primary-button" onClick={() => onNavigate("catalogue")}>Browse available apps <span>→</span></button></div><div className="hero-art" aria-hidden="true"><div className="hero-arch arch-back" /><div className="hero-arch arch-front" /><div className="hero-star">✦</div><div className="hero-glow" /><div className="hero-caption">ONE SYSTEM<br /><b>EVERY POSSIBILITY</b></div></div></section>
    <section className="getting-started">
      <div className="getting-started-heading"><span className="eyebrow">GET STARTED</span><h2>Set up your computer in 3 simple steps</h2><p>No technical knowledge needed. You choose the apps; Bifrost prepares a review.</p></div>
      <div className="getting-started-steps">
        <article><span className="step-number">1</span><div><strong>Choose your apps</strong><p>Browse the available software and add what you want.</p></div></article>
        <article><span className="step-number">2</span><div><strong>Review your choices</strong><p>See what Bifrost has prepared before taking any action.</p></div></article>
        <article><span className="step-number">3</span><div><strong>Save your setup plan</strong><p>Keep a local record of your plan. Installing apps is not enabled yet.</p></div></article>
      </div>
      <button className="primary-button" onClick={() => onNavigate("catalogue")}>Start choosing apps <span>→</span></button>
    </section>
    <div className="section-heading"><div><span className="eyebrow">CHOOSE YOUR GOAL</span><h2>Explore Bifrost</h2></div><span className="muted-label">More collections are being built</span></div>
    <div className="overview-grid">
      <button className="overview-card" onClick={() => onNavigate("essential")}><span className="card-icon icon-blue">✦</span><span className="card-arrow">↗</span><strong>Everyday Apps</strong><small>Common tools for your computer</small><span className="card-bottom">Explore collection <b>→</b></span></button>
      <button className="overview-card" onClick={() => onNavigate("developer")}><span className="card-icon icon-violet">⌘</span><span className="card-arrow">↗</span><strong>For Developers</strong><small>Tools for coding and building</small><span className="card-bottom">Explore profiles <b>→</b></span></button>
      <button className="overview-card" onClick={() => onNavigate("gaming")}><span className="card-icon icon-cyan">◈</span><span className="card-arrow">↗</span><strong>For Gaming</strong><small>Game platforms and useful tools</small><span className="card-bottom">Explore gaming <b>→</b></span></button>
      <button className="overview-card" onClick={() => onNavigate("advanced")}><span className="card-icon icon-amber">⚙</span><span className="card-arrow">↗</span><strong>Advanced Tools</strong><small>Extra controls for experienced users</small><span className="card-bottom">Explore tools <b>→</b></span></button>
    </div>
    <div className="dashboard-bottom">
      <section className="status-panel"><div className="panel-title"><div><span className="eyebrow">SYSTEM STATUS</span><h3>At a glance</h3></div><button className="status-badge" onClick={() => void scanSystem(true)} disabled={scanning}><i /> {scanning ? "Scanning…" : "↻ Refresh scan"}</button></div>
        {systemError ? <div className="status-placeholder"><span className="status-symbol">!</span><div><strong>System discovery could not complete</strong><p>{systemError}</p></div></div> : !system ? <div className="status-placeholder"><span className="status-symbol">⌁</span><div><strong>{scanning ? (scanSlow ? "System scan is taking longer than expected…" : "Discovering your system…") : "Waiting for system information"}</strong><p>{scanning && scanSlow ? "The system query is still running. You can continue using Bifrost; this panel will update when it finishes." : "Bifrost is performing a read-only inventory. No settings or installed applications are being changed."}</p></div></div> : <div className="system-status-content">
          <div className="status-placeholder"><span className="status-symbol">✓</span><div><strong>{system.operatingSystem} · {system.osVersion}</strong><p>{system.computerName} · {system.architecture} · {system.logicalProcessors || "—"} logical processors</p></div></div>
          <details className="system-technical-details"><summary>Technical details · hardware, storage and analysis</summary><div className="status-meta"><span>Processor</span><b>{system.cpuName || "Unavailable"}</b></div>
          <div className="status-meta"><span>Installed memory</span><b>{formatBytes(system.totalMemoryBytes)}</b></div>
          <div className="status-meta"><span>Graphics</span><b>{system.gpus.length ? system.gpus.join(", ") : "Not detected"}</b></div>
          <div className="status-meta"><span>Installed applications</span><b>{system.installedApplicationsCount === null ? "Not available on this platform" : system.installedApplicationsCount.toLocaleString()}</b></div>
          {system.storage.slice(0, 3).map((drive) => <div className="status-meta" key={drive.name}><span>Storage · {drive.name}</span><b>{formatBytes(drive.freeBytes)} free / {formatBytes(drive.totalBytes)}</b></div>)}
          {system.discoveryNotes.map((note) => <p className="system-note" key={note}>{note}</p>)}
          <div className="status-meta"><span>System analysis</span><b>{analysis ? (analysis.readiness === "review_required" ? "Review recommended" : "Baseline clear") : "Unavailable"}</b></div>
          {analysisError && <p className="system-note">Analysis error: {analysisError}</p>}
          {analysis && <div className="analysis-content">
            <div className="analysis-summary" aria-label="System analysis summary">
              <div><strong>{analysis.findings.filter((finding) => finding.severity === "critical").length}</strong><span>Critical</span></div>
              <div><strong>{analysis.findings.filter((finding) => finding.severity === "warning").length}</strong><span>Warnings</span></div>
              <div><strong>{analysis.findings.filter((finding) => finding.severity === "info").length}</strong><span>Information</span></div>
              <span className={analysis.readiness === "review_required" ? "analysis-state review" : "analysis-state clear"}>{analysis.readiness === "review_required" ? "Review recommended" : "Baseline clear"}</span>
            </div>
            <details className="analysis-details">
            <summary>View analysis details · {analysis.findings.length} finding{analysis.findings.length === 1 ? "" : "s"}</summary>
            <div className="analysis-findings">
              {analysis.findings.length === 0 && <p className="system-note">No baseline findings were reported.</p>}
              {analysis.findings.map((finding) => <article className="analysis-finding" key={finding.id}>
                <div className="analysis-finding-heading"><strong>{finding.title}</strong><span className={`analysis-severity ${finding.severity.toLowerCase()}`}>{finding.severity}</span></div>
                <p>{finding.message}</p>
                <p><b>Recommendation:</b> {finding.recommendation}</p>
                <small>Evidence: {finding.evidence} · Confidence: {finding.confidence}</small>
              </article>)}
            </div>
            {analysis.discoveryLimitations.length > 0 && <div className="analysis-limitations">
              <strong>Scope and limitations</strong>
              {analysis.discoveryLimitations.map((limitation) => <p className="system-note" key={limitation}>{limitation}</p>)}
            </div>}
          </details>
          </div>}
         </details>
         </div>}
      </section>
      <section className="quick-panel"><span className="eyebrow">QUICK ACCESS</span><h3>Keep moving.</h3><p>Jump straight into the tools that help you manage your setup.</p><button onClick={() => onNavigate("catalogue")}><span>▦</span> Browse software catalogue <b>→</b></button><button onClick={() => onNavigate("installer")}><span>⇩</span> Installation manager <b>→</b></button><button onClick={() => onNavigate("backup")}><span>◫</span> Backup & restore <b>→</b></button></section>
    </div>
    <section className="manager-panel manager-panel-standalone">
      <div className="manager-panel-heading">
        <div><span className="eyebrow">PACKAGE SOURCES</span><h3>Package managers</h3><p>Read-only detection of supported package manager executables on this device.</p></div>
        <button className="text-button" onClick={() => void detectManagers()} disabled={managerLoading}>{managerLoading ? "Checking…" : "↻ Check again"}</button>
      </div>
      {managerError ? <div className="manager-feedback error" role="status"><strong>Detection could not complete</strong><p>{managerError}</p></div> : managerLoading && !managerReport ? <div className="manager-feedback"><span className="manager-pulse" /> Checking executable availability…</div> : managerReport ? <>
        <div className="manager-overview"><span>{managerReport.managers.filter((manager) => manager.available).length} of {managerReport.managers.length} detected</span><span>{managerReport.platform} · {managerReport.architecture}</span></div>
        {managerReport.managers.length === 0 ? <div className="manager-feedback">Package-manager detection is not implemented for this platform yet.</div> : <div className="manager-list">{managerReport.managers.map((manager) => <article className={manager.available ? "manager-row is-available" : "manager-row"} key={manager.id}><span className={manager.available ? "manager-indicator available" : "manager-indicator"} /><div><strong>{manager.name}</strong><small>{manager.executable} · {manager.note}</small></div><span className="manager-status">{manager.available ? "Available" : "Not found"}</span></article>)}</div>}
        <details className="manager-limitations"><summary>Detection limitations</summary>{managerReport.limitations.map((limitation) => <p className="system-note" key={limitation}>{limitation}</p>)}</details>
      </> : <div className="manager-feedback">Package manager availability has not been checked yet.</div>}
    </section>
    <div className="dashboard-note"><span>✧</span><p><strong>A clear promise:</strong> Bifrost will always show you what it plans to change before anything is installed. You're in control.</p></div>
  </div>;
}


function Catalogue({ selected, setSelected, onNavigate }: { selected: string[]; setSelected: Dispatch<SetStateAction<string[]>>; onNavigate: (id: SectionId) => void }) {
  const [list, setList] = useState<PluginList | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [targetPlatform, setTargetPlatform] = useState("windows");
  const [targetArchitecture, setTargetArchitecture] = useState("x86_64");
  const [plan, setPlan] = useState<PackagePlan | null>(null);
  const [planning, setPlanning] = useState(false);
  const [search, setSearch] = useState("");
  const [category, setCategory] = useState("all");
  const entries = list?.catalogue ?? [];
  const disabledSources = list?.plugins.filter((plugin) => !plugin.enabled) ?? [];
  const categories = useMemo(() => [...new Set(entries.map((entry) => entry.category))].sort((a, b) => a.localeCompare(b)), [entries]);
  const categoryCounts = useMemo(() => entries.reduce<Record<string, number>>((counts, entry) => { counts[entry.category] = (counts[entry.category] ?? 0) + 1; return counts; }, {}), [entries]);
  const selectedEntries = useMemo(() => entries.filter((entry) => selected.includes(entry.id)), [entries, selected]);
  const filteredEntries = useMemo(() => {
    const query = search.trim().toLocaleLowerCase();
    return entries.filter((entry) => {
      const matchesCategory = category === "all" || entry.category === category;
      const searchable = [entry.name, entry.id, entry.publisher, entry.summary, entry.description ?? ""].join(" ").toLocaleLowerCase();
      return matchesCategory && (!query || searchable.includes(query));
    }).sort((a, b) => a.name.localeCompare(b.name));
  }, [entries, search, category]);

  const refresh = useCallback(async () => {
    setLoading(true); setError("");
    try {
      const [result, host] = await Promise.all([
        invoke<PluginList>("list_plugins"),
        invoke<{ platform: string; architecture: string }>("detect_package_managers").catch(() => null),
      ]);
      setList(result);
      if (host) {
        setTargetPlatform(host.platform);
        setTargetArchitecture(host.architecture);
      }
      setSelected((current) => current.filter((id) => result.catalogue.some((entry) => entry.id === id)));
      setPlan(null);
    } catch (reason) { setError(String(reason)); }
    finally { setLoading(false); }
  }, []);

  useEffect(() => { void refresh(); }, [refresh]);

  const toggle = (id: string) => {
    setSelected((current) => current.includes(id) ? current.filter((item) => item !== id) : [...current, id].sort());
    setPlan(null);
  };
  const selectVisible = () => {
    setSelected((current) => [...new Set([...current, ...filteredEntries.map((entry) => entry.id)])].sort());
    setPlan(null);
  };
  const clearSelection = () => { setSelected([]); setPlan(null); };

  const createPlan = async () => {
    setPlanning(true); setError("");
    try {
      const result = await invoke<PackagePlan>("resolve_package_plan", {
        selectedIds: selected,
        targetPlatform,
        targetArchitecture,
      });
      setPlan(result);
    } catch (reason) { setError(String(reason)); }
    finally { setPlanning(false); }
  };

  return <div className="section-page">
    <div className="page-intro"><div><div className="eyebrow"><span className="eyebrow-line" /> FIND THE TOOLS YOU NEED</div><h1>Browse software</h1><p>Choose the apps you want on this computer. Bifrost will prepare a review before anything can change.</p></div><button className="secondary-button" onClick={() => void refresh()} disabled={loading}>{loading ? "Loading…" : "↻ Refresh"}</button></div>
    <details className="advanced-target-settings"><summary>Advanced · choose a different target system</summary><div className="catalogue-toolbar">
      <div><span className="eyebrow">TARGET SYSTEM</span><div className="catalogue-targets">
        <label>Platform<select value={targetPlatform} onChange={(event) => { setTargetPlatform(event.target.value); setPlan(null); }}><option value="windows">Windows</option><option value="linux">Linux</option></select></label>
        <label>Architecture<select value={targetArchitecture} onChange={(event) => { setTargetArchitecture(event.target.value); setPlan(null); }}><option value="x86_64">x86_64</option><option value="aarch64">ARM64 (aarch64)</option></select></label>
      </div></div>
    </div></details>
    <div className="catalogue-review-action"><span>{selected.length === 0 ? "Choose at least one app to continue" : `${selected.length} ${selected.length === 1 ? "app" : "apps"} selected`}</span><button className="primary-button" disabled={!selected.length || planning || loading} onClick={() => void createPlan()}>{planning ? "Checking choices…" : `Review ${selected.length} ${selected.length === 1 ? "app" : "apps"} →`}</button></div>
    <div className="catalogue-browser-tools">
      <label className="catalogue-search"><span aria-hidden="true">⌕</span><input type="search" value={search} onChange={(event) => setSearch(event.target.value)} placeholder="What app are you looking for?" aria-label="Search software catalogue" /></label>
      <div className="catalogue-category-filter" role="group" aria-label="Filter apps by category"><button type="button" className={category === "all" ? "category-chip active" : "category-chip"} onClick={() => setCategory("all")}>All <span>{entries.length}</span></button>{categories.map((item) => <button type="button" key={item} className={category === item ? "category-chip active" : "category-chip"} onClick={() => setCategory(item)}>{item} <span>{categoryCounts[item]}</span></button>)}</div>
      <div className="catalogue-selection-tools"><span>{filteredEntries.length} {filteredEntries.length === 1 ? "app" : "apps"} shown</span><button type="button" onClick={selectVisible} disabled={!filteredEntries.length}>Add all shown</button><button type="button" onClick={clearSelection} disabled={!selected.length}>Clear choices</button></div>
    </div>
    {selectedEntries.length > 0 && <section className="selected-apps-strip" aria-label="Your selected apps"><div><strong>Your setup ({selectedEntries.length})</strong><span>{selectedEntries.map((entry) => entry.name).join(" · ")}</span></div><button type="button" onClick={clearSelection}>Clear</button></section>}
    {error && <div className="error-box" role="alert">{error}</div>}
    {loading ? <div className="empty-state"><span>◌</span><h3>Loading catalogue</h3><p>Reading enabled plugin catalogue metadata.</p></div> : !entries.length ? <div className="empty-state"><span>▦</span><h3>{disabledSources.length ? "A software source is turned off" : list?.errors.length ? "A software source needs attention" : "Your app collection is just getting started"}</h3><p>{disabledSources.length ? `The following source is disabled: ${disabledSources.map((plugin) => plugin.name).join(", ")}. Enable it to make its apps available.` : list?.errors.length ? "Bifrost found a problem while reading software sources. Review the diagnostics below, then refresh the catalogue." : list?.plugins.length ? "Your enabled software sources do not currently provide any app definitions." : "The bundled starter collection should provide Git. If it is missing, refresh the catalogue and review the source status in Plugins."}</p>{(disabledSources.length || list?.errors.length || !list?.plugins.length) && <button className="secondary-button" onClick={() => onNavigate("plugins")}>Review software sources →</button>}</div> : !filteredEntries.length ? <div className="empty-state"><span>⌕</span><h3>We couldn’t find that app</h3><p>Try a shorter name or switch back to All categories.</p><button className="secondary-button" onClick={() => { setSearch(""); setCategory("all"); }}>Clear filters</button></div> : <div className="catalogue-grid">{filteredEntries.map((entry) => <article className={selected.includes(entry.id) ? "catalogue-card selected" : "catalogue-card"} key={entry.id}>
      <label className="catalogue-select"><input type="checkbox" checked={selected.includes(entry.id)} onChange={() => toggle(entry.id)} /><span>Add to my setup</span></label>
      <div className="catalogue-card-category">{entry.category}</div><h3>{entry.name}</h3><p>{entry.summary}</p>
      {entry.description && <p className="catalogue-description">{entry.description}</p>}
      <div className="catalogue-meta">{entry.publisher}{entry.version ? " · v" + entry.version : ""}</div>
      <details className="software-details"><summary>Technical details</summary>
        <div className="catalogue-meta">{entry.platforms?.length ? entry.platforms.join(" / ") : "All supported platforms"} · {entry.architectures?.length ? entry.architectures.join(" / ") : "All supported architectures"}</div>
        <div className="catalogue-meta">{entry.installMethods?.length ? entry.installMethods.map((method) => method.manager + ": " + method.packageId + " — " + (method.verificationStatus === "repository-confirmed" ? "repository confirmed" : method.verificationStatus === "upstream-confirmed" ? "upstream confirmed" : method.verificationStatus === "catalogue-listed" ? "listed in package catalogue" : "not independently verified")).join(" · ") : "No installation source mapped yet"}</div>
        {!!entry.dependencies?.length && <div className="catalogue-meta">{entry.dependencies.length} declared dependencies</div>}
        {entry.metadataReviewedAt && <div className="catalogue-meta">Metadata reviewed: {entry.metadataReviewedAt}</div>}
        {entry.metadataSource && <div className="catalogue-meta">Publisher reference: <a className="catalogue-source-link" href={entry.metadataSource} target="_blank" rel="noreferrer">Open official reference ↗</a></div>}
      </details>
    </article>)}</div>}
    {plan && <section className="package-plan-panel"><div className="section-heading"><div><span className="eyebrow">DEPENDENCY RESOLUTION</span><h2>Installation plan preview</h2></div><span className="muted-label">{plan.targetPlatform} · {plan.targetArchitecture}</span></div>
      <p className="package-plan-note">Your choices have been checked. Nothing has been downloaded or changed.</p><div className="plan-next-step"><div><strong>Next step</strong><span>Review the proposed setup in My Setup.</span></div><button className="primary-button" onClick={() => onNavigate("installer")}>Continue to review →</button></div>
      <div className="package-plan-summary"><div><strong>{plan.items.length}</strong><span>Packages evaluated</span></div><div><strong>{plan.items.filter((item) => item.status === "ready").length}</strong><span>Ready</span></div><div><strong>{plan.items.filter((item) => item.status !== "ready").length}</strong><span>Blocked</span></div><div><strong>{plan.warnings.length}</strong><span>Warnings</span></div></div>
      {plan.installOrder.length > 0 && <div className="package-order"><strong>Dependency-first order</strong><p>{plan.installOrder.join("  →  ")}</p></div>}
      <div className="package-plan-items">{plan.items.map((item) => <article className="package-plan-item" key={item.id}><div><strong>{item.name}</strong><small>{item.id}{item.version ? " · v" + item.version : ""}</small>{item.installMethods.length > 0 ? <small className="package-methods">Sources: {item.installMethods.map((method) => method.manager + " · " + method.packageId).join(" / ")}</small> : <small className="package-methods unavailable">No package-manager mapping declared</small>}</div><span className={item.status === "ready" ? "state-chip enabled" : "state-chip"}>{item.status}</span>{item.reasons.map((reason) => <p className="package-reason" key={reason}>{reason}</p>)}</article>)}</div>
      {!!plan.warnings.length && <div className="package-warning"><strong>Optional dependency notes</strong>{plan.warnings.map((warning) => <p key={warning}>{warning}</p>)}</div>}
      {!!plan.errors.length && <div className="error-box">{plan.errors.map((item) => <p key={item}>{item}</p>)}</div>}
    </section>}
    {!!list?.errors.length && <div className="error-box"><strong>Catalogue diagnostics</strong>{list.errors.map((item, index) => <p key={index}>{item}</p>)}</div>}
  </div>;
}


type InstallationJob = {
  id: string;
  createdAtUnixMs: number;
  updatedAtUnixMs: number;
  targetPlatform: string;
  targetArchitecture: string;
  selectedPackageIds: string[];
  status: "draft" | "awaiting_approval" | "approved" | "running" | "succeeded" | "failed" | "cancelled" | "blocked";
  attempt: number;
  events: { timestampUnixMs: number; from: string | null; to: string; message: string }[];
};

type InstallationPreview = {
  targetPlatform: string;
  targetArchitecture: string;
  installOrder: string[];
  steps: { packageId: string; packageName: string; packageVersion: string | null; manager: string; mappingVerificationStatus: "unverified" | "catalogue-listed" | "upstream-confirmed" | "repository-confirmed"; executable: string; arguments: string[]; commandPreview: string; status: string; note: string; reasons: string[] }[];
  blockedPackages: string[];
  warnings: string[];
  limitations: string[];
  executionEnabled: boolean;
};

function Installer({ selected, setSelected }: { selected: string[]; setSelected: Dispatch<SetStateAction<string[]>> }) {
  const [catalogue, setCatalogue] = useState<PluginList | null>(null);
  const [preview, setPreview] = useState<InstallationPreview | null>(null);
  const [jobs, setJobs] = useState<InstallationJob[]>([]);
  const [savingJob, setSavingJob] = useState(false);
  const [loading, setLoading] = useState(false);
  const [building, setBuilding] = useState(false);
  const [error, setError] = useState("");
  const [platform, setPlatform] = useState("");
  const [architecture, setArchitecture] = useState("");

  const refresh = useCallback(async () => {
    setLoading(true); setError("");
    try {
      const [result, host, history] = await Promise.all([
        invoke<PluginList>("list_plugins"),
        invoke<{ platform: string; architecture: string }>("detect_package_managers").catch(() => null),
        invoke<InstallationJob[]>("list_installation_jobs").catch((reason) => {
          setError("Saved installation history could not be loaded: " + String(reason));
          return [];
        }),
      ]);
      setPlatform(host?.platform ?? "");
      setArchitecture(host?.architecture ?? "");
      if (!host) setError("Host detection is unavailable. Catalogue browsing remains available, but installation previews are disabled.");
      setCatalogue(result);
      setJobs(history);
      setSelected((current) => current.filter((id) => result.catalogue.some((entry) => entry.id === id)));
      setPreview(null);
    } catch (reason) { setError(String(reason)); }
    finally { setLoading(false); }
  }, []);
  useEffect(() => { void refresh(); }, [refresh]);

  const entries = catalogue?.catalogue ?? [];
  const supportedHost = ["windows", "linux"].includes(platform) && ["x86_64", "aarch64"].includes(architecture);
  const toggle = (id: string) => {
    setSelected((current) => current.includes(id) ? current.filter((value) => value !== id) : [...current, id].sort());
    setPreview(null);
  };
  const savePreviewToHistory = async () => {
    if (!preview) return;
    setSavingJob(true); setError("");
    try {
      const job = await invoke<InstallationJob>("create_installation_job", {
        selectedIds: selected,
        targetPlatform: platform,
        targetArchitecture: architecture,
        expectedPreview: preview,
      });
      setJobs((current) => [job, ...current.filter((item) => item.id !== job.id)].slice(0, 100));
    } catch (reason) { setError(String(reason)); }
    finally { setSavingJob(false); }
  };

  const buildPreview = async () => {
    setBuilding(true); setError(""); setPreview(null);
    try {
      const result = await invoke<InstallationPreview>("preview_installation", {
        selectedIds: selected,
        targetPlatform: platform,
        targetArchitecture: architecture,
      });
      setPreview(result);
    } catch (reason) { setError(String(reason)); }
    finally { setBuilding(false); }
  };

  return <div className="section-page">
    <div className="page-intro"><div><div className="eyebrow"><span className="eyebrow-line" /> YOUR SELECTED APPS</div><h1>Review your setup</h1><p>Check what Bifrost has prepared. You stay in control before any system changes.</p></div><button className="secondary-button" onClick={() => void refresh()} disabled={loading}>{loading ? "Refreshing…" : "↻ Refresh"}</button></div>
    <div className="package-warning"><strong>This version is review-only</strong><p>Bifrost can prepare and save a plan, but it cannot download or install apps yet. Your computer will not be changed.</p></div>
    <div className="catalogue-toolbar"><div><span className="eyebrow">DETECTED HOST TARGET</span><div className="catalogue-targets"><label>Platform<select value={platform} disabled><option value="windows">Windows</option><option value="linux">Linux</option></select></label><label>Architecture<select value={architecture} disabled><option value="x86_64">x86_64</option><option value="aarch64">ARM64 (aarch64)</option></select></label></div></div><div className="catalogue-plan-action"><span>{selected.length} apps chosen</span><button className="primary-button" disabled={!selected.length || !supportedHost || loading || building} onClick={() => void buildPreview()}>{building ? "Preparing review…" : "Prepare my review →"}</button></div></div>
    {error && <div className="error-box" role="alert">{error}</div>}
    {loading ? <div className="empty-state"><span>◌</span><h3>Loading software sources</h3><p>Reading enabled plugin catalogue metadata.</p></div> : !entries.length ? <div className="empty-state"><span>⇩</span><h3>No apps are available yet</h3><p>Go to Browse Software to see the apps currently included with Bifrost.</p></div> : <div className="catalogue-grid">{entries.slice().sort((a,b) => a.name.localeCompare(b.name)).map((entry) => <article className={selected.includes(entry.id) ? "catalogue-card selected" : "catalogue-card"} key={entry.id}><label className="catalogue-select"><input type="checkbox" checked={selected.includes(entry.id)} onChange={() => toggle(entry.id)} /><span>Include in my setup</span></label><div className="catalogue-card-category">{entry.category}</div><h3>{entry.name}</h3><p>{entry.summary}</p><div className="catalogue-meta">{entry.publisher} · {entry.id}</div><div className="catalogue-meta">{entry.installMethods?.length ? entry.installMethods.map((method) => method.manager + ": " + method.packageId + " — " + (method.verificationStatus === "repository-confirmed" ? "repository confirmed" : method.verificationStatus === "upstream-confirmed" ? "upstream confirmed" : method.verificationStatus === "catalogue-listed" ? "listed in package catalogue" : "not independently verified")).join(" · ") : "No installation mapping declared"}</div></article>)}</div>}
    {preview && <section className="package-plan-panel"><div className="section-heading"><div><span className="eyebrow">NON-EXECUTING COMMAND PREVIEW</span><h2>Installation preview</h2></div><span className="muted-label">{preview.targetPlatform} · {preview.targetArchitecture}</span></div><p className="package-plan-note">Preview only. Bifrost has not started a process, downloaded software, or modified your system.</p><div className="package-plan-summary"><div><strong>{preview.steps.length}</strong><span>Steps generated</span></div><div><strong>{preview.steps.filter((step) => step.status === "preview_ready").length}</strong><span>Preview ready</span></div><div><strong>{preview.blockedPackages.length}</strong><span>Blocked</span></div><div><strong>{preview.executionEnabled ? "Yes" : "No"}</strong><span>Execution enabled</span></div></div>{preview.installOrder.length > 0 && <div className="package-order"><strong>Dependency-first order</strong><p>{preview.installOrder.join(" → ")}</p></div>}{!!preview.warnings.length && <div className="package-warning"><strong>Resolver warnings</strong>{preview.warnings.map((item, index) => <p key={index}>{item}</p>)}</div>}<div className="package-plan-items">{preview.steps.map((step) => <article className="package-plan-item" key={step.packageId}><div><strong>{step.packageName}</strong><small>{step.packageId}{step.packageVersion ? " · v" + step.packageVersion : ""} · {step.manager || "No manager"}</small>{step.commandPreview && <code className="installer-command">{step.commandPreview}</code>}<small>{step.note}</small>{step.manager && <span className={"mapping-verification " + step.mappingVerificationStatus}>{step.mappingVerificationStatus === "repository-confirmed" ? "Repository mapping confirmed" : step.mappingVerificationStatus === "upstream-confirmed" ? "Upstream mapping confirmed" : step.mappingVerificationStatus === "catalogue-listed" ? "Listed in package catalogue" : "Mapping not independently verified"}</span>}{!!step.reasons.length && <ul className="package-step-reasons">{step.reasons.map((reason, index) => <li key={index}>{reason}</li>)}</ul>}</div><span className={step.status === "preview_ready" ? "state-chip enabled" : "state-chip"}>{step.status.replace(/_/g, " ")}</span></article>)}</div>{!!preview.limitations.length && <div className="package-warning"><strong>Current safety and capability limits</strong>{preview.limitations.map((item) => <p key={item}>{item}</p>)}</div>}<div className="installer-save-row"><p>This saves a local plan snapshot only. It does not approve or execute installation.</p><button className="secondary-button" disabled={savingJob || preview.executionEnabled} onClick={() => void savePreviewToHistory()}>{savingJob ? "Saving plan…" : "Save plan to history"}</button></div></section>}{<section className="installation-history"><div className="section-heading"><div><span className="eyebrow">LOCAL ACTIVITY</span><h2>Installation history</h2></div><span className="muted-label">{jobs.length} saved plans</span></div>{jobs.length ? jobs.map((job) => <article className="installation-job-row" key={job.id}><div><strong>{job.selectedPackageIds.join(" · ")}</strong><small>{job.targetPlatform} · {job.targetArchitecture} · {new Date(Number(job.createdAtUnixMs)).toLocaleString()}</small><small>Retries {job.attempt} · {job.events.length} recorded events</small><div className="installation-job-events">{job.events.slice(-4).map((event, index) => <small key={index}>{event.to.replace(/_/g, " ")} · {event.message}</small>)}</div></div><span className={"state-chip " + (job.status === "draft" ? "enabled" : "")}>{job.status.replace(/_/g, " ")}</span></article>) : <div className="empty-state"><h3>No saved plans yet</h3><p>Prepare a preview and save it to create a local activity record.</p></div>}</section>}
  </div>;
}

type WorkspaceBackupSummary = { id: string; createdAtUnixMs: number; selectedPackageCount: number };

function Backup({ selected, setSelected }: { selected: string[]; setSelected: Dispatch<SetStateAction<string[]>> }) {
  const [backups, setBackups] = useState<WorkspaceBackupSummary[]>([]);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [restoring, setRestoring] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");

  const refresh = useCallback(async () => {
    setLoading(true); setError("");
    try { setBackups(await invoke<WorkspaceBackupSummary[]>("list_workspace_backups")); }
    catch (reason) { setError("Saved backups could not be read: " + String(reason)); }
    finally { setLoading(false); }
  }, []);
  useEffect(() => { void refresh(); }, [refresh]);

  const create = async () => {
    setSaving(true); setError(""); setNotice("");
    try {
      const backup = await invoke<WorkspaceBackupSummary>("create_workspace_backup", { selectedIds: selected });
      setNotice("Backup created successfully. Your current software selection is safely stored inside Bifrost.");
      setBackups((current) => [backup, ...current.filter((item) => item.id !== backup.id)].sort((a, b) => b.createdAtUnixMs - a.createdAtUnixMs).slice(0, 20));
    } catch (reason) { setError("Backup could not be created: " + String(reason)); }
    finally { setSaving(false); }
  };

  const restore = async (backup: WorkspaceBackupSummary) => {
    const confirmed = window.confirm("Restore this saved setup? Your current Bifrost software selection will be replaced. Installed applications and system settings will not be changed.");
    if (!confirmed) return;
    setRestoring(backup.id); setError(""); setNotice("");
    try {
      const currentCatalogue = await invoke<PluginList>("list_plugins");
      const ids = await invoke<string[]>("restore_workspace_backup", { id: backup.id });
      const availableIds = ids.filter((id) => currentCatalogue.catalogue.some((entry) => entry.id === id));
      setSelected(availableIds);
      const skipped = ids.length - availableIds.length;
      setNotice(skipped
        ? `Backup restored with ${skipped} unavailable catalogue selection(s) skipped. Review the result in My Setup.`
        : "Saved software selection restored. Review it in My Setup before taking any further action.");
    } catch (reason) { setError("Backup could not be restored: " + String(reason)); }
    finally { setRestoring(""); }
  };

  return <div className="section-page">
    <div className="page-intro"><div><div className="eyebrow"><span className="eyebrow-line" /> YOUR WORKSPACE</div><h1>Backup & Restore</h1><p>Keep a recoverable copy of the software choices you have made in Bifrost.</p></div><button className="secondary-button" onClick={() => void refresh()} disabled={loading}>↻ Refresh</button></div>
    <div className="package-warning"><strong>Safe, selection-only backups</strong><p>Backups preserve your selected software catalogue IDs. They do not copy installed applications, personal files, Windows/Linux settings, credentials, or plugin files, and restoring one never changes your computer.</p></div>
    <section className="backup-create-panel">
      <div><span className="eyebrow">CURRENT SETUP</span><h2>{selected.length} {selected.length === 1 ? "app" : "apps"} selected</h2><p>Create a local snapshot of your current selection. Bifrost keeps the latest 20 valid backups.</p></div>
      <button className="primary-button" disabled={saving} onClick={() => void create()}>{saving ? "Creating backup…" : "Create backup →"}</button>
    </section>
    {error && <div className="error-box" role="alert">{error}</div>}
    {notice && <div className="notice" role="status">{notice}</div>}
    <section className="backup-list-panel">
      <div className="section-heading"><div><span className="eyebrow">LOCAL BACKUP HISTORY</span><h2>Saved setups</h2></div><span className="muted-label">{backups.length} / 20</span></div>
      {loading ? <div className="empty-state"><span>◌</span><h3>Reading saved backups</h3><p>Checking Bifrost's private application data folder.</p></div> : backups.length ? <div className="backup-list">{backups.map((backup) => <article className="backup-row" key={backup.id}><div className="backup-row-icon">◫</div><div className="backup-row-copy"><strong>{new Date(backup.createdAtUnixMs).toLocaleString()}</strong><small>{backup.selectedPackageCount} selected software {backup.selectedPackageCount === 1 ? "entry" : "entries"}</small><small className="backup-id">{backup.id}</small></div><button className="secondary-button" disabled={!!restoring} onClick={() => void restore(backup)}>{restoring === backup.id ? "Restoring…" : "Restore selection"}</button></article>)}</div> : <div className="empty-state"><span>◫</span><h3>No backups yet</h3><p>Create your first backup to preserve your current Bifrost software selection.</p></div>}
    </section>
  </div>;
}

function InstalledSoftware({ onNavigate }: { onNavigate: (id: SectionId) => void }) {
  const [inventory, setInventory] = useState<InstalledSoftwareInventory | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [search, setSearch] = useState("");
  const [inventoryFilter, setInventoryFilter] = useState<"all" | "matched" | "unmatched">("all");
  const [catalogue, setCatalogue] = useState<CatalogueEntry[]>([]);
  const [catalogueError, setCatalogueError] = useState("");
  const refresh = useCallback(async () => {
    setLoading(true); setError(""); setCatalogueError("");
    const [softwareResult, catalogueResult] = await Promise.allSettled([
      invoke<InstalledSoftwareInventory>("list_installed_software"),
      invoke<PluginList>("list_plugins"),
    ]);
    if (softwareResult.status === "fulfilled") setInventory(softwareResult.value);
    else { setError(String(softwareResult.reason)); setInventory(null); }
    if (catalogueResult.status === "fulfilled") setCatalogue(catalogueResult.value.catalogue);
    else { setCatalogue([]); setInventoryFilter("all"); setCatalogueError(String(catalogueResult.reason)); }
    setLoading(false);
  }, []);
  useEffect(() => { void refresh(); }, [refresh]);
  const matchByInventoryIdentity = useCallback((item: InstalledSoftwareItem): CatalogueIdentityMatch[] => {
    // Only map a package database whose manager identity is unambiguous.
    // Windows registry GUIDs are not WinGet IDs; RPM alone cannot distinguish
    // DNF from Zypper, so neither is used for automatic catalogue association.
    const manager = item.source === "dpkg database" ? "apt"
      : item.source === "Pacman local database" ? "pacman" : null;
    if (!manager || !item.packageId) return [];
    return catalogue.flatMap((entry) => (entry.installMethods ?? [])
      .filter((method) => method.manager === manager && method.packageId === item.packageId)
      .map((method) => ({ id: entry.id, name: entry.name, manager, packageId: method.packageId, catalogueVersion: entry.version, metadataSource: entry.metadataSource, metadataReviewedAt: entry.metadataReviewedAt, verificationStatus: method.verificationStatus ?? "unverified" })));
  }, [catalogue]);
  const matchCounts = useMemo(() => {
    let matched = 0;
    for (const item of inventory?.items ?? []) if (matchByInventoryIdentity(item).length) matched += 1;
    return { matched, unmatched: Math.max(0, (inventory?.items.length ?? 0) - matched) };
  }, [inventory, matchByInventoryIdentity]);
  const items = useMemo(() => {
    const query = search.trim().toLocaleLowerCase();
    return (inventory?.items ?? []).filter((item) => {
      const hasMatch = matchByInventoryIdentity(item).length > 0;
      if (inventoryFilter === "matched" && !hasMatch) return false;
      if (inventoryFilter === "unmatched" && hasMatch) return false;
      return !query || [item.name, item.version ?? "", item.publisher ?? "", item.packageId ?? "", item.source, ...matchByInventoryIdentity(item).map((match) => match.name)].join(" ").toLocaleLowerCase().includes(query);
    }).sort((a, b) => a.name.localeCompare(b.name));
  }, [inventory, search, inventoryFilter, matchByInventoryIdentity]);
  return <div className="section-page">
    <div className="page-intro"><div><div className="eyebrow"><span className="eyebrow-line" /> YOUR COMPUTER</div><h1>Installed Apps</h1><p>See the software registered on this computer. This is a read-only inventory; it does not uninstall, update, or change anything.</p></div><button className="secondary-button" onClick={() => void refresh()} disabled={loading}>{loading ? "Scanning…" : "↻ Refresh list"}</button></div>
    {error && <div className="error-box" role="alert"><strong>Could not read installed apps</strong><p>{error}</p><button className="secondary-button" onClick={() => void refresh()}>Try again</button></div>}
    {loading && !inventory && <div className="empty-state"><span>◌</span><h3>Reading installed apps</h3><p>Bifrost is checking local software records. Your system is not being modified.</p></div>}
    {inventory && <>
      <div className="plugin-summary-strip installed-summary"><div><strong>{inventory.items.length.toLocaleString()}</strong><span>Inventory entries</span></div><div><strong>{inventory.complete ? "Within source limit" : "May be incomplete"}</strong><span>Coverage status</span></div><div><strong>{inventory.source}</strong><span>Data source</span></div><div className="plugin-strip-caption">Read-only local records</div></div>
      {catalogueError && <div className="package-warning"><strong>Catalogue comparison unavailable</strong><p>The inventory is still shown, but Bifrost could not load catalogue identities for comparison: {catalogueError}</p></div>}
      {!inventory.complete && <div className="package-warning"><strong>Inventory may be incomplete</strong><p>The source reached its reporting limit. Some entries may not be shown.</p></div>}
      <label className="catalogue-search installed-search"><span aria-hidden="true">⌕</span><input type="search" value={search} onChange={(event) => setSearch(event.target.value)} placeholder="Search by name, publisher, version, or catalogue match" aria-label="Search installed apps" /></label>
      <div className="catalogue-selection-tools installed-results"><span>{items.length.toLocaleString()} {items.length === 1 ? "app" : "apps"} shown</span>{search && <button type="button" onClick={() => setSearch("")}>Clear search</button>}</div><div className="installed-filter-row" role="group" aria-label="Filter installed software"><button type="button" className={inventoryFilter === "all" ? "installed-filter active" : "installed-filter"} onClick={() => setInventoryFilter("all")}>All ({inventory?.items.length ?? 0})</button><button type="button" className={inventoryFilter === "matched" ? "installed-filter active" : "installed-filter"} disabled={!!catalogueError} onClick={() => setInventoryFilter("matched")}>Catalogue matches ({catalogueError ? "unavailable" : matchCounts.matched})</button><button type="button" className={inventoryFilter === "unmatched" ? "installed-filter active" : "installed-filter"} disabled={!!catalogueError} onClick={() => setInventoryFilter("unmatched")}>Other installed apps ({catalogueError ? "unavailable" : matchCounts.unmatched})</button></div>
      {items.length ? <div className="installed-software-list">{items.map((item, index) => <article className="installed-software-row" key={item.source + ":" + item.name + ":" + (item.version ?? "") + ":" + index}><div className="installed-software-icon" aria-hidden="true">▣</div><div className="installed-software-main"><strong>{item.name}</strong><span>{[item.publisher, item.version ? "Version " + item.version : null].filter(Boolean).join(" · ") || "Version and publisher not provided"}</span>{item.packageId && <small>Source identifier: {item.packageId}</small>}</div>{(() => { const matches = matchByInventoryIdentity(item); return matches.length ? <div className="installed-catalogue-matches"><span className="state-chip enabled">Exact package match</span>{matches.map((match) => { const installedVersion = item.version?.trim(); const referenceVersion = match.catalogueVersion?.trim(); const comparison = installedVersion && referenceVersion ? (installedVersion === referenceVersion ? "same" : "different") : "unknown"; return <div className="installed-version-reference" key={match.id + ":" + match.manager}><strong>{match.name} · {match.manager}</strong><small>Installed version: {installedVersion || "Not reported"} · Catalogue reference: {referenceVersion || "Not provided"}</small><span className={"version-comparison " + comparison}>{comparison === "same" ? "Text matches catalogue reference" : comparison === "different" ? "Text differs from catalogue reference" : "Version comparison unavailable"}</span>{<><small>Catalogue metadata reviewed: {match.metadataReviewedAt || "Date not provided"}</small><span className={"metadata-review-age " + metadataReviewAge(match.metadataReviewedAt).tone}>{metadataReviewAge(match.metadataReviewedAt).label}</span><small>Package mapping evidence</small><span className={"mapping-evidence-chip " + match.verificationStatus}>{match.verificationStatus === "repository-confirmed" ? "Repository confirmed" : match.verificationStatus === "upstream-confirmed" ? "Upstream confirmed" : match.verificationStatus === "catalogue-listed" ? "Listed in package catalogue" : "Not independently verified"}</span></>}{match.metadataSource && <a className="catalogue-source-link" href={match.metadataSource} target="_blank" rel="noreferrer">Open metadata reference ↗</a>}<small className="version-awareness-note">This is an exact text comparison only, not a semantic version or update check. The review-age label measures when this catalogue metadata was last reviewed; it does not prove package currency or safety. Bifrost has not checked the latest upstream or repository version, so no update status can be determined.</small></div>; })}</div> : <span className="state-chip">In inventory</span>; })()}</article>)}</div> : <div className="empty-state"><span>⌕</span><h3>{inventory.items.length ? "No matching apps" : "No apps were reported"}</h3><p>{inventory.items.length ? "Try another search term or clear your search." : "The selected local inventory source returned no software entries. This does not prove that no applications are installed."}</p>{search && <button className="secondary-button" onClick={() => setSearch("")}>Clear search</button>}</div>}
      <details className="software-details inventory-limitations"><summary>About this list and its limitations</summary><div className="catalogue-meta">Source: {inventory.source}. Records do not prove an application is launchable, current, authentic, or safe.</div>{inventory.notes.map((note, index) => <div className="catalogue-meta" key={index}>{note}</div>)}<div className="catalogue-meta">Portable apps and software without a registered package or uninstall record may not appear. Catalogue associations are shown only for exact package-ID matches from the dpkg/APT or Pacman database. Windows registry identifiers are not WinGet IDs; RPM inventory cannot reliably distinguish DNF from Zypper. Similar display names are never treated as proof.</div></details>
      <div className="catalogue-review-action"><span>Looking for software to add?</span><button className="primary-button" onClick={() => onNavigate("catalogue")}>Browse available apps →</button></div>
    </>}
  </div>;
}
function SectionPage({ section, selected, setSelected, onNavigate, onAction }: {
  section: Exclude<SectionId, "dashboard" | "plugins" | "installed">;
  selected: string[];
  setSelected: Dispatch<SetStateAction<string[]>>;
  onNavigate: (id: SectionId) => void;
  onAction: (message: string) => void;
}) {
  const data = sectionCopy[section];
  const categoryBySection: Partial<Record<SectionId, string>> = {
    essential: "Everyday",
    developer: "Developer",
    gaming: "Gaming",
    advanced: "Advanced",
  };
  const category = categoryBySection[section];
  const [list, setList] = useState<PluginList | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");

  useEffect(() => {
    if (!category) return;
    let active = true;
    setLoading(true);
    setError("");
    invoke<PluginList>("list_plugins")
      .then((result) => { if (active) setList(result); })
      .catch((reason) => { if (active) setError(String(reason)); })
      .finally(() => { if (active) setLoading(false); });
    return () => { active = false; };
  }, [category]);

  const entries = useMemo(
    () => (list?.catalogue ?? []).filter((entry) => entry.category === category).sort((a, b) => a.name.localeCompare(b.name)),
    [list, category],
  );
  const toggle = (id: string) => setSelected((current) =>
    current.includes(id) ? current.filter((value) => value !== id) : [...current, id].sort()
  );
  const profileDefinitions = section === "developer" ? [
    { id: "developer-core", title: "Core developer toolkit", description: "A practical foundation for source control, editing and common scripting workflows.", packageIds: ["developer.git.git", "developer.editor.vscode", "developer.runtime.python", "developer.runtime.nodejs"] },
    { id: "github-workflow", title: "GitHub workflow", description: "Work with local repositories, GitHub projects and pull requests.", packageIds: ["developer.git.git", "developer.editor.vscode", "developer.github.cli"] },
  ] : section === "gaming" ? [
    { id: "pc-gaming", title: "PC gaming essentials", description: "Start with a PC game library and community communication.", packageIds: ["gaming.platform.steam", "gaming.chat.discord"] },
    { id: "gaming-creator", title: "Gaming creator toolkit", description: "Add game capture and streaming tools alongside your game library.", packageIds: ["gaming.platform.steam", "gaming.capture.obs", "gaming.chat.discord"] },
  ] : [];
  const availableCatalogueIds = new Set((list?.catalogue ?? []).map((entry) => entry.id));
  const addProfile = (ids: string[]) => setSelected((current) => [...new Set([...current, ...ids.filter((id) => availableCatalogueIds.has(id))])].sort());
  const toggleProfile = (ids: string[]) => addProfile(ids);

  return <div className="section-page">
    <div className="page-intro"><div><div className="eyebrow"><span className="eyebrow-line" /> BIFROST WORKSPACE</div><h1>{data.title}</h1><p>{data.description}</p></div><span className="planned-pill"><i /> {category ? "Connected to software catalogue" : data.status}</span></div>
    {category ? <>
      <div className="section-banner"><div><span className="hero-kicker">CURATED SOFTWARE</span><h2>Tools for your<br /><em>next possibility.</em></h2><p>These are real catalogue entries available from the enabled software sources. Add what you need; you can review every choice before any system changes.</p><button className="primary-button" onClick={() => onNavigate("catalogue")}>Browse all software →</button></div><div className="banner-symbol">{nav.find((item) => item.id === section)?.icon ?? "✦"}</div></div>
      {profileDefinitions.length > 0 && <section className="environment-profiles"><div className="section-heading"><div><span className="eyebrow">QUICK START</span><h2>Start with a ready-made setup</h2></div><span className="muted-label">Optional software selections</span></div><p className="environment-profile-intro">Choose a starting point. Bifrost only adds matching software from the enabled catalogue to your selection; nothing is installed until a future installation workflow is available and approved.</p><div className="environment-profile-grid">{profileDefinitions.map((profile) => { const profileEntries = profile.packageIds.filter((id) => availableCatalogueIds.has(id)); const alreadySelected = profileEntries.filter((id) => selected.includes(id)).length; return <article className="environment-profile-card" key={profile.id}><span className="eyebrow">{section === "developer" ? "DEVELOPER PROFILE" : "GAMING PROFILE"}</span><h3>{profile.title}</h3><p>{profile.description}</p><small>{profileEntries.length} of {profile.packageIds.length} catalogue entries available · {alreadySelected} already selected</small><button className="secondary-button" disabled={!profileEntries.length || profileEntries.every((id) => selected.includes(id))} onClick={() => toggleProfile(profileEntries)}>{!profileEntries.length ? "Not available in catalogue" : profileEntries.every((id) => selected.includes(id)) ? "Already in my setup" : "Add profile to my setup →"}</button></article>; })}</div></section>}
      <div className="section-heading"><div><span className="eyebrow">AVAILABLE APPS</span><h2>{data.title}</h2></div><span className="muted-label">{entries.length} available</span></div>
      {error && <div className="error-box" role="alert">Could not load the software catalogue: {error}</div>}
      {loading && !list ? <div className="empty-state"><span>◌</span><h3>Loading available apps</h3><p>Reading your enabled software sources.</p></div> : entries.length ? <div className="catalogue-grid">{entries.map((entry) => <article className={selected.includes(entry.id) ? "catalogue-card selected" : "catalogue-card"} key={entry.id}>
        <label className="catalogue-select"><input type="checkbox" checked={selected.includes(entry.id)} onChange={() => toggle(entry.id)} /><span>{selected.includes(entry.id) ? "Added to my setup" : "Add to my setup"}</span></label>
        <div className="catalogue-card-category">{entry.category}</div><h3>{entry.name}</h3><p>{entry.summary}</p>{entry.description && <p className="catalogue-description">{entry.description}</p>}
        <div className="catalogue-meta">{entry.publisher}</div>
        <details className="software-details"><summary>Compatibility and sources</summary><div className="catalogue-meta">{entry.platforms?.join(" / ") || "All supported platforms"} · {entry.architectures?.join(" / ") || "All supported architectures"}</div><div className="catalogue-meta">{entry.installMethods?.map((method) => method.manager + ": " + method.packageId + " (" + (method.verificationStatus === "repository-confirmed" ? "repository confirmed" : method.verificationStatus === "upstream-confirmed" ? "upstream confirmed" : method.verificationStatus === "catalogue-listed" ? "listed in package catalogue" : "not independently verified") + ")").join(" · ") || "No package source mapped"}</div></details>
      </article>)}</div> : <div className="empty-state"><span>▦</span><h3>No apps in this collection yet</h3><p>This collection only shows software definitions that have been reviewed and added to an enabled source. We won't fill it with placeholder apps.</p><button className="secondary-button" onClick={() => onNavigate("catalogue")}>Browse all available software →</button></div>}
      {selected.length > 0 && <div className="catalogue-review-action"><span>{selected.length} {selected.length === 1 ? "app" : "apps"} selected across your collections</span><button className="primary-button" onClick={() => onNavigate("installer")}>Review my setup →</button></div>}
    </> : <>
      <div className="section-banner"><div><span className="hero-kicker">BUILT AROUND YOUR WORKFLOW</span><h2>Everything in its<br /><em>right place.</em></h2><p>This section is part of the Bifrost experience. Its backup and preference integrations are still being designed.</p></div><div className="banner-symbol">{nav.find((item) => item.id === section)?.icon ?? "✦"}</div></div>
      <div className="section-heading"><div><span className="eyebrow">EXPLORE</span><h2>What you'll find here</h2></div><span className="muted-label">Planned experience</span></div>
      <div className="content-grid">{data.groups.map((group, index) => <article className="content-card" key={group.title}><div className="content-card-top"><span className="content-number">0{index + 1}</span><span className="content-decoration">{["✧", "⌘", "◈"][index % 3]}</span></div><h3>{group.title}</h3><p>{group.description}</p><ul>{group.items.map((item) => <li key={item}><span>✦</span>{item}</li>)}</ul><span className="coming-label">PLANNED CAPABILITY</span></article>)}</div>
      <div className="implementation-callout"><span className="callout-icon">◷</span><div><strong>This area is a UI preview, not an active feature.</strong><p>Backup and settings integrations are not connected yet. No software is being scanned, downloaded or installed from this screen.</p></div><button onClick={() => onAction("This capability is still being developed.")}>Got it</button></div>
    </>}
  </div>;
}

function Settings({ preferences, ready, status, onChange }: {
  preferences: UserPreferences;
  ready: boolean;
  status: "loading" | "saved" | "saving" | "error" | "unavailable";
  onChange: (value: UserPreferences) => void;
}) {
  const update = (patch: Partial<Pick<UserPreferences, "theme" | "reduceMotion">>) => onChange({ ...preferences, ...patch });
  return <div className="section-page settings-page">
    <div className="page-intro"><div><div className="eyebrow"><span className="eyebrow-line" /> PERSONALIZE YOUR WORKSPACE</div><h1>Settings</h1><p>Adjust how Bifrost looks and moves. Your preferences are stored locally on this computer.</p></div><span className="planned-pill"><i /> {status === "saving" ? "Saving…" : status === "saved" ? "Saved locally" : status === "error" ? "Save failed" : status === "loading" ? "Loading…" : "Settings unavailable"}</span></div>
    {status === "loading" && <div className="manager-feedback" role="status">Loading your saved preferences…</div>}{status === "unavailable" && <div className="package-warning" role="status"><strong>Preferences are read-only right now</strong><p>Bifrost could not load the existing preferences file. Changes are disabled so a damaged or unreadable file is never silently overwritten.</p></div>}{status === "error" && <div className="package-warning" role="status"><strong>Could not save the latest change</strong><p>The displayed preference may not survive an application restart. Try changing it again; Bifrost will report whether the next save succeeds.</p></div>}
    <section className="settings-group">
      <div className="settings-group-heading"><span className="eyebrow">APPEARANCE</span><h2>Choose your workspace theme</h2><p>Switch between the original dark workspace and a brighter light theme.</p></div>
      <div className="settings-choice-grid">
        <button type="button" className={preferences.theme === "dark" ? "settings-choice selected" : "settings-choice"} onClick={() => update({ theme: "dark" })} disabled={!ready} aria-pressed={preferences.theme === "dark"}>
          <span className="theme-preview theme-preview-dark"><i /><i /><i /><b /></span><strong>Dark</strong><small>Focused, low-glare workspace</small>
        </button>
        <button type="button" className={preferences.theme === "light" ? "settings-choice selected" : "settings-choice"} onClick={() => update({ theme: "light" })} disabled={!ready} aria-pressed={preferences.theme === "light"}>
          <span className="theme-preview theme-preview-light"><i /><i /><i /><b /></span><strong>Light</strong><small>Bright, high-contrast workspace</small>
        </button>
      </div>
    </section>
    <section className="settings-group">
      <div className="settings-group-heading"><span className="eyebrow">MOTION</span><h2>Animation and movement</h2><p>Reduce interface movement for a calmer experience. This affects decorative transitions and animations, not system operations.</p></div>
      <label className="settings-toggle-row"><span><strong>Reduce motion</strong><small>Minimize animations and transition effects throughout the app.</small></span><input type="checkbox" checked={preferences.reduceMotion} onChange={(event) => update({ reduceMotion: event.target.checked })} disabled={!ready} /><span className="settings-toggle" aria-hidden="true" /></label>
    </section>
    <section className="settings-group settings-info">
      <div className="settings-group-heading"><span className="eyebrow">LANGUAGE</span><h2>Application language</h2><p><strong>English</strong> is the currently supported interface language. Arabic and right-to-left layout are planned, but are not presented as available until the full interface is translated and reviewed.</p></div>
    </section>
    <div className="settings-footnote">These settings affect the Bifrost interface only. They do not change Windows, Linux, installed applications, or system accessibility preferences.</div>
  </div>;
}

function Plugins({ list, error, loading, onRefresh, onToggle }: { list: PluginList | null; error: string; loading: boolean; onRefresh: () => void; onToggle: (plugin: PluginSummary) => void }) {
  return <div className="section-page"><div className="page-intro"><div><div className="eyebrow"><span className="eyebrow-line" /> MANAGEMENT</div><h1>Plugins</h1><p>Manage local catalogue extensions and inspect their dependency status.</p></div><button className="secondary-button" onClick={onRefresh} disabled={loading}>{loading ? "Refreshing…" : "↻ Refresh"}</button></div>
    <div className="plugin-summary-strip"><div><strong>{list?.plugins.length ?? "—"}</strong><span>Discovered plugins</span></div><div><strong>{list?.catalogue.length ?? "—"}</strong><span>Catalogue entries</span></div><div><strong>{list?.loadOrder.length ?? "—"}</strong><span>Loadable plugins</span></div><div className="plugin-strip-caption">Live data from the local Rust plugin service</div></div>
    {error && <div className="error-box" role="alert">Could not load plugins: {error}</div>}
    {!error && list?.plugins.length === 0 && <div className="empty-state"><span>⌬</span><h3>No plugins found</h3><p>Add a compatible declarative plugin to your local plugins directory, then refresh.</p></div>}
    <div className="plugin-grid">{list?.plugins.map((plugin, index) => <article className="plugin-card" key={plugin.id + index}><div className="plugin-card-head"><span className="plugin-glyph">⌬</span><span className={plugin.enabled ? "state-chip enabled" : "state-chip"}>{plugin.enabled ? "Enabled" : "Disabled"}</span></div><h3>{plugin.name}</h3><p>{plugin.description}</p><div className="plugin-meta">{plugin.id} · v{plugin.version}</div><div className="plugin-dependency">Dependencies <b>{plugin.dependencyStatus}</b></div>{plugin.dependencies.map((dep) => <div className="dependency-row" key={dep.id}>{dep.id} <span>{dep.requirement} · {dep.status}</span></div>)}<button className="secondary-button full-button" disabled={loading} onClick={() => onToggle(plugin)}>{plugin.enabled ? "Disable plugin" : "Enable plugin"}</button></article>)}</div>
    {!!list?.errors.length && <div className="error-box"><strong>Plugin diagnostics</strong>{list.errors.map((item, index) => <p key={index}>{item}</p>)}</div>}
    {!!list?.loadOrder.length && <div className="load-order-panel"><span className="eyebrow">RESOLVED LOAD ORDER</span><p>{list.loadOrder.join("  →  ")}</p></div>}
    {!!list?.catalogue.length && <><div className="section-heading"><div><span className="eyebrow">EXTENSIONS</span><h2>Contributed catalogue</h2></div></div><div className="content-grid">{list.catalogue.map((entry) => <article className="content-card" key={entry.id}><span className="coming-label">{entry.category}</span><h3>{entry.name}</h3><p>{entry.summary}</p><small>{entry.publisher} · {entry.id}</small></article>)}</div></>}
  </div>;
}

export default App;

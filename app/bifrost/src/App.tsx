import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type PluginSummary = {
  id: string;
  name: string;
  version: string;
  description: string;
  status: "compatible" | "incompatible";
  catalogueFileCount: number;
  enabled: boolean;
  dependencyStatus: "pending" | "satisfied" | "blocked" | "cycle" | "duplicate";
  dependencies: { id: string; requirement: string; status: string }[];
};

type CatalogueEntry = {
  id: string;
  name: string;
  publisher: string;
  summary: string;
  category: string;
  pluginId: string;
};

type PluginList = {
  plugins: PluginSummary[];
  catalogue: CatalogueEntry[];
  loadOrder: string[];
  errors: string[];
};

function App() {
  const [list, setList] = useState<PluginList | null>(null);
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);

  const refresh = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      setList(await invoke<PluginList>("list_plugins"));
    } catch (reason) {
      setError(String(reason));
    } finally {
      setLoading(false);
    }
  }, []);

  const toggle = async (plugin: PluginSummary) => {
    setLoading(true);
    try {
      await invoke("set_plugin_enabled", { id: plugin.id, enabled: !plugin.enabled });
      await refresh();
    } catch (reason) {
      setError(String(reason));
      setLoading(false);
    }
  };

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return (
    <main className="workspace">
      <header className="page-header">
        <div>
          <p className="eyebrow">Bifrost Yggdrasil</p>
          <h1>Plugins</h1>
          <p>View local catalogue plugin manifests.</p>
        </div>
        <button onClick={() => void refresh()} disabled={loading}>
          {loading ? "Refreshing…" : "Refresh"}
        </button>
      </header>
      <section aria-label="Plugin list" aria-live="polite">
        {error && <p role="alert">Could not list plugins: {error}</p>}
        {!error && list?.plugins.length === 0 && (
          <p className="empty">No plugin manifests found.</p>
        )}
        {list?.plugins.map((plugin, index) => (
          <article className="plugin" key={`${plugin.id}-${index}`}>
            <div className="plugin-heading">
              <h2>{plugin.name}</h2>
              <span>{plugin.status} · dependencies: {plugin.dependencyStatus}</span>
            </div>
            <p>{plugin.description}</p>
            <small>{plugin.id} · {plugin.version} · {plugin.catalogueFileCount} catalogue files</small>
            {plugin.dependencies.length > 0 && (
              <div className="dependencies">
                <strong>Dependencies</strong>
                <ul>
                  {plugin.dependencies.map((dependency) => (
                    <li key={dependency.id}>
                      {dependency.id} {dependency.requirement} — {dependency.status}
                    </li>
                  ))}
                </ul>
              </div>
            )}
            <button onClick={() => void toggle(plugin)} disabled={loading}>
              {plugin.enabled ? "Disable" : "Enable"}
            </button>
          </article>
        ))}
        {!!list?.errors.length && (
          <div role="alert">
            <h2>Plugin and catalogue errors</h2>
            <ul>{list.errors.map((message, index) => <li key={index}>{message}</li>)}</ul>
          </div>
        )}
      </section>
      <section className="catalogue" aria-label="Plugin catalogue" aria-live="polite">
        <h2>Plugin catalogue</h2>
        {!!list?.loadOrder.length && (
          <p className="load-order">Dependency load order: {list.loadOrder.join(" → ")}</p>
        )}
        {list?.catalogue.length === 0 && <p className="empty">No catalogue entries found.</p>}
        {list?.catalogue.map((entry) => (
          <article className="plugin" key={entry.id}>
            <div className="plugin-heading">
              <h3>{entry.name}</h3>
              <span>{entry.category}</span>
            </div>
            <p>{entry.summary}</p>
            <small>{entry.publisher} · {entry.id} · {entry.pluginId}</small>
          </article>
        ))}
      </section>
    </main>
  );
}

export default App;

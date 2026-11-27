import { useCallback, useEffect, useState } from "react";
import { backend, isPreview } from "./backend";
import Providers from "./Providers";
import { baseName, clock, compactJson, groupFiles, shortHash } from "./format";
import type { EventsView, FileView, ProjectSummary, Question } from "./types";

type Tab = "memory" | "events" | "questions";
const LAST = "smartai.lastProject";

const errText = (e: unknown): string => (typeof e === "string" ? e : e instanceof Error ? e.message : JSON.stringify(e));
const remember = (p: string) => { try { localStorage.setItem(LAST, p); } catch { /* storage unavailable */ } };
const recall = (): string | null => { try { return localStorage.getItem(LAST); } catch { return null; } };

export default function App() {
  const [project, setProject] = useState<ProjectSummary | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [keys, setKeys] = useState(false);

  const open = useCallback(async (root: string) => {
    try { setProject(await backend.openProject(root)); setError(null); remember(root); }
    catch (e) { setError(errText(e)); }
  }, []);

  return (
    <div className="app">
      {isPreview && <div className="preview">Browser preview with sample data. The installed app reads real project folders.</div>}
      {keys
        ? <Providers onBack={() => setKeys(false)} />
        : project
        ? <Workspace project={project} onKeys={() => setKeys(true)} onRefresh={() => open(project.root)} onClose={() => setProject(null)} />
        : <Welcome error={error} onKeys={() => setKeys(true)} onOpen={open} onError={setError} onCreated={(p) => { setProject(p); remember(p.root); setError(null); }} />}
    </div>
  );
}

function Welcome(props: { onKeys: () => void; error: string | null; onOpen: (root: string) => void; onError: (e: string | null) => void; onCreated: (p: ProjectSummary) => void }) {
  const [name, setName] = useState("");
  const last = recall();

  const pickAndOpen = async () => {
    const dir = await backend.pickFolder("Open a SmartAi project folder");
    if (dir) props.onOpen(dir);
  };
  const pickAndCreate = async () => {
    const dir = await backend.pickFolder("Choose an empty folder for the new project");
    if (!dir) return;
    try { props.onCreated(await backend.createProject(dir, name.trim() || baseName(dir))); }
    catch (e) { props.onError(errText(e)); }
  };

  return (
    <main className="welcome">
      <h1>SmartAi</h1>
      <p className="lede">Projects keep their memory as plain files. Every edit is kept as a numbered version, and every step is written to a log that detects tampering.</p>
      {props.error && <p role="alert" className="error">{props.error}</p>}
      <section aria-labelledby="open-h">
        <h2 id="open-h">Open a project</h2>
        <button className="primary" onClick={pickAndOpen}>Choose project folder…</button>
        {last && <button onClick={() => props.onOpen(last)} title={last}>Reopen {baseName(last)}</button>}
      </section>
      <section aria-labelledby="new-h">
        <h2 id="new-h">Start a new project</h2>
        <label htmlFor="pname">Project name</label>
        <input id="pname" value={name} onChange={(e) => setName(e.target.value)} placeholder="My project" />
        <button onClick={pickAndCreate}>Choose an empty folder and create…</button>
      </section>
      <section aria-labelledby="keys-h">
        <h2 id="keys-h">Provider keys</h2>
        <button onClick={props.onKeys}>Manage free-tier keys…</button>
      </section>
    </main>
  );
}

function Workspace({ project, onRefresh, onClose, onKeys }: { project: ProjectSummary; onRefresh: () => void; onClose: () => void; onKeys: () => void }) {
  const [tab, setTab] = useState<Tab>("memory");
  return (
    <div className="workspace">
      <header className="topbar">
        <div className="who">
          <strong>{project.name}</strong>
          <span className="path" title={project.root}>{project.root}</span>
        </div>
        <span className={project.chainOk ? "badge ok" : "badge bad"} role="status">
          {project.chainOk
            ? `Log verified · ${project.eventCount} events`
            : `Log altered at event ${project.brokenAt ?? "?"}`}
        </span>
        <button onClick={onKeys}>Provider keys</button>
        <button onClick={onRefresh}>Refresh</button>
        <button onClick={onClose}>Close project</button>
      </header>
      <nav className="tabs" role="tablist">
        {(["memory", "events", "questions"] as Tab[]).map((t) => (
          <button key={t} role="tab" aria-selected={tab === t} className={tab === t ? "tab on" : "tab"} onClick={() => setTab(t)}>
            {t === "memory" ? "Memory" : t === "events" ? "Event log" : `Open questions (${project.openQuestions})`}
          </button>
        ))}
      </nav>
      <div className="body">
        {project.corruptLines > 0 && <p className="note">{project.corruptLines} unreadable line(s) in the event log were skipped. This is normal after a crash.</p>}
        {tab === "memory" && <Memory root={project.root} />}
        {tab === "events" && <Events root={project.root} />}
        {tab === "questions" && <Questions root={project.root} />}
      </div>
    </div>
  );
}

function Memory({ root }: { root: string }) {
  const [files, setFiles] = useState<string[]>([]);
  const [sel, setSel] = useState<string | null>(null);
  const [view, setView] = useState<FileView | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    backend.listFiles(root).then((f) => { setFiles(f); setSel((s) => s ?? f[0] ?? null); }).catch((e) => setError(errText(e)));
  }, [root]);

  const load = useCallback((rel: string, version?: number) => {
    backend.readFile(root, rel, version).then((v) => { setView(v); setError(null); }).catch((e) => setError(errText(e)));
  }, [root]);
  useEffect(() => { if (sel) load(sel); }, [sel, load]);

  return (
    <div className="memory">
      <nav className="files" aria-label="Memory files">
        {groupFiles(files).map((g) => (
          <div key={g.dir}>
            {g.dir && <div className="dir">{g.dir}</div>}
            {g.files.map((f) => (
              <button key={f.path} className={f.path === sel ? "file on" : "file"} onClick={() => setSel(f.path)}>{f.name}</button>
            ))}
          </div>
        ))}
      </nav>
      <section className="viewer" aria-live="polite">
        {error && <p role="alert" className="error">{error}</p>}
        {view && (
          <>
            <div className="filehead">
              <h2>{view.path}</h2>
              <ol className="rail" aria-label="Versions">
                {view.versions.map((v) => (
                  <li key={v.version}>
                    <button className={v.version === view.version ? "ver on" : "ver"} aria-pressed={v.version === view.version}
                      onClick={() => load(view.path, v.version)} title={v.current ? "Current version" : `Saved copy: ${v.path}`}>
                      v{v.version}{v.current ? " (current)" : ""}
                    </button>
                  </li>
                ))}
              </ol>
            </div>
            {view.version !== view.currentVersion && (
              <p className="oldbanner">
                You are reading version {view.version} of {view.currentVersion}. Older versions are read-only history.{" "}
                <button className="link" onClick={() => load(view.path)}>Show current version</button>
              </p>
            )}
            <pre className="content">{view.content}</pre>
          </>
        )}
        {!view && !error && <p className="empty">No memory files yet.</p>}
      </section>
    </div>
  );
}

function Events({ root }: { root: string }) {
  const [ev, setEv] = useState<EventsView | null>(null);
  const [open, setOpen] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => { backend.listEvents(root, 200).then(setEv).catch((e) => setError(errText(e))); }, [root]);
  if (error) return <p role="alert" className="error">{error}</p>;
  if (!ev) return <p className="empty">Loading…</p>;
  return (
    <div className="events">
      <p className="muted">Newest first. Showing {ev.events.length} of {ev.total}. Each entry’s fingerprint covers the one before it, so any edit to the file shows up above as “Log altered”.</p>
      <table>
        <thead><tr><th>#</th><th>Time (UTC)</th><th>Type</th><th>Session</th><th>Data</th><th>Fingerprint</th></tr></thead>
        <tbody>
          {ev.events.map((e) => (
            <tr key={e.seq} className={ev.brokenAt === e.seq ? "broken" : ""} onClick={() => setOpen(open === e.seq ? null : e.seq)} tabIndex={0}
              onKeyDown={(k) => { if (k.key === "Enter") setOpen(open === e.seq ? null : e.seq); }}>
              <td>{e.seq}</td><td>{clock(e.ts)}</td><td>{e.type}</td><td>{e.session}</td>
              <td className="data">{open === e.seq ? <pre>{JSON.stringify(e.data, null, 2)}</pre> : compactJson(e.data)}</td>
              <td className="mono">{shortHash(e.hash)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function Questions({ root }: { root: string }) {
  const [qs, setQs] = useState<Question[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => { backend.listQuestions(root).then(setQs).catch((e) => setError(errText(e))); }, [root]);
  if (error) return <p role="alert" className="error">{error}</p>;
  if (!qs) return <p className="empty">Loading…</p>;
  if (qs.length === 0) return <p className="empty">No open questions. The agent adds one here whenever something is undecided, instead of guessing.</p>;
  return (
    <ul className="questions">
      {qs.map((q) => (
        <li key={q.id}><span className="qid">{q.id}</span><span className="qtext">{q.text}</span>
          <span className={q.status === "Open" ? "qstatus open" : "qstatus"}>{q.status}</span></li>
      ))}
    </ul>
  );
}

import { useCallback, useEffect, useState } from "react";
import { backend } from "./backend";
import { UNITS, clock, clockUnix, describeDecision, splitSeconds, toSeconds, windowText } from "./format";
import type { KeyRow, Limit, Link, ProviderId, ProviderInfo, WindowStatus } from "./types";

const errText = (e: unknown): string => (typeof e === "string" ? e : e instanceof Error ? e.message : JSON.stringify(e));
const nowS = () => Math.floor(Date.now() / 1000);

export default function Providers({ onBack }: { onBack: () => void }) {
  const [catalog, setCatalog] = useState<ProviderInfo[]>([]);
  const [keys, setKeys] = useState<KeyRow[]>([]);
  const [kill, setKill] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    try {
      const [c, k, ks] = await Promise.all([backend.providerCatalog(), backend.listKeys(), backend.getKillSwitch()]);
      setCatalog(c); setKeys(k); setKill(ks); setError(null);
    } catch (e) { setError(errText(e)); }
  }, []);
  useEffect(() => { reload(); }, [reload]);

  const toggleKill = async () => {
    try { setKill(await backend.setKillSwitch(!kill)); await reload(); } catch (e) { setError(errText(e)); }
  };

  return (
    <div className="workspace">
      <header className="topbar">
        <div className="who"><strong>Provider keys</strong><span className="path">Stored in Windows Credential Manager. Never written to project files or logs, never shown to the AI.</span></div>
        <button onClick={onBack}>Back</button>
      </header>
      <div className="keys">
        {error && <p role="alert" className="error">{error}</p>}
        <section className={kill ? "killbar on" : "killbar"}>
          <div>
            <strong>{kill ? "All AI calls are stopped" : "Kill switch is off"}</strong>
            <span className="muted"> The switch stops every provider call at once and stays on after a restart until you turn it off.</span>
          </div>
          <button onClick={toggleKill}>{kill ? "Resume calls" : "Stop all AI calls"}</button>
        </section>
        <Connect catalog={catalog} onDone={reload} />
        <h2 className="sect">Connected keys</h2>
        {keys.length === 0 && <p className="empty">No keys yet. Connect a free-tier key above.</p>}
        {keys.map((k) => <KeyCard key={k.id} row={k} onChanged={reload} />)}
      </div>
    </div>
  );
}

function CopyLink({ link }: { link: Link }) {
  const [done, setDone] = useState(false);
  const copy = async () => {
    try { await navigator.clipboard.writeText(link.url); setDone(true); setTimeout(() => setDone(false), 1500); } catch { /* clipboard unavailable */ }
  };
  return (
    <li className="linkrow">
      <span>{link.label}</span><code>{link.url}</code>
      <button className="small" onClick={copy}>{done ? "Copied" : "Copy"}</button>
    </li>
  );
}

function Connect({ catalog, onDone }: { catalog: ProviderInfo[]; onDone: () => void }) {
  const [provider, setProvider] = useState<ProviderId>("gemini");
  const [label, setLabel] = useState("");
  const [key, setKey] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notes, setNotes] = useState<string[]>([]);
  const [ok, setOk] = useState(false);
  const info = catalog.find((c) => c.kind === provider);

  const submit = async () => {
    setBusy(true); setError(null); setNotes([]); setOk(false);
    try {
      const r = await backend.connectKey(provider, label, key);
      setKey(""); setLabel(""); setNotes(r.notes); setOk(true); onDone();
    } catch (e) { setError(errText(e)); }
    finally { setBusy(false); }
  };

  return (
    <section className="connect" aria-labelledby="conn-h">
      <h2 id="conn-h" className="sect">Connect a free-tier key</h2>
      <div className="formrow">
        <label>Provider
          <select value={provider} onChange={(e) => setProvider(e.target.value as ProviderId)}>
            {catalog.map((c) => <option key={c.kind} value={c.kind}>{c.name}</option>)}
          </select>
        </label>
        <label>Label (optional)
          <input value={label} onChange={(e) => setLabel(e.target.value)} placeholder="e.g. personal" maxLength={60} />
        </label>
        <label className="grow">API key
          <input type="password" value={key} onChange={(e) => setKey(e.target.value)} autoComplete="off" spellCheck={false} placeholder="Paste the key here" />
        </label>
        <button className="primary" disabled={busy || key.trim() === ""} onClick={submit}>{busy ? "Testing…" : "Test and save"}</button>
      </div>
      <p className="muted small">SmartAi makes one test call to {info?.name ?? "the provider"} first. If it fails, nothing is saved.</p>
      {error && <p role="alert" className="error">{error}</p>}
      {ok && <p role="status" className="okmsg">Key saved. The text box has been cleared.</p>}
      {notes.map((n) => <p key={n} className="note">{n}</p>)}
      {info && (
        <details>
          <summary>Official pages for {info.name} (limits and data use)</summary>
          <p className="muted small">SmartAi shows these as links only. It does not state what is on them: read them yourself and enter the limits that apply to you.</p>
          <ul className="links">{info.links.map((l) => <CopyLink key={l.url} link={l} />)}</ul>
        </details>
      )}
    </section>
  );
}

function Meter({ w }: { w: WindowStatus }) {
  const parts: string[] = [];
  if (w.requestsLimit !== null) parts.push(`${w.requestsUsed} / ${w.requestsLimit} requests`);
  if (w.tokensLimit !== null) parts.push(`${w.tokensUsed} / ${w.tokensLimit} tokens`);
  return (
    <div className="meter">
      <div className="meterhead"><span>{w.label} <span className="muted">(per {windowText(w.windowSecs)})</span></span><span>{parts.join(", ")}</span></div>
      <div className={`bar ${w.state}`} role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.min(100, Math.round(w.fraction * 100))} aria-label={`${w.label} usage`}>
        <i style={{ width: `${Math.min(100, w.fraction * 100)}%` }} />
      </div>
      {w.freesAt !== null && w.requestsUsed + w.tokensUsed > 0 && <div className="muted small">Oldest counted use leaves the window at {clockUnix(w.freesAt)}</div>}
    </div>
  );
}

interface Draft { label: string; value: string; unit: string; requests: string; tokens: string }
const toDraft = (l: Limit): Draft => {
  const s = splitSeconds(l.windowSecs);
  return { label: l.label, value: String(s.value), unit: s.unit, requests: l.requests?.toString() ?? "", tokens: l.tokens?.toString() ?? "" };
};
const blank = (): Draft => ({ label: "", value: "1", unit: "minutes", requests: "", tokens: "" });

function parseDrafts(ds: Draft[]): Limit[] {
  return ds.map((d, i) => {
    const num = (s: string, what: string): number | null => {
      if (s.trim() === "") return null;
      const n = Number(s);
      if (!Number.isInteger(n) || n <= 0) throw new Error(`Row ${i + 1}: ${what} must be a whole number above 0`);
      return n;
    };
    const w = Number(d.value);
    if (!(w > 0)) throw new Error(`Row ${i + 1}: the window must be above 0`);
    return { label: d.label.trim(), windowSecs: toSeconds(w, d.unit), requests: num(d.requests, "requests"), tokens: num(d.tokens, "tokens") };
  });
}

function KeyCard({ row, onChanged }: { row: KeyRow; onChanged: () => void }) {
  const [open, setOpen] = useState(false);
  const [drafts, setDrafts] = useState<Draft[]>((row.entered?.limits ?? []).map(toDraft));
  const [terms, setTerms] = useState(row.entered?.termsNote ?? "");
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const d = describeDecision(row.next, nowS());

  const save = async () => {
    try {
      await backend.setLimits(row.id, parseDrafts(drafts), terms);
      setMsg({ ok: true, text: "Saved as entered by you." }); onChanged();
    } catch (e) { setMsg({ ok: false, text: errText(e) }); }
  };
  const remove = async () => {
    if (!window.confirm(`Remove "${row.label}"? The key is deleted from Windows Credential Manager. Usage history is kept.`)) return;
    try { await backend.removeKey(row.id); onChanged(); } catch (e) { setMsg({ ok: false, text: errText(e) }); }
  };
  const set = (i: number, patch: Partial<Draft>) => setDrafts(drafts.map((x, j) => (j === i ? { ...x, ...patch } : x)));

  return (
    <article className="keycard">
      <header>
        <div><strong>{row.label}</strong> <span className="muted">· {row.providerName} · added {clock(row.added)} UTC</span></div>
        <span className={`chip ${d.tone}`}>{d.text}</span>
      </header>
      {!row.hasSecret && <p className="error">The key is missing from Windows Credential Manager. Remove this entry and connect the key again.</p>}
      {row.status.windows.map((w) => <Meter key={w.label} w={w} />)}
      {row.status.windows.length === 0 && <p className="muted small">No limits entered yet, so SmartAi cannot warn before this key runs out. Add them below.</p>}
      <div className="actions">
        <button onClick={() => setOpen(!open)} aria-expanded={open}>{open ? "Hide limits and terms" : "Limits and terms"}</button>
        <button onClick={remove}>Remove key</button>
      </div>
      {open && (
        <div className="limits">
          <h3>Reported by the provider</h3>
          {row.retrieved && row.retrieved.facts.length > 0 ? (
            <>
              <p className="muted small">As of {clock(row.retrieved.asOf)} UTC, from {row.retrieved.source}. SmartAi shows this as received and does not vouch for it.</p>
              <table className="facts"><tbody>{row.retrieved.facts.map((f) => <tr key={f.name}><td>{f.name}</td><td>{f.value}</td></tr>)}</tbody></table>
            </>
          ) : <p className="muted small">The key check did not report any limits.</p>}
          <h3>Entered by you</h3>
          <p className="muted small">Copy these from the official pages below. SmartAi uses them for the meters and warnings and does not check them.{row.entered && ` Last saved ${clock(row.entered.enteredAt)} UTC.`}</p>
          {drafts.map((x, i) => (
            <div className="formrow" key={i}>
              <label>Name<input value={x.label} onChange={(e) => set(i, { label: e.target.value })} placeholder="per minute" /></label>
              <label>Window<span className="inline"><input className="num" value={x.value} onChange={(e) => set(i, { value: e.target.value })} inputMode="decimal" />
                <select value={x.unit} onChange={(e) => set(i, { unit: e.target.value })}>{UNITS.map(([u]) => <option key={u}>{u}</option>)}</select></span></label>
              <label>Requests<input className="num" value={x.requests} onChange={(e) => set(i, { requests: e.target.value })} inputMode="numeric" placeholder="none" /></label>
              <label>Tokens<input className="num" value={x.tokens} onChange={(e) => set(i, { tokens: e.target.value })} inputMode="numeric" placeholder="none" /></label>
              <button className="small" onClick={() => setDrafts(drafts.filter((_, j) => j !== i))}>Remove row</button>
            </div>
          ))}
          <button className="small" onClick={() => setDrafts([...drafts, blank()])}>Add a limit</button>
          <label className="block">Data-use terms: your own notes
            <textarea value={terms} onChange={(e) => setTerms(e.target.value)} rows={3} maxLength={2000} placeholder="What you read on the provider’s terms page that matters for what you send." />
          </label>
          <div className="actions"><button className="primary" onClick={save}>Save limits and notes</button></div>
          {msg && <p role={msg.ok ? "status" : "alert"} className={msg.ok ? "okmsg" : "error"}>{msg.text}</p>}
          <h3>Official pages</h3>
          <ul className="links">{row.links.map((l) => <CopyLink key={l.url} link={l} />)}</ul>
        </div>
      )}
    </article>
  );
}

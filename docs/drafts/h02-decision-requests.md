# H-02 decision requests (drafts for the owner)

AGENTS.md section 6 says these need your approval. They were built with the defaults below so the slice could proceed, and each is behind a small interface so it can be swapped. Nothing here is recorded as decided (BR-01). Status of every item: **Pending**.

## DR-H02-1: two new dependencies for the real adapters
- **What:** `ureq` 2.x (HTTPS client, rustls) and `keyring` 3.x with its Windows-native backend (Windows Credential Manager). Both live only in `crates/platform`; the core has no new dependencies.
- **Why:** FR-03 needs a live key test call and FR-06 needs the Windows secret store (ADR-003).
- **Alternatives:** `reqwest` (heavier, async runtime); the `windows` crate calling `CredWriteW` directly (no third-party wrapper, more unsafe code); `tauri-plugin-stronghold` (own encrypted file, not the Windows secret store, which ADR-003 asks for).
- **Default used:** `ureq` and `keyring`.
- **Effect if you say no:** swap the adapter in `crates/platform`; the core and UI do not change.

## DR-H02-2: the network calls SmartAi now makes
- **What:** one GET when you press "Test and save": Gemini `GET https://generativelanguage.googleapis.com/v1beta/models?pageSize=1` with the key in the `x-goog-api-key` header; OpenRouter `GET https://openrouter.ai/api/v1/key` with a Bearer header. No project content is sent (BR-09 is not touched). Every request must pass an allow-list of exactly those two hosts, over https, no redirects followed.
- **Checked:** both endpoints exist in the providers' published API references. **Not checked:** the `x-goog-api-key` header on the models endpoint (the reference page shows `?key=` instead; the header form is used elsewhere in Google's docs), and the real answers of either provider. Both are verified only when you try a real key.
- **Open:** whether the Gemini models call counts against free-tier quota. I found no statement either way. The guard does not count the test call.
- **Alternative:** a tiny generation call (certain to hit quota, so worse).

## DR-H02-3 (new OQ-33): numeric defaults in the Quota Guard
These are engineering placeholders, not provider facts. You own them (same family as OQ-24).
| Setting | Placeholder | Meaning |
|---|---|---|
| Warn fraction | 0.8 | warn when use reaches 80 percent of any limit you entered |
| Back-off start | 2 s, doubling | after a rate-limit reply, wait 2 s, then 4, 8, ... |
| Back-off cap | 300 s | longest automatic wait |
| Per-run request cap | none | a hard stop for runaway runs; unset until you choose a number |
Ask: keep, change, or make them editable in the window?

## DR-H02-4 (new OQ-34): what "free tier" means for a key
OpenRouter's key check reports an `is_free_tier` flag. SmartAi shows a note if it is false but still connects the key. NFR-09 says SmartAi must never spend money. Should a non-free key be refused instead, or is a warning enough? (SmartAi itself never calls a paid action; the question is whether a key that *could* spend should be allowed at all.)

## DR-H02-5: quota windows are rolling
Providers may reset on fixed clock times (for example, a daily reset at a fixed hour) rather than a rolling window. The guard uses rolling windows, because it cannot know the provider's reset rule. The meters are therefore approximate and can be wrong in either direction at a reset boundary. Acceptable, or should you enter the reset time too?

## DR-H02-6: draft ADR text (not applied)
- **ADR-003 (secret storage):** Proposed implementation: `SecretStore` trait in the core; Windows Credential Manager adapter, service name "SmartAi", one entry per key id; key metadata (id, provider, label, entered limits) in `providers.json` in the app data folder, never any key fragment (OpenRouter's own `label` field holds a truncated key and is deliberately dropped). Duplicate-key detection is not offered because it would need a stored key hash.
- **ADR-009 (quota guard):** Proposed: limits are owner-entered or provider-reported only; usage is an append-only ledger in the app data folder; kill switch is a marker file so it survives restarts.

## Also noted
- plan.md H-02 lists "Confirm Tauri 2" as a precondition. You answered "sure" to starting the shell, but OQ-04 is still not recorded as decided.
- Windows sandbox mechanism (the other H-02 precondition in plan.md) is not part of this slice; it belongs to H-04.

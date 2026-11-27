// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Thin Tauri layer: each command forwards to `smartai_core::api`, which is tested on its own.
//! Commands are read-only except create_project (which refuses non-empty folders).
use serde::Serialize;
use smartai_core::quota::{now_secs, Decision, KeyStatus, Planned};
use smartai_core::{api, GuardedHttp, KeyView, Limit, ProviderKind, Providers, QuotaConfig, QuotaGuard, Secret, SecretStore};
use smartai_platform::UreqClient;
use std::path::Path;
use std::sync::{Arc, Mutex};
use tauri::Manager;

/// Provider keys, quota counters and the kill switch live in the app data folder, not in any project.
struct AppState {
    providers: Mutex<Providers>,
    quota: Mutex<QuotaGuard>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct KeyRow {
    #[serde(flatten)]
    key: KeyView,
    status: KeyStatus,
    /// What would happen on the next one-request call.
    next: Decision,
}

#[derive(Serialize)]
struct ConnectedRow {
    key: KeyRow,
    notes: Vec<String>,
}

fn lock<'a, T>(m: &'a Mutex<T>) -> Res<std::sync::MutexGuard<'a, T>> {
    m.lock().map_err(|_| "internal error: state is unavailable".to_string())
}

fn row(state: &AppState, key: KeyView) -> Res<KeyRow> {
    let limits: Vec<Limit> = key.record.entered.as_ref().map(|e| e.limits.clone()).unwrap_or_default();
    let q = lock(&state.quota)?;
    let now = now_secs();
    let status = q.status(&key.record.id, &limits, now);
    let next = q.check(&key.record.id, &limits, now, Planned { requests: 1, tokens: 0 }, 0);
    Ok(KeyRow { key, status, next })
}

type Res<T> = Result<T, String>;
fn err(e: smartai_core::Error) -> String {
    e.to_string()
}

#[tauri::command]
async fn create_project(root: String, name: String) -> Res<api::ProjectSummary> {
    api::create(Path::new(&root), &name).map_err(err)
}

#[tauri::command]
async fn open_project(root: String) -> Res<api::ProjectSummary> {
    api::open(Path::new(&root)).map_err(err)
}

#[tauri::command]
async fn list_files(root: String) -> Res<Vec<String>> {
    api::list_files(Path::new(&root)).map_err(err)
}

#[tauri::command]
async fn read_file(root: String, rel: String, version: Option<u32>) -> Res<api::FileView> {
    api::read_file(Path::new(&root), &rel, version).map_err(err)
}

#[tauri::command]
async fn list_events(root: String, limit: usize) -> Res<api::EventsView> {
    api::list_events(Path::new(&root), limit.clamp(1, 1000)).map_err(err)
}

#[tauri::command]
async fn list_questions(root: String) -> Res<Vec<api::QuestionView>> {
    api::list_questions(Path::new(&root)).map_err(err)
}

#[tauri::command(async)]
fn providers_catalog() -> Vec<smartai_core::providers::ProviderInfo> {
    ProviderKind::ALL.iter().map(|k| k.info()).collect()
}

#[tauri::command(async)]
fn keys_list(state: tauri::State<'_, AppState>) -> Res<Vec<KeyRow>> {
    let keys = lock(&state.providers)?.list().map_err(err)?;
    keys.into_iter().map(|k| row(&state, k)).collect()
}

/// The key arrives here once, is tested, goes to the secret store, and is never returned or logged.
#[tauri::command(async)]
fn key_connect(state: tauri::State<'_, AppState>, provider: String, label: String, key: String) -> Res<ConnectedRow> {
    let kind = ProviderKind::parse(&provider).map_err(err)?;
    let c = lock(&state.providers)?.connect(kind, &label, Secret::new(key)).map_err(|e| e.to_string())?;
    Ok(ConnectedRow { key: row(&state, c.key)?, notes: c.notes })
}

#[tauri::command(async)]
fn key_remove(state: tauri::State<'_, AppState>, id: String) -> Res<()> {
    lock(&state.providers)?.remove(&id).map_err(err)
}

#[tauri::command(async)]
fn key_set_limits(state: tauri::State<'_, AppState>, id: String, limits: Vec<Limit>, terms_note: String) -> Res<KeyRow> {
    let v = lock(&state.providers)?.set_entered(&id, limits, &terms_note).map_err(err)?;
    row(&state, v)
}

#[tauri::command(async)]
fn kill_switch_get(state: tauri::State<'_, AppState>) -> Res<bool> {
    Ok(lock(&state.quota)?.kill_switch())
}

#[tauri::command(async)]
fn kill_switch_set(state: tauri::State<'_, AppState>, on: bool) -> Res<bool> {
    let mut q = lock(&state.quota)?;
    q.set_kill_switch(on).map_err(err)?;
    Ok(q.kill_switch())
}

/// Windows: Credential Manager. Other systems exist only for development and keep keys in memory
/// (lost on exit), because v1 targets Windows 11 only (NFR-01).
fn secret_store() -> Arc<dyn SecretStore> {
    #[cfg(windows)]
    {
        Arc::new(smartai_platform::WindowsSecretStore::new())
    }
    #[cfg(not(windows))]
    {
        Arc::new(smartai_core::MemorySecretStore::new())
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            // Every request goes through the approved-host list (Gemini, OpenRouter).
            let http = Arc::new(GuardedHttp(Arc::new(UreqClient::new())));
            let providers = Providers::open(&dir, secret_store(), http)?;
            let quota = QuotaGuard::open(&dir, QuotaConfig::default())?;
            app.manage(AppState { providers: Mutex::new(providers), quota: Mutex::new(quota) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            create_project,
            open_project,
            list_files,
            read_file,
            list_events,
            list_questions,
            providers_catalog,
            keys_list,
            key_connect,
            key_remove,
            key_set_limits,
            kill_switch_get,
            kill_switch_set
        ])
        .run(tauri::generate_context!())
        .expect("error while running SmartAi");
}

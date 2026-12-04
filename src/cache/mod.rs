mod disk;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub(super) ts: u64,
    pub(super) latest: String,
    license: String,
}

pub type Map = HashMap<String, Entry>;

static STORE: OnceLock<Mutex<Map>> = OnceLock::new();
static ENABLED: OnceLock<bool> = OnceLock::new();

pub(super) fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub(super) fn ttl_for(key: &str, val: &str) -> u64 {
    if key == "self:latest" { return 900; }
    let is_osv = key.starts_with("osv:") || key.starts_with("osv-gha:") || key.starts_with("docker-cves:");
    if is_osv { if val.is_empty() { 180 } else { 600 } } else { 300 }
}

fn enabled() -> bool {
    ENABLED.get().copied().unwrap_or(false)
}

pub fn init(on: bool) {
    let _ = ENABLED.set(on);
    let map = if on { disk::load() } else { Map::new() };
    let _ = STORE.set(Mutex::new(map));
}

pub fn get(key: &str) -> Option<(String, String)> {
    if !enabled() { return None; }
    let guard = STORE.get()?.lock().ok()?;
    let e = guard.get(key)?;
    (now_secs().saturating_sub(e.ts) < ttl_for(key, &e.latest)).then(|| (e.latest.clone(), e.license.clone()))
}

pub fn get_for(key: &str, current: &str) -> Option<(String, String)> {
    let (latest, license) = get(key)?;
    (!crate::version::is_newer(&latest, current)).then_some((latest, license))
}

pub fn set(key: String, latest: String, license: String) {
    if !enabled() { return; }
    if let Some(Ok(mut guard)) = STORE.get().map(|m| m.lock()) {
        guard.insert(key, Entry { ts: now_secs(), latest, license });
    }
}

pub fn flush() {
    if !enabled() { return; }
    if let Some(Ok(guard)) = STORE.get().map(|m| m.lock()) {
        disk::save(&guard);
    }
}

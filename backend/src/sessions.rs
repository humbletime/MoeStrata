//! 会话/工作区存储：本地 JSON，支持搜索、排序、重命名、删除。
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    #[serde(default)] pub title: String,
    #[serde(default = "default_ws")] pub workspace: String,
    #[serde(default)] pub model: String,
    #[serde(default)] pub created: f64,
    #[serde(default)] pub updated: f64,
    #[serde(default)] pub messages: Vec<Value>,
}

fn default_ws() -> String { "默认工作区".into() }

fn path() -> PathBuf { crate::paths::config("sessions.json") }

pub fn load() -> Vec<Session> {
    std::fs::read_to_string(path()).ok()
        .and_then(|t| serde_json::from_str::<Vec<Session>>(&t).ok())
        .unwrap_or_default()
}

pub fn save(list: &[Session]) -> std::io::Result<()> {
    let p = path();
    if let Some(d) = p.parent() { std::fs::create_dir_all(d)?; }
    std::fs::write(p, serde_json::to_string_pretty(list).unwrap_or_default())
}

fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

pub fn list_view() -> Value {
    let mut list = load();
    list.sort_by(|a, b| b.updated.partial_cmp(&a.updated).unwrap_or(std::cmp::Ordering::Equal));
    let rows: Vec<Value> = list.iter().map(|s| json!({
        "id": s.id, "title": s.title, "workspace": s.workspace, "model": s.model,
        "created": s.created, "updated": s.updated,
        "count": s.messages.len(),
        "preview": s.messages.last().map(|m| m["content"].as_str().unwrap_or("").chars().take(40).collect::<String>()).unwrap_or_default(),
    })).collect();
    let mut ws: Vec<String> = list.iter().map(|s| s.workspace.clone()).collect();
    ws.sort(); ws.dedup();
    json!({"ok": true, "sessions": rows, "workspaces": ws})
}

pub fn create(title: &str, workspace: &str, model: &str) -> Value {
    let mut list = load();
    let id = format!("s{}", (now() * 1000.0) as u64);
    let s = Session { id: id.clone(), title: if title.is_empty() { "新会话".into() } else { title.into() },
        workspace: if workspace.is_empty() { default_ws() } else { workspace.into() },
        model: model.into(), created: now(), updated: now(), messages: vec![] };
    list.push(s.clone());
    let _ = save(&list);
    json!({"ok": true, "session": s})
}

pub fn get(id: &str) -> Option<Session> { load().into_iter().find(|s| s.id == id) }

pub fn update(id: &str, body: &Value) -> Value {
    let mut list = load();
    let Some(s) = list.iter_mut().find(|s| s.id == id) else { return json!({"ok": false, "say": "没有这个会话"}); };
    if let Some(t) = body["title"].as_str() { s.title = t.to_string(); }
    if let Some(w) = body["workspace"].as_str() { s.workspace = w.to_string(); }
    if let Some(m) = body["model"].as_str() { s.model = m.to_string(); }
    if let Some(arr) = body["messages"].as_array() { s.messages = arr.clone(); }
    if body["touch"].as_bool().unwrap_or(true) { s.updated = now(); }
    let out = s.clone();
    let _ = save(&list);
    json!({"ok": true, "session": out})
}

pub fn delete(id: &str) -> Value {
    let mut list = load();
    let n = list.len();
    list.retain(|s| s.id != id);
    let _ = save(&list);
    json!({"ok": list.len() != n})
}

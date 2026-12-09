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
    #[serde(default)] pub base: Vec<String>,
    #[serde(default)] pub files: Vec<String>,
    #[serde(default)] pub archived: bool,
}

fn default_ws() -> String { "默认工作区".into() }


fn ws_dir(ws: &str) -> PathBuf {
    let root = crate::paths::home().join("workspace");
    if ws.is_empty() || ws == "默认工作区" { root } else { root.join(ws) }
}
fn list_files(dir: &std::path::Path, out: &mut Vec<String>, depth: usize) {
    if depth > 4 || out.len() > 800 { return; }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') { continue; }
        let p = e.path();
        let Ok(md) = e.metadata() else { continue };
        if md.is_dir() { list_files(&p, out, depth + 1); }
        else { out.push(p.to_string_lossy().to_string()); }
    }
}
fn snapshot(ws: &str) -> Vec<String> {
    let mut v = vec![];
    list_files(&ws_dir(ws), &mut v, 0);
    v.sort(); v.dedup(); v
}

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
        "count": s.messages.len(), "archived": s.archived,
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
        model: model.into(), created: now(), updated: now(), messages: vec![],
        base: snapshot(workspace), files: vec![], archived: false };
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
    if let Some(v) = body["archived"].as_bool() { s.archived = v; }
    // 会话里生成过的文件：与建档时快照对比
    if s.base.is_empty() { s.base = snapshot(&s.workspace); }
    let current = snapshot(&s.workspace);
    let base: std::collections::HashSet<String> = s.base.iter().cloned().collect();
    s.files = current.into_iter().filter(|p| !base.contains(p)).collect();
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

/// 外部客户端（/v1 团队）按会话指纹建档；已存在则只更新活跃时间。
pub fn ensure(id: &str, title: &str, model: &str, workspace: &str) {
    let mut list = load();
    if let Some(s) = list.iter_mut().find(|s| s.id == id) {
        s.updated = now();
        if s.base.is_empty() { s.base = snapshot(&s.workspace); }
        if s.title.is_empty() || looks_meta_title(&s.title) { s.title = title.to_string(); }
        // 外部会话跟着 cwd 换工作区：同一会话被别的目录使用时迁移过去
        if id.starts_with("ext-") && !workspace.is_empty() && s.workspace != workspace {
            s.workspace = workspace.to_string();
            s.base = snapshot(&s.workspace);
            s.files.clear();
        }
        let _ = save(&list);
        return;
    }
    let s = Session { id: id.to_string(),
        title: if title.is_empty() { "外部会话".into() } else { title.to_string() },
        workspace: if workspace.is_empty() { default_ws() } else { workspace.to_string() },
        model: model.to_string(), created: now(), updated: now(), messages: vec![],
        base: snapshot(workspace), files: vec![], archived: false };
    list.push(s);
    let _ = save(&list);
}

/// 追加一段消息（外部团队回合结束时调用）。
pub fn append(id: &str, items: &[Value]) {
    if items.is_empty() { return; }
    let mut list = load();
    let Some(s) = list.iter_mut().find(|s| s.id == id) else { return };
    s.messages.extend(items.iter().cloned());
    s.updated = now();
    let current = snapshot(&s.workspace);
    let base: std::collections::HashSet<String> = s.base.iter().cloned().collect();
    s.files = current.into_iter().filter(|p| !base.contains(p)).collect();
    let _ = save(&list);
}

fn looks_meta_title(t: &str) -> bool {
    let t = t.trim();
    if t.is_empty() { return true; }
    if t.starts_with("<acp") || t.starts_with("Attached image") || t.starts_with("Tool result")
        || t.starts_with("Current runtime context") {
        return true;
    }
    let first = t.split_whitespace().next().unwrap_or("");
    first.len() > 1 && first.starts_with('m') && first[1..].chars().all(|c| c.is_ascii_digit())
}

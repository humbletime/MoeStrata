use serde_json::{json, Value};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

static ERRORS: OnceLock<Mutex<Vec<Value>>> = OnceLock::new();

fn store() -> &'static Mutex<Vec<Value>> {
    ERRORS.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn record(kind: &str, msg: &str) {
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    if let Ok(mut v) = store().lock() {
        v.push(json!({"ts": ts, "kind": kind, "msg": msg.chars().take(4000).collect::<String>()}));
        let n = v.len();
        if n > 200 { v.drain(0..n - 200); }
    }
    eprintln!("[{kind}] {msg}");
}

pub fn list() -> Vec<Value> {
    store().lock().map(|v| v.clone()).unwrap_or_default()
}

pub fn install_panic_hook() {
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        record("panic", &info.to_string());
        old(info);
    }));
}

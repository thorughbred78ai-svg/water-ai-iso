//! AI × ISO 水資源回收中心智慧管理平台
//!
//! Rust axum 單一服務：
//! - 前端單檔 HTML（`src/index.html`）以 `include_str!` 內嵌進 binary。
//! - 原本只存在瀏覽器 localStorage 的狀態（`wai_*` key，含使用者自行輸入的
//!   Supabase 連線設定）改由後端持久化：`GET/PUT/DELETE /api/state/{key}`，
//!   每個 key 存成 `data/{key}.json`（`{"key": ..., "value": "<原始字串>"}`）。
//!   前端注入的 shim 在主程式啟動前同步還原、變更時寫回，並保留
//!   localStorage 作為 fallback（後端不可用時仍可運作）。
//! - 僅綁定 127.0.0.1；埠號由環境變數 `PORT` 控制（預設 8891），
//!   資料目錄由 `DATA_DIR` 控制（預設 `./data`）。


// 全域記憶體分配器：mimalloc（Microsoft 維護，小體積、高效能；
// 可用 --no-default-features 關閉，改回系統分配器）。
#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Path, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    net::SocketAddr,
    path::PathBuf,
    sync::Arc,
};
use tokio::sync::Mutex;

const INDEX_HTML: &str = include_str!("index.html");
const MAX_STATE_BYTES: usize = 10 * 1024 * 1024; // 單一 key 上限 10MB

#[derive(Clone)]
struct AppState {
    data_dir: Arc<PathBuf>,
    /// 序列化所有寫入，避免同 key 併發寫入互相覆蓋一半。
    write_lock: Arc<Mutex<()>>,
}

#[derive(Serialize, Deserialize)]
struct StateFile {
    key: String,
    value: String,
}

/// key 消毒：只允許英數字、底線、連字號，長度 1..=128，
/// 杜絕路徑穿越（`..`、`/`）與隱藏檔。
fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 128
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn state_path(dir: &std::path::Path, key: &str) -> PathBuf {
    dir.join(format!("{key}.json"))
}

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn healthz() -> &'static str {
    "ok"
}

/// GET /api/state — 回傳全部 key/value（前端啟動還原用）。
async fn list_state(State(st): State<AppState>) -> Response {
    let mut map = BTreeMap::new();
    let mut entries = match tokio::fs::read_dir(st.data_dir.as_ref()).await {
        Ok(e) => e,
        Err(_) => return Json(map).into_response(),
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Ok(raw) = tokio::fs::read_to_string(&path).await {
            if let Ok(sf) = serde_json::from_str::<StateFile>(&raw) {
                if valid_key(&sf.key) {
                    map.insert(sf.key, sf.value);
                }
            }
        }
    }
    Json(map).into_response()
}

/// GET /api/state/{key} — 回傳該 key 的原始字串值（text/plain）。
async fn get_state(State(st): State<AppState>, Path(key): Path<String>) -> Response {
    if !valid_key(&key) {
        return (StatusCode::BAD_REQUEST, "invalid key").into_response();
    }
    match tokio::fs::read_to_string(state_path(&st.data_dir, &key)).await {
        Ok(raw) => match serde_json::from_str::<StateFile>(&raw) {
            Ok(sf) => (
                [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
                sf.value,
            )
                .into_response(),
            Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "corrupt state file").into_response(),
        },
        Err(_) => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

/// PUT /api/state/{key} — body 為原始字串值，原子寫入 data/{key}.json。
async fn put_state(
    State(st): State<AppState>,
    Path(key): Path<String>,
    body: Bytes,
) -> Response {
    if !valid_key(&key) {
        return (StatusCode::BAD_REQUEST, "invalid key").into_response();
    }
    if body.len() > MAX_STATE_BYTES {
        return (StatusCode::PAYLOAD_TOO_LARGE, "state too large").into_response();
    }
    let value = match String::from_utf8(body.to_vec()) {
        Ok(v) => v,
        Err(_) => return (StatusCode::BAD_REQUEST, "body must be utf-8").into_response(),
    };
    let _guard = st.write_lock.lock().await;
    if let Err(e) = tokio::fs::create_dir_all(st.data_dir.as_ref()).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, format!("mkdir: {e}")).into_response();
    }
    let payload = match serde_json::to_string(&StateFile {
        key: key.clone(),
        value,
    }) {
        Ok(p) => p,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, format!("encode: {e}")).into_response(),
    };
    // 先寫暫存檔再 rename，避免中斷留下半截 JSON。
    let tmp = st.data_dir.join(format!(".{key}.tmp"));
    if let Err(e) = tokio::fs::write(&tmp, payload).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, format!("write: {e}")).into_response();
    }
    if let Err(e) = tokio::fs::rename(&tmp, state_path(&st.data_dir, &key)).await {
        let _ = tokio::fs::remove_file(&tmp).await;
        return (StatusCode::INTERNAL_SERVER_ERROR, format!("rename: {e}")).into_response();
    }
    StatusCode::NO_CONTENT.into_response()
}

/// DELETE /api/state/{key}
async fn delete_state(State(st): State<AppState>, Path(key): Path<String>) -> Response {
    if !valid_key(&key) {
        return (StatusCode::BAD_REQUEST, "invalid key").into_response();
    }
    let _guard = st.write_lock.lock().await;
    let _ = tokio::fs::remove_file(state_path(&st.data_dir, &key)).await;
    StatusCode::NO_CONTENT.into_response()
}


// ---- Batch A flagship parity: local AI gate + evidence labelling ----
// Start/stop toggles only this service's AI gate (shared Ollama untouched).
// Load/temperature: >=90C defers, >=85C downshifts (see ai_status.rs);
// unreadable load/temperature is cannot_judge, never "idle/safe".
mod ai_status;
mod mass_balance;
static AI_GATE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_status::status_json(
        AI_GATE.load(std::sync::atomic::Ordering::Relaxed)))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(true, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(false, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "schema": "tw-evidence-label/1",
        "evidence_classes": ["observed","satellite","model","registry",
                             "statistics","cannot_judge"],
        "pmtiles": "cannot_judge",
        "pmtiles_note_zh": "本套尚未整合 PMTiles 單檔圖磚，明示 cannot_judge，不假造；既有圖層/格式維持原狀",
        "pmtiles_note_en": "PMTiles single-file tiles are not integrated in this package yet: declared cannot_judge, never fabricated; existing layers/formats unchanged",
        "cannot_judge_note": "cannot_judge 不代表安全/良好；缺資料不臆測",
        "creator": "HHHuang", "license": "MIT"
    }))
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8891);
    let data_dir = PathBuf::from(std::env::var("DATA_DIR").unwrap_or_else(|_| "data".into()));
    if let Err(e) = std::fs::create_dir_all(&data_dir) {
        eprintln!("warning: cannot create data dir {}: {e}", data_dir.display());
    }

    let state = AppState {
        data_dir: Arc::new(data_dir),
        write_lock: Arc::new(Mutex::new(())),
    };

    let app = Router::new().route("/api/ai/status", axum::routing::get(ai_status_h)).route("/api/ai/start", axum::routing::post(ai_start_h)).route("/api/ai/stop", axum::routing::post(ai_stop_h)).route("/api/evidence", axum::routing::get(evidence_h)).route("/api/mass-balance/info", axum::routing::get(mass_balance::info_h)).route("/api/mass-balance/simulate", axum::routing::post(mass_balance::simulate_h)).route("/api/mass-balance/optimize", axum::routing::post(mass_balance::optimize_h))
        .route("/", get(index))
        .route("/healthz", get(healthz))
        .route("/api/state", get(list_state))
        .route(
            "/api/state/{key}",
            get(get_state).put(put_state).delete(delete_state),
        )
        .fallback(get(index))
        .layer(DefaultBodyLimit::max(MAX_STATE_BYTES))
        .with_state(state);

    let addr = service_core::resolve_bind(std::env::var("BIND_ADDR").ok().as_deref(), None, port);
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    println!("water-ai-iso listening on http://{addr}");
    if let Err(e) = axum::serve(listener, app).await { eprintln!("error: server failed: {e}"); std::process::exit(1); }
}

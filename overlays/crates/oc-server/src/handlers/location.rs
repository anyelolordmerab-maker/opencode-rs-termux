//! Location + debug handlers: the location info view, reload, and the
//! debug location inspect/evict pair (deep-map §1).

#![allow(clippy::must_use_candidate)]
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::{HeaderMap, Uri};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{json, Value};

use super::common::{no_content, resolve_location, ApiError, SharedState};

pub fn routes() -> axum::Router<SharedState> {
    axum::Router::new()
        .route("/api/debug/location", axum::routing::delete(debug_evict))
        .route("/api/debug/location", axum::routing::get(debug_list))
        .route("/api/debug/heap-dump", axum::routing::post(debug_heap_dump))
        .route("/api/location", axum::routing::get(get))
        .route("/api/location/reload", axum::routing::post(reload))
}

#[derive(Debug, Deserialize)]
struct HeapDumpQuery {
    #[serde(default)]
    directory: Option<String>,
    #[serde(default)]
    global: bool,
}

fn process_memory() -> Value {
    let statm = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
    let mut fields = statm.split_whitespace();
    let total = fields.next().and_then(|value| value.parse::<u64>().ok()).unwrap_or(0);
    let resident = fields.next().and_then(|value| value.parse::<u64>().ok()).unwrap_or(0);
    let page = 4096_u64;
    json!({
        "rss": resident.saturating_mul(page),
        "heapTotal": total.saturating_mul(page),
        "heapUsed": resident.saturating_mul(page),
        "external": 0,
        "arrayBuffers": 0,
    })
}

async fn debug_heap_dump(
    State(state): State<SharedState>,
    Query(query): Query<HeapDumpQuery>,
) -> Result<Response, ApiError> {
    let directory = match query.directory {
        Some(directory) => std::path::PathBuf::from(directory),
        None => state.engine.data_root.join("heap"),
    };
    if !directory.is_absolute() {
        return Err(ApiError::invalid_request(
            "directory must be an absolute path for debug.heap.dump",
        ));
    }
    let _ = query.global; // accepted for wire compatibility; dumps are per-user.
    if let Err(error) = std::fs::create_dir_all(&directory) {
        crate::errors::debug_cause("debug:heap_dump:mkdir", &error);
        return Err(ApiError::unknown());
    }
    let pid = std::process::id();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let path = directory.join(format!("opencode-heap-{pid}-{stamp}.json"));
    let memory = process_memory();
    let dump = json!({
        "pid": pid,
        "memory": memory,
        "note": "Rust process memory summary; not a V8 .heapsnapshot",
    });
    match serde_json::to_vec_pretty(&dump) {
        Ok(bytes) => {
            if let Err(error) = std::fs::write(&path, bytes) {
                crate::errors::debug_cause("debug:heap_dump:write", &error);
                return Err(ApiError::unknown());
            }
        }
        Err(error) => {
            crate::errors::debug_cause("debug:heap_dump:encode", &error);
            return Err(ApiError::unknown());
        }
    }
    Ok(axum::Json(json!({
        "path": path.to_string_lossy(),
        "pid": pid,
        "memory": memory,
    }))
    .into_response())
}

async fn get(
    State(state): State<SharedState>,
    uri: Uri,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let location = resolve_location(&state, uri.query().unwrap_or_default(), &headers)?;
    // Info read (v2 `Location.Service` info path): project identity is
    // resolved WITHOUT assembling the service graph — no boot cascade, no
    // watcher-driven service init. The location is only *tracked* for
    // config watching.
    let projects = Arc::new(oc_core::project::SqliteProjectStore::new((*state.engine.db).clone()));
    let resolver = oc_core::project::Resolver::new(projects, Arc::new(oc_core::project::NoEvents));
    let project = resolver.resolve(location.as_path()).await;
    crate::announce::note_tracked(&state, &location);
    Ok(axum::Json(json!({
        "directory": location.as_path().to_string_lossy(),
        "project": {
            "id": project.id,
            // G-77 — project.ts:358-362 + location.ts:43-44: `directory`
            // is this checkout's directory (resolve input / worktree);
            // `canonical` is the main-worktree realpath. They differ for
            // linked worktrees and symlinked checkouts.
            "directory": project.directory.to_string_lossy(),
            "canonical": project.canonical.to_string_lossy(),
        },
    }))
    .into_response())
}

async fn reload(State(state): State<SharedState>) -> Result<Response, ApiError> {
    // Reload: shut every tracked location down and rebuild it — v2
    // responds once the replacement services have settled. The announce
    // layer owns the frame choreography (project activate → shutdown →
    // rebuild → service frames).
    let mut seen = std::collections::BTreeSet::new();
    let mut targets = Vec::new();
    for location in crate::announce::tracked_locations(&state) {
        if seen.insert(location.directory.display().to_string()) {
            targets.push(location);
        }
    }
    for location in state.engine.live_locations() {
        if seen.insert(location.directory.display().to_string()) {
            targets.push(location);
        }
    }
    for location in targets {
        crate::announce::reload_location(&state, &location).await;
    }
    Ok(no_content())
}

async fn debug_list(State(state): State<SharedState>) -> Result<Response, ApiError> {
    let data: Vec<Value> = state
        .engine
        .live_locations()
        .iter()
        .map(|location| json!({ "directory": location.as_path().to_string_lossy() }))
        .collect();
    Ok(axum::Json(Value::Array(data)).into_response())
}

async fn debug_evict(
    State(state): State<SharedState>,
    uri: Uri,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let location = resolve_location(&state, uri.query().unwrap_or_default(), &headers)?;
    state.engine.invalidate(&location).await;
    Ok(no_content())
}

//! Experimental spaces: revisioned key/value sync (2.4.3 `Space` protocol).
//!
//! Durable state lives in `$XDG_DATA_HOME/opencode/experimental/space.json`.
//! Revisions are monotonic per space and cursors are epoch-scoped, so a
//! `space.reset` invalidates every saved cursor and the next sync returns a
//! snapshot, exactly like the TypeScript server.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

use super::common::{no_content, ApiError, SharedState};

const MAX_CHANGES: usize = 1024;
const MAX_SPACES: usize = 100;
const MAX_VALUE_BYTES: usize = 1024 * 1024;
const PAGE_KEYS: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct KeyState {
    revision: u64,
    /// `None` is a tombstone: the key was deleted at `revision`.
    value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct SpaceState {
    revision: u64,
    keys: BTreeMap<String, KeyState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceDb {
    epoch: String,
    spaces: BTreeMap<String, SpaceState>,
    /// Live subscriptions per stream. Not persisted: they describe connected
    /// clients, so they die with the server instance.
    #[serde(skip)]
    subscriptions: BTreeMap<String, BTreeMap<String, u64>>,
}

impl Default for SpaceDb {
    fn default() -> Self {
        Self {
            epoch: new_epoch(),
            spaces: BTreeMap::new(),
            subscriptions: BTreeMap::new(),
        }
    }
}

fn new_epoch() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}

fn store_path() -> PathBuf {
    let base = std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            std::env::var("HOME")
                .map(|home| PathBuf::from(home).join(".local/share"))
                .unwrap_or_else(|_| PathBuf::from("/tmp"))
        });
    base.join("opencode/experimental/space.json")
}

/// Load the durable store once, when the server instance is built.
#[must_use]
pub fn load() -> SpaceDb {
    std::fs::read_to_string(store_path())
        .ok()
        .and_then(|text| serde_json::from_str::<SpaceDb>(&text).ok())
        .unwrap_or_default()
}

impl SpaceDb {
    /// Atomically persist the store (tmp + rename).
    pub fn persist(&self) {
        let path = store_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_vec(self) {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(tmp, &path);
            }
        }
    }
}

fn invalid(message: &str) -> ApiError {
    ApiError::new(
        StatusCode::BAD_REQUEST,
        json!({ "_tag": "InvalidRequestError", "message": message }),
    )
}

fn valid_name(name: &str) -> bool {
    (1..=128).contains(&name.len())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn hex(text: &str) -> String {
    text.bytes().map(|byte| format!("{byte:02x}")).collect()
}

fn unhex(text: &str) -> Option<String> {
    if text.len() % 2 != 0 {
        return None;
    }
    let mut out = String::new();
    for pair in text.as_bytes().chunks(2) {
        let high = (pair[0] as char).to_digit(16)?;
        let low = (pair[1] as char).to_digit(16)?;
        out.push(char::from((high * 16 + low) as u8));
    }
    Some(out)
}

/// Cursor layout: `1.<epoch>.<revision>.<hex after-key>.<hex space>.<kind>`.
///
/// Pagination is **key-based**, not offset-based: a concurrent insert must not
/// shift the window and make a client skip an entry. `revision` is the
/// watermark: a snapshot stays a snapshot until drained, then the final cursor
/// is a delta from the watermark, so later writes are delivered exactly once.
#[derive(Debug, Clone)]
struct Cursor {
    epoch: String,
    revision: u64,
    after: Option<String>,
    space: String,
    snapshot: bool,
}

fn encode_cursor(cursor: &Cursor) -> String {
    format!(
        "1.{}.{}.{}.{}.{}",
        cursor.epoch,
        cursor.revision,
        hex(cursor.after.as_deref().unwrap_or("")),
        hex(&cursor.space),
        if cursor.snapshot { "snapshot" } else { "delta" }
    )
}

fn decode_cursor(text: &str) -> Option<Cursor> {
    let mut parts = text.split('.');
    if parts.next()? != "1" {
        return None;
    }
    let epoch = parts.next()?.to_owned();
    let revision = parts.next()?.parse().ok()?;
    let after = unhex(parts.next()?).filter(|key| !key.is_empty());
    let space = unhex(parts.next()?)?;
    let snapshot = match parts.next()? {
        "snapshot" => true,
        "delta" => false,
        _ => return None,
    };
    Some(Cursor {
        epoch,
        revision,
        after,
        space,
        snapshot,
    })
}

#[derive(Debug, Deserialize)]
struct Change {
    space: String,
    key: String,
    value: Option<String>,
}

#[derive(Debug, Deserialize)]
struct WritePayload {
    changes: Vec<Change>,
}

#[derive(Debug, Deserialize)]
struct SyncSpace {
    space: String,
    #[serde(default)]
    cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SyncPayload {
    spaces: Vec<SyncSpace>,
}

#[derive(Debug, Deserialize)]
struct StreamSpaces {
    stream: String,
    spaces: Vec<Value>,
}

pub fn routes() -> axum::Router<SharedState> {
    axum::Router::new()
        .route("/api/experimental/space", axum::routing::get(list_spaces))
        .route("/api/experimental/space/write", axum::routing::post(write))
        .route("/api/experimental/space/sync", axum::routing::post(sync))
        .route(
            "/api/experimental/space/subscribe",
            axum::routing::post(subscribe),
        )
        .route(
            "/api/experimental/space/unsubscribe",
            axum::routing::post(unsubscribe),
        )
        .route("/api/experimental/space/reset", axum::routing::post(reset))
}

async fn list_spaces(State(state): State<SharedState>) -> Result<Response, ApiError> {
    let guard = state.spaces.lock();
    let data: Vec<Value> = guard
        .spaces
        .iter()
        .map(|(name, state)| json!({ "space": name, "revision": state.revision }))
        .collect();
    Ok(axum::Json(json!({ "data": data })).into_response())
}

async fn write(
    State(state): State<SharedState>,
    axum::Json(payload): axum::Json<WritePayload>,
) -> Result<Response, ApiError> {
    if payload.changes.is_empty() || payload.changes.len() > MAX_CHANGES {
        return Err(invalid("changes must contain 1 to 1024 entries"));
    }
    let mut total = 0usize;
    for change in &payload.changes {
        if !valid_name(&change.space) {
            return Err(invalid("invalid space name"));
        }
        if change.key.is_empty() || change.key.len() > 1024 {
            return Err(invalid("invalid key"));
        }
        if let Some(value) = &change.value {
            total += value.len();
        }
    }
    if total > MAX_VALUE_BYTES {
        return Err(invalid("values exceed 1 MiB"));
    }

    let mut guard = state.spaces.lock();
    let epoch = guard.epoch.clone();
    let mut order: Vec<String> = Vec::new();
    for change in &payload.changes {
        let state = guard.spaces.entry(change.space.clone()).or_default();
        state.revision += 1;
        let revision = state.revision;
        state.keys.insert(
            change.key.clone(),
            KeyState {
                revision,
                value: change.value.clone(),
            },
        );
        if !order.contains(&change.space) {
            order.push(change.space.clone());
        }
    }
    let spaces: Vec<Value> = order
        .iter()
        .filter_map(|name| {
            guard.spaces.get(name).map(|state| {
                json!({
                    "space": name,
                    "revision": state.revision,
                    "cursor": encode_cursor(&Cursor {
                        epoch: epoch.clone(),
                        revision: state.revision,
                        after: None,
                        space: name.clone(),
                        snapshot: false,
                    }),
                })
            })
        })
        .collect();
    guard.persist();
    Ok(axum::Json(json!({ "spaces": spaces })).into_response())
}

async fn sync(
    State(state): State<SharedState>,
    axum::Json(payload): axum::Json<SyncPayload>,
) -> Result<Response, ApiError> {
    if payload.spaces.is_empty() || payload.spaces.len() > MAX_SPACES {
        return Err(invalid("spaces must contain 1 to 100 entries"));
    }
    let mut seen = BTreeMap::new();
    for entry in &payload.spaces {
        if !valid_name(&entry.space) {
            return Err(invalid("invalid space name"));
        }
        seen.insert(entry.space.clone(), entry.cursor.clone());
    }

    let guard = state.spaces.lock();
    let mut budget = PAGE_KEYS;
    let mut pages = Vec::new();
    for (space, cursor) in seen {
        if budget == 0 {
            break;
        }
        let empty = SpaceState::default();
        let state = guard.spaces.get(&space).unwrap_or(&empty);
        let decoded = cursor.as_deref().and_then(decode_cursor).filter(|cursor| {
            cursor.epoch == guard.epoch
                && cursor.space == space
                && cursor.revision <= state.revision
        });

        // Valid delta cursor: continue from its watermark. Valid snapshot
        // cursor: keep scanning by key. Anything else starts a snapshot at
        // the current revision.
        let (is_snapshot, watermark, after) = match &decoded {
            Some(cursor) => (cursor.snapshot, cursor.revision, cursor.after.clone()),
            None => (true, state.revision, None),
        };

        let mut entries: Vec<(String, String)> = Vec::new();
        let mut deleted: Vec<String> = Vec::new();
        for (key, value) in &state.keys {
            if after.as_deref().is_some_and(|after| key.as_str() <= after) {
                continue;
            }
            if is_snapshot {
                if let Some(text) = &value.value {
                    entries.push((key.clone(), text.clone()));
                }
            } else if value.revision > watermark {
                match &value.value {
                    Some(text) => entries.push((key.clone(), text.clone())),
                    None => deleted.push(key.clone()),
                }
            }
        }
        let total = entries.len() + deleted.len();
        let take = total.min(budget);
        budget -= take;
        let last_key = if take == 0 {
            after.clone()
        } else if take <= entries.len() {
            Some(entries[take - 1].0.clone())
        } else {
            Some(deleted[take - entries.len() - 1].clone())
        };
        let more = take < total;

        let mut page_entries = Vec::new();
        let mut page_deleted = Vec::new();
        for (key, value) in entries.iter().take(take) {
            page_entries.push(json!({ "key": key, "value": value }));
        }
        if !is_snapshot {
            for key in deleted.iter().take(take.saturating_sub(page_entries.len())) {
                page_deleted.push(json!(key));
            }
        }

        let cursor_out = if more {
            encode_cursor(&Cursor {
                epoch: guard.epoch.clone(),
                revision: watermark,
                after: last_key,
                space: space.clone(),
                snapshot: is_snapshot,
            })
        } else {
            // Drained: next sync is a delta from the watermark (snapshot) or
            // from the current revision (delta). The lock makes this stable.
            encode_cursor(&Cursor {
                epoch: guard.epoch.clone(),
                revision: if is_snapshot {
                    watermark
                } else {
                    state.revision
                },
                after: None,
                space: space.clone(),
                snapshot: false,
            })
        };
        let mut page = json!({
            "type": if is_snapshot { "snapshot" } else { "delta" },
            "space": space,
            "epoch": guard.epoch,
            "revision": state.revision,
            "entries": page_entries,
            "cursor": cursor_out,
        });
        if !is_snapshot {
            page["deleted"] = json!(page_deleted);
        }
        if more {
            page["next"] = json!(cursor_out);
        }
        pages.push(page);
    }
    Ok(axum::Json(json!({ "pages": pages })).into_response())
}

async fn subscribe(
    State(state): State<SharedState>,
    axum::Json(payload): axum::Json<StreamSpaces>,
) -> Result<Response, ApiError> {
    if payload.spaces.is_empty() || payload.spaces.len() > MAX_SPACES {
        return Err(invalid("spaces must contain 1 to 100 entries"));
    }
    let mut guard = state.spaces.lock();
    let epoch = guard.epoch.clone();
    let stream = guard.subscriptions.entry(payload.stream).or_default();
    for entry in &payload.spaces {
        let Some(space) = entry.get("space").and_then(Value::as_str) else {
            return Err(invalid("invalid space"));
        };
        if !valid_name(space) {
            return Err(invalid("invalid space name"));
        }
        let revision = entry
            .get("cursor")
            .and_then(Value::as_str)
            .and_then(decode_cursor)
            .filter(|cursor| cursor.epoch == epoch && cursor.space == space)
            .map(|cursor| cursor.revision)
            .unwrap_or(0);
        stream.insert(space.to_owned(), revision);
    }
    Ok(no_content())
}

async fn unsubscribe(
    State(state): State<SharedState>,
    axum::Json(payload): axum::Json<StreamSpaces>,
) -> Result<Response, ApiError> {
    if payload.spaces.is_empty() || payload.spaces.len() > MAX_SPACES {
        return Err(invalid("spaces must contain 1 to 100 entries"));
    }
    let mut guard = state.spaces.lock();
    let stream = guard.subscriptions.entry(payload.stream).or_default();
    for entry in &payload.spaces {
        if let Some(space) = entry.as_str() {
            stream.remove(space);
        }
    }
    Ok(no_content())
}

async fn reset(State(state): State<SharedState>) -> Result<Response, ApiError> {
    let mut guard = state.spaces.lock();
    guard.epoch = new_epoch();
    guard.persist();
    guard.subscriptions.clear();
    Ok(no_content())
}

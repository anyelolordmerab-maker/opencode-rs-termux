//! Push notification state (2.4.3 `Push` protocol).
//!
//! Durable settings, devices and per-session bells under
//! `$XDG_DATA_HOME/opencode/experimental/push.json`. Delivering through APNs /
//! FCM is a separate subsystem; this module owns the exact HTTP contract the
//! phone talks to (levels `all|attention|none`, device UUIDs, bells, settings).

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

use super::common::{no_content, ApiError, SharedState};

const LEVELS: [&str; 3] = ["all", "attention", "none"];
const PLATFORMS: [&str; 2] = ["android", "ios"];

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn store_path() -> PathBuf {
    let base = std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            std::env::var("HOME")
                .map(|home| PathBuf::from(home).join(".local/share"))
                .unwrap_or_else(|_| PathBuf::from("/tmp"))
        });
    base.join("opencode/experimental/push.json")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Bell {
    level: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Settings {
    paused: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DeviceSettings {
    default: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Time {
    created: u64,
    updated: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Device {
    id: String,
    name: String,
    platform: String,
    #[serde(rename = "expiresAt")]
    expires_at: u64,
    settings: DeviceSettings,
    paused: bool,
    sessions: BTreeMap<String, Bell>,
    time: Time,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushDb {
    server_key: String,
    settings: Settings,
    devices: BTreeMap<String, Device>,
    sessions: BTreeMap<String, Bell>,
}

impl Default for PushDb {
    fn default() -> Self {
        Self {
            server_key: new_server_key(),
            settings: Settings {
                paused: false,
                until: None,
            },
            devices: BTreeMap::new(),
            sessions: BTreeMap::new(),
        }
    }
}

/// A stable 32-byte key rendered as lowercase hex. The relay handshake that
/// consumes it is a separate subsystem; the value must be stable per store.
fn new_server_key() -> String {
    let mut bytes = [0u8; 32];
    if let Ok(mut file) = std::fs::File::open("/dev/urandom") {
        use std::io::Read;
        let _ = file.read_exact(&mut bytes);
    }
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Load the durable store once, when the server instance is built.
#[must_use]
pub fn load() -> PushDb {
    std::fs::read_to_string(store_path())
        .ok()
        .and_then(|text| serde_json::from_str::<PushDb>(&text).ok())
        .unwrap_or_default()
}

impl PushDb {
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

fn not_found(id: &str) -> ApiError {
    ApiError::new(
        StatusCode::NOT_FOUND,
        json!({
            "_tag": "PushDeviceNotFoundError",
            "message": format!("Push device {id} not found"),
        }),
    )
}

fn valid_device_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (index, byte) in bytes.iter().enumerate() {
        let expected_dash = matches!(index, 8 | 13 | 18 | 23);
        if expected_dash {
            if *byte != b'-' {
                return false;
            }
        } else if !byte.is_ascii_digit() && !(b'a'..=b'f').contains(byte) {
            return false;
        }
    }
    true
}

fn level(body: &Value) -> Result<String, ApiError> {
    let value = body
        .get("level")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("level: Required"))?;
    if !LEVELS.contains(&value) {
        return Err(invalid("level: Invalid"));
    }
    Ok(value.to_owned())
}

fn bell(body: &Value) -> Result<Bell, ApiError> {
    Ok(Bell {
        level: level(body)?,
        until: body.get("until").and_then(Value::as_u64),
    })
}

fn settings(body: &Value) -> Result<Settings, ApiError> {
    let paused = body
        .get("paused")
        .and_then(Value::as_bool)
        .ok_or_else(|| invalid("paused: Required"))?;
    Ok(Settings {
        paused,
        until: body.get("until").and_then(Value::as_u64),
    })
}

fn device_settings(body: &Value) -> Result<DeviceSettings, ApiError> {
    let default = body
        .get("default")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("settings.default: Required"))?;
    if !LEVELS.contains(&default) {
        return Err(invalid("settings.default: Invalid"));
    }
    Ok(DeviceSettings {
        default: default.to_owned(),
    })
}

pub fn routes() -> axum::Router<SharedState> {
    axum::Router::new()
        .route("/api/experimental/push", axum::routing::get(info))
        .route(
            "/api/experimental/push/device/:deviceID",
            axum::routing::put(register)
                .patch(patch_device)
                .delete(delete_device),
        )
        .route(
            "/api/experimental/push/device/:deviceID/session/:sessionID",
            axum::routing::put(device_bell).delete(clear_device_bell),
        )
        .route(
            "/api/experimental/push/session/:sessionID",
            axum::routing::put(session_bell).delete(clear_session_bell),
        )
        .route(
            "/api/experimental/push/settings",
            axum::routing::put(update_settings),
        )
}

async fn info(State(state): State<SharedState>) -> Result<Response, ApiError> {
    let guard = state.push.lock();
    let devices: Vec<&Device> = guard.devices.values().collect();
    Ok(axum::Json(json!({
        "data": {
            "settings": guard.settings,
            "devices": devices,
            "sessions": guard.sessions,
        }
    }))
    .into_response())
}

async fn register(
    State(state): State<SharedState>,
    Path(params): Path<BTreeMap<String, String>>,
    axum::Json(body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let id = params
        .get("deviceID")
        .cloned()
        .ok_or_else(|| invalid("deviceID: Required"))?;
    if !valid_device_id(&id) {
        return Err(invalid("deviceID: Invalid"));
    }
    let callback = body
        .get("callbackURL")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("callbackURL: Required"))?;
    if callback.is_empty() {
        return Err(invalid("callbackURL: Required"));
    }
    let expires_at = body
        .get("expiresAt")
        .and_then(Value::as_u64)
        .ok_or_else(|| invalid("expiresAt: Required"))?;
    let public_key = body
        .get("publicKey")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("publicKey: Required"))?;
    if public_key.is_empty() {
        return Err(invalid("publicKey: Required"));
    }
    let platform = body
        .get("platform")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("platform: Required"))?;
    if !PLATFORMS.contains(&platform) {
        return Err(invalid("platform: Invalid"));
    }
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("name: Required"))?;
    let device_settings = match body.get("settings") {
        Some(value) => device_settings(value)?,
        None => DeviceSettings {
            default: "all".to_owned(),
        },
    };

    let mut guard = state.push.lock();
    let created = guard
        .devices
        .get(&id)
        .map(|device| device.time.created)
        .unwrap_or_else(now_ms);
    let sessions = guard
        .devices
        .get(&id)
        .map(|device| device.sessions.clone())
        .unwrap_or_default();
    guard.devices.insert(
        id.clone(),
        Device {
            id: id.clone(),
            name: name.to_owned(),
            platform: platform.to_owned(),
            expires_at,
            settings: device_settings,
            paused: false,
            sessions,
            time: Time {
                created,
                updated: now_ms(),
            },
        },
    );
    let server_key = guard.server_key.clone();
    guard.persist();
    Ok(axum::Json(json!({ "data": { "publicKey": server_key } })).into_response())
}

async fn patch_device(
    State(state): State<SharedState>,
    Path(params): Path<BTreeMap<String, String>>,
    axum::Json(body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let id = params
        .get("deviceID")
        .cloned()
        .ok_or_else(|| invalid("deviceID: Required"))?;
    if !valid_device_id(&id) {
        return Err(invalid("deviceID: Invalid"));
    }
    let mut guard = state.push.lock();
    let Some(device) = guard.devices.get_mut(&id) else {
        return Err(not_found(&id));
    };
    if let Some(paused) = body.get("paused").and_then(Value::as_bool) {
        device.paused = paused;
    }
    if let Some(value) = body.get("settings") {
        device.settings = device_settings(value)?;
    }
    device.time.updated = now_ms();
    let device = device.clone();
    guard.persist();
    Ok(axum::Json(json!({ "data": device })).into_response())
}

async fn delete_device(
    State(state): State<SharedState>,
    Path(params): Path<BTreeMap<String, String>>,
) -> Result<Response, ApiError> {
    let id = params
        .get("deviceID")
        .cloned()
        .ok_or_else(|| invalid("deviceID: Required"))?;
    let mut guard = state.push.lock();
    guard.devices.remove(&id);
    guard.persist();
    Ok(no_content())
}

async fn device_bell(
    State(state): State<SharedState>,
    Path(params): Path<BTreeMap<String, String>>,
    axum::Json(body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let device_id = params
        .get("deviceID")
        .cloned()
        .ok_or_else(|| invalid("deviceID: Required"))?;
    let session_id = params
        .get("sessionID")
        .cloned()
        .ok_or_else(|| invalid("sessionID: Required"))?;
    let bell = bell(&body)?;
    let mut guard = state.push.lock();
    let Some(device) = guard.devices.get_mut(&device_id) else {
        return Err(not_found(&device_id));
    };
    device.sessions.insert(session_id, bell.clone());
    device.time.updated = now_ms();
    guard.persist();
    Ok(axum::Json(json!({ "data": bell })).into_response())
}

async fn clear_device_bell(
    State(state): State<SharedState>,
    Path(params): Path<BTreeMap<String, String>>,
) -> Result<Response, ApiError> {
    let device_id = params
        .get("deviceID")
        .cloned()
        .ok_or_else(|| invalid("deviceID: Required"))?;
    let session_id = params
        .get("sessionID")
        .cloned()
        .ok_or_else(|| invalid("sessionID: Required"))?;
    let mut guard = state.push.lock();
    if let Some(device) = guard.devices.get_mut(&device_id) {
        device.sessions.remove(&session_id);
        device.time.updated = now_ms();
    }
    guard.persist();
    Ok(no_content())
}

async fn session_bell(
    State(state): State<SharedState>,
    Path(params): Path<BTreeMap<String, String>>,
    axum::Json(body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let session_id = params
        .get("sessionID")
        .cloned()
        .ok_or_else(|| invalid("sessionID: Required"))?;
    let bell = bell(&body)?;
    let mut guard = state.push.lock();
    guard.sessions.insert(session_id, bell.clone());
    guard.persist();
    Ok(axum::Json(json!({ "data": bell })).into_response())
}

async fn clear_session_bell(
    State(state): State<SharedState>,
    Path(params): Path<BTreeMap<String, String>>,
) -> Result<Response, ApiError> {
    let session_id = params
        .get("sessionID")
        .cloned()
        .ok_or_else(|| invalid("sessionID: Required"))?;
    let mut guard = state.push.lock();
    guard.sessions.remove(&session_id);
    guard.persist();
    Ok(no_content())
}

async fn update_settings(
    State(state): State<SharedState>,
    axum::Json(body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let settings = settings(&body)?;
    let mut guard = state.push.lock();
    guard.settings = settings.clone();
    guard.persist();
    Ok(axum::Json(json!({ "data": settings })).into_response())
}

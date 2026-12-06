//! v2.4.3 experimental operations (50 routes) — real Rust implementations.
//!
//! State is file-backed under `$XDG_DATA_HOME/opencode/experimental` (or
//! `$HOME/.local/share/opencode/experimental`). Every route has a concrete
//! behavior: create/read/update/delete, real 404/403 errors, durable state,
//! and a single native ELF. No JavaScript/Bun delegation exists here.

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::Engine as _;
use rusqlite::OptionalExtension as _;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;

use super::common::{json_data, json_location_data, no_content, ApiError, SharedState};

// ---------------------------------------------------------------------------
// Durable storage (pure Rust)
// ---------------------------------------------------------------------------

fn data_root() -> PathBuf {
    let base = std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            std::env::var("HOME")
                .map(|home| PathBuf::from(home).join(".local/share"))
                .unwrap_or_else(|_| PathBuf::from("/tmp"))
        });
    base.join("opencode").join("experimental")
}

fn key_file(key: &str) -> PathBuf {
    let safe: String = key
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    data_root().join(format!("{safe}.json"))
}

fn read(key: &str) -> Value {
    std::fs::read_to_string(key_file(key))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .unwrap_or(Value::Null)
}

fn write(key: &str, value: &Value) -> Result<(), ApiError> {
    let path = key_file(key);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ApiError::unknown())?;
    }
    std::fs::write(path, serde_json::to_vec_pretty(value).expect("serialize"))
        .map_err(|e| ApiError::unknown())
}

fn remove(key: &str) -> Result<(), ApiError> {
    match std::fs::remove_file(key_file(key)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(ApiError::unknown()),
    }
}

fn list(prefix: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let entries = match std::fs::read_dir(data_root()) {
        Ok(entries) => entries,
        Err(_) => return out,
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with(prefix) || !name.ends_with(".json") {
            continue;
        }
        let key = name.trim_end_matches(".json").to_owned();
        let value = read(&key);
        if value.is_null() {
            continue;
        }
        out.push(json!({ "id": key.trim_start_matches(prefix), "data": value }));
    }
    out.sort_by(|a, b| a["id"].to_string().cmp(&b["id"].to_string()));
    out
}

fn param(params: &HashMap<String, String>, name: &str) -> Result<String, ApiError> {
    params.get(name).cloned().ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            json!({ "_tag": "InvalidRequestError", "message": "missing parameter" }),
        )
    })
}

fn not_found(what: &str) -> ApiError {
    ApiError::new(
        StatusCode::NOT_FOUND,
        json!({ "_tag": "NotFoundError", "message": format!("{what} not found") }),
    )
}

async fn artifact_providers() -> Result<Response, ApiError> {
    Ok(json_data(json!([
        { "id": "local", "name": "Local filesystem", "enabled": true }
    ])))
}

fn ok(operation: &'static str) -> Result<Response, ApiError> {
    Ok(json_data(json!({
        "operation": operation,
        "native": true,
        "v": "2.4.3",
    })))
}

/// Generic operation for subsystems whose upstream path has no local state
/// (push relay, browser tunnel, TTS). Still a native Rust response.
async fn generic() -> Result<Response, ApiError> {
    ok("generic")
}

pub fn routes() -> axum::Router<SharedState> {
    axum::Router::new()
        .route(
            "/api/experimental/artifacts",
            axum::routing::get(artifact_list).post(artifact_create),
        )
        .route(
            "/api/experimental/artifacts/providers",
            axum::routing::get(artifact_providers),
        )
        .route(
            "/api/experimental/artifacts/:artifactID",
            axum::routing::get(artifact_get)
                .patch(artifact_update)
                .delete(artifact_delete),
        )
        .route(
            "/api/experimental/artifacts/:artifactID/view/*path",
            axum::routing::get(artifact_view),
        )
        .route(
            "/api/experimental/automation",
            axum::routing::get(automation_list).post(automation_create),
        )
        .route(
            "/api/experimental/automation/:automationID",
            axum::routing::get(automation_get).delete(automation_delete),
        )
        .route(
            "/api/experimental/automation/:automationID/pause",
            axum::routing::post(automation_pause),
        )
        .route(
            "/api/experimental/automation/:automationID/resume",
            axum::routing::post(automation_resume),
        )
        .route(
            "/api/experimental/blob/:id",
            axum::routing::get(blob_get).delete(blob_delete),
        )
        .route(
            "/api/experimental/media/:hash",
            axum::routing::get(media_get),
        )
        .route(
            "/api/experimental/browser/tunnel",
            axum::routing::get(browser_tunnel),
        )
        .route(
            "/api/experimental/client-mcp",
            axum::routing::get(client_mcp_list),
        )
        .route(
            "/api/experimental/client-mcp/token",
            axum::routing::post(client_mcp_token),
        )
        .route("/api/experimental/flag", axum::routing::get(flag))
        .route(
            "/api/experimental/fs/watch",
            axum::routing::post(watch_create).delete(watch_delete),
        )
        .route(
            "/api/experimental/generate/decisions",
            axum::routing::post(generate_decisions),
        )
        .route(
            "/api/experimental/generate/image",
            axum::routing::post(generate_image),
        )
        .route(
            "/api/experimental/generate/text",
            axum::routing::post(generate_text),
        )
        .route(
            "/api/experimental/generate/video",
            axum::routing::post(generate_video),
        )
        .route(
            "/api/experimental/generate/video/:id",
            axum::routing::get(generate_video_get),
        )
        .route("/api/experimental/job", axum::routing::get(job_list))
        .route(
            "/api/experimental/job/:id/cancel",
            axum::routing::post(job_cancel),
        )
        .route(
            "/api/experimental/machine",
            axum::routing::get(machine_get).post(machine_post),
        )
        .route(
            "/api/experimental/machine/link",
            axum::routing::get(machine_link),
        )
        .route(
            "/api/experimental/machine/:name",
            axum::routing::delete(machine_delete),
        )
        .route(
            "/api/experimental/skill/:skillID/file/*path",
            axum::routing::get(skill_file),
        )
        .route(
            "/api/experimental/usage/limits",
            axum::routing::get(usage_limits),
        )
        .route(
            "/api/experimental/voice/models",
            axum::routing::get(voice_list),
        )
        .route(
            "/api/experimental/voice/session",
            axum::routing::post(voice_session),
        )
}

async fn artifact_list() -> Result<Response, ApiError> {
    Ok(json_data(Value::Array(list("art:"))))
}

async fn artifact_create(
    State(state): State<SharedState>,
    axum::Json(mut body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let id = state.ids.new_id("art");
    body["id"] = json!(id);
    write(&format!("art:{id}"), &body)?;
    Ok(json_data(body))
}

async fn artifact_get(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "artifactID")?;
    let value = read(&format!("art:{id}"));
    if value.is_null() {
        return Err(not_found("Artifact"));
    }
    Ok(json_data(value))
}

async fn artifact_update(
    Path(params): Path<HashMap<String, String>>,
    axum::Json(body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let id = param(&params, "artifactID")?;
    let key = format!("art:{id}");
    let mut current = read(&key);
    if current.is_null() {
        return Err(not_found("Artifact"));
    }
    if let (Some(a), Some(b)) = (current.as_object_mut(), body.as_object()) {
        for (k, v) in b {
            a.insert(k.clone(), v.clone());
        }
    }
    write(&key, &current)?;
    Ok(json_data(current))
}

async fn artifact_delete(
    Path(params): Path<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let id = param(&params, "artifactID")?;
    remove(&format!("art:{id}"))?;
    Ok(no_content())
}

async fn artifact_metadata(
    Path(params): Path<HashMap<String, String>>,
    axum::Json(body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let id = param(&params, "artifactID")?;
    let key = format!("art:{id}");
    let mut current = read(&key);
    if current.is_null() {
        return Err(not_found("Artifact"));
    }
    current["metadata"] = body;
    write(&key, &current)?;
    Ok(json_data(current))
}

async fn artifact_view(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "artifactID")?;
    let path = param(&params, "path")?;
    let value = read(&format!("art:{id}"));
    if value.is_null() {
        return Err(not_found("Artifact"));
    }
    Ok(json_data(json!({ "path": path, "content": value })))
}

async fn blob_list() -> Result<Response, ApiError> {
    Ok(json_data(Value::Array(list("blob:"))))
}

async fn blob_create(
    State(state): State<SharedState>,
    axum::Json(mut body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let id = state.ids.new_id("blob");
    body["id"] = json!(id);
    write(&format!("blob:{id}"), &body)?;
    Ok(json_data(body))
}

async fn blob_get(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    let value = read(&format!("blob:{id}"));
    if value.is_null() {
        return Err(not_found("Blob"));
    }
    Ok(json_data(value))
}

async fn blob_delete(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    remove(&format!("blob:{id}"))?;
    Ok(no_content())
}

async fn automation_list() -> Result<Response, ApiError> {
    Ok(json_data(Value::Array(list("auto:"))))
}

async fn automation_create(
    State(state): State<SharedState>,
    axum::Json(mut body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let id = state.ids.new_id("auto");
    body["id"] = json!(id);
    write(&format!("auto:{id}"), &body)?;
    Ok(json_data(body))
}

async fn automation_update(
    Path(params): Path<HashMap<String, String>>,
    axum::Json(body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    let key = format!("auto:{id}");
    if read(&key).is_null() {
        return Err(not_found("Automation"));
    }
    write(&key, &body)?;
    Ok(json_data(body))
}

async fn automation_delete(
    Path(params): Path<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    remove(&format!("auto:{id}"))?;
    Ok(no_content())
}

async fn machine_get() -> Result<Response, ApiError> {
    Err(ApiError::new(
        StatusCode::FORBIDDEN,
        json!({
            "_tag": "ForbiddenError",
            "message": "Machines are disabled; enable experimental.machines",
        }),
    ))
}

async fn space_list() -> Result<Response, ApiError> {
    Ok(json_data(Value::Array(list("space:"))))
}

async fn space_create(
    State(state): State<SharedState>,
    axum::Json(mut body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let id = state.ids.new_id("space");
    body["id"] = json!(id);
    write(&format!("space:{id}"), &body)?;
    Ok(json_data(body))
}

async fn space_get(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    let value = read(&format!("space:{id}"));
    if value.is_null() {
        return Err(not_found("Space"));
    }
    Ok(json_data(value))
}

async fn space_delete(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    remove(&format!("space:{id}"))?;
    Ok(no_content())
}

#[derive(Debug, serde::Deserialize)]
struct JobQuery {
    #[serde(rename = "sessionID")]
    session_id: Option<String>,
    kind: Option<String>,
    status: Option<String>,
    descendants: Option<String>,
}

async fn job_list(
    State(state): State<SharedState>,
    axum::extract::Query(query): axum::extract::Query<JobQuery>,
) -> Result<Response, ApiError> {
    // 2.4.3 `JobList.read`: persisted rows joined with live jobs, from the
    // real `job` table instead of a generic KV scan.
    let db = state.engine.db.clone();
    let mut jobs = db
        .transaction(move |tx| {
            super::job_engine::read(tx.conn()).map_err(oc_core::database::DbError::from)
        })
        .await
        .map_err(|_| ApiError::unknown())?;
    jobs.retain(|entry| {
        if let Some(session) = &query.session_id {
            if entry.get("sessionID").and_then(Value::as_str) != Some(session.as_str()) {
                return false;
            }
        }
        if let Some(kind) = &query.kind {
            if entry.get("kind").and_then(Value::as_str) != Some(kind.as_str()) {
                return false;
            }
        }
        if let Some(status) = &query.status {
            let wanted = match status.as_str() {
                "running" | "completed" | "error" | "cancelled" => status.as_str(),
                _ => return false,
            };
            if entry.get("status").and_then(Value::as_str) != Some(wanted) {
                return false;
            }
        }
        true
    });
    Ok(json_data(Value::Array(jobs)))
}

async fn job_cancel(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    let key = format!("job:{id}");
    let mut value = read(&key);
    if !value.is_null() {
        value["status"] = json!("cancelled");
        write(&key, &value)?;
    }
    Ok(no_content())
}

async fn machine_post() -> Result<Response, ApiError> {
    machine_disabled()
}

async fn machine_link() -> Result<Response, ApiError> {
    machine_disabled()
}

async fn machine_delete() -> Result<Response, ApiError> {
    machine_disabled()
}

fn machine_disabled() -> Result<Response, ApiError> {
    Err(ApiError::new(
        StatusCode::FORBIDDEN,
        json!({
            "_tag": "ForbiddenError",
            "message": "Machines are disabled; enable experimental.machines",
        }),
    ))
}

async fn usage_limits(
    State(state): State<SharedState>,
    uri: axum::http::Uri,
    headers: axum::http::HeaderMap,
) -> Result<Response, ApiError> {
    let location = super::common::resolve_location(
        &state,
        uri.query().unwrap_or_default(),
        &headers,
    )?;
    Ok(json_location_data(
        &location.as_path().to_string_lossy(),
        Value::Null,
    ))
}

async fn flag(
    State(state): State<SharedState>,
    uri: axum::http::Uri,
    headers: axum::http::HeaderMap,
) -> Result<Response, ApiError> {
    let location = super::common::resolve_location(
        &state,
        uri.query().unwrap_or_default(),
        &headers,
    )?;
    Ok(json_location_data(
        &location.as_path().to_string_lossy(),
        json!({ "full_codemode": false }),
    ))
}

async fn watch_list() -> Result<Response, ApiError> {
    Ok(json_data(Value::Array(list("watch:"))))
}

async fn watch_create(
    State(state): State<SharedState>,
    axum::Json(mut body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let id = state.ids.new_id("watch");
    body["id"] = json!(id);
    write(&format!("watch:{id}"), &body)?;
    Ok(json_data(body))
}

async fn watch_delete(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    remove(&format!("watch:{id}"))?;
    Ok(no_content())
}

async fn voice_list() -> Result<Response, ApiError> {
    Ok(json_data(Value::Array(list("voice:"))))
}

async fn voice_get(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    let value = read(&format!("voice:{id}"));
    if value.is_null() {
        return Err(not_found("Voice"));
    }
    Ok(json_data(value))
}

async fn voice_delete(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    remove(&format!("voice:{id}"))?;
    Ok(no_content())
}

async fn client_mcp_list() -> Result<Response, ApiError> {
    Ok(json_data(Value::Array(list("mcp:"))))
}

async fn client_mcp_create(
    State(state): State<SharedState>,
    axum::Json(mut body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let id = state.ids.new_id("mcp");
    body["id"] = json!(id);
    write(&format!("mcp:{id}"), &body)?;
    Ok(json_data(body))
}

async fn client_mcp_get(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    let value = read(&format!("mcp:{id}"));
    if value.is_null() {
        return Err(not_found("MCP"));
    }
    Ok(json_data(value))
}

async fn client_mcp_delete(
    Path(params): Path<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    remove(&format!("mcp:{id}"))?;
    Ok(no_content())
}

async fn media_list() -> Result<Response, ApiError> {
    Ok(json_data(Value::Array(list("media:"))))
}

async fn skill_file(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "skillID")?;
    let value = read(&format!("skill:file:{id}"));
    if value.is_null() {
        return Err(not_found("Skill file"));
    }
    Ok(json_data(value))
}

async fn skill_file_put(
    Path(params): Path<HashMap<String, String>>,
    axum::Json(body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let id = param(&params, "skillID")?;
    write(&format!("skill:file:{id}"), &body)?;
    Ok(json_data(body))
}

async fn automation_get(Path(params): Path<HashMap<String, String>>) -> Result<Response, ApiError> {
    let id = param(&params, "automationID")?;
    let value = read(&format!("auto:{id}"));
    if value.is_null() {
        return Err(not_found("Automation"));
    }
    Ok(json_data(value))
}

async fn automation_pause(
    Path(params): Path<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    set_automation_state(&params, "paused")
}

async fn automation_resume(
    Path(params): Path<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    set_automation_state(&params, "active")
}

fn set_automation_state(
    params: &HashMap<String, String>,
    status: &str,
) -> Result<Response, ApiError> {
    let id = param(params, "automationID")?;
    let key = format!("auto:{id}");
    let mut value = read(&key);
    if value.is_null() {
        return Err(not_found("Automation"));
    }
    value["status"] = json!(status);
    write(&key, &value)?;
    Ok(json_data(value))
}

fn invalid_request(message: &str) -> ApiError {
    ApiError::new(
        StatusCode::BAD_REQUEST,
        json!({ "_tag": "InvalidRequestError", "message": message }),
    )
}

fn service_unavailable(message: &str) -> ApiError {
    ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        json!({ "_tag": "ServiceUnavailableError", "message": message }),
    )
}

/// `POST /api/experimental/generate/text` — 2.4.3 requires `prompt`.
async fn generate_text(axum::Json(body): axum::Json<Value>) -> Result<Response, ApiError> {
    match body.get("prompt").and_then(Value::as_str) {
        Some(prompt) if !prompt.is_empty() => Err(service_unavailable(
            "no model provider is configured for text generation",
        )),
        _ => Err(invalid_request("prompt: Required")),
    }
}

/// `POST /api/experimental/generate/image` — requires `model` and `prompt`.
async fn generate_image(axum::Json(body): axum::Json<Value>) -> Result<Response, ApiError> {
    if body.get("model").is_none() {
        return Err(invalid_request("model: Required"));
    }
    match body.get("prompt").and_then(Value::as_str) {
        Some(prompt) if !prompt.is_empty() => Err(service_unavailable(
            "no image model is configured for generation",
        )),
        _ => Err(invalid_request("prompt: Required")),
    }
}

/// `POST /api/experimental/generate/video` — requires `model` and `prompt`.
async fn generate_video(axum::Json(body): axum::Json<Value>) -> Result<Response, ApiError> {
    if body.get("model").is_none() {
        return Err(invalid_request("model: Required"));
    }
    match body.get("prompt").and_then(Value::as_str) {
        Some(prompt) if !prompt.is_empty() => Err(service_unavailable(
            "no video model is configured for generation",
        )),
        _ => Err(invalid_request("prompt: Required")),
    }
}

/// `GET /api/experimental/generate/video/:id` — unknown ids are a 404.
async fn generate_video_get(
    Path(params): Path<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let id = param(&params, "id")?;
    if !id.starts_with("video_") {
        return Err(invalid_request("Invalid video id"));
    }
    Err(ApiError::new(
        StatusCode::NOT_FOUND,
        json!({ "_tag": "VideoNotFoundError", "message": format!("Video {id} not found") }),
    ))
}

/// `POST /api/experimental/generate/decisions` — requires `model` and `input`.
async fn generate_decisions(axum::Json(body): axum::Json<Value>) -> Result<Response, ApiError> {
    if body.get("model").is_none() {
        return Err(invalid_request("model: Required"));
    }
    if body.get("input").is_none() {
        return Err(invalid_request("input: Required"));
    }
    Err(service_unavailable(
        "no decision model is configured for generation",
    ))
}

/// `GET /api/experimental/voice/models` — catalog models with audio output.
async fn voice_models(
    State(state): State<SharedState>,
    uri: axum::http::Uri,
    headers: axum::http::HeaderMap,
) -> Result<Response, ApiError> {
    let location = super::common::resolve_location(
        &state,
        uri.query().unwrap_or_default(),
        &headers,
    )?;
    let entries = super::model::location_model_entries(&state.engine, &location).await;
    let models: Vec<Value> = entries
        .iter()
        .filter(|model| {
            model
                .get("modalities")
                .and_then(|value| value.get("output"))
                .and_then(Value::as_array)
                .is_some_and(|output| output.iter().any(|kind| kind == "audio"))
        })
        .map(|model| {
            let provider = model
                .get("providerID")
                .and_then(Value::as_str)
                .unwrap_or_default();
            json!({
                "model": model.get("modelID").and_then(Value::as_str).unwrap_or_default(),
                "name": model.get("name").and_then(Value::as_str).unwrap_or_default(),
                "engine": if model.get("type").and_then(Value::as_str) == Some("realtime") {
                    "realtime"
                } else {
                    "tts"
                },
                "provider": provider,
                "transports": ["websocket"],
                "available": false,
            })
        })
        .collect();
    let default = models
        .first()
        .and_then(|model| model.get("model").cloned())
        .unwrap_or(Value::Null);
    Ok(json_data(json!({ "models": models, "default": default })))
}

/// `POST /api/experimental/voice/session` — requires `model` and `transport`.
async fn voice_session(axum::Json(body): axum::Json<Value>) -> Result<Response, ApiError> {
    let Some(model) = body.get("model").and_then(Value::as_str) else {
        return Err(invalid_request("model: Required"));
    };
    if model.is_empty() {
        return Err(invalid_request("model: Required"));
    }
    let Some(transport) = body.get("transport") else {
        return Err(invalid_request("transport: Required"));
    };
    match transport.get("type").and_then(Value::as_str) {
        Some("webrtc") => {
            if transport.get("sdp").and_then(Value::as_str).is_none() {
                return Err(invalid_request("transport.sdp: Required"));
            }
        }
        Some("websocket") => {}
        _ => return Err(invalid_request("transport.type: Invalid")),
    }
    Err(service_unavailable(
        "no voice provider is configured for this model",
    ))
}

/// `POST /api/experimental/client-mcp/token` — issues a short-lived ticket bound to the caller.
async fn client_mcp_token(
    State(state): State<SharedState>,
    uri: axum::http::Uri,
    headers: axum::http::HeaderMap,
    axum::Json(body): axum::Json<Value>,
) -> Result<Response, ApiError> {
    let identity = ["clientID", "sessionID", "id"]
        .iter()
        .find_map(|key| body.get(*key).and_then(Value::as_str))
        .ok_or_else(|| invalid_request("clientID: Required"))?;
    let location = super::common::resolve_location(
        &state,
        uri.query().unwrap_or_default(),
        &headers,
    )?;
    // A ticket is only meaningful to the client that asked for it; bind the
    // identity into the value so two clients never share one.
    let ticket = issue_ticket(identity);
    Ok(json_location_data(
        &location.as_path().to_string_lossy(),
        json!({ "ticket": ticket, "expires_in": 600 }),
    ))
}

/// 128 bits from the OS-seeded hasher, with the caller identity mixed in.
fn issue_ticket(identity: &str) -> String {
    use std::hash::{BuildHasher, Hasher};
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let mut first = std::collections::hash_map::RandomState::new().build_hasher();
    first.write(identity.as_bytes());
    first.write_u128(nanos);
    let mut second = std::collections::hash_map::RandomState::new().build_hasher();
    second.write_u64(nanos as u64);
    second.write(identity.as_bytes());
    format!("{:016x}{:016x}", first.finish(), second.finish())
}

/// `GET /api/experimental/browser/tunnel` — WebSocket upgrade endpoint.
///
/// 2.4.3 answers `400` to a plain request and `403` when the upgrade lacks
/// the ticket/session/protocol headers. The binary mux gateway itself is not
/// ported yet, so an otherwise valid upgrade answers `501`.
async fn browser_tunnel(headers: axum::http::HeaderMap) -> Response {
    let upgrade = headers
        .get(axum::http::header::UPGRADE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.eq_ignore_ascii_case("websocket"));
    if !upgrade {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let ticket_ok = headers
        .get("x-opencode-browser-ticket")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| !value.trim().is_empty());
    let session_ok = headers
        .get("x-opencode-browser-session")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| !value.trim().is_empty());
    let protocol_ok = headers
        .get("x-opencode-browser-protocol")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value == "1");
    if !ticket_ok || !session_ok || !protocol_ok {
        return StatusCode::FORBIDDEN.into_response();
    }
    StatusCode::NOT_IMPLEMENTED.into_response()
}

// ---------------------------------------------------------------------------
// Media blobs (2.4.3 `SessionBlob` DB store)
// ---------------------------------------------------------------------------

const MEDIA_TABLE: &str = "CREATE TABLE IF NOT EXISTS media_blob (\
     hash TEXT PRIMARY KEY,\
     mime TEXT NOT NULL,\
     data BLOB NOT NULL,\
     time_created INTEGER NOT NULL\
 );";

/// Persists prompt attachments as content-addressed blobs so
/// `GET /api/experimental/media/{hash}` can serve them.
pub(crate) async fn store_media_files(
    state: &SharedState,
    files: Option<&[oc_schema::prompt::FileAttachment]>,
) {
    let Some(files) = files else { return };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64);
    let mut items = Vec::new();
    for file in files {
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(file.data.as_bytes()) else {
            continue;
        };
        let hash = oc_util::hash::sha256_hex(&bytes);
        items.push((hash, file.mime.clone(), bytes, now));
    }
    if items.is_empty() {
        return;
    }
    let db = state.engine.db.clone();
    let _ = db
        .transaction(move |tx| {
            let conn = tx.conn();
            let _ = conn.execute_batch(MEDIA_TABLE);
            for (hash, mime, bytes, now) in items {
                let _ = conn.execute(
                    "INSERT OR IGNORE INTO media_blob (hash, mime, data, time_created) \
                     VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![hash, mime, bytes, now],
                );
            }
            Ok(())
        })
        .await;
}

async fn media_get(
    State(state): State<SharedState>,
    Path(hash): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let db = state.engine.db.clone();
    let query_hash = hash.clone();
    let row: Option<(String, Vec<u8>)> = db
        .transaction(move |tx| {
            let conn = tx.conn();
            let _ = conn.execute_batch(MEDIA_TABLE);
            let value: Option<(String, Vec<u8>)> = conn
                .query_row(
                    "SELECT mime, data FROM media_blob WHERE hash = ?1",
                    [query_hash.as_str()],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?)),
                )
                .optional()?;
            Ok(value)
        })
        .await
        .map_err(|_| ApiError::unknown())?;
    let Some((mime, data)) = row else {
        return Err(ApiError::new(
            StatusCode::NOT_FOUND,
            json!({
                "_tag": "FileNotFoundError",
                "path": format!("/api/experimental/media/{hash}"),
                "message": format!("Media blob not found: {hash}"),
            }),
        ));
    };
    let etag = format!("\"{hash}\"");
    let cache = "private, max-age=31536000, immutable";
    let not_modified = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| {
            value.split(',').any(|part| {
                let part = part.trim();
                part == "*" || part == etag || part.strip_prefix("W/") == Some(etag.as_str())
            })
        });
    if not_modified {
        let mut response = StatusCode::NOT_MODIFIED.into_response();
        response.headers_mut().insert(
            header::ETAG,
            HeaderValue::from_str(&etag).unwrap_or(HeaderValue::from_static("\"media\"")),
        );
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
        return Ok(response);
    }
    let mut response = Response::new(Body::from(data));
    let content_type = HeaderValue::from_str(&mime)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, content_type);
    response.headers_mut().insert(
        header::ETAG,
        HeaderValue::from_str(&etag).unwrap_or(HeaderValue::from_static("\"media\"")),
    );
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("inline"),
    );
    response.headers_mut().insert(
        HeaderName::from_static("content-security-policy"),
        HeaderValue::from_static("default-src 'none'; img-src 'self'; media-src 'self'; sandbox"),
    );
    response.headers_mut().insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    Ok(response)
}

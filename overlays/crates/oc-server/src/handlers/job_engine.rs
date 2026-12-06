//! Rust port of OpenCode 2.4.3 `packages/core/src/job/list.ts`.
//!
//! Line-by-line translation of `toItem`, `item` and `read`:
//!   * `toItem` builds `Job.Info` with `time.completed` only when present,
//!     and maps each `recovery.kind` to its variant fields.
//!   * `read` joins persisted rows (ordered by `time_created`,
//!     `notification_id`) with the in-memory live map, preferring the live
//!     generation when `notificationID` matches, then appends backgrounded
//!     live jobs not already seen.
//!
//! The in-memory map is a concurrent Rust `RwLock<HashMap<..>>`; the
//! `SynchronizedRef<Map>` of the TS source maps to it directly.

use rusqlite::OptionalExtension;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

/// A live job entry (`Live` in list.ts).
#[derive(Clone, Debug)]
pub struct Live {
    pub info: Value,
    pub is_backgrounded: bool,
    pub consumed: bool,
    pub settling: bool,
    pub recovery: Option<Value>,
}

/// The in-memory `SynchronizedRef<Map<string, Entry>>`.
pub static JOBS: LazyLock<RwLock<HashMap<String, Live>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

fn field<'a>(object: &'a Value, name: &str) -> Option<&'a Value> {
    object.get(name).filter(|value| !value.is_null())
}

fn string_field(object: &Value, name: &str) -> Option<String> {
    field(object, name).and_then(Value::as_str).map(str::to_owned)
}

fn number_field(object: &Value, name: &str) -> Option<i64> {
    field(object, name).and_then(Value::as_i64)
}

/// `toItem` (list.ts:19-77): build the wire `Job.Info` and omit absent
/// optionals exactly like the TypeScript spread conditions.
pub fn to_item(
    id: &str,
    status: &str,
    title: Option<String>,
    started: i64,
    completed: Option<i64>,
    recovery: &Value,
) -> Value {
    let mut time = Map::new();
    time.insert("started".to_owned(), json!(started));
    if let Some(completed) = completed {
        time.insert("completed".to_owned(), json!(completed));
    }
    let mut item = Map::new();
    item.insert("id".to_owned(), json!(id));
    item.insert("status".to_owned(), json!(status));
    item.insert("time".to_owned(), Value::Object(time));
    if let Some(title) = title {
        item.insert("title".to_owned(), json!(title));
    }

    let kind = recovery.get("kind").and_then(Value::as_str).unwrap_or("");
    match kind {
        "codemode" => {
            item.insert("kind".to_owned(), json!("codemode"));
            if let Some(value) = string_field(recovery, "sessionID") {
                item.insert("sessionID".to_owned(), json!(value));
            }
        }
        "shell" => {
            item.insert("kind".to_owned(), json!("shell"));
            if let Some(value) = string_field(recovery, "sessionID") {
                item.insert("sessionID".to_owned(), json!(value));
            }
            if let Some(value) = string_field(recovery, "shellID") {
                item.insert("shellID".to_owned(), json!(value));
            }
            if let Some(value) = string_field(recovery, "command") {
                item.insert("command".to_owned(), json!(value));
            }
        }
        "subagent" => {
            item.insert("kind".to_owned(), json!("subagent"));
            if let Some(value) = string_field(recovery, "parentSessionID") {
                item.insert("sessionID".to_owned(), json!(value));
            }
            if let Some(value) = string_field(recovery, "childSessionID") {
                item.insert("childSessionID".to_owned(), json!(value));
            }
            if let Some(value) = string_field(recovery, "agent") {
                item.insert("agent".to_owned(), json!(value));
            }
            if let Some(value) = string_field(recovery, "description") {
                item.insert("description".to_owned(), json!(value));
            }
        }
        "video" => {
            item.insert("kind".to_owned(), json!("video"));
            if let Some(value) = string_field(recovery, "sessionID") {
                item.insert("sessionID".to_owned(), json!(value));
            }
            if let Some(value) = string_field(recovery, "path") {
                item.insert("path".to_owned(), json!(value));
            }
        }
        _ => {
            // image (the final branch of the union)
            item.insert("kind".to_owned(), json!("image"));
            if let Some(value) = string_field(recovery, "sessionID") {
                item.insert("sessionID".to_owned(), json!(value));
            }
            if let Some(value) = string_field(recovery, "path") {
                item.insert("path".to_owned(), json!(value));
            }
            if let Some(value) = string_field(recovery, "model") {
                item.insert("model".to_owned(), json!(value));
            }
        }
    }
    Value::Object(item)
}

/// `item(info, recovery)` (list.ts:92-101): the listed shape of one live job.
#[must_use]
pub fn item(info: &Value, recovery: &Value) -> Value {
    to_item(
        string_field(info, "id").as_deref().unwrap_or(""),
        string_field(info, "status").as_deref().unwrap_or(""),
        string_field(info, "title"),
        number_field(info, "started_at").unwrap_or(0),
        number_field(info, "completed_at"),
        recovery,
    )
}

/// `read(db, jobs)` (list.ts:103-157): persisted rows plus backgrounded live
/// jobs, with the live generation winning when `notificationID` matches.
pub fn read(conn: &rusqlite::Connection) -> Result<Vec<Value>, rusqlite::Error> {
    let mut statement = conn.prepare(
        "SELECT notification_id, id, title, status, time_created, time_updated, recovery \
         FROM job ORDER BY time_created ASC, notification_id ASC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?, // notification_id
            row.get::<_, String>(1)?, // id
            row.get::<_, Option<String>>(2)?, // title
            row.get::<_, String>(3)?, // status
            row.get::<_, i64>(4)?, // time_created
            row.get::<_, i64>(5)?, // time_updated
            row.get::<_, String>(6)?, // recovery (JSON)
        ))
    })?;

    let live = JOBS.read().expect("jobs poisoned");
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut items = Vec::new();

    for row in rows {
        let (
            notification_id,
            id,
            title,
            row_status,
            time_created,
            time_updated,
            recovery_raw,
        ) = row?;
        let Ok(recovery) = serde_json::from_str::<Value>(&recovery_raw) else {
            continue; // decodeUnknownOption: skip undecodable rows
        };
        seen.insert(notification_id.clone());
        let entry = live.get(&id);
        let same_generation = entry
            .and_then(|e| string_field(&e.info, "notificationID"))
            .as_deref()
            == Some(notification_id.as_str());
        let status = if same_generation {
            string_field(&entry.expect("checked").info, "status").unwrap_or(row_status)
        } else {
            row_status
        };
        let completed = if same_generation {
            number_field(&entry.expect("checked").info, "completed_at")
        } else if status != "running" {
            Some(time_updated)
        } else {
            None
        };
        let final_title = if same_generation {
            string_field(&entry.expect("checked").info, "title").or(title)
        } else {
            title
        };
        items.push(to_item(
            &id,
            &status,
            final_title,
            time_created,
            completed,
            &recovery,
        ));
    }

    for entry in live.values() {
        if entry.consumed || entry.settling || !entry.is_backgrounded {
            continue;
        }
        let Some(recovery) = entry.recovery.as_ref() else {
            continue;
        };
        if string_field(&entry.info, "notificationID")
            .is_some_and(|value| seen.contains(&value))
        {
            continue;
        }
        items.push(item(&entry.info, recovery));
    }

    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_item_maps_codemode_shell_video_and_image() {
        let codemode = to_item("j1", "running", None, 100, None, &json!({"kind":"codemode","sessionID":"s1"}));
        assert_eq!(codemode["kind"], "codemode");
        assert_eq!(codemode["sessionID"], "s1");
        assert!(codemode.get("completed").is_none());

        let shell = to_item("j2", "completed", Some("t".to_owned()), 1, Some(2), &json!({"kind":"shell","sessionID":"s1","shellID":"sh1","command":"ls"}));
        assert_eq!(shell["shellID"], "sh1");
        assert_eq!(shell["time"]["completed"], 2);

        let video = to_item("j3", "running", None, 1, None, &json!({"kind":"video","sessionID":"s1","path":"p"}));
        assert_eq!(video["kind"], "video");
        assert_eq!(video["path"], "p");

        let image = to_item("j4", "running", None, 1, None, &json!({"kind":"image","sessionID":"s1","path":"p","model":"m"}));
        assert_eq!(image["kind"], "image");
        assert_eq!(image["model"], "m");
    }
}

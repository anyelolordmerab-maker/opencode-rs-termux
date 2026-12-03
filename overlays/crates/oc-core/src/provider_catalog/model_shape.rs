//! Forma de `GET /api/model` (ModelV2.Info) de OpenCode 2.4.3.
//!
//! Fuentes TS (anomalyco/opencode). Leídas en el commit d432a06 de `dev`, NO en el tag
//! v2.4.3: verificar cada una contra el tag con `scripts/list-upstream-tree.sh`.
//!   - packages/schema/src/model.ts : Capabilities {tools,input,output}, Info, `limit.input` opcional,
//!                                    `family` opcional, `compatibility` opcional.
//!   - packages/core/src/model.ts   : `compatibility()`, fusión provider+model, OPENCODE_DISABLE_FREE_MODELS,
//!                                    PREFERRED_FREE, orden por `time.released` descendente.
//!
//! Estado: NO compilado contra el donante (no hay toolchain en el entorno donde se escribió).
//! Solo depende de `serde_json`. Pensado para colgar de `provider_catalog/mod.rs`:
//!     pub mod model_shape;

use serde_json::{json, Map, Value};

pub const PROVIDER_OPENCODE: &str = "opencode";
pub const PROVIDER_OPENCODE_GO: &str = "opencode-go";

/// Orden de modelos gratuitos cuando no hay sesión iniciada (packages/core/src/model.ts, `PREFERRED_FREE`).
pub const PREFERRED_FREE: [&str; 4] = [
    "big-pickle",
    "deepseek-v4.1-flash-free",
    "glm-5.3-flash-free",
    "muse-spark-1.3-contributor-free",
];

/// Equivalente a `Model.compatibility(input)` (packages/core/src/model.ts):
/// - string            -> { reasoningField: <string> }
/// - objeto con `field` string -> { reasoningField: <field> }
/// - cualquier otra cosa (incluido `true`) -> None
pub fn compatibility_from_interleaved(input: &Value) -> Option<Value> {
    match input {
        Value::String(s) => Some(json!({ "reasoningField": s })),
        Value::Object(o) => match o.get("field") {
            Some(Value::String(f)) => Some(json!({ "reasoningField": f })),
            _ => None,
        },
        _ => None,
    }
}

/// `provider.compatibility === undefined ? model.compatibility : { ...provider.compatibility, ...model.compatibility }`
pub fn merge_compatibility(provider: Option<&Value>, model: Option<&Value>) -> Option<Value> {
    match provider {
        None => model.cloned(),
        Some(p) => {
            let mut out: Map<String, Value> = p.as_object().cloned().unwrap_or_default();
            if let Some(Value::Object(m)) = model {
                for (k, v) in m {
                    out.insert(k.clone(), v.clone());
                }
            }
            Some(Value::Object(out))
        }
    }
}

/// `limit`: `input` solo existe si el catálogo lo define (en TS: `input === undefined ? {} : { input }`).
pub fn limit_value(context: u64, input: Option<u64>, output: u64) -> Value {
    let mut m = Map::new();
    m.insert("context".into(), json!(context));
    if let Some(i) = input {
        m.insert("input".into(), json!(i));
    }
    m.insert("output".into(), json!(output));
    Value::Object(m)
}

fn is_missing(obj: &Map<String, Value>, key: &str) -> bool {
    obj.get(key).map_or(true, Value::is_null)
}

/// Completa `family`, `compatibility` y `limit.input` de un modelo ya construido a partir de la
/// entrada del catálogo models.dev (`md`). No pisa valores presentes.
/// Campos de models.dev usados: `family`, `interleaved` (true | string | {field}), `limit.input`.
pub fn apply_models_dev(model: &mut Value, md: &Value) {
    let Some(obj) = model.as_object_mut() else {
        return;
    };

    if is_missing(obj, "family") {
        if let Some(Value::String(f)) = md.get("family") {
            obj.insert("family".into(), json!(f));
        }
    }

    if is_missing(obj, "compatibility") {
        if let Some(c) = md.get("interleaved").and_then(compatibility_from_interleaved) {
            obj.insert("compatibility".into(), c);
        }
    }

    if let Some(input) = md.pointer("/limit/input").and_then(Value::as_u64) {
        let limit = obj
            .entry("limit".to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(lim) = limit.as_object_mut() {
            if is_missing(lim, "input") {
                lim.insert("input".into(), json!(input));
            }
        }
    }
}

/// Normaliza la forma de salida:
/// - `variants: []` se omite (◐ confirmado solo por la matriz de paridad: «sobra variants»).
///   Rust no debe fabricar variantes: solo catálogo, configuración o derivadas del paquete.
/// - `family`, `compatibility`, `limit.input` nulos se omiten.
pub fn normalize(model: &mut Value) {
    let Some(obj) = model.as_object_mut() else {
        return;
    };
    if matches!(obj.get("variants"), Some(Value::Array(a)) if a.is_empty()) {
        obj.remove("variants");
    }
    for key in ["family", "compatibility"] {
        if matches!(obj.get(key), Some(Value::Null)) {
            obj.remove(key);
        }
    }
    if let Some(Value::Object(lim)) = obj.get_mut("limit") {
        if matches!(lim.get("input"), Some(Value::Null)) {
            lim.remove("input");
        }
    }
}

fn provider_id(m: &Value) -> Option<&str> {
    m.get("providerID").and_then(Value::as_str)
}

fn model_id(m: &Value) -> Option<&str> {
    m.get("id").and_then(Value::as_str)
}

fn released(m: &Value) -> f64 {
    m.pointer("/time/released").and_then(Value::as_f64).unwrap_or(0.0)
}

/// `model.cost.some(c => c.input > 0)`
pub fn has_paid_cost(m: &Value) -> bool {
    m.get("cost").and_then(Value::as_array).map_or(false, |tiers| {
        tiers
            .iter()
            .any(|c| c.get("input").and_then(Value::as_f64).unwrap_or(0.0) > 0.0)
    })
}

/// Orden estable por `time.released` descendente (`all` en packages/core/src/model.ts).
pub fn sort_by_release_desc(models: &mut [Value]) {
    models.sort_by(|a, b| {
        released(b)
            .partial_cmp(&released(a))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}

/// OPENCODE_DISABLE_FREE_MODELS=1|true: quita los modelos sin coste de `opencode` y `opencode-go`.
pub fn disable_free_models(models: &mut Vec<Value>) {
    models.retain(|m| {
        let is_opencode = matches!(provider_id(m), Some(PROVIDER_OPENCODE) | Some(PROVIDER_OPENCODE_GO));
        !(is_opencode && !has_paid_cost(m))
    });
}

pub fn disable_free_from_env(value: Option<&str>) -> bool {
    matches!(value.map(|v| v.to_ascii_lowercase()).as_deref(), Some("1") | Some("true"))
}

/// Sin sesión: si todos los modelos son gratuitos de `opencode`, los preferidos van primero.
pub fn prefer_free(models: Vec<Value>) -> Vec<Value> {
    let free_only = models
        .iter()
        .all(|m| provider_id(m) == Some(PROVIDER_OPENCODE) && !has_paid_cost(m));
    if !free_only {
        return models;
    }
    let mut picks: Vec<Value> = Vec::new();
    for id in PREFERRED_FREE {
        if let Some(m) = models.iter().find(|m| model_id(m) == Some(id)) {
            picks.push(m.clone());
        }
    }
    let rest: Vec<Value> = models
        .iter()
        .filter(|m| !picks.iter().any(|p| model_id(p) == model_id(m)))
        .cloned()
        .collect();
    picks.extend(rest);
    picks
}

/// Solo los modelos de tipo chat (ausente = "chat") se ofrecen para sesiones.
pub fn is_chat(m: &Value) -> bool {
    m.get("type").and_then(Value::as_str).map_or(true, |t| t == "chat")
}

/// `available()` del servicio Model: habilitados, de tipo chat, ordenados y con preferencia de gratis.
/// ◐ Qué lista devuelve exactamente `/api/model` (all vs available) hay que leerlo en
///   packages/server/src/handlers/** (modelo) antes de enlazar el handler.
pub fn available(mut all: Vec<Value>) -> Vec<Value> {
    sort_by_release_desc(&mut all);
    let enabled: Vec<Value> = all
        .into_iter()
        .filter(|m| is_chat(m) && m.get("enabled").and_then(Value::as_bool).unwrap_or(false))
        .collect();
    prefer_free(enabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compatibility_cases() {
        assert_eq!(
            compatibility_from_interleaved(&json!("reasoning_content")),
            Some(json!({ "reasoningField": "reasoning_content" }))
        );
        assert_eq!(
            compatibility_from_interleaved(&json!({ "field": "reasoning_details" })),
            Some(json!({ "reasoningField": "reasoning_details" }))
        );
        assert_eq!(compatibility_from_interleaved(&json!(true)), None);
        assert_eq!(compatibility_from_interleaved(&json!({ "field": 3 })), None);
    }

    #[test]
    fn merge_compat_model_wins() {
        let p = json!({ "reasoningField": "a", "cacheFormat": "anthropic" });
        let m = json!({ "reasoningField": "b" });
        assert_eq!(
            merge_compatibility(Some(&p), Some(&m)),
            Some(json!({ "reasoningField": "b", "cacheFormat": "anthropic" }))
        );
        assert_eq!(merge_compatibility(None, Some(&m)), Some(m.clone()));
    }

    #[test]
    fn limit_input_is_optional() {
        assert_eq!(limit_value(10, None, 5), json!({ "context": 10, "output": 5 }));
        assert_eq!(limit_value(10, Some(7), 5), json!({ "context": 10, "input": 7, "output": 5 }));
    }

    #[test]
    fn apply_models_dev_fills_missing_only() {
        let mut m = json!({ "id": "x", "limit": { "context": 1, "output": 1 } });
        let md = json!({ "family": "deepseek-flash", "interleaved": { "field": "reasoning_content" }, "limit": { "input": 9 } });
        apply_models_dev(&mut m, &md);
        assert_eq!(m["family"], "deepseek-flash");
        assert_eq!(m["compatibility"], json!({ "reasoningField": "reasoning_content" }));
        assert_eq!(m["limit"]["input"], 9);

        let mut kept = json!({ "family": "mine", "limit": { "context": 1, "input": 2, "output": 1 } });
        apply_models_dev(&mut kept, &md);
        assert_eq!(kept["family"], "mine");
        assert_eq!(kept["limit"]["input"], 2);
    }

    #[test]
    fn normalize_drops_empty_variants_and_nulls() {
        let mut m = json!({ "variants": [], "family": null, "limit": { "context": 1, "input": null, "output": 1 } });
        normalize(&mut m);
        assert!(m.get("variants").is_none());
        assert!(m.get("family").is_none());
        assert!(m["limit"].get("input").is_none());

        let mut keep = json!({ "variants": [{ "id": "low" }] });
        normalize(&mut keep);
        assert!(keep.get("variants").is_some());
    }

    fn free(id: &str, released: u64) -> Value {
        json!({ "id": id, "providerID": "opencode", "enabled": true, "cost": [{ "input": 0.0, "output": 0.0 }], "time": { "released": released } })
    }

    #[test]
    fn prefer_free_puts_preferred_first_when_free_only() {
        let models = vec![free("zzz", 3), free("glm-5.3-flash-free", 2), free("big-pickle", 1)];
        let out = available(models);
        let ids: Vec<&str> = out.iter().filter_map(|m| m["id"].as_str()).collect();
        assert_eq!(ids, vec!["big-pickle", "glm-5.3-flash-free", "zzz"]);
    }

    #[test]
    fn no_reorder_when_a_paid_model_exists() {
        let paid = json!({ "id": "p", "providerID": "anthropic", "enabled": true, "cost": [{ "input": 3.0 }], "time": { "released": 5 } });
        let out = available(vec![free("big-pickle", 1), paid]);
        assert_eq!(out[0]["id"], "p"); // más reciente primero
    }

    #[test]
    fn disable_free_removes_only_opencode_free() {
        let paid_oc = json!({ "id": "a", "providerID": "opencode", "cost": [{ "input": 1.0 }] });
        let free_oc = free("b", 1);
        let other = json!({ "id": "c", "providerID": "openai", "cost": [] });
        let mut v = vec![paid_oc, free_oc, other];
        disable_free_models(&mut v);
        let ids: Vec<&str> = v.iter().filter_map(|m| m["id"].as_str()).collect();
        assert_eq!(ids, vec!["a", "c"]);
        assert!(disable_free_from_env(Some("TRUE")));
        assert!(!disable_free_from_env(Some("0")));
    }

    #[test]
    fn non_chat_models_are_not_available() {
        let img = json!({ "id": "i", "providerID": "x", "enabled": true, "type": "image", "time": { "released": 1 } });
        assert!(available(vec![img]).is_empty());
    }
}

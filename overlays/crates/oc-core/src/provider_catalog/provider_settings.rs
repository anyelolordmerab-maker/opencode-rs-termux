//! `settings` de provider/modelo en `GET /api/provider` y `GET /api/model` (OpenCode 2.4.3).
//!
//! Fuentes TS (anomalyco/opencode):
//!   - packages/core/src/provider.ts              : `Provider.mergeOverlay`, `Provider.modelSettings`
//!   - packages/core/src/config/plugin/provider.ts: aplica la config del usuario sobre el proveedor
//!   - packages/core/src/plugin/models-dev.ts     : del catálogo models.dev toma `provider.api` y la
//!                                                  convierte en `settings.baseURL` (PR #56069 / #40011)
//!
//! Reglas verificadas en PRs/issues (no en el tag):
//!   1. Un modelo del catálogo (p. ej. opencode y opencode-go) trae su propio endpoint como
//!      `settings.baseURL`; los settings del modelo ganan sobre los del provider (PR #56069).
//!   2. Si la config pone `settings.baseURL` a nivel de provider, se QUITA el endpoint del catálogo de
//!      TODOS los modelos de ese provider; un baseURL puesto en config a nivel de modelo sigue ganando.
//!   3. `mergeOverlay(base, overlay)`: donde `overlay[key]` es undefined se conserva `base[key]` (issue #56834).
//!
//! ◐ Sin verificar: si `mergeOverlay` recorre objetos anidados o reemplaza. Aquí se asume recursión de
//!   objetos y reemplazo del resto. Leer `mergeOverlay` en packages/core/src/provider.ts del tag antes
//!   de dar por cerrada la diferencia.
//! ◐ Sin verificar: que el `settings.baseURL` a nivel de provider sea exactamente `api` del catálogo.
//!   Es lo que implica la diferencia medida (#3 del §0 del documento maestro) más el PR #56069.
//!
//! Estado: NO compilado contra el donante. Solo depende de `serde_json`.

use serde_json::{json, Map, Value};

/// Fusión «el overlay gana donde está definido». `null` se trata como «no definido».
pub fn merge_overlay(base: &Value, overlay: &Value) -> Value {
    match (base, overlay) {
        (Value::Object(b), Value::Object(o)) => {
            let mut out: Map<String, Value> = Map::new();
            for (k, left) in b {
                match o.get(k) {
                    None | Some(Value::Null) => {
                        out.insert(k.clone(), left.clone());
                    }
                    Some(right) => {
                        out.insert(k.clone(), merge_overlay(left, right));
                    }
                }
            }
            for (k, right) in o {
                if !b.contains_key(k) && !right.is_null() {
                    out.insert(k.clone(), right.clone());
                }
            }
            Value::Object(out)
        }
        (_, Value::Null) => base.clone(),
        (_, right) => right.clone(),
    }
}

/// `settings` que el catálogo aporta a un provider o modelo a partir de su `api`.
pub fn catalog_settings(api: Option<&str>) -> Option<Value> {
    api.filter(|a| !a.is_empty()).map(|a| json!({ "baseURL": a }))
}

/// Calcula `settings` efectivos de un provider: catálogo (`api`) bajo la config del usuario.
/// Devuelve `None` si no hay nada que mostrar (no se emite `settings: {}`).
pub fn provider_settings(catalog_api: Option<&str>, config_settings: Option<&Value>) -> Option<Value> {
    let base = catalog_settings(catalog_api).unwrap_or_else(|| json!({}));
    let merged = match config_settings {
        Some(cfg) => merge_overlay(&base, cfg),
        None => base,
    };
    match merged.as_object() {
        Some(o) if !o.is_empty() => Some(merged),
        _ => None,
    }
}

/// Regla 2: quita `settings.baseURL` de los modelos del catálogo cuando la config fija `settings.baseURL`
/// del provider. Debe ejecutarse sobre los modelos de origen catálogo ANTES de aplicar la config por modelo.
pub fn strip_catalog_base_url(models: &mut [Value], provider_config_settings: Option<&Value>) {
    let configured = provider_config_settings
        .and_then(|s| s.get("baseURL"))
        .map_or(false, |v| !v.is_null());
    if !configured {
        return;
    }
    for m in models.iter_mut() {
        let Some(obj) = m.as_object_mut() else { continue };
        let mut remove_settings = false;
        if let Some(Value::Object(s)) = obj.get_mut("settings") {
            s.remove("baseURL");
            remove_settings = s.is_empty();
        }
        if remove_settings {
            obj.remove("settings");
        }
    }
}

/// Asigna `settings` al objeto provider (si hay algo que mostrar).
pub fn apply_provider_settings(provider: &mut Value, catalog_api: Option<&str>, config_settings: Option<&Value>) {
    let Some(obj) = provider.as_object_mut() else { return };
    match provider_settings(catalog_api, config_settings) {
        Some(s) => {
            obj.insert("settings".into(), s);
        }
        None => {
            obj.remove("settings");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_keeps_base_where_undefined() {
        let base = json!({ "baseURL": "a", "modelsDiscovery": { "enabled": true, "smartModelName": true } });
        let over = json!({ "modelsDiscovery": { "enabled": false } });
        assert_eq!(
            merge_overlay(&base, &over),
            json!({ "baseURL": "a", "modelsDiscovery": { "enabled": false, "smartModelName": true } })
        );
    }

    #[test]
    fn provider_settings_catalog_then_config() {
        assert_eq!(
            provider_settings(Some("https://c/v1"), None),
            Some(json!({ "baseURL": "https://c/v1" }))
        );
        assert_eq!(
            provider_settings(Some("https://c/v1"), Some(&json!({ "baseURL": "https://gw/v1" }))),
            Some(json!({ "baseURL": "https://gw/v1" }))
        );
        assert_eq!(provider_settings(None, None), None);
    }

    #[test]
    fn strip_only_when_provider_config_sets_base_url() {
        let mut models = vec![
            json!({ "id": "m1", "settings": { "baseURL": "https://cat/openai/v1" } }),
            json!({ "id": "m2", "settings": { "baseURL": "https://cat/x", "other": 1 } }),
        ];
        strip_catalog_base_url(&mut models, None);
        assert!(models[0]["settings"]["baseURL"].is_string());

        strip_catalog_base_url(&mut models, Some(&json!({ "baseURL": "https://gw" })));
        assert!(models[0].get("settings").is_none());
        assert_eq!(models[1]["settings"], json!({ "other": 1 }));
    }

    #[test]
    fn apply_removes_empty_settings() {
        let mut p = json!({ "id": "p", "settings": { "x": 1 } });
        apply_provider_settings(&mut p, None, None);
        assert!(p.get("settings").is_none());
    }
}

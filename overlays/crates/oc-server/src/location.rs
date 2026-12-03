//! `location.directory` de las respuestas de `GET /api/experimental/usage/limits`,
//! `GET /api/experimental/flag` y del resto de rutas con alcance de ubicación (OpenCode 2.4.3).
//!
//! Evidencia:
//!   - Los eventos del bus llevan `{ location: { directory, workspaceID } }` tomado del servicio Location
//!     (packages/core/src/model.ts, `bus.publish(... { location: { directory: location.directory, workspaceID: location.workspaceID } })`).
//!   - Los clientes envían el directorio en la cabecera `x-opencode-directory`
//!     (SDK Rust opencode-client-sdk: «Directory header support: x-opencode-directory auto-applied»).
//!
//! ◐ Sin verificar en v2.4.3: (a) precedencia query `directory` vs cabecera (v1: query primero, luego cabecera,
//!   luego cwd); (b) si la cabecera va codificada en porcentaje (aquí se decodifica); (c) de dónde sale
//!   `workspaceID`. Leer packages/server/src/** (middleware de Location) y packages/protocol/src/groups/experimental.ts.
//!
//! Solo std + serde_json. Estado: NO compilado contra el donante.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Decodifica %XX (UTF-8). Una secuencia inválida se deja tal cual.
pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h = (bytes[i + 1] as char).to_digit(16);
            let l = (bytes[i + 2] as char).to_digit(16);
            if let (Some(h), Some(l)) = (h, l) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Directorio de la petición: query `directory` > cabecera `x-opencode-directory` > cwd del proceso.
pub fn resolve_directory(query: Option<&str>, header: Option<&str>, cwd: &Path) -> PathBuf {
    let raw = query
        .filter(|s| !s.is_empty())
        .or_else(|| header.filter(|s| !s.is_empty()));
    match raw {
        Some(r) => PathBuf::from(percent_decode(r)),
        None => cwd.to_path_buf(),
    }
}

/// Objeto `location` de una respuesta. `workspaceID` solo si existe.
pub fn location_json(directory: &Path, workspace_id: Option<&str>) -> Value {
    let mut v = json!({ "directory": directory.to_string_lossy() });
    if let (Some(id), Some(obj)) = (workspace_id, v.as_object_mut()) {
        obj.insert("workspaceID".into(), json!(id));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_basic() {
        assert_eq!(percent_decode("/home/u/my%20dir"), "/home/u/my dir");
        assert_eq!(percent_decode("/a%2"), "/a%2");
        assert_eq!(percent_decode("%C3%B1"), "ñ");
        assert_eq!(percent_decode("100%"), "100%");
    }

    #[test]
    fn precedence_and_fallback() {
        let cwd = Path::new("/cwd");
        assert_eq!(resolve_directory(Some("/q"), Some("/h"), cwd), PathBuf::from("/q"));
        assert_eq!(resolve_directory(None, Some("/h%20x"), cwd), PathBuf::from("/h x"));
        assert_eq!(resolve_directory(Some(""), None, cwd), PathBuf::from("/cwd"));
    }

    #[test]
    fn location_shape() {
        assert_eq!(location_json(Path::new("/p"), None), json!({ "directory": "/p" }));
        assert_eq!(
            location_json(Path::new("/p"), Some("w1")),
            json!({ "directory": "/p", "workspaceID": "w1" })
        );
    }
}

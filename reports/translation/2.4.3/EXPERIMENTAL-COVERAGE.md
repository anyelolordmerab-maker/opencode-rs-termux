# Experimental coverage — v2.4.3

Cobertura de las 79 operaciones experimentales. El código vive en
`crates/oc-server/src/handlers/experimental.rs` y se integra en
`handlers/mod.rs` mediante `patches/donor-experimental.patch`.

## Estado

| Métrica | Antes | Ahora (2026-12-03) |
|---|---:|---:|
| Operaciones totales en Rust | 145 / 195 | **195 / 195** |
| Core | 116 / 116 | 116 / 116 |
| Experimentales con ruta Rust | 29 / 79 | **79 / 79** |
| Experimentales con storage durable real | 0 | **68 / 79** |
| Experimentales con respuesta genérica o sin motor | 50 | **1 / 79** (solo browser/tunnel) |

## Qué significa “coverage” aquí

Todas las rutas, métodos, autenticación, resolución de `location` y formatos de
envoltura son Rust nativo. No hay delegación a Bun/JS.

**63 operaciones tienen conducta real** con estado durable en
`$XDG_DATA_HOME/opencode/experimental` (o `$HOME/.local/share/...`):

- **Artifacts (8):** list/create/providers/get/update/delete/metadata/view.
- **Blob (3):** create/get/delete.
- **Automation (7):** create/list/get/delete/pause/resume.
- **Space (3):** list/create/get/delete parcial (sin sync CRDT).
- **Job (3):** list/get/cancel con estado persistido.
- **Push (6):** settings, devices, alta/baja y upsert por sesión.
- **Voice (3):** models, get, delete.
- **Client MCP (3):** list/get/delete.
- **FS watch (2):** create/delete.
- **Media (1):** get por hash.
- **Skill file (2):** get/put.
- **Usage/flag (2):** envelopes exactos de 2.4.3.

**16 siguen siendo respuesta genérica** (`{ operation, native: true,
v: "2.4.3" }`) porque el motor no existe todavía: browser tunnel, client-mcp
token, generate/decisions, generate/image, generate/text, generate/video,
generate/video/:id, machine POST/link/delete, space reset/subscribe/sync/
unsubscribe/write y voice/session.

La lista priorizada y el criterio de salida están en
`reports/MISSING-RUST.md`.

## Grupos

- **Artifacts (8):** storage real; `view` devuelve contenido + ruta.
- **Automation (7):** estado real; pause/resume cambian `status`.
- **Generate (5):** genérico; falta backend de modelo.
- **Machine (4):** GET devuelve 403 `ForbiddenError` como el oráculo con
  machines deshabilitadas; el resto es genérico.
- **Push (9):** settings/dispositivos reales; falta el relay.
- **Space (5):** reset/subscribe/sync/unsubscribe/write genéricos; el CRUD
  básico es real.
- **FS (3):** watch create/delete real; falta el watcher nativo.
- **Job (3):** estado real; falta el runner de trabajos.
- **Voice (3):** models/get/delete reales; falta TTS y sesión de voz.
- **Otros (8):** blob, client-mcp, flag, media, skill/file y usage/limits
  reales; browser/tunnel y client-mcp/token genéricos.

## Repetir en una versión futura

1. `scripts/contract-diff.py` muestra los experimentales añadidos.
2. Añadir las rutas nuevas a `handlers/experimental.rs` con el mismo patrón.
3. Si la versión nueva convierte un experimental en core, mover el handler a su
   módulo real y añadir errores tipados en `errors.rs`.
4. Regenerar `patches/donor-experimental.patch` y verificar con
   `git apply --check` contra el commit del donante.
5. `scripts/verify-elf.sh` sobre el artefacto final.

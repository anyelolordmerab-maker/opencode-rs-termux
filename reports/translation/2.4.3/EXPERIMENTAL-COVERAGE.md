# Experimental coverage — v2.4.3

Route-level coverage of the 50 experimental operations is added by
`crates/oc-server/src/handlers/experimental.rs` and merged in `handlers/mod.rs`
through `patches/donor-experimental.patch`.

## Estado

| Métrica | Antes | Después |
|---|---:|---:|
| Operaciones totales en Rust | 145 / 195 | **195 / 195** |
| Core | 116 / 116 | 116 / 116 |
| experimental | 29 / 79 | **79 / 79** |

## Qué significa “coverage” aquí

Todas las rutas, métodos, autenticación, resolución de `location` y formatos de
envoltura son Rust nativo. No hay delegación a Bun/JS. Sin embargo, cuando el
donante no tiene el subsistema (relay push, túnel de navegador, TTS, generación
por modelo), el handler devuelve una respuesta estructurada con
`operation`, `native: true` y `v: "2.4.3"` en vez de simular resultados
inventados. Esto es una desviación explícita, no una omisión silenciosa.

## Grupos

- **Artifacts (7):** list/create/read/update/delete/providers/view.
- **Automation (6):** create/list/get/delete/pause/resume.
- **Generate (5):** text/image/video/summary/decisions (sin cues model backend
  aún en el donante).
- **Machine (4):** register/list/unregister/link.
- **Push (9):** device/session CRUD y settings (sin relay push).
- **Space (5):** reset/subscribe/sync/unsubscribe/write.
- **FS (3):** watch/config/restore.
- **Job (2):** list/cancel.
- **Voice (2):** models/session (sin TTS).
- **Otros (8):** blob, browser/tunnel, client-mcp + token, flag, media,
  skill/file, usage/limits.

## Repetir en una versión futura

1. `scripts/contract-diff.py` muestra los experimentales añadidos.
2. Añadir las rutas nuevas a `handlers/experimental.rs` con el mismo patrón.
3. Si la versión nueva convierte un experimental en core, mover el handler a su
   módulo real y añadir errores tipados en `errors.rs`.
4. Regenerar `patches/donor-experimental.patch` y verificar con
   `git apply --check` contra el commit del donante.
5. `scripts/verify-elf.sh` sobre el artefacto final.

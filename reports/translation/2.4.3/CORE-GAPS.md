# Core gaps cerrados en v2.4.3

Objetivo: que el donante Rust `Eternal130/OpenCode-Rust` cubra los **4
endpoints core** que faltaban frente al contrato canónico de 195 operaciones.
El parche se aplica en el build, no en el teléfono:
`patches/donor-core-gaps.patch` vía `scripts/patch-donor-android.sh`.

## Antes / después

| Métrica | Antes | Después del parche |
|---|---:|---:|
| Operaciones cubiertas | 141 / 195 (72,3 %) | 145 / 195 (74,4 %) |
| Core | 112 / 116 (96,6 %) | **116 / 116 (100 %)** |
| Experimentales | 29 / 79 (36,7 %) | 29 / 79 (36,7 %) |

## 1. `GET /api/plugin/gui`

- Upstream: `packages/server/src/handlers/plugin.ts` → `Plugin.gui`,
  `packages/core/src/plugin/instance.ts` (`exports["./gui-experimental"]`).
- Respuesta: `{location: {directory}, data: {code, revision, options}}`.
- 404: `PluginNotFoundError` con `pluginID`.
- Donante: `crates/oc-server/src/plugins.rs` añade `PluginBoot::gui_bundle()`,
  que reutiliza `probe_feature_entry` para resolver el bundle, calcula
  `revision` con SHA-256 y usa `options` del plugin.
- Handler: `crates/oc-server/src/handlers/misc.rs` (`plugin_gui`), ruta
  `/api/plugin/gui`.

**Desviación documentada:** el donante no declara `features.gui` en
`/api/plugin`; el bundle se sirve si existe en el paquete.

## 2. `PATCH /api/permission/saved/{id}`

- Upstream: `packages/server/src/handlers/permission.ts` →
  `PermissionSaved.update` (`packages/core/src/permission/saved.ts`).
- Cuerpo: `{action?, resource?}`. Respuesta: `PermissionSaved.Info`.
- Errores: 404 `PermissionSavedNotFoundError`, 409 `ConflictError`.
- Donante: transacción SQLite en `handlers/permission.rs`: lee la fila,
  comprueba el slot único `(project_id, action, resource)`, actualiza
  `action`, `resource` y `time_updated`, y devuelve la fila.
- Errores nuevos en `crates/oc-server/src/errors.rs`:
  `permission_saved_not_found`, `plugin_not_found` (y reutilizado
  `conflict_resource`).

## 3. `POST /api/debug/heap-dump`

- Upstream: `packages/server/src/handlers/debug.ts` → `HeapSnapshot.write`.
- Query: `directory` (absoluta), `global?` (aceptado por compatibilidad).
- Respuesta: `{path, pid, memory: {rss, heapTotal, heapUsed, external,
  arrayBuffers}}`.
- Donante: `handlers/location.rs` (`debug_heap_dump`) escribe un JSON de
  resumen de memoria del proceso leyendo `/proc/self/statm` y devuelve la
  ruta. Directorio por defecto: `<data_root>/heap`.

**Desviación documentada:** es un volcado Rust nativo, no un `.heapsnapshot`
de V8. El sobre de respuesta, `pid` y `memory` son compatibles; el archivo se
guarda como `.json` con una nota explícita.

## 4. `POST /api/integration/{id}/connect/external`

- Upstream: `packages/server/src/handlers/integration.ts` →
  `Integration.connection.external`
  (`packages/core/src/integration.ts`, `interfaces/connection.ts`).
- Cuerpo: `{methodID, answer?, label?}`. Sin cuerpo de respuesta (204).
- Error upstream: 400 `IntegrationAuthorizationError` cuando el método no
  existe; valida `form`.
- Donante:
  - `crates/oc-core/src/integration/types.rs`: `Method::External`,
    `ExternalValue`, `CredentialValue::External`.
  - `crates/oc-core/src/integration/mod.rs`:
    `IntegrationHost::connect_external()`.
  - `crates/oc-server/src/handlers/integration.rs`: ruta y handler.
  - Se añadieron brazos `External` en `console.rs`, `copilot.rs` y
    `providers_enterprise.rs` para mantener los matches exhaustivos.
- Los proveedores integrados no registran métodos `external`, por lo que el
  caso normal devuelve el mismo 400 de autorización que upstream.

## Cómo repetir esto para una versión futura

1. `scripts/freeze-version.sh <version> --base <anterior>` fija commit y
   contrato.
2. `scripts/contract-diff.py` muestra los endpoints añadidos/cambiados.
3. Para cada endpoint core nuevo: copiar el handler upstream relevante de
   `packages/server/src/handlers/<area>.ts`, identificar la llamada de core y
   mapearla a un crate del donante (`oc-server`, `oc-core`, `oc-plugin-host`).
4. Añadir ruta + handler + error tipado en `crates/oc-server/src/errors.rs`.
5. Añadir el cambio como parche en `patches/`, no como commit en el teléfono.
6. Ejecutar `scripts/verify-elf.sh` sobre el ELF resultante.

La regla sigue siendo: **ruta + error + comportamiento**, nunca sólo la ruta.

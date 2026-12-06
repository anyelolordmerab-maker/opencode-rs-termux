# Lo que falta por reescribir a Rust — OpenCode 2.4.3 en Termux

Fecha: 2026-12-03. Alcance: **todo lo que usa el OpenCode de terminal**
(CLI + TUI + servidor + plugins + PTY + proveedores). Quedan fuera `app`,
`ui`, `session-ui`, `gui-plugins` y `desktop`, como fija
`rust/docs/TERMUX-SCOPE.md`.

Este documento es la lista canónica de trabajo pendiente. Cada punto indica
**qué falta**, **dónde está el código Rust actual** y **cómo se verificará**.
Las causas raíz de los fallos y los riesgos del código están en
`reports/RUST-RISKS.md`.

---

## 0. Estado verificado hoy (2026-12-03, tras integrar los módulos de Sonnet)

| Área | Estado |
|---|---|
| Rutas del contrato 2.4.3 | **195 / 195** (116 core + 79 experimentales) |
| Rutas experimentales con contrato/estado real | 78 / 79 (solo `browser/tunnel` sin mux WS) |
| Catálogo `models.dev` v2.4.3 | **Portado** (`source.rs` con `type`, `capabilities` anidadas, `cost.text`, overrides por contexto) |
| Snapshot de modelos | Descargado del tag 2.4.3 y verificado por SHA-256 |
| Plugin ABI | Motor **Boa** embebido (JS puro Rust), sin Bun ni `.so` |
| Carga/descarga de plugins | `add_entry` / `remove_entry` usan el motor embebido primero |
| Preflight de compilación | `cargo check --workspace --all-targets` para host y Android, todos los errores en un reporte |
| Paridad funcional | ELF Android ejecutado en qemu con rootfs Termux; 23 casos curados: 15 PASS y 8 diferencias ya diagnosticadas |
| Módulos de Sonnet | `model_shape`, `provider_settings`, `project_discovery`, `location` integrados en `overlays/` y compilando |
| OpenAPI 2.4.3 | `contracts/openapi-2.4.3.json` (esquemas exactos; `/api/plugin/install` no existe → 404) |

Código Rust actual: **664.558 líneas** en 14 crates (`oc-core` 175k,
`oc-tui` 187k, `oc-ai` 71k, `oc-server` 36k, `oc-cli` 26k, `oc-client` 21k,
`oc-plugin-host` 11k, `oc-schema` 9k, resto 24k).

---

## 1. Bloqueantes para “igual que el instalado”

### 1.0 Diferencias de paridad pendientes (medidas)

1. `/api/provider`: añadir `settings.baseURL` (usar `provider_settings` + catálogo).
2. `/api/plugin`: forma exacta `{id, source, state, features}` (esquema en
   `contracts/openapi-2.4.3.json`); capturar los valores reales.
3. `/api/project`: conectar `project_discovery` al `ProjectStore` (el módulo ya
   está en `overlays/crates/oc-core/src/project_discovery.rs`).
4. `/api/info`: decidir si `version` debe reportar 2.4.3 y unificar `hostname`.
5. Barrido de las 85 rutas GET + mutante: aún no se ejecutó completo.

### 1.1 Motores que faltan detrás de rutas ya validadas

Las rutas ya validan payload y devuelven los errores 2.4.3; falta el motor
externo (modelo, TTS, relay) y el túnel:

| Método | Ruta | Qué falta |
|---|---|---|
| GET | `/api/experimental/browser/tunnel` | Única ruta aún genérica; falta túnel WS + proxy |
| POST | `/api/experimental/client-mcp/token` | Emisión/rotación de token con caducidad |
| POST | `/api/experimental/generate/decisions` | Validación 400 y 503 reales; falta backend de modelo |
| POST | `/api/experimental/generate/image` | Validación 400 y 503 reales; falta backend de imagen |
| POST | `/api/experimental/generate/text` | Validación 400 y 503 reales; falta proveedor de texto |
| POST | `/api/experimental/generate/video` | Validación 400 y 503 reales; falta job de vídeo |
| GET | `/api/experimental/generate/video/:id` | 404 `VideoNotFoundError` real; falta persistencia de jobs |
| POST | `/api/experimental/machine` | **403 `ForbiddenError`** como el oráculo |
| GET | `/api/experimental/machine/link` | **403 `ForbiddenError`** |
| DELETE | `/api/experimental/machine/:name` | **403 `ForbiddenError`** |
| POST | `/api/experimental/space/reset` | **Portado**: cambio de epoch y persistencia |
| POST | `/api/experimental/space/subscribe` | **Portado**: registro de suscripción (falta entrega SSE) |
| POST | `/api/experimental/space/sync` | **Portado**: snapshot/delta con cursores y páginas |
| POST | `/api/experimental/space/unsubscribe` | **Portado** |
| POST | `/api/experimental/space/write` | **Portado**: revisiones, límites y tombstones |
| POST | `/api/experimental/voice/session` | Validación 400/503 real; falta broker WebRTC/WS |

Además, estas áreas tienen CRUD pero no el motor detrás:

- **push**: falta el relay (APNs/FCM/WebPush), reintentos y cifrado.
- **voice**: falta TTS real y streaming de audio.
- **job**: falta un runner con colas, cancelación cooperativa y persistencia.
- **fs/watch**: falta watcher nativo (`notify`) y entrega de eventos.
- **media**: falta almacenamiento por hash, cuotas y limpieza.
- **machine**: falta el daemon de máquinas remotas.

### 1.2 Núcleo: cuerpos y validación de las 116 operaciones core

Las rutas existen y los GET principales ya se comparan. Falta cerrar:

- cuerpos exactos de `POST/PUT/PATCH/DELETE` (campos obligatorios, defaults,
  errores 400 con `_tag`);
- validación de tipos y rangos (hoy varios handlers aceptan `Value` libre);
- paginación, filtros y orden de listados;
- códigos 404/409/422 por caso;
- `location`/`directory` en todas las respuestas que lo llevan.

Se mide con el barrido mutante del harness (mismo `{}` contra ambos binarios).

### 1.3 PTY y `process-daemon`

`oc-pty` son **1.262 líneas**; el `process-daemon` upstream tiene **39 `.rs`**.
Falta:

- protocolo del daemon (attach/detach, múltiples clientes);
- buffer de scrollback y replay al reconectar;
- resize persistente y señales;
- recuperación tras muerte del cliente;
- límites de procesos y limpieza de zombies;
- integración con `OC_PTY_DAEMON` y con el modo in-process.

### 1.4 SQLite y migraciones

- migraciones de 2.4.3 (comparar `packages/core/src/storage` contra el esquema
  del donante);
- lectura/escritura bidireccional de una DB creada por el binario oficial;
- tablas de sesión, mensaje, parte, todo, permiso, snapshot y share;
- transacciones y recuperación ante cierre abrupto;
- backups y `VACUUM`.

### 1.5 SSE

- orden y payload de eventos (`session.updated`, `message.part.updated`, ...);
- `Last-Event-ID` y replay;
- heartbeats y desconexión limpia;
- `gzip`/`deflate` cuando el cliente lo pide;
- backpressure y límites por cliente.

### 1.6 MCP y OAuth

- transportes **stdio**, **HTTP** y **SSE**;
- OAuth: authorization code + PKCE, device flow, refresh y revocación;
- descubrimiento de tools/recursos/prompts;
- permisos por tool y por proyecto;
- timeouts, reintentos y errores del servidor MCP.

### 1.7 Code Mode

- intérprete/sandbox completo (`oc-core/src/tool/codemode.rs` es parcial);
- catálogo de funciones expuestas y límites de tiempo/memoria;
- aislamiento sin acceso arbitrario al host;
- paridad de resultados con 2.4.3.

### 1.8 Plugins (ABI completo)

El motor ya existe, pero falta la superficie del SDK:

- resolución de manifiesto (`package.json` → campo `opencode`);
- instalación/desinstalación de plugins npm y resolución de versiones;
- hooks de `auth`, `tool`, `chat.params`, `chat.headers`, `command`, `event`;
- permisos de plugin y aislamiento;
- bindings Boa para `tool`, `client`, `ui` y almacenamiento;
- compatibilidad con plugins publicados que hoy usan Bun.

### 1.9 AI y proveedores

- selección de ruta 2.4.3 (`sdk.opencodeai` vs `sdk.aisdk`, `recommended_api`);
- transformaciones de streaming por proveedor (OpenAI, Anthropic, Gemini,
  Bedrock, Mistral, Groq, OpenRouter, ...);
- parseo de tool-calls y razonamiento;
- reintentos, rate limits y errores normalizados;
- contabilidad de tokens y coste (incluidos tiers por contexto);
- imágenes, audio y PDF.

### 1.10 Autenticación

- `auth login/logout` completos;
- OAuth de proveedores y refresco de tokens;
- `CredentialValue::External` y su resolución;
- almacenamiento seguro y migración de credenciales.

### 1.11 Tools

- catálogo completo (bash, edit, read, write, grep, glob, lsp, task, todo,
  webfetch, websearch, ...);
- permisos por tool/proyecto y “always allow”;
- sandbox de rutas y límites de salida;
- paridad de mensajes de error.

### 1.12 LSP, formatters y sintaxis

- ciclo de vida de servidores LSP y diagnóstico en vivo;
- formatters por lenguaje y `format_on_save`;
- resaltado y temas con paridad visual.

### 1.13 Worktrees, snapshots y revert

- creación/eliminación de worktrees y limpieza;
- snapshots de sesión y restauración;
- revert de mensajes/partes y consistencia con la DB.

### 1.14 ACP

El donante tiene `oc-cli/src/acp/*`, pero falta el delta de 2.4.3:
`agent`, `client`, `compaction`, `connection`, `permission`, `prompt`,
`replay`, `perf`, `child` y `capabilities`.

### 1.15 Ruta del frontend (CLI/TUI) — corregido

El CLI/TUI oficial de 2.4.3 **ya está en Rust** (`packages/cli-rs`, ~200k
líneas). No hay que reescribirlo: hay que integrarlo. Su única dependencia
nativa es **OpenTUI**.

- `opentui` publica un `.so`/`.a` por plataforma en sus releases, y **no**
  incluye Android/bionic. Eso no significa que no se pueda: en este proyecto ya
  existe la receta que lo compila desde fuente con NDK + Zig
  (`~/termux-native-repo/build/RECETA-OPENTUI-ANDROID.md`; 0.9.4 validado con
  Zig 0.17.1) y el puerto Rust `~/community/opentui-rust-eternal`
  (pinned a `@opentui` 0.5.14, 127 escenarios IDENTICAL).
- `cli-rs` 2.4.3 consume `opentui` **0.9.9**. Caminos, en orden:
  1. Compilar `libopentui` 0.9.9 para `aarch64-linux-android` con la receta y
     enlazarlo estático (`opentui` feature `static`) dentro del ELF.
  2. Re-pinear `opentui-rust-eternal` de 0.5.14 a 0.9.9 y usarlo como backend
     puro Rust (sin librería nativa).
  3. Mantener la TUI pura Rust del donante (ya compila) y portar el delta.
- El ELF nunca lleva Bun/Node; OpenTUI es nativo y se enlaza estático.

### 1.15 CLI

Faltan comandos de nivel superior que sí tiene 2.4.3:

| Comando | Estado |
|---|---|
| `machine` | **añadido** (`list`/`add`/`remove` contra `/api/experimental/machine`) |
| `heap-dump` | **añadido** (`POST /api/debug/heap-dump`) |
| `agents`, `config`, `login`, `logout`, `export`, `import`, `switch` | existen parcialmente; falta paridad de flags y salida |
| `completion`, `serve`, `session`, `models`, `plugin`, `mcp`, `acp`, `api`, `debug`, `stats`, `mini`, `run`, `service`, `reload`, `pair`, `upgrade`, `uninstall` | presentes; falta delta de 2.4.3 |

### 1.16 TUI

- rutas/tabs/paneles de 2.4.3 (`routes`, `tabs`, `panel`, `dialog`, `plugins`);
- keymaps y comandos;
- goldens de pantalla y frame budget;
- editor, diffs, imágenes y adjuntos;
- paridad de temas.

---

## 2. Tamaño de la brecha (medido)

| Componente | Rust actual | Upstream 2.4.3 | Nota |
|---|---:|---:|---|
| CLI + UI + util | 32.585 | ~36.800 | `oc-cli` + `oc-client` vs `cli` + `api` + `util` |
| TUI | 187.597 | ~72.900 | donante más grande, pero de otra generación |
| Servidor | 35.934 | (TS) | rutas completas; conducta parcial |
| Core | 175.058 | (TS) | base v2.0.24 |
| AI | 71.585 | (TS) | adaptadores por cerrar |
| Plugins | 10.671 + Boa | ~50.000 | falta superficie SDK |
| PTY | 1.262 | 39 `.rs` | daemon incompleto |

La brecha **no es de volumen**: es de **versión y conducta**. Reescribir de cero
sería peor; el camino correcto es portar el delta y verificarlo contra el
oráculo.

---

## 3. Verificación pendiente (lo que decide si está “igual”)

1. **qemu + ELF Android** contra el binario oficial 2.4.3:
   - 23 casos curados (status + forma JSON);
   - 85 rutas GET del contrato;
   - barrido mutante (POST/PUT/PATCH/DELETE con cuerpo vacío).
2. **SSE**: orden y payload de una sesión real.
3. **SQLite**: DB oficial leída por Rust y viceversa.
4. **PTY**: resize, entrada/salida, cierre y reconexión.
5. **TUI**: goldens con PTY y secuencias de teclas.
6. **LLM**: cassettes de Anthropic/OpenAI/Gemini (request + stream).
7. **Plugins**: con y sin runtime externo, usando el motor embebido.
8. **RAM y tamaño** del ELF bajo qemu y en el teléfono.

---

## 4. Orden de ejecución

| Sprint | Contenido | Criterio de salida |
|---|---|---|
| S1 | Check verde + baseline qemu | `TOTAL_BUILD_ERRORS=0` y reporte de paridad sin crash |
| S2 | 16 genéricas + cuerpos core | barrido mutante sin diferencias de status |
| S3 | PTY, DB, SSE | suites dedicadas verdes |
| S4 | Plugins SDK | plugin de prueba con hooks/tools funciona sin Bun |
| S5 | AI/proveedores | cassettes verdes |
| S6 | CLI/TUI delta | comandos y goldens de 2.4.3 |
| S7 | ACP, tools, LSP | pruebas de integración |
| S8 | ELF final | tamaño/RAM medidos y `--version`, `serve`, API y TUI en el teléfono |

---

## 5. Definición de terminado

- `cargo check` host y Android sin errores.
- Las 195 rutas con conducta real (ninguna genérica).
- Barrido de contrato sin diferencias de status/forma (salvo desviaciones
  declaradas y justificadas).
- Suites de SSE, DB, PTY, TUI, LLM y plugins en verde.
- Un solo ELF `aarch64-bionic`, sin Bun/Node externo y sin `.so` sueltos.
- `--version`, `serve`, API y TUI funcionando en Termux con el mismo
  comportamiento que el OpenCode instalado.

## Progreso 2026-12-06 — port a mano

- **`job` (HECHO, run `47666697244` verde)**: `overlays/crates/oc-server/src/handlers/job_engine.rs` traduce línea a línea `packages/core/src/job/list.ts` (`toItem`, `item`, `read`), con la generación viva ganando por `notificationID`, backgrounded al final y test de las 5 variantes de recovery (codemode/shell/subagent/video/image). `job_list` usa la tabla `job` real vía `Database::transaction`. Fuente TS congelada en `reference/protocol/job243/`.


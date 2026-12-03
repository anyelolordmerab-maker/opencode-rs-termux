# Auditoría de cobertura Rust frente a OpenCode v2.4.3

Fecha: 2026-12-03
Fuente normativa: `OpenCode-2.4.3-servidor-Rust-informe-final.docx`
Contrato medido: `rust/crates/server/src/endpoints.rs` (190 operaciones)
Donante principal: `Eternal130/OpenCode-Rust` @ `cf5d0754c359660e43cc2036bed41fc8ced8066b` (MIT)

## 1. Qué dice el informe y qué se verificó

El informe concluye que Eternal130 es la base comunitaria más avanzada, pero que
declara paridad con **v2.0.24**, no con v2.4.3, y que no publica binarios
Android/Bionic. Esa conclusión se confirma. La novedad de esta auditoría es que
se midió el contrato real de v2.4.3 contra el OpenAPI del donante y se separó la
cobertura por capas, no sólo por número de endpoints.

## 2. Cobertura por capas

| Capa | ¿Eternal130 la cubre? | Evidencia en el repo | Brecha real |
|---|---|---|---|
| HTTP/OpenAPI/auth/errores | Sí, casi total | `crates/oc-server/src/routes.gen.rs`, `handlers/*`, `auth.rs`, `errors.rs` | 4 endpoints core y 48 experimentales |
| SSE y bus de eventos | Sí | `crates/oc-server/src/sse.rs`, `event_manifest.rs`, `oc-core/src/bus/*` | Falta diff de secuencias/orden v2.4.3 |
| PTY / WebSocket | Sí, con daemon | `oc-pty`, `oc-core/src/persistent_pty/*`, `handlers/pty*` | Falta probarlo en Bionic y con `OC_PTY_DAEMON=0` |
| Sesiones y dominio | Sí | `oc-core/src/engine/*`, `session`, `message`, `permission` | Delta semántico v2.0.24 → v2.4.3 sin medir |
| LLM/proveedores | Sí | `oc-ai` (111 `.rs`), cassettes y golden bodies | Adaptadores nuevos de v2.4.3 sin cassette |
| Herramientas/permisos | Sí | 14 tools, `permission/*`, `file_*`, `hooks.rs` | Aprobación de skills MCP por versión (v2.4.3) |
| Persistencia SQLite | Sí | `oc-core/src/database/*`, esquema drizzle-compatible | Migraciones v2.4.3 no probadas en ambos sentidos |
| MCP/LSP/plugins | Sí | `oc-core/src/mcp/*`, `oc-plugin-host` | OAuth/pooling/event streams de v2.4.3; Bun en Android |
| CLI | Sí | `oc-cli` (48 `.rs`) | Base v2.0.24, no v2.4.3 |
| TUI | Sí | `oc-tui` (207 `.rs`), `oc-tui-core` | Base v2.0.24; OpenTUI en Android requiere parches |
| Runtime/Android | No publicado | Sin target `aarch64-linux-android` | Termios, pthread, OpenTUI, TLS, PTY, rutas XDG |

## 2.1 Mapa de crates del donante (evidencia directa)

| Crate | `.rs` | Responsabilidad verificada |
|---|---:|---|
| `oc-core` | 204 | sesiones, mensajes, DB, tools, permisos, MCP, hooks, PTY persistente |
| `oc-tui` | 207 | pantallas, editor, diffs, temas, keymaps, diálogos |
| `oc-ai` | 111 | proveedores LLM, streaming, tool calls, cassettes |
| `oc-schema` | 50 | schemas y tipos compartidos |
| `oc-cli` | 48 | comandos, `serve`, `run`, `tui`, `api`, `models` |
| `oc-server` | 48 | rutas HTTP/SSE, auth, PTY WS, static assets |
| `oc-util` | 18 | paths, logging, procesos, entorno |
| `oc-plugin-host` | 14 | host de plugins Bun/JS |
| `oc-theme` | 12 | temas |
| `oc-client` | 10 | cliente HTTP |
| `oc-tui-core` | 7 | núcleo de render/input |
| `oc-syntax` | 5 | resaltado |
| `oc-pty` | 4 | daemon PTY |
| `oc-http` | 1 | capa HTTP |

Esto confirma que el donante **no es sólo un servidor**: cubre CLI, TUI, core,
AI, DB, MCP, plugins y PTY. Lo que no cubre es el target Android ni el delta
exacto v2.4.3.

## 3. Cobertura HTTP medida

| Métrica | Valor |
|---|---:|
| Operaciones del contrato v2.4.3 | 190 |
| Core | 115 |
| Experimentales | 75 |
| Operaciones del OpenAPI Eternal130 | 142 |
| Cubiertas por Eternal130 | 138 |
| Cobertura total | 72,6 % |
| Cobertura core | 96,5 % |
| Cobertura experimental | 36,0 % |

### 3.1 Faltan 4 endpoints core

- `GET /api/plugin/gui`
- `PATCH /api/permission/saved/{id}`
- `POST /api/debug/heap-dump`
- `POST /api/integration/{id}/connect/external`

### 3.2 Faltan 48 experimentales

Por prefijo: `push` 9, `artifacts` 7, `automation` 6, `generate` 5, `space` 5,
`machine` 3, `fs` 2, `job` 2, `voice` 2, y uno cada uno de `blob`, `browser`,
`flag`, `media`, `skill`, `usage`, `client-mcp`.

### 3.3 Operaciones del donante que ya no existen en v2.4.3

- `GET /api/experimental/persistent-pty/{id}/connect`
- `GET /api/pty/{id}/connect`
- `POST /api/experimental/generate`
- `POST /api/plugin/install`

Deben quedar como alias de compatibilidad o eliminarse con nota explícita.

## 4. Cobertura no-HTTP que el informe exige y no se mide con OpenAPI

El propio informe advierte que un OpenAPI idéntico no garantiza paridad. Faltan
pruebas diferenciales de:

- compresión gzip de cuerpos (v2.4.3);
- orden, deduplicación y reconexión de SSE;
- migraciones SQLite bidireccionales desde v2.4.3;
- PTY real en Android (resize, señales, cierre, procesos huérfanos);
- OAuth/MCP, scopes, pooling y aprobación de skills por versión;
- Code Mode `agent()`/`llm()` y JSON Schema;
- adaptadores LLM nuevos y tool calls;
- TLS/DNS con CA de Termux;
- rutas XDG, watchers y `service.json`.

## 5. Conclusión operativa

Eternal130 cubre **casi todo el core HTTP** y una parte importante del dominio,
pero **no es un binario v2.4.3 ni un binario Android**. El trabajo restante no es
“traducir de nuevo”: es (a) cerrar 4 core + 48 experimentales, (b) probar el delta
v2.0.24 → v2.4.3, (c) portar el runtime a Bionic y (d) demostrar comportamiento
con replay/shadow, no sólo con rutas.

Para que una versión futura sea reproducible, el proceso completo está en
`rust/docs/REWRITE-PIPELINE.md` y los scripts `scripts/contract-*.py`,
`scripts/translate-version.sh`, `scripts/build-termux-elf.sh` y
`scripts/verify-elf.sh`.

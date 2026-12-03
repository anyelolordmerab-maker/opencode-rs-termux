# Auditoría de código fuente: OpenCode v2.4.3 vs repos Rust

Fecha: 2026-12-03. Fuente: tag `v2.4.3` de `anomalyco/opencode` (17.422 rutas).

## 1. Rust que ya trae el propio v2.4.3

| Paquete | TS/TSX | `.rs` |
|---|---:|---:|
| `packages/cli-rs` | 616 (tests/fixtures) | **696** |
| `packages/process-daemon` | 1 | **39** |

`cli-rs` es CLI + TUI + ACP + API + store + service + plugin ABI en Rust, pero
es **cliente del servidor TypeScript**, no un servidor.

Totales del tag: **7.445 TS/TSX**, **735 `.rs`**.

## 2. Repos de la comunidad

| Repo | `.rs` | Crates | Cubre |
|---|---:|---:|---|
| Eternal130/OpenCode-Rust | 982 en crates (1.170 total) | 14 | servidor, core, AI, DB, PTY, plugins, CLI, TUI |
| vakandi/opencode-rust | 246 | 20 | superficie legacy `/session`; arquitectura, sesión, storage, MCP, LSP |
| ChrisFeldmeier/OpenCodeRust | 208 | 19 | similar a vakandi, referencia secundaria |
| EustaceSop / rodri45l / grave0x / aaronz / exgg1453 | — | — | andamiajes parciales, sin contrato 2.4.3 |

### Mapa de Eternal130

| Crate | `.rs` | Subsistema original cubierto |
|---|---:|---|
| `oc-core` | 204 | `core`, `data`, sesiones, DB, tools, permisos, MCP, hooks |
| `oc-tui` | 207 | `tui` de terminal |
| `oc-ai` | 111 | `ai`, proveedores LLM |
| `oc-server` | 49 | `server`, HTTP/SSE/PTY |
| `oc-schema` | 50 | `schema`, `protocol` |
| `oc-cli` | 48 | `cli` |
| `oc-util` | 18 | `util` |
| `oc-plugin-host` | 14 | `plugin` |
| `oc-theme` | 12 | tema |
| `oc-client` | 10 | `client` |
| `oc-tui-core` | 7 | render/input |
| `oc-syntax` | 5 | resaltado |
| `oc-pty` | 4 | PTY parcial |
| `oc-http` | 1 | capa HTTP |

## 3. Lo que falta según el objetivo

### Si “completo” = servidor + CLI + TUI (estado 2026-12-03)

- **195/195 rutas** en el servidor; de las 79 experimentales, **63 tienen
  storage durable real** y **16 siguen devolviendo una respuesta genérica**
  (lista exacta en `reports/MISSING-RUST.md`).
- **Catálogo `models.dev` v2.4.3 portado**: esquema v2 (`type`, `capabilities`
  anidadas, `cost.text`, overrides por contexto) y snapshot del tag 2.4.3
  verificado por SHA-256.
- **Plugin ABI sin Bun**: crate `oc-js-plugin` con motor **Boa** (JS puro Rust)
  integrado en `oc-plugin-host`; falta la superficie SDK completa (manifiesto,
  npm, tools, auth, permisos).
- **CLI/TUI**: sigue siendo la base v2.0.24. Faltan los comandos `machine` y
  `heap-dump` y el delta de rutas/paneles/keymaps de 2.4.3.
- **`codemode` (27 TS), `merman` (89 TS), `latex` (14 TS)**: parciales.
- **`process-daemon`**: 39 `.rs` upstream; donante sólo `oc-pty` (1.262 líneas).
- **PTY, SQLite, SSE, MCP/OAuth, tools, LSP, snapshots y ACP**: conducta
  parcial; se cierran con las suites de paridad.

### Si “completo” = todo el repositorio original

Faltan además **~3.476 archivos TS/TSX** sin equivalente Rust conocido:

| Paquete | TS/TSX |
|---|---:|
| `packages/app` | 1.302 |
| `packages/gui-plugins` | 1.268 |
| `packages/ui` | 344 |
| `packages/session-ui` | 303 |
| `packages/desktop` | 259 |

El informe original excluía escritorio/web; por eso el ELF objetivo es
CLI+TUI+server, no GUI.

## 4. Conclusión

Eternal130 cubre la **estructura** del backend y del cliente de terminal, con
base v2.0.24. La brecha ya no es de rutas: es de **conducta y versión**. El
trabajo pendiente está priorizado en `reports/MISSING-RUST.md`. El preflight
`rust-check.yml` compila todo el workspace para host y Android en una pasada, y
el harness `functional-parity-android.yml` ejecuta el ELF real bajo qemu contra
el binario oficial 2.4.3. Ningún repo comunitario cubre el frontend web/desktop.

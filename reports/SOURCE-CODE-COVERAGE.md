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

### Si “completo” = servidor + CLI + TUI

- **Conducta real de 195 endpoints**: las rutas están cubiertas por parches, pero
  50 experimentales son envelopes, no subsistemas reales.
- **Integrar `packages/cli-rs` v2.4.3** en el ELF; hoy el binario usa CLI/TUI
  v2.0.24 del donante.
- **Delta semántico v2.0.24 → v2.4.3**: gzip, orden SSE, migraciones SQLite,
  PTY en Bionic, MCP/OAuth/skills, Code Mode, adaptadores LLM.
- **`codemode` (27 TS), `merman` (89 TS), `latex` (14 TS)**: prácticamente sin
  equivalente Rust en la comunidad.
- **`process-daemon`**: 39 `.rs` upstream; donante sólo `oc-pty` (4 `.rs`).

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
base v2.0.24. Ningún repo comunitario cubre el frontend web/desktop. Para decir
“2.4.3 completo en Rust” hay que cerrar conducta, integrar `cli-rs`, portar
`codemode`/`merman`/`latex`/plugin GUI y decidir si el frente web entra en
alcance. El pipeline de versiones futuras existe, pero requiere una corrida
real con `execute=true` y `app lift`.

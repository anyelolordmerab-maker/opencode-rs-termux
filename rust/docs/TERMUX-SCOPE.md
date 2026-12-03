# Alcance Termux: qué se porta a Rust y qué no

Este documento fija el alcance real de “OpenCode nativo para Termux”. No incluye
frente web ni escritorio, porque el usuario los usa en terminal.

## 1. Lo que SÍ se porta a Rust

| Paquete original | Estado en el ELF | Acción pendiente |
|---|---|---|
| `server` | Rutas 195/195; core real | Conducta real de experimentales |
| `core` | `oc-core` 204 `.rs`, base v2.0.24 | Delta semántico v2.0.24 → v2.4.3 |
| `ai` | `oc-ai` 111 `.rs` | Adaptadores/cassettes 2.4.3 |
| `schema` + `protocol` | `oc-schema` 50 `.rs`, contrato 195 | — |
| `cli` | `oc-cli` v2.0.24 | Integrar `packages/cli-rs` v2.4.3; fuente se obtiene con `scripts/fetch-cli-rs.sh 2.4.3` |
| `tui` | `oc-tui` v2.0.24 | Integrar TUI de `cli-rs` v2.4.3 (mismo fetch) |
| `plugin` / `plugins` | `oc-plugin-host`, sin Bun embebido | ABI Rust para plugins reales |
| `codemode` | Parcial: `oc-core/src/tool/codemode.rs` y seam en `EngineOptions` | Completar intérprete y catálogo |
| `process-daemon` | `oc-pty` 4 `.rs` + PTY in-process | Paridad completa del daemon PTY |
| `merman` / `latex` | Parcial: `oc-tui/.../markdown.rs` ya renderiza fences | Completar render y extensiones |
| `data` / `util` / `client` / `theme` / `syntax` | Parcial | Cerrar deltas |
| Subsistemas experimentales | Envelopes 200 | Storage real: artifacts, blob, automation, push, voice, machine, space, job, fs watch, usage, browser tunnel |

## 2. Lo que NO se porta

| Paquete | Razón |
|---|---|
| `app` | Frontend web; no usado en terminal |
| `ui` | Componentes web |
| `session-ui` | UI web de sesiones |
| `gui-plugins` | Plugins gráficos web |
| `desktop` | App Tauri/Electron; irrelevante en Android |

Meterlos subiría tamaño y RAM, justo lo que se quiere evitar.

## 3. Cómo funciona hoy el OpenCode del teléfono

Los binarios actuales son JS sobre Bun. Al ejecutar `opencode`:

1. `cli` arranca y levanta `server` en el mismo proceso.
2. `tui` dibuja en el PTY de Termux.
3. `core` maneja sesiones, DB, tools, permisos y MCP.
4. `ai` habla con proveedores.
5. Los plugins se ejecutan con Bun/Node externo, no embebido.
6. `app`, `ui`, `session-ui`, `gui-plugins` y `desktop` solo se usan si se abre
   la UI web o la app de escritorio.

El ELF Rust persigue exactamente los puntos 1–5, sin JS en el binario.

## 4. Regla de oro

- Un solo ELF aarch64-bionic.
- Sin `.so` propios; solo libc/libdl del sistema.
- Sin Bun/Node dentro del ELF. Si no hay runtime externo, los plugins se
  deshabilitan con error controlado, no se inventan.
- 195 rutas, pero no se declara paridad hasta que haya replay/shadow real.
- Toda corrección se escribe en un script o parche, nunca solo en la charla.

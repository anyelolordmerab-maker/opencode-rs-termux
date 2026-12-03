# Alcance Termux: qué se porta a Rust y qué no

Este documento fija el alcance real de “OpenCode nativo para Termux”. No incluye
frente web ni escritorio, porque el usuario los usa en terminal.

## 1. Lo que SÍ se porta a Rust

Estado detallado y orden de trabajo: `reports/MISSING-RUST.md`.

| Paquete original | Estado en el ELF (2026-12-03) | Acción pendiente |
|---|---|---|
| `server` | Rutas **195/195**; 63 experimentales con storage real y 16 genéricas | Sustituir las 16 genéricas y cerrar cuerpos/validación de las 116 core |
| `core` | `oc-core` 175k líneas, base v2.0.24 | Delta semántico v2.0.24 → v2.4.3 |
| `ai` | `oc-ai` 71k líneas; catálogo `models.dev` v2.4.3 portado | Adaptadores, streaming y coste 2.4.3 |
| `schema` + `protocol` | `oc-schema` 9k líneas, contrato 195 | Campos v2 (`type`, `temperature`) ya portados |
| `cli` | `oc-cli` v2.0.24 | Faltan `machine` y `heap-dump`; paridad de flags del resto |
| `tui` | `oc-tui` 187k líneas, v2.0.24 | Delta de rutas/paneles/keymaps de 2.4.3 |
| `plugin` / `plugins` | `oc-js-plugin` con **Boa** embebido, sin Bun | Superficie SDK: manifiesto, npm, `tool`/`auth`/`chat.params`, permisos |
| `codemode` | Parcial: `oc-core/src/tool/codemode.rs` y seam en `EngineOptions` | Completar intérprete y catálogo |
| `process-daemon` | `oc-pty` 1.262 líneas + PTY in-process | Protocolo del daemon, replay y reconexión |
| `merman` / `latex` | Parcial: `oc-tui/.../markdown.rs` ya renderiza fences | Completar render y extensiones |
| `data` / `util` / `client` / `theme` / `syntax` | Parcial | Cerrar deltas |
| Subsistemas experimentales | Artifacts, blob, automation, machine, space, job, usage, flag, fs-watch, push, voice, client-mcp, media y skill-file con estado durable | Motores reales de push, voice/TTS, generate, browser tunnel, space sync y job runner |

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

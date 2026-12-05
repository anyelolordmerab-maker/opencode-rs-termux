# Inventario profundo y exacto — qué NO es Rust en el OpenCode nativo 2.4.3

2026-12-05. Medido con `grep`/`git show` sobre el repo y el donante,
no estimado. `INVENTORY-RUST-PURE.md` anterior solo cubría C/C++; este lo
sustituye y amplía.

## Metodología

```bash
# Procesos en runtime desde Rust
grep -rhoE 'Command::new\("[^"]+"\)' overlays/crates/*/src | sort | uniq -c
# JS/TS embebido
grep -rn 'include_str!\|include_bytes!' overlays/crates/*/src | grep -E '\.(js|ts|json)'
git ls-tree -r --name-only <donor> | grep -E '\.(js|ts|mjs|cjs)$'
# Nativo en el ELF
readelf -d <elf> | grep NEEDED
grep -rn 'cc::Build\|CXXSTDLIB\|staticlib' recipes/ .github/workflows/
```

## Resultado: 6 bloques NO-Rust

| # | Bloque | Magnitud | ¿Entra en el ELF? | ¿Se ejecuta? | Estado |
|---|---|---:|---|---|---|
| 1 | **JS del plugin host** (`host.js`) | **5.431 líneas** | Sí (`include_str!`) | Sí, con Bun/Node | ⛔ no portado |
| 2 | **Renderer OpenTUI** (`opentui/src/native`) | 456 símbolos C ABI, 623 usos, `libopentui.a` 9,38 MB compr. | Sí | Sí | ⛔ no portado |
| 3 | **SQLite C** (`libsqlite3-sys`, bundled) | librería C | Sí | Sí | ⛔ no portado |
| 4 | **Crypto C** (`aws-lc-sys`) | librería C | Sí | Sí | ⛔ no portado |
| 5 | **zlib C** (`libz-sys`) | librería C | Sí | Sí | parcial: `flate2` rust_backend disponible |
| 6 | **Bun/Node como proceso externo** | runtime | No (no se empaqueta) | Sí, si hay plugins | ⛔ fachada sigue ahí |
| 7 | **Zig libc++/libc++abi** dentro de `libopentui.a` | incluidos | Sí | Sí | ⛔ depende de 2 |
| 8 | **`liblog`/`libm`/`libdl`** del linker Android | NEEDED | Sí | Sí | sistema (bionic), inevitable salvo syscall Rust |

Detalle del bloque 2 (medido en `recipes/opentui-sys/build.rs`): el archive
`libopentui.a` contiene el runtime C++ de Zig; en Android se enlaza además
`log` (para `__android_log_*`), `m` y `dl`. Quitar el bloque 2 elimina 7 y
reduce 8 a lo que el linker bionic exige.

Además, **procesos del sistema invocados en runtime** (no son "Rust", pero
son externos al ELF): `git` (7 sitios), `hg` (1), `bash` (1), `az` (1). El
discovery de proyectos ya es Rust puro; quedan llamadas en `project.rs` y
`plugins.rs`.

### Bloque 1 — `host.js` (el más grande y el que faltaba en el inventario anterior)

- `crates/oc-plugin-host/src/host/host.js` en el donante: **5.431 líneas**.
- `overlays/crates/oc-plugin-host/src/lib.rs:146`: `include_str!("host/host.js")`.
- `lib.rs:447`: `host_js::materialize(&sandbox, HOST_JS)` → escribe el JS al
  sandbox y lo ejecuta con Bun (o Node).
- Implementa: carga ESM/CJS/npm, JSON-RPC NDJSON sobre stdio, puentes de
  contexto (comandos, hooks, storage KV, sesión), fan-out de eventos y
  hot-reload.
- **No hay reemplazo Boa completo**: `oc-js-plugin` solo implementa un
  `opencode.hook` mínimo con un test; no cubre el ABI de 5.431 líneas.

### Bloque 2 — Renderer C de OpenTUI

- `recipes/opentui-sys/src/generated.rs`: 222 KB, 456 declaraciones C ABI.
- `recipes/opentui-crate/src/native/`: 16 archivos, 15 con FFI, 623 símbolos.
- No existe backend Rust puro oficial en 0.9.9 ni en `main`.

### Bloques 3–5 — Librerías C transitivas

`rusqlite` (bundled SQLite), `aws-lc-rs` (TLS), `libz-sys`. `tree-sitter`
también compila su parser C (aunque la API es Rust).

### Bloque 6 — Bun/Node

- Ya no se descarga ni se empaqueta (`patch-no-bun.py`).
- Pero `oc-plugin-host` sigue modelado sobre Bun y materializa `host.js`.

## Lo que SÍ es Rust 100% (no portar)

- CLI + framework TUI: `app/`, `widget/`, `layout/`, `style/`, `input/`,
  `host/`, `syntax/`, `packages/cli-rs`.
- Servidor 2.4.3: 195/195 rutas, OpenAPI, 71 IDs, esquema BD, SSE, PTY WS,
  media/blob, project/vcs/model/provider, plugin builtin repair.
- Motor Boa (`oc-js-plugin`), sin Bun descargado.
- Contrato, preflight, scripts de versión y reproducibilidad.

## Orden real de port (por impacto y dependencia)

1. **Bloque 1**: port `host.js` a Rust (reutilizando `oc-js-plugin` y
   implementando el ABI de hooks/comandos/RPC que hoy hace el JS).
   → elimina Bun/Node de ejecución y ~5.431 líneas de JS embebido.
2. **Bloque 2**: port `native/` a Rust.
   → elimina `libopentui.a` y `libc++_static` (mayor ahorro de tamaño/RAM).
3. **Bloques 3–5**: driver SQLite puro, TLS con menos C, `flate2` rust_backend.
4. **Bloque 6**: desaparece al cerrar 1.
5. Procesos `git`/`hg`/`az`: portar a Rust (`gix` ya en marcha) para que el
   ELF no dependa de Binarios del sistema.

## Gate de "100% Rust"

- `cargo check --target aarch64-linux-android` sin `cc::Build`, sin
  `CXXSTDLIB`, sin `libopentui.a`, sin `include_str!("host/host.js")`.
- `readelf -d`: solo `libc.so`, `libm.so`, `libdl.so` del linker bionic.
- `grep -r 'Command::new("git"\|"hg"\|"bash"\|"az"'` → 0 en producción.
- `grep -r '\.(js|ts)'` en `include_str!` → 0.
- Paridad 195 operaciones + SSE + PTY WS en verde.

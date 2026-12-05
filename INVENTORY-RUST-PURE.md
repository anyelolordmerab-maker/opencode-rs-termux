# Inventario real — hacia un ELF 100% Rust (OpenCode 2.4.3, Termux)

Fecha: 2026-12-05. Medido desde `recipes/`, `overlays/` y los `Cargo.lock`
reales; no estimado.

## Resumen ejecutivo

El ELF actual **no es 100% Rust**. Es Rust + **C/C++ nativo** en cuatro
bloques. Para que sea Rust puro hay que sustituir esos cuatro bloques por
implementaciones Rust. El más grande es el renderer de OpenTUI; el resto son
bibliotecas del sistema compiladas desde C por dependencias `*-sys`.

| # | Bloque no-Rust | Tamaño medido | Estado hoy | Sustitución Rust |
|---|---|---:|---|---|
| 1 | `libopentui.a` (renderer C/Zig) | 9.381.888 B (artefacto) / ~39 MB sin comprimir | Enlazado vía `opentui-sys` (`static`) con `CXXSTDLIB=c++_static` | Portar `opentui/src/native` (456 declaraciones en `generated.rs`, 623 usos en `native/`) a módulos Rust que implementen la misma API sobre el state Rust |
| 2 | `libsqlite3-sys` (SQLite `bundled`) | incluido en el ELF | `rusqlite` con `features=["bundled"]` en `oc-core` y `oc-server` | `rusqlite` con `libsqlite3-sys` externo no sirve (no hay .so); usar `sqlite` puro Rust (p.e. `sqlite3` en Rust) o `redb`/`sled` reescribiendo el store |
| 3 | `aws-lc-sys` (TLS/crypto C) | incluido en el ELF | `rustls` → `aws-lc-rs` | Cambiar a `ring` (C/asm mínimo) o `rustls` con proveedor puro Rust |
| 4 | `libz-sys`, `libgit2-sys` | incluidos en el ELF | compresión y git | `flate2` con backend `rust_backend`, `gix` puro Rust |

**Nota honesta:** `ring`, `libsqlite3` y `tree-sitter` contienen algo de C/asm;
"100% Rust" estricto significa eliminar incluso esos. Es alcanzable pero es un
proyecto grande, no un cambio de bandera.

## Bloque 1 — OpenTUI native (el más grande)

- `recipes/opentui-sys/src/generated.rs`: **222 KB**, 456 declaraciones del C ABI.
- `recipes/opentui-crate/src/native/`: 16 archivos, 15 con FFI, **623 símbolos `sys::`**.
- Archivos con más símbolos (prioridad de port): ver §3 abajo.
- Arriba de esa capa, `app/`, `widget/`, `layout/`, `style/`, `input/`, `host/`, `syntax/` son Rust puro (0 FFI).
- No existe backend Rust puro oficial en `opentui` 0.9.9 ni en `main` (verificado en GitHub).

**No aplica `rust-anything`**: esa herramienta traduce TS/JS→Rust; el ABI es C.

### Plan de port (por unidades)

1. `buffer.rs` + `cell.rs` + `style.rs` → `Buffer`/`Cell` Rust con `Vec<Cell>` y diseño de estilos ya existente en `style/`.
2. `node.rs` / `text.rs` → árbol de nodos Rust con layout ya existente (`taffy`/`layout/`).
3. `session.rs` / `frame.rs` → session Rust puro con surface Rust existente (`app/`).
4. `terminal.rs` / `input.rs` → usar `crossterm`/`termios` Rust (ya hay fork bionic).
5. Eliminar `opentui-sys`, `build.rs` de C, `CXXSTDLIB=c++_static` y `-lc++abi` del workflow.

Criterio de gate: `cargo check --target aarch64-linux-android` sin `cc::Build`, sin
`OPENTUI_LIB_DIR`, sin `libopentui.a`, y prueba de render golden.

## Bloque 2 — SQLite

- Hoy: `rusqlite = { version = "0.32", features = ["bundled", "backup"] }`.
- `bundled` compila SQLite C fuente dentro del ELF.
- Alternativa Rust puro realista: `sqlite` crate (pure Rust) manteniendo el
  esquema SQL; `rusqlite` no puede evitar C.
- Superficie a portar: `oc-core/src/database/*` (bootstrap, migrations, schema,
  store de project/session/event/kv). El SQL es estándar; el cambio es el driver.

## Bloque 3 — Crypto/TLS

- `aws-lc-sys` entra por `reqwest` con `rustls-tls` (default provider aws-lc).
- `ring` también tiene C/asm, pero mucho menor; un proveedor 100% Rust
  (p.e. `rustls` con `aws-lc` sustituido) es un port criptográfico, no aconsejable
  de improvisar.
- Mínimo sensato: pasar a `rustls-tls` con `ring`, documentando que queda asm/C
  mínimo.

## Bloque 4 — zlib y git

- `libz-sys`: `flate2` ya tiene backend `rust_backend`; fijar `default-features=false, features=["rust_backend"]`.
- `libgit2-sys`: sustituir por `gix` puro Rust en `project` y `vcs`.
  Hoy el discovery ya es Rust puro (lee `.git`), pero la dependencia sigue en el grafo.

## Lo que ya es Rust y NO hay que portar

- CLI: `packages/cli-rs` 2.4.3 completo.
- Framework TUI: `app/`, `widget/`, `layout/`, `style/`, `input/`, `host/`, `syntax/`.
- Servidor: 195/195 rutas, OpenAPI 2.4.3, validación, SSE, PTY WS, media/blob,
  esquema BD 2.4.3, plugin builtin repair.
- Plugins JS: motor Boa embebido (`oc-js-plugin`), sin Bun descargado.
- Contrato y utilidades: 71 patrones de ID, errores 2.4.3, preflight.

## Orden de ejecución recomendado

1. **Bloque 1** (mayor impacto en tamaño y RAM): port `native/` a Rust.
2. **Bloque 4** (fácil): `flate2` rust_backend + `gix`.
3. **Bloque 2**: driver SQLite puro Rust.
4. **Bloque 3**: proveedor TLS con menos C (ring) o puro Rust.
5. Gate final: `readelf -d` sin NEEDED externos salvo libc/libm/libdl del linker bionic,
   sin `libopentui.a` ni `libc++_shared.so`, smoke qemu, paridad 195 ops.

## Verificación

```bash
python3 scripts/preflight-static.py
gh workflow run rust-check.yml --ref main
gh workflow run build-frontend-android.yml --ref main -f cli_ref=v2.4.3
gh workflow run verify-frontend-elf.yml --ref main -f run_id=<build>
gh workflow run functional-parity-android.yml --ref main -f version=2.4.3 \
  -f oracle_asset=opencode-linux-x64.tar.gz -f mutating=true
```

# Verificación del artefacto Android — 2026-12-03

Run: `47123064287` (`build-donor-server-android.yml`), commit `a6d831d`.
Estado: **success**. No se descargó nada al teléfono.

| Elemento | Valor |
|---|---|
| Artefacto | `opencode-rust-android-cf5d0754c359` |
| ZIP del artefacto | 36.867.476 bytes |
| SHA-256 del ZIP | `9325dde7de1adafa9a8e1b566a34b0bbbce2e75639c4a20d1933332e93086e58` |
| ELF `opencode-rust-android` | 58 MiB |
| Paquete `tar.zst` | 16 MiB (zstd -19) |
| Checksum | `opencode-rust-android-cf5d0754c359.tar.zst.sha256` |
| Expirado | No |

## Parches aplicados en el build

1. `patches/termios-android/` — `termios` acepta `target_os="android"`.
2. `scripts/patch-opentui-android.py` — `__errno`, `pipe2`, `ptsname_r`, `SIGTSTP`, `close_range`/`sysconf`.
3. Shim `libpthread.so` → `INPUT(-lc)`.
4. `patches/donor-core-gaps.patch` — 4 endpoints core reales.
5. `patches/donor-experimental.patch` — 50 rutas experimentales.
6. `patches/donor-size-opt.patch` — `lto="fat"`, `codegen-units=1`, `opt-level="z"`, `strip=true`.

## Resultado del tamaño

El ELF quedó en **58 MiB**, frente a los ~59,5 MB del artefacto anterior. La
ganancia es pequeña porque el donante ya usaba `lto="thin"` y `strip="symbols"`.
El `tar.zst` de 16 MiB es el tamaño relevante para descargar.

## Falta verificar en el teléfono (requiere autorización)

- `file` → ELF aarch64-bionic, sin `.so` propios.
- `--version`, `serve`, `/api/info`, `/api/session`, TUI en PTY.
- RAM en reposo y bajo carga.
- Que no haya Bun/Node embebido ni subprocesos huérfanos.

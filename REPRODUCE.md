# Reproducir el ELF Rust de OpenCode 2.4.3 para Termux

Todo lo necesario para reconstruir el binario está en este repositorio:
**código fuente (`overlays/`), transformaciones (`scripts/`) y workflows**.
No hay pasos manuales fuera del repo.

## 1. Entradas congeladas

| Entrada | Valor |
|---|---|
| Versión objetivo | **2.4.3** |
| Donante Rust | `Eternal130/OpenCode-Rust` @ `cf5d0754c359660e43cc2036bed41fc8ced8066b` (MIT) |
| Contrato | `contracts/2.4.3.json` (195 operaciones) |
| Snapshot `models.dev` | tag `v2.4.3`, SHA-256 `84218d33aacf0f589e872e5854b55f2b27b7a9da71bc7b1ff3bc64023f5f612f` |
| Toolchain | Rust **1.99.0** (`rust-toolchain.toml` del donante) |
| Target | `aarch64-linux-android` (API 24, bionic) |
| NDK | r27 (el que trae el runner de GitHub) |

## 2. Dónde está el código

```
overlays/                 # FUENTE DE VERDAD: árbol espejo del donante
  Cargo.toml
  crates/oc-server/src/handlers/experimental.rs
  crates/oc-server/src/handlers/space.rs
  crates/oc-server/src/handlers/mod.rs
  crates/oc-core/src/provider_catalog/source.rs
  crates/oc-schema/src/model.rs
  crates/oc-cli/src/{main.rs,cli.rs,handlers/misc.rs}
  crates/oc-js-plugin/{Cargo.toml,src/lib.rs}
  ... (38 archivos)
scripts/apply-overlays.sh # copia overlays/ sobre el donante (idempotente)
scripts/patch-donor-android.sh # overlays + termios Android + snapshot
scripts/verify-patches.sh # donante limpio + overlays -> comprueba el árbol
patches/                  # artefactos de revisión (NO son la fuente)
  termios-android/        # crate vendorizado (Android no tiene termios 0.2.2)
  donor-*.patch           # diff histórico para revisión
```

Cambiar comportamiento = editar el archivo en `overlays/`, nunca un parche a
mano.

## 3. Reproducir

```bash
# 1. donante en el commit fijo
scripts/fetch-eternal130.sh vendor/eternal130

# 2. verificar que los overlays reconstruyen el árbol
DONOR_DIR=vendor/eternal130 scripts/verify-patches.sh

# 3. aplicar overlays + termios + snapshot
scripts/patch-donor-android.sh vendor/eternal130

# 4. comprobar tipos (host y Android) — esto es el "preflight"
cd vendor/eternal130
cargo check --workspace --all-targets
CC=$(find "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin" -name 'aarch64-linux-android24-clang')
AR="$(dirname "$CC")/llvm-ar" cargo check --workspace --all-targets --target aarch64-linux-android

# 5. construir el ELF
cd -
scripts/build-termux-elf.sh --out "$PWD/dist"
scripts/verify-elf.sh "$PWD/dist/opencode-rust-android"
```

En CI esto es `rust-check.yml` (host + Android + clippy) y
`build-donor-server-android.yml` (artefacto final).

## 4. Paridad contra el binario oficial

- `functional-parity-android.yml`: construye el ELF, lo ejecuta en un **rootfs
  Termux real** bajo `qemu-aarch64-static` (sin Docker) y lo compara con el
  release oficial 2.4.3.
- `scripts/fetch-termux-rootfs.py`: baja el rootfs OCI con `curl` + `tar`.
- `scripts/parity-http.py`: 23 casos curados + rutas del contrato
  (`--contract contracts/2.4.3.json`, `--mutating` opcional).
- `scripts/parity-report.py`: genera `PARITY-MATRIX.md` con PASS/SHAPE/FAIL.

## 5. Por qué este diseño no se rompe como antes

| Antes | Ahora |
|---|---|
| Parche regenerado desde `HEAD~1` → sólo el último delta | `overlays/` es la fuente; no hay base que elegir |
| `git apply` falla si el donante cambia de contexto | Copia de archivos completos, idempotente |
| `cargo check ... || true` ocultaba errores | El step propaga el código real de cargo |
| Errores descubiertos de uno en uno | Host + Android + clippy en paralelo, todos los diagnósticos |
| Toolchain/target desalineados | 1.99.0 fijo y `--toolchain 1.99.0` |

## 6. Identidad del artefacto verificado

- Run `47123064287`, artefacto `opencode-rust-android-cf5d0754c359`.
- ZIP 36.867.476 B, SHA-256 `9325dde7de1adafa9a8e1b566a34b0bbbce2e75639c4a20d1933332e93086e58`.
- ELF 58 MiB, `tar.zst` 16 MiB. **No descargado al teléfono** (requiere
  autorización explícita).

## Frontend `opencode-native` 2.4.3 (bionic)

```sh
# Compila el CLI/TUI oficial + servidor Rust embebido (en CI, nunca en el teléfono).
gh workflow run build-frontend-android.yml --ref main \
  -f cli_ref=v2.4.3 -f opentui_run_id=47216117648

# Verifica el ELF resultante sin descargarlo al teléfono.
gh workflow run verify-frontend-elf.yml --ref main -f run_id=<run del build>
```

El workflow ensambla el donante, aplica `overlays/`, ejecuta
`scripts/integrate-donor-server.py` (hace que `opencode serve` arranque
`oc_server::boot::boot_and_serve` en el mismo proceso) y publica
`opencode-native-android-v2.4.3` + `.sha256`.

Preflight obligatorio antes de cada build:

```sh
python3 scripts/preflight-static.py
```

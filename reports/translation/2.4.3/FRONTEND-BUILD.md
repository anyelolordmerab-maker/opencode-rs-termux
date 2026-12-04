# Frontend `opencode-native` (2.4.3) para bionic

## Estado

- Compila y enlaza para `aarch64-linux-android` (run `47346483653`).
- ELF verificado en CI sin descargarlo al teléfono (run `47348427834`):
  - `ELF 64-bit LSB pie executable, ARM aarch64`
  - `INTERP /system/bin/linker64`
  - NEEDED: `libc.so`, `libm.so`, `libdl.so`, `libc++_shared.so`
  - 445 MB con debug; el siguiente build lo enlaza estático y lo stripéa.

## Fallos que costaron builds (ya corregidos)

| Síntoma | Causa | Arreglo |
| --- | --- | --- |
| `couldn't read .../ui/src/assets/audio/*.mp3` | sparse checkout sin `packages/ui` | añadir `/packages/ui/`, `/packages/core/src/`, `/packages/opencode/` |
| `unable to find library -lpthread` | bionic no tiene stub; pthread vive en libc | no emitir `-lpthread` en `*-android` |
| warnings `master`/`name` sin usar | `ptsname_r` bajo `cfg(linux)` | `cfg(any(linux, android))` |
| `libc++_shared.so` como NEEDED | el crate `cc` enlaza C++ dinámico | `CXXSTDLIB=c++_static` + `-lc++abi` + `llvm-strip` |
| artefacto sin binario | `upload-artifact` con ruta absoluta `/tmp/...` | copiar logs al workspace |
| `use of unstable hasher_prefixfree_extras` | `Hasher::write_str` | `Hasher::write(bytes)` |
| `mismatched types` en `SqliteProjectStore::new` | `engine.db` es `Arc<Database>` | `(*state.engine.db).clone()` |
| `Process completed with exit code 1` en Verify | `llvm-strip` no encontrado por PATH | derivarlo de `CC` y no fallar si falta |

## Integración servidor + CLI

`scripts/integrate-donor-server.py` inyecta `oc-server` como dependencia de
`crates/cli`, añade `internal_server.rs` y hace que `opencode serve` arranque
`oc_server::boot::boot_and_serve` en el mismo proceso (modo `--service` con
fichero de registro y modo `--stdio` con una línea JSON). El workflow
`build-frontend-android.yml` ensambla el donante, aplica overlays y ejecuta la
integración antes de compilar.

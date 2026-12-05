# OpenCode 2.4.3 → Rust nativo Termux — documento maestro

Fecha: 2026-12-03
Repositorio de trabajo: `https://github.com/anyelolordmerab-maker/opencode-rs-termux`
Rama: `main` · commit de referencia: `2242e58`
Objetivo: un **único ELF `aarch64-bionic`** con **server + CLI + TUI + plugins** en
Rust, sin Bun/Node ni `.so` sueltos, que se comporte como el OpenCode 2.4.3 que ya
está instalado en Termux.

---

## 0. Estado real (medido, no estimado)

| Elemento | Estado |
|---|---|
| Donante Rust | `Eternal130/OpenCode-Rust` @ `cf5d0754c359660e43cc2036bed41fc8ced8066b` (MIT), base interna **v2.0.24** |
| Objetivo | `anomalyco/opencode` tag **v2.4.3** |
| Contrato | `contracts/2.4.3.json`: **195 operaciones** (116 core, 79 experimentales), SHA-256 `29a18a77490ad17392ff90a8386777c1b33e3153cef58bac86a55e3a885a149d` |
| ELF Android | **compila y arranca** bajo `qemu-aarch64` con un rootfs Termux real; escucha en `127.0.0.1:4098` y responde |
| Paridad HTTP (23 casos curados) | **15 PASS**, 1 diferencia de status, 7 de forma |
| Catálogo de modelos | esquema v2 de 2.4.3 portado + snapshot verificado por SHA-256 |
| Plugins | motor **Boa** embebido (JS puro Rust), sin Bun; falta el SDK completo |
| Preflight | `cargo check --all-targets` host + Android + clippy, todos los diagnósticos en una pasada |
| Reproducibilidad | `overlays/` = fuente de verdad; `patches/*.patch` son artefactos de revisión |

### Diferencias exactas de la última paridad

| # | Endpoint | Rust | Oficial | Causa / clave |
|---|---|---|---|---|
| 1 | `POST /api/plugin/install` | 400 | 404 | la ruta debe responder `NotFoundError` |
| 2 | `GET /api/model` | 200 | 200 | sobra `variants`; falta `compatibility.reasoningField`, `family`, `limit.input` |
| 3 | `GET /api/provider` | 200 | 200 | falta `settings.baseURL` |
| 4 | `GET /api/plugin` | 200 | 200 | faltan `id`, `source`, `state`, `features` |
| 5 | `GET /api/project` | 200 `[]` | 200 con proyecto | falta descubrimiento de proyecto |
| 6 | `GET /api/info` | 200 | 200 | solo valores de entorno (hostname/version) |
| 7 | `GET /api/experimental/usage/limits` | 200 | 200 | solo `location.directory` |
| 8 | `GET /api/experimental/flag` | 200 | 200 | solo `location.directory` |

Además, el barrido de las **85 rutas GET del contrato** no llegó a ejecutarse en
esa corrida (solo entraron los 23 curados); hay que verificar el paso de
`--contract` en `.github/workflows/functional-parity-android.yml`.

---

## 1. Restricciones duras

1. **Un solo ELF** `aarch64-linux-android` (bionic), sin Bun/Node en runtime y
   sin `.so` sueltos. OpenTUI, si se usa, enlazado estático.
2. **Nada de `static` globales innecesarios**: el estado vive en `AppState` por
   instancia (ya corregido en `space` y `push`).
3. **No compilar en el teléfono**. El móvil solo ejecuta el ELF.
4. **No descargar al teléfono** sin autorización explícita.
5. **Fuente de verdad**: `overlays/`. Nunca editar parches a mano ni regenerar
   con `git diff HEAD~1`.
6. **Preflight antes de build**: `scripts/preflight-static.py` + `cargo check`
   host/Android + clippy.
7. **Paridad medida**: cada cambio se valida contra el binario oficial v2.4.3.

---

## 2. Fuentes exactas que hay que leer en GitHub

Árbol completo (para rutas exactas):
`https://github.com/anomalyco/opencode/tree/v2.4.3`

Rutas verificadas que importan:

| Área | Ruta upstream @ v2.4.3 |
|---|---|
| Definición de la API experimental | `packages/protocol/src/groups/experimental.ts` y `packages/protocol/src/groups/experimental/browser-tunnel.ts` |
| Esquemas de dominio | `packages/schema/src/{space,push,job,generate,artifact,automation,machine}.ts`, `packages/schema/src/blob-store.ts`, `packages/schema/src/config/media.ts` |
| Grupos de protocolo | `packages/protocol/src/groups/{machine,space,job,push,automation,artifact,blob,media,persistent-pty,generate,voice,mcp}.ts` |
| Catálogo de modelos | `packages/core/src/models-dev.ts` y `packages/core/src/models-dev/snapshot.txt` |
| Provider/modelo | `packages/core/src/provider.ts`, `packages/core/src/model.ts`, `packages/core/src/config/plugin/provider*.ts` |
| Handlers del server | `packages/server/src/handlers/**` (incluye `experimental/browser-tunnel.ts`) |
| Proyecto | `packages/core/src/project*.ts` |
| Almacenamiento/migraciones | `packages/core/src/database/**` (migraciones y `storage-failure.ts`) |
| Sesiones/mensajes | `packages/core/src/session/**` |
| Herramientas | `packages/core/src/tool/**` |
| MCP/OAuth/Auth | `packages/core/src/mcp/**`, `packages/core/src/oauth/**`, `packages/cli-rs/crates/cli/src/commands/auth.rs` |
| Code Mode | `packages/codemode/**` |
| LSP | `packages/schema/src/lsp-event.ts` |
| Snapshots/worktrees | `packages/core/src/snapshot*`, `packages/core/src/worktree*` |
| CLI/TUI oficial en Rust | `packages/cli-rs/crates/{cli,tui,ui,api,api-types,plugin,plugin-abi,acp,store,service,util,local,mini,drive,latex,mermaid,parity}` |
| OpenTUI | repo `anomalyco/opentui` tag **v0.9.9** — `native/build.zig` |

Receta local ya validada para OpenTUI en bionic (copiada al repo en
`recipes/opentui/`):
`build-opentui-android-099.sh`, `patch-099-static.py`, `required-symbols-099.txt`.

---

## 3. Arquitectura objetivo

```
opencode (ELF único aarch64-bionic)
├── server   : oc-server + oc-core + oc-ai + oc-schema + oc-plugin-host (Rust)
├── cli      : packages/cli-rs/crates/cli (Rust oficial 2.4.3)
├── tui      : packages/cli-rs/crates/tui + ui (Rust oficial 2.4.3)
├── opentui  : libopentui 0.9.9 compilada para bionic y enlazada estática
└── plugins  : oc-js-plugin (Boa) + SDK de plugins
```

Modo de arranque: el CLI/TUI arranca el server **in-process** (`oc_server::boot`)
y usa su propio cliente (`opencode-api`). El binario despacha subcomandos sin
spawnear otro ejecutable.

---

## 4. Lista completa de lo que falta (con destino Rust)

### 4.1 Server: cerrar conducta 2.4.3

| Qué | Fuente | Destino en el repo | Aceptación |
|---|---|---|---|
| `/api/model` exacto: sin `variants` vacíos, con `compatibility`, `family`, `limit.input` | `packages/core/src/model.ts`, `provider.ts` | `overlays/crates/oc-server/src/handlers/model.rs` + `overlays/crates/oc-core/src/provider_catalog/*` | matriz sin `SHAPE` |
| `/api/provider` con `settings.baseURL` | `packages/core/src/provider.ts` | mismo | idem |
| `/api/plugin` con `id/source/state/features` | `packages/protocol/src/groups/plugin.ts`, `packages/core/src/plugin/**` | `overlays/crates/oc-server/src/plugins.rs` | idem |
| `/api/project` descubre el cwd | `packages/core/src/project*.ts` | `overlays/crates/oc-server/src/handlers/project.rs` | idem |
| `/api/plugin/install` → 404 | protocolo 2.4.3 | `misc.rs`/router | status 404 |
| Barrido de las 85 GET + mutante | contrato local | workflow + `parity-http.py` | matriz completa |
| SSE: orden, payload, `Last-Event-ID`, gzip | `packages/core/src/session/event.ts`, `packages/core/src/session/projector.ts` | `oc-server` (event bus) | suite SSE |
| SQLite: migraciones 2.4.3 y DB bidireccional | `packages/core/src/database/**` | `oc-core` storage | suite DB |
| PTY/process-daemon | `packages/process-daemon/**` (**ya es Rust**, 63 archivos) — vendorizar, no reescribir; ojo `libghostty-vt` estático | `oc-pty` | suite PTY |
| MCP stdio/HTTP/SSE + OAuth | `packages/core/src/mcp/**` | `oc-core`/`oc-server` | suite MCP |
| Code Mode sandbox | `packages/codemode/**` | `oc-core/src/tool/codemode.rs` | suite Code Mode |
| Auth (login/logout, refresh, external) | `packages/cli-rs/crates/cli/src/commands/auth.rs` y `packages/core/src/oauth/**` | `oc-cli`/`oc-core` | comandos y API |
| Tools y permisos | `packages/core/src/tool/**` | `oc-core/src/tool/**` | suite tools |
| LSP/formatters | `packages/schema/src/lsp-event.ts` | `oc-core`/`oc-cli` | suite LSP |
| Snapshots/worktrees/revert | `packages/core/src/snapshot*`, `worktree*` | `oc-core` | suite |
| ACP | `packages/cli-rs/crates/acp/**` | nuevo crate/port | tests ACP |

### 4.2 CLI/TUI oficial 2.4.3

1. Compilar **OpenTUI 0.9.9** para `aarch64-linux-android` (estático):

```bash
cd recipes/opentui
REPO_ROOT="$PWD" OUT_LIB="$PWD/libopentui.android-arm64.a" \
  ./build-opentui-android-099.sh
```

2. Traer `packages/cli-rs` del tag v2.4.3 y fijar `OPENTUI_LIB_DIR` a la lib
   estática; compilar para Android.
3. Sustituir el `oc-cli`/`oc-tui` del donante por esos crates en el binario
   final; el server se arranca in-process.
4. Fallback si el enlace estático falla: `opentui-rust-eternal` (puerto Rust
   puro, hoy pinned a 0.5.14; re-pinear a 0.9.9).

### 4.3 Plugins

- Manifiesto `package.json` campo `opencode`.
- Instalación/desinstalación npm y resolución de versiones.
- Hooks `auth`, `tool`, `chat.params`, `chat.headers`, `command`, `event`.
- Permisos y aislamiento; bindings Boa para `tool`, `client`, `ui`.
- Compatibilidad con plugins publicados que hoy usan Bun.

### 4.4 Empaquetado

- Un solo ELF; sin Bun/Node; sin `.so` sueltos.
- `tar.zst` + `.sha256`; medir tamaño y RAM en qemu y en el teléfono.

---

## 4.5 Suites de paridad del CLI/TUI oficial

`packages/cli-rs` ya trae `parity:cli`, `parity:pty`, `check:drift` y
`parity/deviations/`; usarlas como aceptación del frente, además de la matriz
HTTP del server.

## 5. Plan de ejecución (orden estricto)

| Fase | Contenido | Salida |
|---|---|---|
| S1 | Cerrar las 8 diferencias del §0 | matriz sin `FAIL`/`SHAPE` |
| S2 | Barrido 85 GET + mutante; corregir | matriz completa |
| S3 | SSE + SQLite | suites verdes |
| S4 | PTY/process-daemon | suite PTY |
| S5 | Plugins SDK | plugin de prueba sin Bun |
| S6 | CLI/TUI 2.4.3 + OpenTUI 0.9.9 bionic | `opencode` TUI arranca |
| S7 | MCP/OAuth, tools, LSP, snapshots, ACP | suites |
| S8 | ELF final, tamaño/RAM, Termux real | artefacto |

---

## 6. Comandos de reproducción y verificación

```bash
# donante fijo
scripts/fetch-eternal130.sh vendor/eternal130

# preflight estático (rápido, sin compilar)
python3 scripts/preflight-static.py

# overlays + termios + snapshot
scripts/patch-donor-android.sh vendor/eternal130

# tipos host + Android + clippy (workflow rust-check.yml)
gh workflow run rust-check.yml --ref main

# build ELF + paridad en qemu con rootfs Termux real
gh workflow run functional-parity-android.yml --ref main -f version=2.4.3

# build del artefacto final
gh workflow run build-donor-server-android.yml --ref main
```

Archivos clave del repo:

```
overlays/                      # código Rust (fuente de verdad, 40 archivos)
contracts/2.4.3.json           # 195 operaciones
scripts/preflight-static.py    # errores antes de builds
scripts/parity-http.py         # diferencial 23 curados + contrato
scripts/parity-report.py       # matriz PASS/SHAPE/FAIL
scripts/fetch-termux-rootfs.py # rootfs OCI sin Docker
scripts/apply-overlays.sh      # overlays -> donante
scripts/verify-patches.sh      # valida overlays sobre árbol limpio
recipes/opentui/         # receta OpenTUI 0.9.9 bionic
.github/workflows/             # rust-check, parity, build
reports/MISSING-RUST.md        # lista canónica
reports/RUST-RISKS.md          # causas raíz y riesgos
reports/translation/2.4.3/PARITY-MATRIX.md
```

---

## 7. Errores ya encontrados (no repetir)

1. Parches regenerados desde `HEAD~1` → parche parcial. **Usar `overlays/`.**
2. `cargo check ... || true` → jobs verdes con errores. **Propagar el exit code.**
3. Toolchain: el donante fija **1.99.0**; añadir el target con `--toolchain 1.99.0`.
4. `rquickjs` no compila para Android → **Boa**.
5. `rustls-platform-verifier` **panica** en Android (sin JNI) → usar **webpki roots**
   en `#[cfg(target_os = "android")]` (ya corregido en `oc-http`).
6. `$PWD/...` después de `cd` en un workflow → ruta inválida. El preflight lo detecta.
7. El NDK **no trae `linker64`** → rootfs Termux real (`fetch-termux-rootfs.py`).
8. `space` con cursores por offset → pérdida de claves; usar **clave + watermark**.
9. Estado global estático → mover a `AppState` (hecho en `space`/`push`).

---

## 8. PROMPT para Claude Sonnet (copiar tal cual)

```text
Actúa como ingeniero senior de sistemas Rust especializado en Android/Termux y en
portar TypeScript a Rust con paridad de comportamiento verificable.

CONTEXTO
- Objetivo: portar TODO lo necesario de OpenCode v2.4.3 (tag `v2.4.3` de
  https://github.com/anomalyco/opencode) a Rust, en un único ELF
  aarch64-linux-android (bionic) que incluya server + CLI + TUI + plugins, sin
  Bun/Node en runtime y sin .so sueltos, para que funcione en Termux igual que el
  OpenCode 2.4.3 ya instalado.
- Repo de trabajo: https://github.com/anyelolordmerab-maker/opencode-rs-termux
  rama `main` (commit 2242e58). Lee README/REPRODUCE.md, reports/MISSING-RUST.md,
  reports/RUST-RISKS.md y reports/translation/2.4.3/PARITY-MATRIX.md.
- Base Rust: donante Eternal130/OpenCode-Rust @
  cf5d0754c359660e43cc2036bed41fc8ced8066b (MIT), internamente v2.0.24.
- Fuente de verdad del código: `overlays/` (espejo del árbol del donante).
  `patches/*.patch` son artefactos de revisión. Nunca edites parches a mano.
- Contrato: `contracts/2.4.3.json` (195 operaciones: 116 core, 79 experimentales).
- El ELF ya compila y arranca bajo qemu con rootfs Termux; la paridad de 23 casos
  da 15 PASS, 1 diferencia de status y 7 de forma (ver §0 del documento maestro).

TAREA
1. Lee el árbol de `anomalyco/opencode` en el tag v2.4.3 y localiza las rutas
   exactas de: protocol (`packages/protocol/src/groups/*.ts` y
   `.../groups/experimental/browser-tunnel.ts`), schemas
   (`packages/schema/src/*.ts`), core (`packages/core/src/{model,provider,project,
   storage,session,tool,mcp,codemode,lsp,snapshot,worktree}*`), server
   (`packages/server/src/handlers/**`), CLI/TUI (`packages/cli-rs/crates/**`) y
   OpenTUI (anomalyco/opentui v0.9.9, `native/build.zig` (repo opentui)).
2. Produce un DOCUMENTO DE PORTE completo, archivo por archivo:
   - ruta TS de origen (con tag y ruta exacta),
   - ruta Rust destino dentro de `overlays/`,
   - comportamiento esperado (entradas, salidas, errores, límites, orden de
     eventos, persistencia),
   - criterio de aceptación verificable.
3. Escribe el código Rust que falte, con sintaxis correcta, en `overlays/`,
   manteniendo el estilo del donante. Sin `static` globales innecesarios (estado
   en AppState), sin `unwrap` en rutas de request, sin bloquear el runtime async.
4. Corrige primero estas diferencias medidas: `/api/plugin/install` 404;
   `/api/model` sin `variants` vacíos y con `compatibility.reasoningField`,
   `family`, `limit.input`; `/api/provider` con `settings.baseURL`;
   `/api/plugin` con `id/source/state/features`; `/api/project` con descubrimiento
   real; `usage/limits` y `flag` con `location.directory` real.
5. Implementa después, en este orden: SSE (orden/payload/Last-Event-ID/gzip),
   SQLite y migraciones 2.4.3, PTY/process-daemon, MCP+OAuth, Code Mode, tools y
   permisos, LSP, snapshots/worktrees, ACP.
6. Integra el CLI/TUI oficial: compila OpenTUI 0.9.9 estático para
   aarch64-linux-android con `recipes/opentui/build-opentui-android-099.sh`,
   enlaza `packages/cli-rs` 2.4.3 y arranca el server in-process en el mismo ELF.
7. Entrega también los comandos exactos de verificación y un checklist de
   aceptación por fase. No inventes APIs: cada forma debe citar la ruta TS que la
   define.

RESTRICCIONES
- Un solo ELF bionic; OpenTUI estático; Boa para plugins JS.
- Nada de Docker en Termux. El teléfono solo ejecuta el ELF.
- No descargar nada al teléfono sin autorización.
- No declarar nada "portado" sin: preflight estático + cargo check host/Android +
  clippy + matriz de paridad + suite de conducta.
- Si una ruta o forma no está clara, cita la ruta exacta del fuente y marca la
  duda; no la inventes.

SALIDA ESPERADA
1. Documento Markdown con el plan completo y la tabla archivo TS → archivo Rust →
   comportamiento → aceptación.
2. Parches/archivos completos para `overlays/` en orden de aplicación.
3. Lista de riesgos y de lo que queda fuera de alcance, con justificación.
```

---

## 9. Definición de terminado

- `preflight-static.py` OK, `cargo check` host/Android y clippy sin errores.
- Matriz de paridad sin `FAIL` ni `SHAPE` (o desviaciones declaradas y aprobadas).
- Suites SSE, DB, PTY, TUI, LLM y plugins verdes.
- `opencode` (TUI) arranca en Termux, crea sesión, habla con un proveedor y
  ejecuta herramientas.
- Un solo ELF, sin Bun/Node, sin `.so`; tamaño y RAM medidos.

---

## 10. Estado 2026-12-04 (frente `opencode-native`)

Hecho:

- El frontend oficial (`packages/cli-rs`, 2.4.3) **compila y enlaza** para
  `aarch64-linux-android` (run `47346483653`). Artefacto
  `opencode-native-android-v2.4.3`.
- Verificación sin descargar al teléfono (`verify-frontend-elf.yml`, run
  `47348427834`): ELF aarch64 PIE, `INTERP /system/bin/linker64`, NEEDED
  `libc.so`, `libm.so`, `libdl.so`. El enlace Android usa libc++ **estática**
  (`CXXSTDLIB=c++_static` + `-lc++abi`); la verificación debe confirmar que no
  queda `libc++_shared.so`. 445 MB con debug.
- Correcciones de enlace: bionic no tiene `libpthread`; `ptsname_r` existe en
  Android; el crate `cc` enlaza `libc++_shared` (se cambia a `c++_static` +
  `-lc++abi` y se hace `llvm-strip`).
- Sparse checkout del cli-rs ampliado a `packages/ui`, `packages/core/src` y
  `packages/opencode` (la TUI embebe MP3 de `ui/src/assets/audio`).
- Preflight estático ampliado: rutas/handlers duplicados, `Hasher::write_str`
  inestable, `Arc<Database>` mal clonado, `ptsname_r`, rutas absolutas en
  `upload-artifact` y parseo rustfmt de cada overlay en el árbol ensamblado.
- Servidor: `/api/plugin/install` eliminado (2.4.3 responde 404), tickets
  reales en `client-mcp/token`, `voice/models` desde el catálogo, solo modelos
  `chat` en `/api/model`, y `GET /api/project` registra el proyecto descubierto
  antes de listarlo. `cargo check` host+Android y clippy verdes.

- Servidor elevado a 2.4.3: workspace `2.4.3`, tabla de rutas **195/195**
  (OpenAPI `bc555d38…`), validación y tipos de cliente regenerados desde el
  spec real. `location` se serializa como deepObject (`location[directory]`) y
  las uniones de query 2.4.3 (`types`, `parentID`, `event.subscribe`) tienen
  codificación explícita. `oc-client` compila con **0 errores** en
  `cargo check` local (Termux, offline, `--lib`).
- tree-sitter a **0.27** (opentui 0.9.9): `oc-core` sube a 0.27 y el TUI legado
  (`oc-cli`, `oc-tui`, `oc-tui-core`, `oc-syntax`, `tools/parity`) sale del
  workspace; el binario final usa `cli-rs`. El lock resuelve solo
  `tree-sitter 0.27.2` y **cero** opentui.

Pendiente inmediato:

1. Confirmar el ELF sin `libc++_shared` en el siguiente build.
2. Cablear el motor Boa (`oc-js-plugin`) y retirar el host Bun de plugins.
3. Media/blob (`/api/experimental/media/:hash`) y esquema 2.4.3.
4. Conducta SSE y PTY WebSocket; barrido de paridad de las 195 operaciones.
5. Rebuild del ELF integrado y release.

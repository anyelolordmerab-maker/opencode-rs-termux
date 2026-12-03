# Proceso reproducible de reescritura a Rust (cualquier versión)

Este documento es la receta única para portar OpenCode a Rust **sin empezar de
cero** y para repetir el proceso con v2.5.0, v2.6.0 o la versión que venga.

## 0. Modelo mental

1. **Upstream TypeScript es la norma.** El tag oficial define rutas, schemas,
   eventos y comportamiento. No se inventa nada.
2. **El donante Rust es un acelerador, no la verdad.** Eternal130 aporta
   servidor, core, DB, PTY, TUI y CLI, pero está fijado a v2.0.24.
3. **El contrato HTTP es la puerta, no la meta.** SSE, SQLite, PTY, permisos,
   proveedores y plugins se validan con replay/shadow.
4. **Una unidad cada vez.** Bridge → record → go → gate → wire → replay. Nunca
   se conecta una unidad antes de que su gate pase.

## 1. Congelar referencias

```bash
export VERSION=2.5.0
export BASE_VERSION=2.4.3
export DONOR_REF=cf5d0754c359660e43cc2036bed41fc8ced8066b

git clone --depth 1 --branch "v$VERSION" \
  https://github.com/anomalyco/opencode.git "upstream/$VERSION"

git clone https://github.com/Eternal130/OpenCode-Rust.git donor
git -C donor checkout "$DONOR_REF"
```

Registrar en `THIRD_PARTY.md`: repo, commit, licencia, SHA-256 de artefactos.
Sin este paso no hay auditoría posible.

## 1.1 Congelar la versión (obligatorio)

```bash
scripts/freeze-version.sh "$VERSION" --base "$BASE_VERSION" \
  --donor-ref "$DONOR_REF"
```

Escribe `contracts/<version>.json` y `versions/<version>.lock.json` con commit
upstream, SHA-256 del contrato, conteos, commit del donante y artefacto Android.
Ese lock es la fuente de verdad. Si ya existe, el script sólo verifica y sale;
para re-congelar a propósito hay que pasar `--force`.

## 2. Extraer el contrato de la versión nueva

```bash
python3 scripts/contract-extract.py "upstream/$VERSION" \
  --version "$VERSION" --prefer auto --deterministic -o "contracts/$VERSION.json"

python3 scripts/contract-diff.py "contracts/$BASE_VERSION.json" "contracts/$VERSION.json" \
  --json-out "reports/translation/$VERSION/contract-diff.json" \
  --md-out  "reports/translation/$VERSION/contract-diff.md"
```

El extractor acepta OpenAPI JSON/YAML, rutas TypeScript y, como respaldo, la
tabla Rust. Para el contrato v2.4.3 ya congelado usar `--prefer rust`.

Clasificar cada diferencia:

- **added**: se porta primero; es la cola de trabajo real.
- **removed**: alias de compatibilidad o borrado con nota.
- **changed** (schema/params/responses): test de contrato nuevo antes de tocar
  el handler.

## 2.1 Cliente Rust upstream

Desde 2.4.x, OpenCode incluye `packages/cli-rs`: un CLI + TUI Rust
(`opencode-native`) que es cliente del servidor TypeScript. Es más nuevo que el
cliente del donante (v2.0.24), así que **el cliente y el TUI se toman de
`cli-rs`**, no se portan desde el donante. El donante se usa para
servidor/core/AI/PTY.

```bash
cd "upstream/$VERSION/packages/cli-rs"
bun run cargo build --release --bin opencode-native
```

## 3. Análisis y mapa de unidades

```bash
rust-anything analyze "upstream/$VERSION" --whole-app --json \
  -o "reports/translation/$VERSION/analyze.json"

rust-anything map "upstream/$VERSION" --write
```

El mapa queda en `upstream/$VERSION/rust/PORT_MAP.md`. Cada fila es una unidad
con su archivo de origen y su crate de destino. Ese archivo es el contrato de
trabajo: no se porta nada que no esté en el mapa.

## 4. Front door y grabaciones

El front door crea la app Rust y mantiene el original como fallback hasta que
cada unidad esté cableada.

```bash
rust-anything app record "upstream/$VERSION" -- \
  bun "$PWD/upstream/$VERSION/packages/cli/src/index.ts" --version

rust-anything app record --http "upstream/$VERSION" -- \
  bun "$PWD/upstream/$VERSION/packages/cli/src/index.ts" serve --port {port}

rust-anything app front-door "upstream/$VERSION"
```

Las grabaciones son la definición ejecutable de “funciona igual”. Se guardan
junto al crate y se versionan.

## 5. Bucle por unidad

Para cada fila de `PORT_MAP.md`:

```bash
UNIT='<unit-id>'
CRATE='<crate-name>'
WORKLOAD='bun "$PWD/upstream/'"$VERSION"'/packages/cli/src/index.ts" --version'

rust-anything bridge "upstream/$VERSION" "$UNIT" --lang ts
rust-anything record "upstream/$VERSION/rust/$CRATE" --count 200 -- <test-command>
rust-anything go "upstream/$VERSION" --function "$UNIT" \
  --agent scripts/ci/apinex-agent.sh --lang ts --count 200 --rounds 3 \
  -- $WORKLOAD
rust-anything gate "upstream/$VERSION/rust/$CRATE"
```

Sólo si `gate` pasa:

```bash
rust-anything app wire "upstream/$VERSION" "$CRATE" \
  --route 'GET /api/lo-que-sea'
rust-anything app replay "upstream/$VERSION" --build <rust-binary>
```

Si replay falla, se vuelve a `go`; no se acumulan unidades rotas. El kill switch
`RUST_ANYTHING_UNIT_<NAME>=original` permite volver al original sin revertir
código.

## 6. Gates de servidor

```bash
rust-anything app replay "upstream/$VERSION" --build <rust-binary>
rust-anything app shadow "upstream/$VERSION" -- <original-command>
rust-anything app drift  "upstream/$VERSION" -- <original-command>
rust-anything app lift   "upstream/$VERSION" --build <rust-binary>
```

Definición de terminado para una versión:

- 100 % de endpoints **core** cableados.
- 100 % de **experimentales** cableados o exentos por escrito en
  `contracts/$VERSION.exemptions.json` con motivo y test.
- replay 100 % pasado y fallback 0.
- shadow y drift verdes.
- `app lift` produce app Rust pura, sin fallback.
- SSE, SQLite, PTY, MCP/OAuth, TLS y XDG probados con casos reales.
- Un solo ELF, sin `.so` sueltos, sólo librerías del sistema.

## 6.1 Regla de oro del hardware

**Nunca se compila en el teléfono.** El móvil sólo ejecuta el ELF terminado.
Toda compilación, `cargo check`, `rustfmt` y generación de parches ocurre en
GitHub Actions o en una workstation. En Termux sólo se hacen pruebas de
ejecución (`termux-test-donor.sh`, `termux-test-tui.py`) y eso únicamente
cuando el usuario autoriza la descarga.

## 7. Android / Termux

```bash
scripts/build-termux-elf.sh --donor-ref "$DONOR_REF" --out dist
scripts/verify-elf.sh dist/opencode-rust-android
```

El script aplica los parches reutilizables, en este orden:
- `patches/donor-core-gaps.patch`: los 4 endpoints core de v2.4.3 (ver
  `reports/translation/2.4.3/CORE-GAPS.md`).

- `patches/termios-android`: `termios` acepta `target_os = "android"`.
- `scripts/patch-opentui-android.py`: `ptsname_r`, `pipe2`, `raise`,
  `close_range`/`sysconf`, `__errno`.
- `scripts/patch-opentui-sys-android.py`: target y librería OpenTUI.
- shim `libpthread.so → INPUT(-lc)` para NDK r27.

Instalación y prueba **sólo cuando el usuario autorice descargar al teléfono**:

```bash
scripts/termux-install-donor.sh dist/opencode-rust-android-<sha>.tar.zst
scripts/termux-test-donor.sh
python3 scripts/termux-test-tui.py
```

## 8. Añadir una versión futura: checklist

- [ ] Tag y commit upstream fijados en `versions/<version>.lock.json`.
- [ ] `scripts/verify-freeze.py <version>` verde.
- [ ] `contracts/<version>.json` generado desde OpenAPI y commiteado.
- [ ] `contract-diff.md` revisado; cada added tiene unidad dueña.
- [ ] `upstream/<version>/rust/PORT_MAP.md` commiteado.
- [ ] Cada unidad: bridge/record/go/gate/wire/replay.
- [ ] SSE, DB, PTY, MCP, LLM y TLS con cassettes de la versión.
- [ ] `app lift` sin fallback.
- [ ] `scripts/build-termux-elf.sh` y `scripts/verify-elf.sh` verdes.
- [ ] Smoke en Termux: `--version`, `serve`, API, TUI.
- [ ] Release `.tar.zst` + `.sha256`; no reemplazar la release anterior.

## 8.1 Prueba real con 2.4.4 (sin adoptarla)

El 2026-12-03 se corrió el workflow con `version=2.4.4`, `base=2.4.3`,
`execute=false`, `publish=false`. Resultado:

- contrato 2.4.4: **201 operaciones (116 core, 85 experimentales)**;
- frente a 2.4.3: **+6 experimentales, 0 cambios en core**;
- se generaron `contracts/2.4.4.json`, `versions/2.4.4.lock.json`,
  `reports/translation/2.4.4/PLAN.md` y el artefacto `translation-2.4.4`.

Esto demuestra que el pipeline detecta una versión posterior y produce el plan
sin tocar el objetivo congelado 2.4.3. La corrida final también grabó 1 caso CLI,
2 casos HTTP y generó el front door. Los dos ajustes necesarios quedaron en el
workflow: instalar el peer `react` que importa el TUI al arrancar `serve`, y
dejar que el front door sea dueño del puerto con `--port {port}` (sin `--port`
en `app record --http`).

## 9. Automatización

- `scripts/freeze-version.sh <version>`: clona el tag, extrae el OpenAPI y
  escribe `contracts/<version>.json` + `versions/<version>.lock.json`.
- `scripts/verify-freeze.py <version>`: verifica SHA-256 y conteos del lock.
- `scripts/translate-version.sh <version>`: freeze, diff, analyze y map; escribe
  `reports/translation/<version>/PLAN.md` con los comandos exactos.
- `.github/workflows/rust-translate.yml`: ejecuta el plan, el bucle de unidades,
  los gates y sube el artefacto de traducción.
- `scripts/build-termux-elf.sh`: build Android reproducible.
- `scripts/verify-elf.sh`: auditoría de ELF único.

La regla de oro: **si un paso no está en este documento o en un script, no es
reproducible**. Cualquier corrección nueva se añade aquí y al script, no se deja
sólo en la conversación.

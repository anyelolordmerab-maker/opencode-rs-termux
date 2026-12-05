# Reproducibilidad y bump de versión (2.4.3 → 2.4.5+)

Estado a 2026-12-05. Todo lo que se entrega está en este repo, público. La
fuente de verdad es `overlays/`; `patches/*.patch` son artefactos de revisión.

## 1. Reproducir 2.4.3 exactamente

Desde un checkout limpio:

```bash
python3 scripts/preflight-static.py
python3 scripts/verify-freeze.py 2.4.3
bash scripts/apply-overlays.sh /ruta/al/donante   # Eternal130 @ cf5d0754
bash scripts/patch-donor-android.sh /ruta/al/donante
bash scripts/fetch-eternal130.sh /ruta/al/donante  # si hace falta
```

Congelación canónica: `versions/2.4.3.lock.json`. Incluye commit del donante,
hash del fork termios, hash del OpenAPI y del contrato. El OpenAPI 2.4.3 está
en `contracts/openapi-2.4.3.json` y su SHA (`bc555d38…`) se comprueba en
`routes.gen.rs` y en el preflight.

CI (órdenes exactas):

```bash
gh workflow run rust-check.yml --ref main
gh workflow run regen-openapi-2.4.3.yml --ref main
gh workflow run build-frontend-android.yml --ref main \
  -f cli_ref=v2.4.3 -f opentui_run_id=47216117648
gh workflow run verify-frontend-elf.yml --ref main \
  -f run_id=<build> -f artifact=opencode-native-android-v2.4.3
gh workflow run functional-parity-android.yml --ref main \
  -f version=2.4.3 -f oracle_asset=opencode-linux-x64.tar.gz -f mutating=true
```

El build no descarga nada al teléfono; la verificación es qemu con rootfs
Termux. El teléfono solo ejecuta el ELF.

## 2. Bump a 2.4.5 (el tag ya existe)

`v2.4.5` → commit `891bb1ba27226896e237752663fa4d9e5067ed1d`. El OpenAPI
oficial está en `packages/protocol/openapi.json` (1.045.986 B; 2.4.3 era
1.001.266 B). El extractor lo detecta (`contract-extract.py --prefer openapi`).

```bash
# 1. Congelar el nuevo upstream (clon depth 1 del tag; requiere red en CI)
bash scripts/freeze-version.sh 2.4.5
python3 scripts/verify-freeze.py 2.4.5

# 2. Regenerar contrato y tabla de rutas (el workflow ya aplica los parches)
gh workflow run regen-openapi-2.4.3.yml --ref main

# 3. Adaptar los overlays a los cambios del contrato:
#    - `overlays/tools/openapi-gen/openapi.json` ← contracts/openapi-2.4.5.json
#    - `overlays/Cargo.toml` → version = "2.4.5"
#    - `OPENCODE_VERSION=2.4.5` en build-frontend-android.yml
#    - nombre del artefacto/verificación → v2.4.5
#    - scripts/*.py/sh con la versión literala
# 4. Checks y release
gh workflow run rust-check.yml --ref main
gh workflow run functional-parity-android.yml --ref main \
  -f version=2.4.5 -f oracle_asset=opencode-linux-x64.tar.gz -f mutating=true
gh workflow run build-frontend-android.yml --ref main \
  -f cli_ref=v2.4.5 -f opentui_run_id=<nuevo>
```

`scripts/translate-version.sh` prepara el净 change-set entre dos tags
(`diff --name-status v2.4.3..v2.4.5`) y usa `rust-anything` si está en PATH.
No sustituye a la revisión humana: cada handler nuevo hay que portarlo y
verificarlo con paridad.

### Riesgos reales del bump

1. **Referencias literales a 2.4.3** en scripts/docs (históricas). La fuente
   única de la versión del binario es `VERSION` (leída por
   `build-frontend-android.yml` vía `vars.OPENCODE_VERSION` y comprobada por
   `preflight-static.py`). El bump de build es: actualizar `VERSION` y el
   repository variable `OPENCODE_VERSION`. Los textos históricos de
   `contracts/` no se renombran: son el freeze de esa versión.
2. El OpenAPI creció ~44 KB; pueden aparecer nuevas operaciones (la tabla
   `routes.gen.rs` se regenera, pero los handlers y los tests hay que portar).
3. El donante es internamente 2.0.24; cada versión nueva amplía la distancia
   entre el contrato y el código portado. `HANDOFF-CLAUDE-2.4.3.md` lista los
   subsistemas pendientes (Boa, migraciones antiguas, nota del repair).
4. `rust-anything` no está en PATH en el teléfono: `translate-version.sh`
   degrada a un diff, no a una traducción.

## 3. Qué NO es reproducible hoy

- El clon de `anomalyco/opencode` a veces corta por red en el teléfono;
  `freeze-version.sh` reintenta, pero en CI es más estable.
- La verificación del ELF depende de un run de build previo (`run_id`).
- Las migraciones 2.4.3 cubren BDs existentes desde el snapshot 2.0.24, pero
  no se han probado contra una BD creada por 2.4.3 real (solo contra el
  bootstrap del donante).

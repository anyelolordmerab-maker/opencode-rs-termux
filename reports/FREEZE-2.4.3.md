# Freeze 2.4.3

Fecha de congelación: 2026-12-03.

## Identidad

| Elemento | Valor |
|---|---|
| Upstream | `anomalyco/opencode` |
| Tag | `v2.4.3` |
| Commit | `4e517ca4987fd57daffef1b47dd16c31c165b114` |
| Contrato | `contracts/2.4.3.json` |
| SHA-256 contrato | `29a18a77490ad17392ff90a8386777c1b33e3153cef58bac86a55e3a885a149d` |
| Operaciones | 195 (116 core, 79 experimentales) |
| OpenAPI fuente | `reference/protocol/openapi.json` |
| SHA-256 OpenAPI | `bc555d388c3f484b42544a012652fdd915fba1b00309881570ae176f09b1e6da` |
| Donante | `Eternal130/OpenCode-Rust` @ `cf5d0754c359660e43cc2036bed41fc8ced8066b` (MIT) |
| Artefacto Android | run `47101674227`, `opencode-rust-android-cf5d0754c359`, 59.480.750 B, no descargado |

El contrato se genera en modo determinista (sin `generated_at`), así que su
SHA-256 es reproducible. El lock ejecutable es `versions/2.4.3.lock.json`; se
valida con:

```bash
python3 scripts/verify-freeze.py 2.4.3
```

## Cobertura congelada

| Métrica | Valor |
|---|---:|
| Operaciones del donante | 142 |
| Cubiertas | 141 |
| Cobertura total | 72,3 % |
| Core cubierto | 112 / 116 (96,6 %) |
| Experimental cubierto | 29 / 79 (36,7 %) |
| Core faltante | 4 |
| Experimental faltante | 50 |
| Extra del donante | `POST /api/plugin/install` |

El contrato canónico es el OpenAPI de 195 operaciones. La tabla Rust de 190
omitía cinco rutas que sí existen en v2.4.3; por eso se corrigió el freeze.

## Cliente Rust upstream

`packages/cli-rs` de v2.4.3 ya es un CLI + TUI Rust (`opencode-native`), cliente
del servidor TypeScript. Es la base canónica para CLI/TUI; el donante queda como
base del servidor/core/AI/PTY.

## Cómo pasar a una versión posterior

```bash
scripts/freeze-version.sh 2.4.4 --base 2.4.3
scripts/translate-version.sh 2.4.4 --base 2.4.3
```

Esto produce `contracts/2.4.4.json`, `versions/2.4.4.lock.json`,
`reports/translation/2.4.4/contract-diff.md` y `PLAN.md`, sin modificar el
freeze 2.4.3.

## Validación real con 2.4.4

El workflow `rust-translate.yml` corrió con `version=2.4.4`, `base=2.4.3`,
`execute=false`, `publish=false`:

- contrato 2.4.4: **201 operaciones (116 core, 85 experimentales)**;
- frente a 2.4.3: **+6 experimentales, 0 cambios en core**;
- se generaron contrato, lock, plan y artefacto de traducción;
- la corrida final grabó 1 caso CLI, 2 casos HTTP y generó el front door.

No se adoptó 2.4.4: el objetivo sigue congelado en 2.4.3.

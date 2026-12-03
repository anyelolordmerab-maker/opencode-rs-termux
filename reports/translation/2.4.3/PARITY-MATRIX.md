# Matriz de paridad — ELF Rust vs OpenCode 2.4.3

Casos: **23** (curados: 23).

Estados: **PASS** = mismo status y forma; **SHAPE** = mismo status, cuerpo distinto; **FAIL** = status distinto; **KNOWN** = desviación declarada.

## Resumen por grupo

| Grupo | PASS | SHAPE | FAIL | KNOWN |
|---|---:|---:|---:|---:|
| `api/artifact` | 1 | 0 | 0 | 0 |
| `api/config` | 2 | 0 | 0 | 0 |
| `api/debug` | 1 | 0 | 0 | 0 |
| `api/info` | 0 | 1 | 0 | 0 |
| `api/integration` | 2 | 0 | 0 | 0 |
| `api/mcp` | 1 | 0 | 0 | 0 |
| `api/message` | 1 | 0 | 0 | 0 |
| `api/model` | 0 | 1 | 0 | 0 |
| `api/permission` | 2 | 0 | 0 | 0 |
| `api/plugin` | 1 | 1 | 1 | 0 |
| `api/project` | 0 | 1 | 0 | 0 |
| `api/provider` | 0 | 1 | 0 | 0 |
| `api/session` | 1 | 0 | 0 | 0 |
| `api/tool` | 1 | 0 | 0 | 0 |
| `experimental/artifact` | 1 | 0 | 0 | 0 |
| `experimental/flag` | 0 | 1 | 0 | 0 |
| `experimental/machine` | 1 | 0 | 0 | 0 |
| `experimental/usage` | 0 | 1 | 0 | 0 |

## Diferencias (8)

| Método | Ruta | Rust | Oracle | Tipo |
|---|---|---:|---:|---|
| POST | `/api/plugin/install` | 400 | 404 | FAIL |
| GET | `/api/experimental/flag` | 200 | 200 | SHAPE |
| GET | `/api/experimental/usage/limits` | 200 | 200 | SHAPE |
| GET | `/api/info` | 200 | 200 | SHAPE |
| GET | `/api/model` | 200 | 200 | SHAPE |
| GET | `/api/plugin` | 200 | 200 | SHAPE |
| GET | `/api/project` | 200 | 200 | SHAPE |
| GET | `/api/provider` | 200 | 200 | SHAPE |

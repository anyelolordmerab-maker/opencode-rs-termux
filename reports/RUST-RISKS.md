# Riesgos y causas raíz del port a Rust (OpenCode 2.4.3)

Fecha: 2026-12-03. Este documento responde a dos preguntas: **por qué seguían
saliendo cosas mal** y **qué problemas reales tiene el código Rust**, con el
estado de cada corrección.

---

## 1. Causas raíz de los fallos de proceso

| # | Causa | Efecto | Corrección aplicada |
|---|---|---|---|
| 1 | Parche regenerado con `git diff HEAD~1 HEAD` | El parche sólo llevaba el último delta y dejó de aplicar en CI | `scripts/verify-patches.sh`: aplica la cadena completa sobre un árbol limpio y exige que existan `experimental.rs`, `space.rs` y `oc-js-plugin` |
| 2 | Un error de compilación por corrida | Ciclos de ~10 min para descubrir E0463, E0308, E0599… | `rust-check.yml` compila host y Android en paralelo y publica **todos** los diagnósticos; `TOTAL_BUILD_ERRORS` decide el gate |
| 3 | Toolchain despistado | `rust-toolchain.toml` fija 1.99.0 y el target se añadía a 1.99.1 → `E0463 can't find crate for core` | Target con `--toolchain 1.99.0` |
| 4 | Dependencia sin soporte Android | `rquickjs-sys` no tiene bindings `aarch64-linux-android` | Motor JS puro Rust (**Boa**) |
| 5 | Entorno de prueba inexistente | El NDK no trae `linker64`, así que qemu no arrancaba el ELF | Rootfs Termux real desde el registry OCI, sin Docker (`scripts/fetch-termux-rootfs.py`) |
| 6 | Specs adivinadas | Formas y errores inventados generaban diferencias | Portar desde `packages/protocol/src/groups/*.ts` y `packages/schema/src/*.ts` del tag 2.4.3 |
| 7 | Ruta registrada dos veces | `space` estaba en `experimental.rs` y en su módulo → panic de axum por solapamiento | Rutas movidas al módulo; `verify-patches.sh` comprueba el wiring |

## 2. Problemas reales encontrados en el código Rust (corregidos)

| Problema | Dónde | Corrección |
|---|---|---|
| `IntoResponse` no importado (E0599) | `handlers/experimental.rs` | `use axum::response::{IntoResponse, Response}` |
| Cursores de `space` por **offset** | `handlers/space.rs` | Cursor por **clave + watermark**: una inserción concurrente ya no desplaza la ventana ni hace perder entradas |
| `space` sin límites de payload | `handlers/space.rs` | 1–1024 cambios, 1 MiB total, nombres validados, tombstones |
| `job cancel` devolvía 200 con cuerpo | `handlers/experimental.rs` | 204 sin cuerpo, como 2.4.3 |
| `job list` ignoraba filtros | `handlers/experimental.rs` | `sessionID`, `kind`, `status` reales |
| `machine` POST/link/delete devolvían 200 genérico | `handlers/experimental.rs` | 403 `ForbiddenError` igual que el oráculo con machines off |
| `generate/*` y `voice/session` aceptaban cualquier cuerpo | `handlers/experimental.rs` | 400 `InvalidRequestError` con el campo exacto; 503 `ServiceUnavailableError` cuando falta el proveedor |
| `browser/tunnel` respondía 200 a todo | `handlers/experimental.rs` | 400 sin upgrade WS; 403 sin ticket/sesión/protocolo |

## 3. Riesgos abiertos (y plan)

### 3.1 Corrección y concurrencia

1. **Estado global estático** (`static OnceLock<Mutex<…>>` en `space.rs`).
   Es correcto para un servidor por proceso, pero no para tests que levanten
   varios servidores in-process y cachea la primera ruta de datos.
   *Plan:* mover el store a `AppState` y pasarlo por `State`.
2. **`std::fs` bloqueante en handlers async** (57 usos en `oc-server`).
   En un teléfono con almacenamiento lento puede bloquear el runtime.
   *Plan:* `tokio::fs` o `spawn_blocking` en las rutas calientes (DB, artifacts,
   space, media).
3. **`unwrap`/`expect`** (153 en handlers, mayoría en tests). Hay que separar
   los de producción y devolver `ApiError` en rutas de request.
4. **Límite de body**: axum aplica 2 MiB por defecto; los endpoints nuevos
   validan después de parsear. *Plan:* `DefaultBodyLimit` por router.

### 3.2 Semántica que aún no es exacta

5. `space.reset` cambia el epoch y **conserva** los datos; hay que confirmar
   contra el oráculo si 2.4.3 además borra.
6. `space.subscribe` registra suscripciones pero **no entrega eventos**; falta
   el bus SSE/WebSocket.
7. `browser/tunnel` valida pero no multiplexa el WebSocket (501 tras validar).
8. `voice/models` devuelve lista vacía porque no hay proveedor configurado.
9. `generate/*` responde 503 hasta que exista backend de modelo.
10. Plugins: el motor Boa ejecuta hooks, pero falta el SDK completo
    (manifiesto, npm, `tool`/`auth`/`chat.params`, permisos).

### 3.3 Seguridad

11. Las rutas experimentales escriben en disco con nombres saneados, pero
    faltan cuotas por artefacto/blob y validación de contenido.
12. El sandbox de Code Mode no aísla el host; no debe exponerse antes de
    cerrarlo.
13. `space` acepta valores de hasta 1 MiB por request; falta límite por clave y
    por proyecto.

### 3.3-bis Bloqueo real del frente oficial (resuelto)

`opentui-sys 0.9.9` **rechaza explícitamente** `aarch64-linux-android` en su
`build.rs` (allowlist de targets) y exige `opentui.h` con el hash ABI exacto.
Solución aplicada y versionada en el repo:

- `recipes/opentui-sys/` es el crate vendorizado con el target Android añadido
  y el enlace `-lm -ldl -lpthread -llog`.
- `recipes/opentui/` compila `libopentui.a` estático para bionic (hecho:
  39 MB, SHA-256 `b31eca28…`).
- `build-frontend-android.yml` copia el crate parcheado, añade
  `[patch.crates-io]` al workspace de cli-rs y compila `opencode-native`.

### 3.4 Lo que no es “imposible”, pero sí es un subsistema

- **Generación con modelo**: requiere el motor de `oc-ai`, credenciales y
  streaming; no es un handler.
- **TTS/voz**: requiere broker WebRTC/WS y proveedor de audio.
- **Relay push**: requiere APNs/FCM/WebPush y cifrado de extremo a extremo.
- **Túnel de navegador**: es un mux binario sobre WebSocket con tickets.
- **PTY daemon**: protocolo attach/detach, replay y recuperación.
- **SSE/DB/MCP**: conducta, no rutas.

Estos son grandes porque son **sistemas**, no porque Rust no pueda. La
diferencia con los stubs es que ahora cada uno tiene contrato, estado y errores
reales; falta el motor.

## 4. Controles que evitan repetir los fallos

| Control | Qué detecta |
|---|---|
| `scripts/verify-patches.sh` | Parches incompletos, conflictos, wiring perdido |
| `rust-check.yml` (host + Android) | Tipos, targets y APIs por plataforma |
| Job `clippy` | `unwrap`, locks cruzando `await`, código muerto, comparaciones sospechosas |
| `functional-parity-android.yml` | Diferencias de status y forma contra 2.4.3 real |
| `scripts/parity-report.py` | Matriz PASS/SHAPE/FAIL/KNOWN por grupo |
| Suites SSE/DB/PTY/TUI/LLM | Conducta que el HTTP no ve |

## 5. Regla operativa

Ninguna pieza se marca como portada por tener ruta o compilar: se marca cuando
pasa **check + clippy + paridad + suite de conducta**. Un handler genérico o un
`503` sin motor cuenta como deuda declarada, no como cobertura.

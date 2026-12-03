# patches/

Estos archivos son **artefactos de revisión**, no la fuente de verdad.

- La fuente de verdad del código Rust es `overlays/`.
- `scripts/patch-donor-android.sh` aplica `overlays/` (copia idempotente),
  el crate vendorizado `termios-android/` y el snapshot de `models.dev`.
- `scripts/verify-patches.sh` comprueba sobre un donante limpio que los
  overlays reconstruyen el árbol completo.

Los `donor-*.patch` se conservan para revisar el diff histórico contra el
commit fijado del donante. No los edites a mano ni los uses para construir:
regenera el cambio en `overlays/` y verifica con el script.

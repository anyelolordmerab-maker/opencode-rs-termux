import json
import pathlib
import re
from collections import Counter, defaultdict

ROOT = pathlib.Path(".")
REPO = ROOT / "rust"
OUT = REPO / "SERVER-ROADMAP.md"
UNITS = REPO / "SERVER-UNITS.json"

rows = json.loads((REPO / "FUNCTION-MAP.json").read_text())
methods = (REPO / "crates/api/src/generated/methods.rs").read_text()
endpoint_pat = re.compile(
    r'endpoint!\(\s*"\s*`([A-Z]+)\s+([^`]+)`\s*\(`([^`]+)`\)"\s*,\s*'
    r'(\w+),\s*\w+,\s*(\w+),\s*([^,;]+?)(?:,\s*input:\s*([A-Za-z0-9_]+))?\s*\);'
)
endpoints = []
for m in endpoint_pat.finditer(methods):
    endpoints.append({
        "method": m.group(1),
        "path": m.group(2).strip(),
        "name": m.group(3),
        "fn": m.group(4),
        "mode": m.group(5),
        "output": m.group(6).strip(),
        "input": m.group(7) or "-",
    })

WAVES = {
    0: ("Contrato y scaffold", "Tabla de endpoints, crate opencode-server, plan y function-map."),
    1: ("Boot/config/health", "version, help, config, env, info, location, pair y arranque del servidor embebido."),
    2: ("Sesión/mensaje/DB/SSE", "session CRUD, messages, eventos SSE, store SQLite y protocolo."),
    3: ("Providers/modelos/auth", "catálogo, credenciales, routing de modelos, account y límites."),
    4: ("Tools/permisos/sandbox", "bash, filesystem, patch, web, permisos, FFF y sandbox."),
    5: ("MCP/LSP/agentes/plugins", "MCP, LSP, agents, plugins, skills y capacidades avanzadas."),
    6: ("Superficie web (opcional)", "app/ui/sdk: assets web embebidos o port incremental a Rust."),
    7: ("Lift final", "Integrar servidor Rust en opencode-native, quitar fallback TS, single ELF."),
}


def wave_of(r):
    src = r["file"]
    if src.startswith("cli/") or src.startswith("tui/"):
        return 0
    if src.startswith("app/") or src.startswith("ui/") or src.startswith("sdk/"):
        return 6
    if src.startswith("server/") or re.search(r"(config|env|info|health|version|location|pair)", src, re.I):
        return 1
    if re.search(r"(session|message|event|storage|database|protocol|db)", src, re.I) or src.startswith("data/"):
        return 2
    if re.search(r"(provider|model|auth|account|credential|catalog)", src, re.I):
        return 3
    if re.search(r"(tool|permission|sandbox|bash|filesystem|patch|web|fff)", src, re.I):
        return 4
    if re.search(r"(mcp|lsp|agent|plugin|skill)", src, re.I):
        return 5
    return 5


def group_of(path):
    parts = [p for p in path.split("/") if p]
    if parts and parts[0] == "api" and len(parts) > 1:
        return parts[1]
    return parts[0] if parts else "root"


by_wave = defaultdict(list)
for r in rows:
    r["wave"] = wave_of(r)
    by_wave[r["wave"]].append(r)

by_group = defaultdict(list)
for e in endpoints:
    by_group[group_of(e["path"])].append(e)

wave_counts = Counter(r["wave"] for r in rows)
state_counts = Counter(r["state"] for r in rows)

lines = []
lines.append("# OpenCode Rust server roadmap (single final build)")
lines.append("")
lines.append("Fuente: tag `v2.4.3` (`4e517ca4987fd57daffef1b47dd16c31c165b114`), OpenTUI `v0.9.9`.")
lines.append("")
lines.append("Objetivo: un único ELF aarch64-bionic con CLI + TUI + servidor en Rust, sin Bun/JS, con todos los natives embebidos.")
lines.append("")
lines.append("## Inventario")
lines.append("")
lines.append(f"- Funciones/clases inventariadas: **{len(rows)}**")
lines.append(f"- Cubiertas por `cli-rs`: **{state_counts['covered-by-cli-rs']}**")
lines.append(f"- Pendientes de port: **{state_counts['to-port']}**")
lines.append(f"- Endpoints del contrato Rust (`opencode-api`): **{len(endpoints)}**")
lines.append("")
lines.append("## Resumen por ola")
lines.append("")
lines.append("| Ola | Nombre | Funciones | Cubiertas | Pendientes | Gate |")
lines.append("|---|---|---:|---:|---:|---|")
gates = {
    0: "Crate compila; tabla de 190 endpoints; plan y mapa generados.",
    1: "`--version`/`--help`; `/api/info`, config y health con replay del original.",
    2: "Replay de sesión/mensaje; SSE; DB SQLite compatible.",
    3: "Replay de providers/modelos; auth; límites y errores.",
    4: "Replay de tools/permisos; sandbox; FFF.",
    5: "Replay de MCP/LSP/agentes/plugins/skills.",
    6: "Assets web servidos desde el mismo binario (si se conserva la UI web).",
    7: "`app lift` sin fallback TS; replay completo; ELF final; .tar.zst + sha256.",
}
for w in sorted(WAVES):
    wr = by_wave[w]
    c = sum(1 for r in wr if r["state"] == "covered-by-cli-rs")
    t = sum(1 for r in wr if r["state"] == "to-port")
    lines.append(f"| {w} | {WAVES[w][0]} | {len(wr)} | {c} | {t} | {gates[w]} |")
lines.append("")
lines.append("## Grupos de endpoints")
lines.append("")
lines.append("| Grupo | Endpoints | Ola sugerida |")
lines.append("|---|---:|---:|")
group_wave = {"info": 1, "config": 1, "location": 1, "pair": 1, "auth": 3,
              "session": 2, "message": 2, "event": 2, "provider": 3, "model": 3,
              "tool": 4, "permission": 4, "file": 4, "command": 4, "project": 1,
              "mcp": 5, "plugin": 5, "agent": 5, "skill": 5, "lsp": 5}
for g in sorted(by_group):
    w = group_wave.get(g, 5)
    lines.append(f"| {g} | {len(by_group[g])} | {w} |")
lines.append("")
lines.append("## Reglas de port")
lines.append("")
lines.append("1. Ninguna unidad se marca terminada sin `gate` y `app replay` en verde.")
lines.append("2. El front door Rust delega en el original solo mientras exista fallback.")
lines.append("3. `app lift` elimina todo fallback y deja solo Rust.")
lines.append("4. El binario final es uno solo: CLI + TUI + servidor + OpenTUI estático.")
lines.append("5. `app/ui/sdk` se tratan como superficie web: primero embebir assets; port a Rust después si se exige cero TS.")
lines.append("")
lines.append("## Detalle por ola")
for w in sorted(WAVES):
    lines.append("")
    lines.append(f"### Ola {w} — {WAVES[w][0]}")
    lines.append("")
    lines.append(WAVES[w][1])
    lines.append("")
    lines.append("| Fuente | Símbolo | Crate Rust | Destino | Estado |")
    lines.append("|---|---|---|---|---|")
    for r in sorted(by_wave[w], key=lambda x: (x["file"], x["line"])):
        src = f"{r['file']}:{r['line']}"
        lines.append(f"| {src} | {r['symbol']} | {r['rust_crate']} | {r['rust_target']} | {r['state']} |")
lines.append("")
lines.append("## Checklist del build final")
lines.append("")
lines.append("- [ ] Servidor Rust compilado en el mismo workspace que cli-rs.")
lines.append("- [ ] `opencode-service` arranca servidor Rust embebido, no TS.")
lines.append("- [ ] Fallback TS eliminado (`app lift`).")
lines.append("- [ ] Replay completo contra el binario original.")
lines.append("- [ ] ELF AArch64, intérprete `/system/bin/linker64`, sin `libc.so.6`/`libstdc++`.")
lines.append("- [ ] TUI PTY con escapes y sin `Unsupported OpenTUI`.")
lines.append("- [ ] Prompt funcional y HTTP 200 en `serve`.")
lines.append("- [ ] Release con `.tar.zst` + `.sha256`.")
lines.append("")

OUT.write_text("\n".join(lines))
units = [{
    "wave": w,
    "name": WAVES[w][0],
    "description": WAVES[w][1],
    "gate": gates[w],
    "functions": len(by_wave[w]),
    "covered": sum(1 for r in by_wave[w] if r["state"] == "covered-by-cli-rs"),
    "to_port": sum(1 for r in by_wave[w] if r["state"] == "to-port"),
} for w in sorted(WAVES)]
UNITS.write_text(json.dumps({
    "source": "FUNCTION-MAP.json + crates/api/src/generated/methods.rs",
    "tag": "v2.4.3",
    "commit": "4e517ca4987fd57daffef1b47dd16c31c165b114",
    "functions": len(rows),
    "endpoints": len(endpoints),
    "waves": units,
    "endpoint_groups": {g: len(v) for g, v in sorted(by_group.items())},
}, indent=2))
print("roadmap", len(rows), "functions", len(endpoints), "endpoints")

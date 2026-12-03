#!/usr/bin/env python3
"""Muestra el esquema de respuesta de una operación de contracts/2.4.3.json con los $ref resueltos.

Uso:  python3 scripts/contract-shape.py contracts/2.4.3.json GET /api/model [--status 200]
      python3 scripts/contract-shape.py contracts/2.4.3.json --list /api/plugin     # rutas que contienen el texto
Imprime cada propiedad con (req|opt), tipo y enum. Sirve para cerrar diferencias SHAPE sin adivinar.
"""
import json, sys

def resolve(spec, node, depth=0):
    if isinstance(node, dict) and "$ref" in node:
        cur = spec
        for part in node["$ref"].lstrip("#/").split("/"):
            cur = cur[part.replace("~1", "/").replace("~0", "~")]
        return resolve(spec, cur, depth + 1)
    return node

def show(spec, node, indent=0, seen=None, name=""):
    seen = seen or set()
    pad = "  " * indent
    ref = node.get("$ref") if isinstance(node, dict) else None
    if ref:
        if ref in seen:
            print(f"{pad}{name}: <recursivo {ref}>"); return
        seen = seen | {ref}
    n = resolve(spec, node)
    for key in ("allOf", "anyOf", "oneOf"):
        if key in n:
            print(f"{pad}{name}: {key}")
            for sub in n[key]:
                show(spec, sub, indent + 1, seen, "-")
            if len(n) == 1:
                return
    t = n.get("type", "object" if "properties" in n else "?")
    extra = f" enum={n['enum']}" if "enum" in n else ""
    extra += f" additionalProperties={n['additionalProperties']}" if "additionalProperties" in n and isinstance(n["additionalProperties"], bool) else ""
    print(f"{pad}{name}: {t}{extra}")
    if t == "array" and "items" in n:
        show(spec, n["items"], indent + 1, seen, "[]")
    for pname, sub in (n.get("properties") or {}).items():
        req = "req" if pname in (n.get("required") or []) else "opt"
        show(spec, sub, indent + 1, seen, f"{pname} ({req})")

def main(argv):
    spec = json.load(open(argv[0], encoding="utf-8"))
    paths = spec.get("paths", {})
    if len(argv) >= 2 and argv[1] == "--list":
        needle = argv[2] if len(argv) > 2 else ""
        for p, ops in sorted(paths.items()):
            if needle in p:
                print(p, [m.upper() for m in ops if m in ("get", "post", "put", "patch", "delete")])
        return 0
    method, path = argv[1].lower(), argv[2]
    status = argv[argv.index("--status") + 1] if "--status" in argv else "200"
    op = paths.get(path, {}).get(method)
    if not op:
        print(f"no existe {method.upper()} {path} en el contrato"); return 2
    resp = op.get("responses", {}).get(status) or op.get("responses", {}).get("default") or {}
    schema = (resp.get("content", {}).get("application/json", {}) or {}).get("schema")
    print(f"{method.upper()} {path} -> {status}  operationId={op.get('operationId')}")
    if schema is None:
        print("(sin cuerpo JSON)"); return 0
    show(spec, schema, 0, None, "body")
    return 0

if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    sys.exit(main(sys.argv[1:]))

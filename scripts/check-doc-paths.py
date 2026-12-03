#!/usr/bin/env python3
"""Valida que cada ruta `packages/...` citada en un .md exista en el árbol upstream.

Uso:  python3 scripts/check-doc-paths.py DOC.md reports/translation/2.4.3/upstream-tree.txt
Soporta llaves {a,b}, comodines * y ** (como en el documento maestro). Sale con 1 si falta alguna.
"""
import fnmatch, itertools, re, sys

def expand(p):
    m = re.search(r"\{([^{}]*)\}", p)
    if not m:
        return [p]
    return [e for alt in m.group(1).split(",") for e in expand(p[:m.start()] + alt + p[m.end():])]

def cites(md):
    for span in re.findall(r"`([^`\n]+)`", md):
        # una celda puede traer varias rutas separadas por " y " o ","
        for part in re.split(r"\s+y\s+|,\s+(?=packages/)", span):
            part = part.strip().rstrip(".")
            if part.startswith("packages/"):
                yield part

def main(doc, tree_file):
    tree = [l.strip() for l in open(tree_file, encoding="utf-8") if l.strip()]
    dirs = {"/".join(t.split("/")[:i]) for t in tree for i in range(1, len(t.split("/")))}
    seen, bad = set(), []
    for c in cites(open(doc, encoding="utf-8").read()):
        for p in expand(c):
            if p in seen:
                continue
            seen.add(p)
            q = p.replace("**", "*")
            ok = (p in tree or p.rstrip("/") in dirs or
                  any(fnmatch.fnmatch(t, q) or fnmatch.fnmatch(t, q + "*") or fnmatch.fnmatch(t, q.rstrip("/") + "/*") for t in tree))
            print(("OK      " if ok else "FALTA   ") + p)
            if not ok:
                bad.append(p)
    print(f"\n{len(seen)} rutas, {len(bad)} sin coincidencia")
    return 1 if bad else 0

if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    sys.exit(main(*sys.argv[1:]))

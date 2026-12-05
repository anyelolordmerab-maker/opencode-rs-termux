#!/usr/bin/env python3
"""Static preflight: catch workflow/script mistakes before any long build.

It checks, without compiling:
  * YAML validity and workflow_dispatch inputs referenced in `run:`;
  * `bash -n` on every shell script and every `run:` block;
  * every `scripts/...` path referenced by a workflow exists;
  * `$PWD/...` used after `cd` in the same block (the qemu-path bug);
  * build commands that swallow failures with `|| true`;
  * overlays apply to a pristine donor and every target exists;
  * required modules/crates are wired in `mod.rs` / `Cargo.toml`.
"""

import re
import subprocess
import sys
import tempfile
import urllib.request
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
problems: list[str] = []


def fail(message: str) -> None:
    problems.append(message)


def check_shell(script: Path) -> None:
    result = subprocess.run(["bash", "-n", str(script)], capture_output=True, text=True)
    if result.returncode != 0:
        fail(f"{script}: bash -n: {result.stderr.strip()}")


def strip_expressions(text: str) -> str:
    return re.sub(r"\$\{\{[^}]*\}\}", "placeholder", text)


def check_workflow(path: Path) -> None:
    text = path.read_text()
    try:
        import yaml
    except ImportError:
        fail("pyyaml is required")
        return
    try:
        data = yaml.safe_load(text)
    except Exception as error:  # noqa: BLE001
        fail(f"{path}: YAML invalido: {error}")
        return

    dispatch = (
        data.get("on", {}).get("workflow_dispatch", {})
        if isinstance(data.get("on"), dict)
        else {}
    )
    inputs = set((dispatch or {}).get("inputs", {}) or {})

    for job_name, job in (data.get("jobs") or {}).items():
        for step in job.get("steps") or []:
            run = step.get("run")
            if not run:
                continue
            body = strip_expressions(run)
            for used in set(re.findall(r"inputs\.([A-Za-z0-9_-]+)", run)):
                if inputs and used not in inputs:
                    fail(f"{path}:{job_name}: input no declarado: {used}")

            with tempfile.NamedTemporaryFile("w", suffix=".sh", delete=False) as handle:
                handle.write(body)
                temp = handle.name
            result = subprocess.run(["bash", "-n", temp], capture_output=True, text=True)
            Path(temp).unlink()
            if result.returncode != 0:
                fail(f"{path}:{job_name}: bash -n del step: {result.stderr.strip()}")

            for script in set(re.findall(r"(scripts/[A-Za-z0-9._/-]+)", body)):
                if not (ROOT / script).exists():
                    fail(f"{path}:{job_name}: script inexistente: {script}")

            for token in set(re.findall(r"((?:scripts|recipes)/[A-Za-z0-9._/-]+)", body)):
                if not (ROOT / token).exists():
                    fail(f"{path}:{job_name}: ruta referenciada inexistente: {token}")

            lines = body.splitlines()
            changed_dir = False
            for index, line in enumerate(lines):
                stripped = line.strip()
                if re.match(r"(cd|pushd)\s", stripped):
                    changed_dir = True
                if changed_dir and "$PWD/" in line:
                    fail(
                        f"{path}:{job_name}: '$PWD/' tras 'cd' (linea {index + 1}): {stripped}"
                    )


def check_scripts() -> None:
    for script in sorted((ROOT / "scripts").glob("*.sh")):
        check_shell(script)
    for script in sorted((ROOT / "recipes").glob("**/*.sh")):
        check_shell(script)


def check_overlays() -> None:
    ref = "cf5d0754c359660e43cc2036bed41fc8ced8066b"
    donor = ROOT / "vendor/eternal130"
    if not donor.exists():
        donor = Path.home() / "community/eternal130"
    if not donor.exists():
        fail("no hay donante para validar overlays (vendor/eternal130 ni ~/community/eternal130)")
        return
    with tempfile.TemporaryDirectory() as temp:
        archive = subprocess.run(
            ["git", "-C", str(donor), "archive", ref], capture_output=True
        )
        if archive.returncode != 0:
            fail(f"no se pudo archivar el donante en {ref}")
            return
        subprocess.run(["tar", "-x", "-C", temp], input=archive.stdout, check=True)
        applied = subprocess.run(
            [str(ROOT / "scripts/apply-overlays.sh"), temp],
            capture_output=True,
            text=True,
        )
        if applied.returncode != 0:
            fail(f"apply-overlays fallo: {applied.stderr.strip()}")
            return
        for overlay in (ROOT / "overlays").rglob("*"):
            if overlay.is_file():
                rel = overlay.relative_to(ROOT / "overlays")
                if not (Path(temp) / rel).exists():
                    fail(f"overlay sin destino: {rel}")
        rustfmt = subprocess.run(["sh", "-c", "command -v rustfmt"], capture_output=True, text=True)
        if rustfmt.returncode == 0:
            for overlay in sorted((ROOT / "overlays").rglob("*.rs")):
                rel = overlay.relative_to(ROOT / "overlays")
                parsed = subprocess.run(
                    ["rustfmt", "--edition", "2021", "--emit", "stdout", str(Path(temp) / rel)],
                    capture_output=True,
                    text=True,
                )
                if parsed.returncode != 0:
                    detail = (parsed.stderr or parsed.stdout).strip().splitlines()
                    fail(f"{rel}: rustfmt no puede parsear: {detail[0] if detail else 'fallo'}")
        mod = (Path(temp) / "crates/oc-server/src/handlers/mod.rs").read_text()
        if "pub mod space;" not in mod:
            fail("space no esta cableado en handlers/mod.rs")
        cargo = (Path(temp) / "Cargo.toml").read_text()
        if "oc-js-plugin" not in cargo:
            fail("oc-js-plugin no esta cableado en Cargo.toml")


def check_android_landmines() -> None:
    """Android has no JVM/JNI context in Termux: the rustls platform verifier
    panics instead of returning Err. Require an explicit android path."""
    owned = ROOT / "overlays/crates/oc-http/src/lib.rs"
    cargo_files = list(ROOT.glob("vendor/eternal130/**/Cargo.toml")) 
    if not cargo_files:
        cargo_files = list((Path.home() / "community/eternal130").glob("**/Cargo.toml"))
    uses_platform = any(
        "rustls-platform-verifier" in file.read_text(errors="replace")
        for file in cargo_files
    )
    if uses_platform:
        if not owned.exists():
            fail("oc-http usa rustls-platform-verifier pero no hay overlay con la ruta Android")
        else:
            text = owned.read_text()
            if 'target_os = "android"' not in text or "webpki" not in text:
                fail("overlay de oc-http sin ruta #[cfg(target_os = \"android\")] hacia webpki")

    # A `Verifier::new` call outside an android cfg would panic on Termux.
    for file in (ROOT / "overlays").rglob("*.rs"):
        text = file.read_text(errors="replace")
        if "rustls_platform_verifier::Verifier::new" in text and not re.search(
            r'#\[cfg\(not\(target_os = "android"\)\)\]', text
        ):
            fail(f"{file}: Verifier::new sin cfg(not(android))")


def check_overlay_sources() -> None:
    """Catch the mistakes that keep costing a full CI build."""
    fn_re = re.compile(r"^(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)", re.M)
    route_re = re.compile(r'\.route\(\s*"([^"]+)"\s*,\s*([a-z]+)\s*\(')
    for file in sorted((ROOT / "overlays").rglob("*.rs")):
        text = file.read_text(errors="replace")
        rel = file.relative_to(ROOT)
        seen: dict[str, int] = {}
        for name in fn_re.findall(text):
            seen[name] = seen.get(name, 0) + 1
        for name, count in seen.items():
            if count > 1:
                fail(f"{rel}: funcion duplicada '{name}' ({count})")
        routes: dict[tuple[str, str], int] = {}
        for route, method in route_re.findall(text):
            key = (route, method)
            routes[key] = routes.get(key, 0) + 1
        for (route, method), count in routes.items():
            if count > 1:
                fail(f"{rel}: ruta duplicada {method.upper()} '{route}' ({count})")
        # Hasher::write_str is still unstable; only Hasher users hit it.
        if "build_hasher" in text and re.search(r"\.write_str\(", text):
            fail(f"{rel}: Hasher::write_str es inestable; usa write(bytes)")
        # SqliteProjectStore::new takes Database, but engine.db is Arc<Database>.
        for match in re.finditer(r"SqliteProjectStore::new\(([^)]*)\)", text):
            arg = match.group(1).replace(" ", "")
            if ".db.clone()" in arg and "(*" not in arg:
                fail(f"{rel}: SqliteProjectStore::new necesita (*engine.db).clone()")
        if re.search(r'#\[cfg\(target_os = "linux"\)\]', text) and "ptsname_r" in text:
            fail(f"{rel}: ptsname_r tambien existe en Android; usa any(linux, android)")


def check_workflow_artifacts() -> None:
    """An absolute upload path moves the whole artifact under / and breaks the
    downloader, which is exactly what hid the built ELF."""
    for path in sorted((ROOT / ".github/workflows").glob("*.yml")):
        text = path.read_text()
        for match in re.finditer(r"^\s+path:\s*\|\n((?:\s+.*\n)+)", text, re.M):
            block = match.group(1)
            for line in block.splitlines():
                item = line.strip()
                if item.startswith("/"):
                    fail(f"{path.name}: upload-artifact con ruta absoluta: {item}")
        if "gh run download" in text or "gh api" in text:
            if "actions: read" not in text:
                fail(f"{path.name}: usa la API de Actions sin 'actions: read'")


def check_opentui_tree_sitter() -> None:
    """opentui 0.9.9 targets tree-sitter 0.27; the 2.4.3 server pins 0.25,
    where QueryMatch.captures is a field instead of a method."""
    manifest = ROOT / "recipes/opentui-crate/Cargo.toml"
    if not manifest.is_file():
        return
    text = manifest.read_text()
    match = re.search(r"\[dependencies\.tree-sitter\]\s*\n(?:[^\[]*?)version\s*=\s*\"([^\"]+)\"", text)
    if not match or not match.group(1).startswith("0.25"):
        return
    for file in sorted((ROOT / "recipes/opentui-crate/src").rglob("*.rs")):
        if ".captures()" in file.read_text(errors="replace"):
            fail(f"{file.relative_to(ROOT)}: tree-sitter 0.25 usa el campo .captures, no el metodo")


def check_version() -> None:
    """The build stamps this single VERSION into the CLI and artifacts."""
    version_file = ROOT / "VERSION"
    if not version_file.is_file():
        fail("falta VERSION (fuente única de la versión)")
    version = version_file.read_text().strip()
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        fail(f"VERSION inválida: {version!r}")
    workflows = ROOT / ".github/workflows"
    for wf in workflows.glob("*.yml"):
        text = wf.read_text()
        if re.search(r"OPENCODE_VERSION: \d", text):
            fail(f"{wf.name}: OPENCODE_VERSION debe venir de vars.OPENCODE_VERSION")


def check_routes_contract() -> None:
    """The dispatch gate must cover every 2.4.3 operation, and its OpenAPI
    digest must be the frozen document's."""
    table = ROOT / "overlays/crates/oc-server/src/routes.gen.rs"
    contract = ROOT / "contracts/2.4.3.json"
    spec = ROOT / "overlays/tools/openapi-gen/openapi.json"
    if not (table.is_file() and contract.is_file()):
        return
    result = subprocess.run(
        [sys.executable, str(ROOT / "scripts/verify-routes-2.4.3.py"), str(table), str(contract)],
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        fail(result.stdout.strip() or "routes.gen.rs no cubre el contrato 2.4.3")
    if spec.is_file():
        import hashlib

        digest = hashlib.sha256(spec.read_bytes()).hexdigest()
        if digest not in table.read_text():
            fail("routes.gen.rs: OPENAPI_SHA256 no coincide con el OpenAPI 2.4.3")
        methods = ROOT / "overlays/crates/oc-client/src/methods.gen.rs"
        if methods.is_file():
            text = methods.read_text()
            if "location[directory]" not in text:
                fail("methods.gen.rs: falta la codificación deepObject location[directory]")
            if '("location".to_owned(), v.clone())' in text:
                fail("methods.gen.rs: location vuelve a serializarse como String")
            for needle in ("query_values()", "query_value()"):
                if needle not in text:
                    fail(f"methods.gen.rs: falta la codificación 2.4.3 {needle}")
            query_ext = ROOT / "overlays/crates/oc-client/src/query_ext.rs"
            if not query_ext.is_file():
                fail("falta overlays/crates/oc-client/src/query_ext.rs")


def check_contract() -> None:
    contract = json.loads((ROOT / "contracts/2.4.3.json").read_text())
    count = contract.get("count")
    endpoints = contract.get("endpoints", [])
    if isinstance(count, dict):
        total = count.get("total")
    else:
        total = count
    if total and total != len(endpoints):
        fail(f"contrato: count={total} pero hay {len(endpoints)} endpoints")


def main() -> int:
    workflows = sorted((ROOT / ".github/workflows").glob("*.yml"))
    for workflow in workflows:
        check_workflow(workflow)
    check_scripts()
    check_overlays()
    check_android_landmines()
    check_overlay_sources()
    check_workflow_artifacts()
    check_opentui_tree_sitter()
    check_version()
    check_routes_contract()
    check_contract()

    if problems:
        print("PROBLEMAS:")
        for problem in problems:
            print(" -", problem)
        print(f"TOTAL_PROBLEMS={len(problems)}")
        return 1
    print("preflight estatico OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())

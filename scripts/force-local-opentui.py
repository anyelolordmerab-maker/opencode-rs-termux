import pathlib

p = pathlib.Path("rust/Cargo.toml")
s = p.read_text()
marker = '[profile.dev.package."*"]'
block = '''[patch.crates-io]
opentui = { path = "../reference/opentui-rust/crates/opentui" }
opentui-sys = { path = "../reference/opentui-rust/crates/opentui-sys" }

'''
if "[patch.crates-io]" not in s:
    if marker not in s:
        raise SystemExit("anchor missing: profile.dev")
    s = s.replace(marker, block + marker, 1)
    p.write_text(s)
print("patch.crates-io activo")

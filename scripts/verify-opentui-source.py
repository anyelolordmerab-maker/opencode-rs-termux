import json
import sys

d = json.load(open(sys.argv[1]))
found = [p for p in d["packages"] if p["name"] == "opentui-sys"]
if len(found) != 1:
    raise SystemExit("opentui-sys packages: " + str(found))
src = found[0]["manifest_path"]
print("opentui-sys source:", src)
if "/reference/opentui-rust/crates/opentui-sys/" not in src:
    raise SystemExit("opentui-sys NO es local: " + src)

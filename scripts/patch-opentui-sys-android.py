import sys
import shutil

if len(sys.argv) != 2:
    sys.exit("usage: patch-opentui-sys-android.py <build.rs>")

p = sys.argv[1]
shutil.copy(p, p + ".bak")
s = open(p).read()
orig = s

old = '        ("aarch64-unknown-linux-gnu", "aarch64-unknown-linux-gnu", "libopentui.so", "linux-arm64"),'
new = old + '\n        ("aarch64-linux-android", "aarch64-linux-android", "libopentui.so", "android-arm64"),'
if '("aarch64-linux-android"' not in s:
    if old not in s:
        sys.exit("anchor missing: TARGETS aarch64 gnu")
    s = s.replace(old, new, 1)

if s == orig:
    sys.exit("nothing changed")
open(p, "w").write(s)
print("patched", p)

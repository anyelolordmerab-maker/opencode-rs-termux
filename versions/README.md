# Frozen versions

Each `<version>.lock.json` is immutable by default. It records:

- upstream repo, tag and commit;
- canonical OpenAPI contract path, SHA-256 and operation counts;
- the donor commit used for server/core/AI/PTY;
- the Android artifact identity (if one exists).

Verify a lock:

```bash
python3 scripts/verify-freeze.py 2.4.3
```

Create a lock for a later version:

```bash
scripts/freeze-version.sh 2.4.4 --base 2.4.3
```

If the lock already exists, the script verifies it and exits. Use `--force` only
when you intentionally want to replace a frozen version.

Then generate the translation plan:

```bash
scripts/translate-version.sh 2.4.4 --base 2.4.3
```

This does not modify `2.4.3.lock.json`.

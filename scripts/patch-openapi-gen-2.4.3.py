#!/usr/bin/env python3
"""Teach the 2.0.24 OpenAPI generator the 2.4.3 `location` query shape.

2.0.24 wrapped the query object in `anyOf: [object, null]`; 2.4.3 inlines
`type: object` with a single nullable `directory` property. Without this,
`Ty` is the inline struct but the client emitter still pushes `v.clone()`
into a `String` pair (231 E0308 errors in `methods.gen.rs`).

Usage: patch-openapi-gen-2.4.3.py <donor-root>
"""

from __future__ import annotations

import sys
from pathlib import Path

OLD = '''fn is_query_location(schema: &Value) -> bool {
    let Some(members) = schema.get("anyOf").and_then(Value::as_array) else {
        return false;
    };
    let non_null: Vec<&Value> = members.iter().filter(|m| !is_null_schema(m)).collect();
    if non_null.len() != 1 {
        return false;
    }
    let Some(props) = non_null[0].get("properties").and_then(Value::as_object) else {
        return false;
    };
    let Some(directory) = props.get("directory") else {
        return false;
    };
    props.len() == 1 && nullable_string(directory)
}'''

NEW = '''fn is_query_location(schema: &Value) -> bool {
    // 2.4.3 inlines the query object (`type: object`); 2.0.24 wrapped the
    // same shape in `anyOf: [object, null]`. Accept both.
    if schema.get("type").and_then(Value::as_str) == Some("object") {
        return location_object(schema);
    }
    let Some(members) = schema.get("anyOf").and_then(Value::as_array) else {
        return false;
    };
    let non_null: Vec<&Value> = members.iter().filter(|m| !is_null_schema(m)).collect();
    if non_null.len() != 1 {
        return false;
    }
    location_object(non_null[0])
}

fn location_object(schema: &Value) -> bool {
    let Some(props) = schema.get("properties").and_then(Value::as_object) else {
        return false;
    };
    let Some(directory) = props.get("directory") else {
        return false;
    };
    props.len() == 1 && nullable_string(directory)
}'''


PARAMS_OLD = """            let pattern = param
                .get("schema")
                .and_then(|schema| schema.get("pattern"))
                .and_then(Ordered::as_str)
                .and_then(plain_prefix);"""

PARAMS_NEW = """            // 2.4.3 path ids are $refs (Session.ID, Pty.ID, ...); resolve
            // before looking for the startswith pattern.
            let schema = param.get("schema");
            let resolved = match schema.and_then(|value| value.get("$ref")).and_then(Ordered::as_str) {
                Some(reference) => {
                    let name = reference.rsplit('/').next().unwrap_or_default();
                    root.get("components")
                        .and_then(|components| components.get("schemas"))
                        .and_then(|schemas| schemas.get(name))
                }
                None => schema,
            };
            let pattern = resolved
                .and_then(|schema| schema.get("pattern"))
                .and_then(Ordered::as_str)
                .or_else(|| {
                    schema
                        .and_then(|value| value.get("anyOf"))
                        .and_then(Ordered::as_array)?
                        .iter()
                        .find_map(|member| member.get("pattern").and_then(Ordered::as_str))
                })
                .and_then(plain_prefix);"""


def apply(target: Path, old: str, new: str, label: str) -> bool:
    text = target.read_text()
    if new in text:
        print(f"openapi-gen: {label} already applied")
        return False
    if old not in text:
        raise SystemExit(f"openapi-gen: {label} anchor not found in {target}")
    target.write_text(text.replace(old, new, 1))
    print(f"openapi-gen: {label} applied")
    return True


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-openapi-gen-2.4.3.py <donor-root>")
    root = Path(sys.argv[1]) / "tools/openapi-gen/src"
    apply(root / "tygen.rs", OLD, NEW, "location")
    apply(root / "emit_validation.rs", PARAMS_OLD, PARAMS_NEW, "path params")


if __name__ == "__main__":
    main()

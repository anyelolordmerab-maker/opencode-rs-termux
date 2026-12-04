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


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-openapi-gen-2.4.3.py <donor-root>")
    target = Path(sys.argv[1]) / "tools/openapi-gen/src/tygen.rs"
    text = target.read_text()
    if NEW in text:
        print("openapi-gen: location patch already applied")
        return
    if OLD not in text:
        raise SystemExit(f"openapi-gen: is_query_location not found in {target}")
    target.write_text(text.replace(OLD, NEW, 1))
    print("openapi-gen: 2.4.3 location patch applied")


if __name__ == "__main__":
    main()

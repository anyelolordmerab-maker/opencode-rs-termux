// Generated file — DO NOT EDIT by hand.
// Regenerate with: cargo run -p openapi-gen
// Source: tools/openapi-gen/openapi.json (sha256 bc555d388c3f484b42544a012652fdd915fba1b00309881570ae176f09b1e6da)
//! Request-validation constraint table for the 142-op HttpApi surface
//! (HTTP-H0): one row per operation mapping its request body AND its
//! declared query parameters to JSON-shape constraints. DATA ONLY —
//! the interpreter/seam lives in `request_validation.rs`, which
//! enforces a rollout subset (the rest of the table is emitted for
//! review/coverage but stays pass-through).
//! Arena: every schema node is one `NODES` entry; object fields are
//! inline slices; children are indices. Field order is the spec's
//! DECLARATION order (Effect reports first-field-wins). Unsupported
//! constructs degrade to `Any` (accept) — counted in CAPPED_NODES,
//! never a silent false-reject.
//! Query rows: URL strings are never JSON null, so optional
//! `anyOf [X, null]` wrappers are UNWRAPPED to X (kind-mismatch
//! suffixes are interpreter-owned, probe-pinned to
//! `Expected … | undefined`); NumberFromString integer filters
//! (limit/context/lines) are decode-time in v2 and absent from the
//! spec — the seam carries those probe-pinned bounds separately.
#![allow(clippy::must_use_candidate, clippy::doc_markdown)]

pub const OPENAPI_SHA256: &str = "bc555d388c3f484b42544a012652fdd915fba1b00309881570ae176f09b1e6da";
pub const OPERATION_COUNT: usize = 195;
/// Operations declaring at least one query parameter.
pub const QUERY_PARAM_ROUTES: usize = 92;

/// `$ref` back-edges / nests beyond the generator cap (8) —
/// emitted as `Any` (accept), counted here so drift is reviewable.
pub const CAPPED_NODES: usize = 0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SchemaNode {
    /// Accept anything (unsupported/unmapped construct — never reject).
    Any,
    /// JSON string.
    Str,
    /// JSON string that must start with `prefix` (the spec's `^literal`
    /// patterns — Effect's `startsWith` filter; message-pinned:
    /// `Expected a string starting with "ses"`).
    Pattern { prefix: &'static str },
    /// JSON number, integral; `minimum`/`exclusive_minimum` bounds.
    Int { minimum: Option<f64>, exclusive_minimum: Option<f64> },
    /// JSON number (any).
    Num,
    /// JSON boolean.
    Bool,
    /// Inline string-literal union (`Expected "a" | "b"`).
    Literal(&'static [&'static str]),
    /// Annotated schema ($ref): `label` is the Effect identifier printed
    /// for whole-field mismatches; `node` is the wrapped constraint.
    Ref { label: &'static str, node: u32 },
    /// `anyOf [X, null]` — null passes, else `X` (label gains `| null`).
    Nullable(u32),
    /// JSON array of the item node.
    Arr(u32),
    /// JSON object with declared fields (declaration order preserved).
    Obj { fields: &'static [FieldSpec] },
    /// JSON object with arbitrary string keys of the value node (also the
    /// plain `{"type":"object"}` shape: value node `Any`).
    Record(u32),
    /// Multi-member `anyOf` without a null member. Only emitted for the
    /// two probe-pinned shapes: string-unions (query filters — the seam
    /// accepts on any member and reports the FIRST member's message) and
    /// discriminator-struct unions (mcp.add `config` — the seam delegates
    /// to the member whose `type` literal matches, else renders the union
    /// label `{ readonly "type": "local", ... } | …`).
    Union(&'static [u32]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldSpec {
    /// Wire name (exact spelling).
    pub name: &'static str,
    /// In the spec's `required` list.
    pub required: bool,
    /// Index into `NODES`.
    pub ty: u32,
}

/// What a route's request body must be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyValidation {
    /// No request body.
    None,
    /// `application/octet-stream` (bytes; not JSON-validated).
    Binary,
    /// `application/json` constrained by `NODES[index]`.
    Json(u32),
}

/// What a route's query string must satisfy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryValidation {
    /// No query parameters declared (unknown keys are stripped upstream).
    None,
    /// Declared parameters as an `Obj` node (`NODES[index]`), spec
    /// declaration order; URL values are strings — see the seam for the
    /// string-semantics interpretation.
    Params(u32),
}

/// One path parameter's `^literal` startsWith filter (spec `pattern`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec {
    /// Wire name (exact spelling, e.g. `sessionID`).
    pub name: &'static str,
    /// The `^literal` prefix without the anchor (e.g. `ses`).
    pub prefix: &'static str,
}

/// What a route's path parameters must satisfy (v2 decodes them FIRST —
/// Params → Query → Payload; kind `Params`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamsValidation {
    /// No pattern-constrained path parameters (plain strings — no-op).
    None,
    /// `(name, prefix)` startsWith constraints, spec declaration order.
    Patterns(&'static [ParamSpec]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteValidation {
    pub operation_id: &'static str,
    pub body: BodyValidation,
    pub query: QueryValidation,
    pub params: ParamsValidation,
}

pub static NODES: &[SchemaNode] = &[
    SchemaNode::Str,         // 0
    SchemaNode::Nullable(0), // 1
    SchemaNode::Obj { fields: &[FieldSpec { name: "directory", required: false, ty: 1 }] }, // 2
    SchemaNode::Obj { fields: &[FieldSpec { name: "location", required: false, ty: 2 }] }, // 3
    SchemaNode::Ref { label: "Credential.ID", node: 0 }, // 4
    SchemaNode::Ref { label: "Integration.ID", node: 0 }, // 5
    SchemaNode::Any,         // 6
    SchemaNode::Ref { label: "Credential.Value", node: 6 }, // 7
    SchemaNode::Bool,        // 8
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "id", required: false, ty: 4 },
            FieldSpec { name: "integrationID", required: true, ty: 5 },
            FieldSpec { name: "label", required: false, ty: 0 },
            FieldSpec { name: "value", required: true, ty: 7 },
            FieldSpec { name: "activate", required: false, ty: 8 },
        ],
    }, // 9
    SchemaNode::Ref { label: "Credential.CreateInput", node: 9 }, // 10
    SchemaNode::Obj { fields: &[FieldSpec { name: "label", required: true, ty: 0 }] }, // 11
    SchemaNode::Obj { fields: &[FieldSpec { name: "directory", required: false, ty: 0 }] }, // 12
    SchemaNode::Obj { fields: &[FieldSpec { name: "types", required: false, ty: 6 }] }, // 13
    SchemaNode::Pattern { prefix: "ses" }, // 14
    SchemaNode::Ref { label: "Session.ID", node: 14 }, // 15
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location", required: false, ty: 2 },
            FieldSpec { name: "sessionID", required: false, ty: 15 },
            FieldSpec { name: "provider", required: false, ty: 0 },
        ],
    }, // 16
    SchemaNode::Record(0),   // 17
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "title", required: true, ty: 0 },
            FieldSpec { name: "files", required: true, ty: 17 },
            FieldSpec { name: "entry", required: false, ty: 0 },
            FieldSpec { name: "provider", required: false, ty: 0 },
            FieldSpec { name: "sessionID", required: false, ty: 15 },
        ],
    }, // 18
    SchemaNode::Ref { label: "Artifact.CreateInput", node: 18 }, // 19
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "title", required: false, ty: 0 },
            FieldSpec { name: "files", required: true, ty: 17 },
            FieldSpec { name: "entry", required: false, ty: 0 },
            FieldSpec { name: "sessionID", required: false, ty: 15 },
        ],
    }, // 20
    SchemaNode::Ref { label: "Artifact.UpdateInput", node: 20 }, // 21
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "sessionID", required: false, ty: 15 },
            FieldSpec { name: "directory", required: false, ty: 0 },
        ],
    }, // 22
    SchemaNode::Ref { label: "Automation.Trigger", node: 6 }, // 23
    SchemaNode::Ref { label: "Automation.ActionInput", node: 6 }, // 24
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "sessionID", required: false, ty: 15 },
            FieldSpec { name: "directory", required: false, ty: 0 },
            FieldSpec { name: "name", required: true, ty: 0 },
            FieldSpec { name: "trigger", required: true, ty: 23 },
            FieldSpec { name: "action", required: true, ty: 24 },
            FieldSpec { name: "expires", required: false, ty: 0 },
        ],
    }, // 25
    SchemaNode::Ref { label: "Automation.CreatePayload", node: 25 }, // 26
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location", required: false, ty: 2 },
            FieldSpec { name: "name", required: true, ty: 0 },
            FieldSpec { name: "ticket", required: false, ty: 0 },
        ],
    }, // 27
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location", required: false, ty: 2 },
            FieldSpec { name: "name", required: true, ty: 0 },
        ],
    }, // 28
    SchemaNode::Obj { fields: &[FieldSpec { name: "shell", required: true, ty: 1 }] }, // 29
    SchemaNode::Ref { label: "Config.Patch", node: 29 }, // 30
    SchemaNode::Obj { fields: &[FieldSpec { name: "path", required: true, ty: 0 }] }, // 31
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location", required: false, ty: 2 },
            FieldSpec { name: "path", required: true, ty: 0 },
        ],
    }, // 32
    SchemaNode::Ref { label: "Provider.ID", node: 0 }, // 33
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "id", required: true, ty: 0 },
            FieldSpec { name: "providerID", required: true, ty: 33 },
            FieldSpec { name: "variant", required: false, ty: 0 },
        ],
    }, // 34
    SchemaNode::Ref { label: "Model.Ref", node: 34 }, // 35
    SchemaNode::Nullable(35), // 36
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "prompt", required: true, ty: 0 },
            FieldSpec { name: "model", required: false, ty: 36 },
        ],
    }, // 37
    SchemaNode::Ref { label: "Generate.DecisionPart", node: 6 }, // 38
    SchemaNode::Arr(38),     // 39
    SchemaNode::Ref { label: "Generate.DecisionQuestion", node: 6 }, // 40
    SchemaNode::Arr(40),     // 41
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "model", required: true, ty: 35 },
            FieldSpec { name: "input", required: true, ty: 39 },
            FieldSpec { name: "questions", required: true, ty: 41 },
        ],
    }, // 42
    SchemaNode::Ref { label: "Generate.DecisionRequest", node: 42 }, // 43
    SchemaNode::Ref { label: "Prompt.Base64", node: 0 }, // 44
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "data", required: true, ty: 44 },
            FieldSpec { name: "mime", required: true, ty: 0 },
            FieldSpec { name: "name", required: false, ty: 0 },
        ],
    }, // 45
    SchemaNode::Ref { label: "Generate.File", node: 45 }, // 46
    SchemaNode::Arr(46),     // 47
    SchemaNode::Int { minimum: None, exclusive_minimum: Some(0.0) }, // 48
    SchemaNode::Ref { label: "Generate.ImageAspect", node: 0 }, // 49
    SchemaNode::Literal(&["1K", "2K", "4K"]), // 50
    SchemaNode::Union(&[50, 0]), // 51
    SchemaNode::Ref { label: "Generate.ImageResolution", node: 51 }, // 52
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "model", required: true, ty: 35 },
            FieldSpec { name: "prompt", required: true, ty: 0 },
            FieldSpec { name: "images", required: false, ty: 47 },
            FieldSpec { name: "n", required: false, ty: 48 },
            FieldSpec { name: "aspect", required: false, ty: 49 },
            FieldSpec { name: "resolution", required: false, ty: 52 },
        ],
    }, // 53
    SchemaNode::Ref { label: "Generate.ImageRequest", node: 53 }, // 54
    SchemaNode::Ref { label: "Generate.ImageFile", node: 45 }, // 55
    SchemaNode::Ref { label: "Generate.VideoAspect", node: 6 }, // 56
    SchemaNode::Literal(&["480p", "720p", "1080p", "4k"]), // 57
    SchemaNode::Union(&[57, 0]), // 58
    SchemaNode::Ref { label: "Generate.VideoResolution", node: 58 }, // 59
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "model", required: true, ty: 35 },
            FieldSpec { name: "prompt", required: true, ty: 0 },
            FieldSpec { name: "start", required: false, ty: 55 },
            FieldSpec { name: "end", required: false, ty: 55 },
            FieldSpec { name: "references", required: false, ty: 47 },
            FieldSpec { name: "duration", required: false, ty: 48 },
            FieldSpec { name: "aspect", required: false, ty: 56 },
            FieldSpec { name: "resolution", required: false, ty: 59 },
            FieldSpec { name: "sound", required: false, ty: 8 },
        ],
    }, // 60
    SchemaNode::Ref { label: "Generate.VideoRequest", node: 60 }, // 61
    SchemaNode::Obj { fields: &[FieldSpec { name: "url", required: true, ty: 0 }] }, // 62
    SchemaNode::Literal(&["shell", "subagent", "image", "video", "codemode"]), // 63
    SchemaNode::Ref { label: "Job.Kind", node: 63 }, // 64
    SchemaNode::Literal(&["running", "completed", "error", "cancelled"]), // 65
    SchemaNode::Ref { label: "Job.Status", node: 65 }, // 66
    SchemaNode::Literal(&["true", "false"]), // 67
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "sessionID", required: false, ty: 15 },
            FieldSpec { name: "kind", required: false, ty: 64 },
            FieldSpec { name: "status", required: false, ty: 66 },
            FieldSpec { name: "descendants", required: false, ty: 67 },
        ],
    }, // 68
    SchemaNode::Literal(&["url"]), // 69
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "type", required: true, ty: 69 },
            FieldSpec { name: "url", required: true, ty: 0 },
        ],
    }, // 70
    SchemaNode::Ref { label: "Machine.Reach", node: 70 }, // 71
    SchemaNode::Arr(71),     // 72
    SchemaNode::Nullable(8), // 73
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "name", required: true, ty: 0 },
            FieldSpec { name: "reach", required: true, ty: 72 },
            FieldSpec { name: "replace", required: false, ty: 73 },
        ],
    }, // 74
    SchemaNode::Ref { label: "Machine.AddPayload", node: 74 }, // 75
    SchemaNode::Literal(&["local"]), // 76
    SchemaNode::Arr(0),      // 77
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "startup", required: false, ty: 48 },
            FieldSpec { name: "catalog", required: false, ty: 48 },
            FieldSpec { name: "execution", required: false, ty: 48 },
        ],
    }, // 78
    SchemaNode::Literal(&["legacy", "auto", "2026-07-28"]), // 79
    SchemaNode::Ref { label: "Mcp.Protocol", node: 79 }, // 80
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "type", required: true, ty: 76 },
            FieldSpec { name: "command", required: true, ty: 77 },
            FieldSpec { name: "cwd", required: false, ty: 0 },
            FieldSpec { name: "environment", required: false, ty: 17 },
            FieldSpec { name: "disabled", required: false, ty: 8 },
            FieldSpec { name: "codemode", required: false, ty: 8 },
            FieldSpec { name: "timeout", required: false, ty: 78 },
            FieldSpec { name: "protocol", required: false, ty: 80 },
            FieldSpec { name: "pool", required: false, ty: 8 },
        ],
    }, // 81
    SchemaNode::Ref { label: "Mcp.LocalConfigEncoded", node: 81 }, // 82
    SchemaNode::Literal(&["remote"]), // 83
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "type", required: true, ty: 83 },
            FieldSpec { name: "url", required: true, ty: 0 },
            FieldSpec { name: "headers", required: false, ty: 17 },
            FieldSpec { name: "oauth", required: false, ty: 6 },
            FieldSpec { name: "disabled", required: false, ty: 8 },
            FieldSpec { name: "codemode", required: false, ty: 8 },
            FieldSpec { name: "timeout", required: false, ty: 78 },
            FieldSpec { name: "protocol", required: false, ty: 80 },
            FieldSpec { name: "pool", required: false, ty: 8 },
        ],
    }, // 84
    SchemaNode::Ref { label: "Mcp.RemoteConfigEncoded", node: 84 }, // 85
    SchemaNode::Union(&[82, 85]), // 86
    SchemaNode::Obj { fields: &[FieldSpec { name: "config", required: true, ty: 86 }] }, // 87
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "cols", required: true, ty: 48 },
            FieldSpec { name: "rows", required: true, ty: 48 },
        ],
    }, // 88
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "attachmentID", required: false, ty: 0 },
            FieldSpec { name: "size", required: false, ty: 88 },
            FieldSpec { name: "title", required: false, ty: 1 },
        ],
    }, // 89
    SchemaNode::Ref { label: "PersistentPty.UpdateInput", node: 89 }, // 90
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "attachment_id", required: false, ty: 0 },
            FieldSpec { name: "cursor", required: false, ty: 0 },
            FieldSpec { name: "role", required: false, ty: 0 },
            FieldSpec { name: "takeover", required: false, ty: 0 },
            FieldSpec { name: "input_protocol", required: false, ty: 0 },
            FieldSpec { name: "ticket", required: false, ty: 0 },
        ],
    }, // 91
    SchemaNode::Literal(&["all", "attention", "none"]), // 92
    SchemaNode::Ref { label: "Push.Level", node: 92 }, // 93
    SchemaNode::Obj { fields: &[FieldSpec { name: "default", required: true, ty: 93 }] }, // 94
    SchemaNode::Ref { label: "Push.DeviceSettings", node: 94 }, // 95
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "paused", required: false, ty: 8 },
            FieldSpec { name: "settings", required: false, ty: 95 },
        ],
    }, // 96
    SchemaNode::Ref { label: "Push.DevicePatch", node: 96 }, // 97
    SchemaNode::Int { minimum: Some(0.0), exclusive_minimum: None }, // 98
    SchemaNode::Literal(&["android", "ios"]), // 99
    SchemaNode::Ref { label: "Push.Platform", node: 99 }, // 100
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "callbackURL", required: true, ty: 0 },
            FieldSpec { name: "expiresAt", required: true, ty: 98 },
            FieldSpec { name: "publicKey", required: true, ty: 0 },
            FieldSpec { name: "platform", required: true, ty: 100 },
            FieldSpec { name: "name", required: true, ty: 0 },
            FieldSpec { name: "settings", required: false, ty: 95 },
        ],
    }, // 101
    SchemaNode::Ref { label: "Push.Register", node: 101 }, // 102
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "level", required: true, ty: 93 },
            FieldSpec { name: "until", required: false, ty: 98 },
        ],
    }, // 103
    SchemaNode::Ref { label: "Push.Bell", node: 103 }, // 104
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "paused", required: true, ty: 8 },
            FieldSpec { name: "until", required: false, ty: 98 },
        ],
    }, // 105
    SchemaNode::Ref { label: "Push.Settings", node: 105 }, // 106
    SchemaNode::Ref { label: "Session.ForkBoundary", node: 6 }, // 107
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "sessionID", required: true, ty: 15 },
            FieldSpec { name: "boundary", required: true, ty: 107 },
        ],
    }, // 108
    SchemaNode::Ref { label: "Project.ID", node: 0 }, // 109
    SchemaNode::Ref { label: "Agent.ID", node: 0 }, // 110
    SchemaNode::Num,         // 111
    SchemaNode::Ref { label: "Money.USD", node: 111 }, // 112
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "read", required: true, ty: 111 },
            FieldSpec { name: "write", required: true, ty: 111 },
        ],
    }, // 113
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "input", required: true, ty: 111 },
            FieldSpec { name: "output", required: true, ty: 111 },
            FieldSpec { name: "reasoning", required: true, ty: 111 },
            FieldSpec { name: "cache", required: true, ty: 113 },
        ],
    }, // 114
    SchemaNode::Ref { label: "TokenUsage.Info", node: 114 }, // 115
    SchemaNode::Literal(&["succeeded", "failed", "interrupted"]), // 116
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "created", required: true, ty: 111 },
            FieldSpec { name: "updated", required: true, ty: 111 },
            FieldSpec { name: "busy", required: false, ty: 111 },
            FieldSpec { name: "idle", required: false, ty: 111 },
            FieldSpec { name: "viewed", required: false, ty: 111 },
            FieldSpec { name: "archived", required: false, ty: 111 },
        ],
    }, // 117
    SchemaNode::Ref { label: "RelativePath", node: 0 }, // 118
    SchemaNode::Record(6),   // 119
    SchemaNode::Ref { label: "Session.Metadata", node: 119 }, // 120
    SchemaNode::Literal(&["allow", "deny", "ask"]), // 121
    SchemaNode::Ref { label: "Permission.Effect", node: 121 }, // 122
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "action", required: true, ty: 0 },
            FieldSpec { name: "resource", required: true, ty: 0 },
            FieldSpec { name: "effect", required: true, ty: 122 },
        ],
    }, // 123
    SchemaNode::Ref { label: "Permission.Rule", node: 123 }, // 124
    SchemaNode::Arr(124),    // 125
    SchemaNode::Ref { label: "Permission.Ruleset", node: 125 }, // 126
    SchemaNode::Pattern { prefix: "msg_" }, // 127
    SchemaNode::Ref { label: "Session.Message.ID", node: 127 }, // 128
    SchemaNode::Ref { label: "Snapshot.ID", node: 0 }, // 129
    SchemaNode::Literal(&["added", "deleted", "modified"]), // 130
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "file", required: true, ty: 0 },
            FieldSpec { name: "patch", required: true, ty: 0 },
            FieldSpec { name: "additions", required: true, ty: 98 },
            FieldSpec { name: "deletions", required: true, ty: 98 },
            FieldSpec { name: "status", required: true, ty: 130 },
            FieldSpec { name: "more", required: false, ty: 8 },
        ],
    }, // 131
    SchemaNode::Ref { label: "FileDiff.Info", node: 131 }, // 132
    SchemaNode::Arr(132),    // 133
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "messageID", required: true, ty: 128 },
            FieldSpec { name: "partID", required: false, ty: 0 },
            FieldSpec { name: "snapshot", required: false, ty: 129 },
            FieldSpec { name: "files", required: false, ty: 133 },
        ],
    }, // 134
    SchemaNode::Ref { label: "Session.Revert", node: 134 }, // 135
    SchemaNode::Ref { label: "AbsolutePath", node: 0 }, // 136
    SchemaNode::Obj { fields: &[FieldSpec { name: "directory", required: true, ty: 136 }] }, // 137
    SchemaNode::Ref { label: "Location.PublicRef", node: 137 }, // 138
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "id", required: true, ty: 15 },
            FieldSpec { name: "parentID", required: false, ty: 15 },
            FieldSpec { name: "fork", required: false, ty: 108 },
            FieldSpec { name: "projectID", required: true, ty: 109 },
            FieldSpec { name: "agent", required: false, ty: 110 },
            FieldSpec { name: "model", required: false, ty: 35 },
            FieldSpec { name: "cost", required: true, ty: 112 },
            FieldSpec { name: "tokens", required: true, ty: 115 },
            FieldSpec { name: "outcome", required: false, ty: 116 },
            FieldSpec { name: "time", required: true, ty: 117 },
            FieldSpec { name: "title", required: false, ty: 0 },
            FieldSpec { name: "subpath", required: false, ty: 118 },
            FieldSpec { name: "metadata", required: false, ty: 120 },
            FieldSpec { name: "permissions", required: false, ty: 126 },
            FieldSpec { name: "revert", required: false, ty: 135 },
            FieldSpec { name: "location", required: true, ty: 138 },
        ],
    }, // 139
    SchemaNode::Ref { label: "Session.Info", node: 139 }, // 140
    SchemaNode::Arr(6),      // 141
    SchemaNode::Nullable(138), // 142
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "info", required: true, ty: 140 },
            FieldSpec { name: "messages", required: true, ty: 141 },
            FieldSpec { name: "location", required: false, ty: 142 },
        ],
    }, // 143
    SchemaNode::Literal(&["none", "summary", "detail"]), // 144
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "from", required: false, ty: 0 },
            FieldSpec { name: "to", required: false, ty: 0 },
            FieldSpec { name: "project", required: false, ty: 109 },
            FieldSpec { name: "timezone", required: false, ty: 0 },
            FieldSpec { name: "tools", required: false, ty: 144 },
        ],
    }, // 145
    SchemaNode::Obj { fields: &[FieldSpec { name: "sanitize", required: false, ty: 67 }] }, // 146
    SchemaNode::Obj { fields: &[FieldSpec { name: "value", required: true, ty: 6 }] }, // 147
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "after", required: false, ty: 0 },
            FieldSpec { name: "follow", required: false, ty: 67 },
        ],
    }, // 148
    SchemaNode::Ref { label: "Skill.ID", node: 0 }, // 149
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "id", required: true, ty: 149 },
            FieldSpec { name: "resume", required: false, ty: 73 },
        ],
    }, // 150
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "command", required: false, ty: 0 },
            FieldSpec { name: "args", required: true, ty: 77 },
            FieldSpec { name: "cwd", required: false, ty: 0 },
            FieldSpec { name: "title", required: true, ty: 0 },
            FieldSpec { name: "env", required: true, ty: 17 },
            FieldSpec { name: "size", required: false, ty: 88 },
        ],
    }, // 151
    SchemaNode::Ref { label: "PersistentPty.CreateInput", node: 151 }, // 152
    SchemaNode::Obj { fields: &[FieldSpec { name: "lines", required: false, ty: 0 }] }, // 153
    SchemaNode::Ref { label: "Space.Name", node: 0 }, // 154
    SchemaNode::Ref { label: "Space.Cursor_1", node: 0 }, // 155
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "space", required: true, ty: 154 },
            FieldSpec { name: "cursor", required: true, ty: 155 },
        ],
    }, // 156
    SchemaNode::Arr(156),    // 157
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "stream", required: true, ty: 0 },
            FieldSpec { name: "spaces", required: true, ty: 157 },
        ],
    }, // 158
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "space", required: true, ty: 154 },
            FieldSpec { name: "cursor", required: false, ty: 155 },
        ],
    }, // 159
    SchemaNode::Arr(159),    // 160
    SchemaNode::Obj { fields: &[FieldSpec { name: "spaces", required: true, ty: 160 }] }, // 161
    SchemaNode::Arr(154),    // 162
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "stream", required: true, ty: 0 },
            FieldSpec { name: "spaces", required: true, ty: 162 },
        ],
    }, // 163
    SchemaNode::Ref { label: "Space.Key", node: 0 }, // 164
    SchemaNode::Ref { label: "Space.Value", node: 0 }, // 165
    SchemaNode::Nullable(165), // 166
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "space", required: true, ty: 154 },
            FieldSpec { name: "key", required: true, ty: 164 },
            FieldSpec { name: "value", required: true, ty: 166 },
        ],
    }, // 167
    SchemaNode::Ref { label: "Space.Change", node: 167 }, // 168
    SchemaNode::Arr(168),    // 169
    SchemaNode::Obj { fields: &[FieldSpec { name: "changes", required: true, ty: 169 }] }, // 170
    SchemaNode::Nullable(119), // 171
    SchemaNode::Ref { label: "VoiceTransportInput", node: 6 }, // 172
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "model", required: true, ty: 0 },
            FieldSpec { name: "session", required: false, ty: 171 },
            FieldSpec { name: "transport", required: true, ty: 172 },
        ],
    }, // 173
    SchemaNode::Literal(&["file", "directory"]), // 174
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location", required: false, ty: 2 },
            FieldSpec { name: "query", required: true, ty: 0 },
            FieldSpec { name: "type", required: false, ty: 174 },
            FieldSpec { name: "limit", required: false, ty: 0 },
        ],
    }, // 175
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location", required: false, ty: 2 },
            FieldSpec { name: "path", required: false, ty: 0 },
        ],
    }, // 176
    SchemaNode::Ref { label: "Integration.MethodID", node: 0 }, // 177
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "methodID", required: true, ty: 177 },
            FieldSpec { name: "label", required: false, ty: 1 },
        ],
    }, // 178
    SchemaNode::Ref { label: "Form.Value", node: 6 }, // 179
    SchemaNode::Record(179), // 180
    SchemaNode::Ref { label: "Form.Answer", node: 180 }, // 181
    SchemaNode::Nullable(181), // 182
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "methodID", required: true, ty: 177 },
            FieldSpec { name: "answer", required: false, ty: 182 },
            FieldSpec { name: "label", required: false, ty: 1 },
        ],
    }, // 183
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "key", required: true, ty: 0 },
            FieldSpec { name: "answer", required: false, ty: 182 },
            FieldSpec { name: "label", required: false, ty: 1 },
        ],
    }, // 184
    SchemaNode::Obj { fields: &[FieldSpec { name: "code", required: false, ty: 1 }] }, // 185
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location", required: false, ty: 2 },
            FieldSpec { name: "types", required: false, ty: 6 },
        ],
    }, // 186
    SchemaNode::Obj { fields: &[FieldSpec { name: "projectID", required: false, ty: 109 }] }, // 187
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "action", required: false, ty: 1 },
            FieldSpec { name: "resource", required: false, ty: 1 },
        ],
    }, // 188
    SchemaNode::Obj { fields: &[FieldSpec { name: "target", required: false, ty: 1 }] }, // 189
    SchemaNode::Ref { label: "Plugin.ID", node: 0 }, // 190
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location", required: false, ty: 2 },
            FieldSpec { name: "id", required: true, ty: 190 },
        ],
    }, // 191
    SchemaNode::Obj { fields: &[FieldSpec { name: "targets", required: true, ty: 77 }] }, // 192
    SchemaNode::Obj { fields: &[FieldSpec { name: "archived", required: false, ty: 67 }] }, // 193
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "url", required: false, ty: 0 },
            FieldSpec { name: "override", required: false, ty: 0 },
            FieldSpec { name: "color", required: false, ty: 0 },
        ],
    }, // 194
    SchemaNode::Ref { label: "Project.Icon", node: 194 }, // 195
    SchemaNode::Obj { fields: &[FieldSpec { name: "start", required: false, ty: 0 }] }, // 196
    SchemaNode::Ref { label: "Project.Commands", node: 196 }, // 197
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "canonical", required: false, ty: 136 },
            FieldSpec { name: "name", required: false, ty: 0 },
            FieldSpec { name: "icon", required: false, ty: 195 },
            FieldSpec { name: "commands", required: false, ty: 197 },
        ],
    }, // 198
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "command", required: false, ty: 0 },
            FieldSpec { name: "args", required: false, ty: 77 },
            FieldSpec { name: "cwd", required: false, ty: 0 },
            FieldSpec { name: "title", required: false, ty: 0 },
            FieldSpec { name: "env", required: false, ty: 17 },
        ],
    }, // 199
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "rows", required: true, ty: 48 },
            FieldSpec { name: "cols", required: true, ty: 48 },
        ],
    }, // 200
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "title", required: false, ty: 0 },
            FieldSpec { name: "size", required: false, ty: 200 },
        ],
    }, // 201
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location[directory]", required: false, ty: 0 },
            FieldSpec { name: "cursor", required: false, ty: 0 },
            FieldSpec { name: "ticket", required: false, ty: 0 },
        ],
    }, // 202
    SchemaNode::Obj { fields: &[FieldSpec { name: "input", required: false, ty: 6 }] }, // 203
    SchemaNode::Ref { label: "Rpc.Input", node: 203 }, // 204
    SchemaNode::Literal(&["asc", "desc"]), // 205
    SchemaNode::Ref { label: "SessionsCursor", node: 0 }, // 206
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "limit", required: false, ty: 0 },
            FieldSpec { name: "order", required: false, ty: 205 },
            FieldSpec { name: "search", required: false, ty: 0 },
            FieldSpec { name: "parentID", required: false, ty: 6 },
            FieldSpec { name: "archived", required: false, ty: 67 },
            FieldSpec { name: "directory", required: false, ty: 136 },
            FieldSpec { name: "project", required: false, ty: 109 },
            FieldSpec { name: "subpath", required: false, ty: 118 },
            FieldSpec { name: "cursor", required: false, ty: 206 },
        ],
    }, // 207
    SchemaNode::Nullable(15), // 208
    SchemaNode::Nullable(110), // 209
    SchemaNode::Nullable(120), // 210
    SchemaNode::Nullable(126), // 211
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "id", required: false, ty: 208 },
            FieldSpec { name: "parentID", required: false, ty: 208 },
            FieldSpec { name: "title", required: false, ty: 1 },
            FieldSpec { name: "agent", required: false, ty: 209 },
            FieldSpec { name: "model", required: false, ty: 36 },
            FieldSpec { name: "location", required: false, ty: 142 },
            FieldSpec { name: "metadata", required: false, ty: 210 },
            FieldSpec { name: "permissions", required: false, ty: 211 },
        ],
    }, // 212
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "title", required: false, ty: 1 },
            FieldSpec { name: "metadata", required: false, ty: 210 },
            FieldSpec { name: "permissions", required: false, ty: 211 },
            FieldSpec { name: "archived", required: false, ty: 73 },
        ],
    }, // 213
    SchemaNode::Obj { fields: &[FieldSpec { name: "agent", required: true, ty: 110 }] }, // 214
    SchemaNode::Ref { label: "Prompt.FileSource", node: 6 }, // 215
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "start", required: true, ty: 111 },
            FieldSpec { name: "end", required: true, ty: 111 },
            FieldSpec { name: "text", required: true, ty: 0 },
        ],
    }, // 216
    SchemaNode::Ref { label: "Prompt.Mention", node: 216 }, // 217
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "uri", required: true, ty: 0 },
            FieldSpec { name: "source", required: false, ty: 215 },
            FieldSpec { name: "name", required: false, ty: 0 },
            FieldSpec { name: "description", required: false, ty: 0 },
            FieldSpec { name: "mention", required: false, ty: 217 },
        ],
    }, // 218
    SchemaNode::Ref { label: "PromptInput.FileAttachment", node: 218 }, // 219
    SchemaNode::Arr(219),    // 220
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "name", required: true, ty: 0 },
            FieldSpec { name: "mention", required: false, ty: 217 },
        ],
    }, // 221
    SchemaNode::Ref { label: "Prompt.AgentAttachment", node: 221 }, // 222
    SchemaNode::Arr(222),    // 223
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "id", required: true, ty: 149 },
            FieldSpec { name: "mention", required: false, ty: 217 },
        ],
    }, // 224
    SchemaNode::Ref { label: "PromptInput.SkillAttachment", node: 224 }, // 225
    SchemaNode::Arr(225),    // 226
    SchemaNode::Literal(&["steer", "queue"]), // 227
    SchemaNode::Ref { label: "Session.Inbox.Delivery", node: 227 }, // 228
    SchemaNode::Nullable(228), // 229
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "name", required: true, ty: 0 },
            FieldSpec { name: "text", required: true, ty: 0 },
            FieldSpec { name: "files", required: false, ty: 220 },
            FieldSpec { name: "agents", required: false, ty: 223 },
            FieldSpec { name: "skills", required: false, ty: 226 },
            FieldSpec { name: "delivery", required: false, ty: 229 },
        ],
    }, // 230
    SchemaNode::Nullable(128), // 231
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "id", required: false, ty: 231 },
            FieldSpec { name: "delivery", required: false, ty: 229 },
        ],
    }, // 232
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "from", required: false, ty: 128 },
            FieldSpec { name: "to", required: false, ty: 128 },
            FieldSpec { name: "context", required: false, ty: 0 },
        ],
    }, // 233
    SchemaNode::Obj { fields: &[FieldSpec { name: "variables", required: true, ty: 17 }] }, // 234
    SchemaNode::Obj { fields: &[FieldSpec { name: "before", required: false, ty: 231 }] }, // 235
    SchemaNode::Pattern { prefix: "frm_" }, // 236
    SchemaNode::Ref { label: "Form.ID", node: 236 }, // 237
    SchemaNode::Nullable(237), // 238
    SchemaNode::Ref { label: "Form.Metadata", node: 119 }, // 239
    SchemaNode::Ref { label: "Form.Field", node: 6 }, // 240
    SchemaNode::Arr(240),    // 241
    SchemaNode::Ref { label: "Form.Fields", node: 241 }, // 242
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "id", required: false, ty: 238 },
            FieldSpec { name: "title", required: true, ty: 0 },
            FieldSpec { name: "metadata", required: false, ty: 239 },
            FieldSpec { name: "fields", required: true, ty: 242 },
        ],
    }, // 243
    SchemaNode::Ref { label: "Form.CreatePayload", node: 243 }, // 244
    SchemaNode::Obj { fields: &[FieldSpec { name: "message", required: false, ty: 0 }] }, // 245
    SchemaNode::Obj { fields: &[FieldSpec { name: "answer", required: true, ty: 181 }] }, // 246
    SchemaNode::Ref { label: "Form.Reply", node: 246 }, // 247
    SchemaNode::Obj { fields: &[FieldSpec { name: "prompt", required: true, ty: 0 }] }, // 248
    SchemaNode::Obj { fields: &[FieldSpec { name: "delivery", required: true, ty: 228 }] }, // 249
    SchemaNode::Obj { fields: &[FieldSpec { name: "resume", required: false, ty: 67 }] }, // 250
    SchemaNode::Literal(&[
        "agent-switched",
        "model-switched",
        "location-switched",
        "user",
        "synthetic",
        "system",
        "skill",
        "shell",
        "assistant",
        "compaction",
        "idle",
    ]), // 251
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "limit", required: false, ty: 0 },
            FieldSpec { name: "order", required: false, ty: 205 },
            FieldSpec { name: "cursor", required: false, ty: 0 },
            FieldSpec { name: "type", required: false, ty: 251 },
        ],
    }, // 252
    SchemaNode::Obj { fields: &[FieldSpec { name: "model", required: true, ty: 35 }] }, // 253
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "directory", required: true, ty: 136 },
            FieldSpec { name: "delivery", required: false, ty: 229 },
        ],
    }, // 254
    SchemaNode::Pattern { prefix: "per" }, // 255
    SchemaNode::Ref { label: "Permission.ID", node: 255 }, // 256
    SchemaNode::Nullable(256), // 257
    SchemaNode::Literal(&["tool"]), // 258
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "type", required: true, ty: 258 },
            FieldSpec { name: "messageID", required: true, ty: 0 },
            FieldSpec { name: "id", required: true, ty: 0 },
        ],
    }, // 259
    SchemaNode::Ref { label: "Permission.Source", node: 259 }, // 260
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "id", required: false, ty: 257 },
            FieldSpec { name: "action", required: true, ty: 0 },
            FieldSpec { name: "resources", required: true, ty: 77 },
            FieldSpec { name: "save", required: false, ty: 77 },
            FieldSpec { name: "metadata", required: false, ty: 119 },
            FieldSpec { name: "source", required: false, ty: 260 },
            FieldSpec { name: "agent", required: false, ty: 209 },
        ],
    }, // 261
    SchemaNode::Literal(&["once", "always", "reject"]), // 262
    SchemaNode::Ref { label: "Permission.Reply", node: 262 }, // 263
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "decision", required: true, ty: 263 },
            FieldSpec { name: "message", required: false, ty: 1 },
        ],
    }, // 264
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "id", required: false, ty: 231 },
            FieldSpec { name: "text", required: true, ty: 0 },
            FieldSpec { name: "files", required: false, ty: 220 },
            FieldSpec { name: "agents", required: false, ty: 223 },
            FieldSpec { name: "skills", required: false, ty: 226 },
            FieldSpec { name: "metadata", required: false, ty: 119 },
            FieldSpec { name: "delivery", required: false, ty: 229 },
            FieldSpec { name: "resume", required: false, ty: 73 },
        ],
    }, // 265
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "messageID", required: true, ty: 128 },
            FieldSpec { name: "files", required: false, ty: 73 },
        ],
    }, // 266
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "id", required: false, ty: 231 },
            FieldSpec { name: "command", required: true, ty: 0 },
        ],
    }, // 267
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "id", required: false, ty: 231 },
            FieldSpec { name: "text", required: true, ty: 0 },
            FieldSpec { name: "description", required: false, ty: 1 },
            FieldSpec { name: "metadata", required: false, ty: 119 },
            FieldSpec { name: "delivery", required: false, ty: 229 },
            FieldSpec { name: "resume", required: false, ty: 73 },
        ],
    }, // 268
    SchemaNode::Obj { fields: &[FieldSpec { name: "idle", required: true, ty: 111 }] }, // 269
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "command", required: true, ty: 0 },
            FieldSpec { name: "cwd", required: false, ty: 0 },
            FieldSpec { name: "timeout", required: false, ty: 98 },
            FieldSpec { name: "metadata", required: false, ty: 119 },
        ],
    }, // 270
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location", required: false, ty: 2 },
            FieldSpec { name: "cursor", required: false, ty: 0 },
            FieldSpec { name: "limit", required: false, ty: 0 },
        ],
    }, // 271
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location", required: false, ty: 2 },
            FieldSpec { name: "search", required: false, ty: 0 },
            FieldSpec { name: "limit", required: false, ty: 0 },
        ],
    }, // 272
    SchemaNode::Literal(&["working", "branch", "committed"]), // 273
    SchemaNode::Ref { label: "Vcs.Mode", node: 273 }, // 274
    SchemaNode::Literal(&["files", "folders"]), // 275
    SchemaNode::Ref { label: "Vcs.Untracked", node: 275 }, // 276
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location", required: false, ty: 2 },
            FieldSpec { name: "mode", required: true, ty: 274 },
            FieldSpec { name: "base", required: false, ty: 0 },
            FieldSpec { name: "context", required: false, ty: 0 },
            FieldSpec { name: "untracked", required: false, ty: 276 },
        ],
    }, // 277
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "location", required: false, ty: 2 },
            FieldSpec { name: "provider", required: false, ty: 0 },
        ],
    }, // 278
    SchemaNode::Ref { label: "WebSearch.ID", node: 0 }, // 279
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "query", required: true, ty: 0 },
            FieldSpec { name: "providerID", required: false, ty: 279 },
        ],
    }, // 280
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "projectID", required: true, ty: 109 },
            FieldSpec { name: "directory", required: true, ty: 136 },
            FieldSpec { name: "force", required: true, ty: 8 },
        ],
    }, // 281
    SchemaNode::Ref { label: "Worktree.RemoveInput", node: 281 }, // 282
    SchemaNode::Obj { fields: &[FieldSpec { name: "projectID", required: true, ty: 109 }] }, // 283
    SchemaNode::Obj {
        fields: &[
            FieldSpec { name: "projectID", required: true, ty: 109 },
            FieldSpec { name: "from", required: false, ty: 136 },
            FieldSpec { name: "branch", required: false, ty: 0 },
            FieldSpec { name: "directory", required: false, ty: 136 },
            FieldSpec { name: "name", required: false, ty: 0 },
        ],
    }, // 284
    SchemaNode::Ref { label: "Worktree.CreateInput", node: 284 }, // 285
];

pub static ROUTES: &[RouteValidation] = &[
    RouteValidation {
        operation_id: "agent.get",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "agent.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "command.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "config.get",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "config.shells",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "credential.activate",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "credential.create",
        body: BodyValidation::Json(10),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "credential.list",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "credential.remove",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "credential.update",
        body: BodyValidation::Json(11),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "debug.heapDump",
        body: BodyValidation::None,
        query: QueryValidation::Params(12),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "debug.location.evict",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "debug.location.list",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "event.subscribe",
        body: BodyValidation::None,
        query: QueryValidation::Params(13),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.artifacts.create",
        body: BodyValidation::Json(19),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.artifacts.delete",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "artifactID", prefix: "art_" }]),
    },
    RouteValidation {
        operation_id: "experimental.artifacts.get",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "artifactID", prefix: "art_" }]),
    },
    RouteValidation {
        operation_id: "experimental.artifacts.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(16),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.artifacts.providers",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.artifacts.update",
        body: BodyValidation::Json(21),
        query: QueryValidation::Params(3),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "artifactID", prefix: "art_" }]),
    },
    RouteValidation {
        operation_id: "experimental.artifacts.view",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "artifactID", prefix: "art_" }]),
    },
    RouteValidation {
        operation_id: "experimental.automation.create",
        body: BodyValidation::Json(26),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.automation.delete",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "automationID", prefix: "aut_" }]),
    },
    RouteValidation {
        operation_id: "experimental.automation.get",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "automationID", prefix: "aut_" }]),
    },
    RouteValidation {
        operation_id: "experimental.automation.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(22),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.automation.pause",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "automationID", prefix: "aut_" }]),
    },
    RouteValidation {
        operation_id: "experimental.automation.resume",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "automationID", prefix: "aut_" }]),
    },
    RouteValidation {
        operation_id: "experimental.blob.get",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.browser.tunnel",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.config.update",
        body: BodyValidation::Json(30),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.flag.get",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.fs.unwatch",
        body: BodyValidation::Json(31),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.fs.watch",
        body: BodyValidation::Json(31),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.fs.write",
        body: BodyValidation::Binary,
        query: QueryValidation::Params(32),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.generate.decisions",
        body: BodyValidation::Json(43),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.generate.image",
        body: BodyValidation::Json(54),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.generate.text",
        body: BodyValidation::Json(37),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.generate.textLegacy",
        body: BodyValidation::Json(37),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.generate.video.create",
        body: BodyValidation::Json(61),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.generate.video.get",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.integration.wellknown.add",
        body: BodyValidation::Json(62),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.job.cancel",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.job.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(68),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.machine.add",
        body: BodyValidation::Json(75),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.machine.link",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.machine.list",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.machine.remove",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.mcp.add",
        body: BodyValidation::Json(87),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.mcp.client",
        body: BodyValidation::None,
        query: QueryValidation::Params(27),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.mcp.client.token",
        body: BodyValidation::None,
        query: QueryValidation::Params(28),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.mcp.connect",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.mcp.disconnect",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.mcp.remove",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.media.get",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.migration.v1.status",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.persistentPty.connect",
        body: BodyValidation::None,
        query: QueryValidation::Params(91),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "ptyID", prefix: "pty" }]),
    },
    RouteValidation {
        operation_id: "experimental.persistentPty.connectToken",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "ptyID", prefix: "pty" }]),
    },
    RouteValidation {
        operation_id: "experimental.persistentPty.create",
        body: BodyValidation::Json(152),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.persistentPty.get",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "ptyID", prefix: "pty" }]),
    },
    RouteValidation {
        operation_id: "experimental.persistentPty.handoff",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.persistentPty.list",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.persistentPty.read",
        body: BodyValidation::None,
        query: QueryValidation::Params(153),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.persistentPty.remove",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "ptyID", prefix: "pty" }]),
    },
    RouteValidation {
        operation_id: "experimental.persistentPty.shutdown",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.persistentPty.snapshot",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "ptyID", prefix: "pty" }]),
    },
    RouteValidation {
        operation_id: "experimental.persistentPty.update",
        body: BodyValidation::Json(90),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "ptyID", prefix: "pty" }]),
    },
    RouteValidation {
        operation_id: "experimental.push.device.register",
        body: BodyValidation::Json(102),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.push.device.remove",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.push.device.session.remove",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.push.device.session.set",
        body: BodyValidation::Json(104),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.push.device.update",
        body: BodyValidation::Json(97),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.push.get",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.push.session.remove",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.push.session.set",
        body: BodyValidation::Json(104),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.push.settings.set",
        body: BodyValidation::Json(106),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.session.export",
        body: BodyValidation::None,
        query: QueryValidation::Params(146),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.session.import",
        body: BodyValidation::Json(143),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.session.instructions.entry.list",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.session.instructions.entry.put",
        body: BodyValidation::Json(147),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.session.instructions.entry.remove",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.session.log",
        body: BodyValidation::None,
        query: QueryValidation::Params(148),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.session.skill",
        body: BodyValidation::Json(150),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.session.stats",
        body: BodyValidation::None,
        query: QueryValidation::Params(145),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.session.wait",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "experimental.skill.file",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.space.reset",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.space.subscribe",
        body: BodyValidation::Json(158),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.space.sync",
        body: BodyValidation::Json(161),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.space.unsubscribe",
        body: BodyValidation::Json(163),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.space.write",
        body: BodyValidation::Json(170),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.usage.limits",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.voice.models",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "experimental.voice.session",
        body: BodyValidation::Json(173),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "form.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "fs.find",
        body: BodyValidation::None,
        query: QueryValidation::Params(175),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "fs.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(176),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "fs.read",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "integration.command.cancel",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "integration.command.connect",
        body: BodyValidation::Json(178),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "integration.command.status",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "integration.connect.external",
        body: BodyValidation::Json(183),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "integration.connect.key",
        body: BodyValidation::Json(184),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "integration.get",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "integration.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "integration.oauth.cancel",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "integration.oauth.complete",
        body: BodyValidation::Json(185),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "integration.oauth.connect",
        body: BodyValidation::Json(183),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "integration.oauth.status",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "location.get",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "location.reload",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "mcp.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "mcp.resource.catalog",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "model.default",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "model.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(186),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "permission.request.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "permission.saved.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(187),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "permission.saved.remove",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "permission.saved.update",
        body: BodyValidation::Json(188),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "plugin.check",
        body: BodyValidation::Json(189),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "plugin.gui",
        body: BodyValidation::None,
        query: QueryValidation::Params(191),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "plugin.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "plugin.update",
        body: BodyValidation::Json(192),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "project.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(193),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "project.update",
        body: BodyValidation::Json(198),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "provider.get",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "provider.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "pty.connect",
        body: BodyValidation::None,
        query: QueryValidation::Params(202),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "ptyID", prefix: "pty" }]),
    },
    RouteValidation {
        operation_id: "pty.connect.token",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "ptyID", prefix: "pty" }]),
    },
    RouteValidation {
        operation_id: "pty.create",
        body: BodyValidation::Json(199),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "pty.get",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "ptyID", prefix: "pty" }]),
    },
    RouteValidation {
        operation_id: "pty.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "pty.remove",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "ptyID", prefix: "pty" }]),
    },
    RouteValidation {
        operation_id: "pty.update",
        body: BodyValidation::Json(201),
        query: QueryValidation::Params(3),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "ptyID", prefix: "pty" }]),
    },
    RouteValidation {
        operation_id: "reference.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "rpc.call",
        body: BodyValidation::Json(204),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "server.connect",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "server.info",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "server.pair",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "session.active",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "session.background",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.command",
        body: BodyValidation::Json(230),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.compact",
        body: BodyValidation::Json(232),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.context",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.create",
        body: BodyValidation::Json(212),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "session.diff",
        body: BodyValidation::None,
        query: QueryValidation::Params(233),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.environment",
        body: BodyValidation::Json(234),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.fork",
        body: BodyValidation::Json(235),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.form.cancel",
        body: BodyValidation::None,
        query: QueryValidation::Params(245),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "formID", prefix: "frm_" }]),
    },
    RouteValidation {
        operation_id: "session.form.create",
        body: BodyValidation::Json(244),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "session.form.get",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "formID", prefix: "frm_" }]),
    },
    RouteValidation {
        operation_id: "session.form.list",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "session.form.reply",
        body: BodyValidation::Json(247),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "formID", prefix: "frm_" }]),
    },
    RouteValidation {
        operation_id: "session.generate",
        body: BodyValidation::Json(248),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.get",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.inbox.cancel",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[
            ParamSpec { name: "sessionID", prefix: "ses" },
            ParamSpec { name: "inboxID", prefix: "msg_" },
        ]),
    },
    RouteValidation {
        operation_id: "session.inbox.list",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.inbox.update",
        body: BodyValidation::Json(249),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[
            ParamSpec { name: "sessionID", prefix: "ses" },
            ParamSpec { name: "inboxID", prefix: "msg_" },
        ]),
    },
    RouteValidation {
        operation_id: "session.interrupt",
        body: BodyValidation::None,
        query: QueryValidation::Params(250),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(207),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "session.message.get",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[
            ParamSpec { name: "sessionID", prefix: "ses" },
            ParamSpec { name: "messageID", prefix: "msg_" },
        ]),
    },
    RouteValidation {
        operation_id: "session.message.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(252),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.move",
        body: BodyValidation::Json(254),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.permission.create",
        body: BodyValidation::Json(261),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.permission.get",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[
            ParamSpec { name: "sessionID", prefix: "ses" },
            ParamSpec { name: "requestID", prefix: "per" },
        ]),
    },
    RouteValidation {
        operation_id: "session.permission.list",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.permission.reply",
        body: BodyValidation::Json(264),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[
            ParamSpec { name: "sessionID", prefix: "ses" },
            ParamSpec { name: "requestID", prefix: "per" },
        ]),
    },
    RouteValidation {
        operation_id: "session.prompt",
        body: BodyValidation::Json(265),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.remove",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.revert.clear",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.revert.commit",
        body: BodyValidation::None,
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.revert.stage",
        body: BodyValidation::Json(266),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.shell",
        body: BodyValidation::Json(267),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.switchAgent",
        body: BodyValidation::Json(214),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.switchModel",
        body: BodyValidation::Json(253),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.synthetic",
        body: BodyValidation::Json(268),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.update",
        body: BodyValidation::Json(213),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "session.view",
        body: BodyValidation::Json(269),
        query: QueryValidation::None,
        params: ParamsValidation::Patterns(&[ParamSpec { name: "sessionID", prefix: "ses" }]),
    },
    RouteValidation {
        operation_id: "shell.create",
        body: BodyValidation::Json(270),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "shell.get",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "id", prefix: "sh_" }]),
    },
    RouteValidation {
        operation_id: "shell.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "shell.output",
        body: BodyValidation::None,
        query: QueryValidation::Params(271),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "id", prefix: "sh_" }]),
    },
    RouteValidation {
        operation_id: "shell.remove",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::Patterns(&[ParamSpec { name: "id", prefix: "sh_" }]),
    },
    RouteValidation {
        operation_id: "skill.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "vcs.base",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "vcs.branch.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(272),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "vcs.diff",
        body: BodyValidation::None,
        query: QueryValidation::Params(277),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "vcs.get",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "vcs.init",
        body: BodyValidation::None,
        query: QueryValidation::Params(278),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "vcs.status",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "websearch.providers",
        body: BodyValidation::None,
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "websearch.query",
        body: BodyValidation::Json(280),
        query: QueryValidation::Params(3),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "worktree.create",
        body: BodyValidation::Json(285),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "worktree.list",
        body: BodyValidation::None,
        query: QueryValidation::Params(283),
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "worktree.refresh",
        body: BodyValidation::Json(283),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
    RouteValidation {
        operation_id: "worktree.remove",
        body: BodyValidation::Json(282),
        query: QueryValidation::None,
        params: ParamsValidation::None,
    },
];

/// Looks a row up by operation id (binary search; `ROUTES` is sorted).
pub fn find(operation_id: &str) -> Option<&'static RouteValidation> {
    ROUTES
        .binary_search_by(|row| row.operation_id.as_bytes().cmp(operation_id.as_bytes()))
        .ok()
        .map(|index| &ROUTES[index])
}

/// Resolves the JSON-body node index for an operation, if it declares one.
pub fn body_node(operation_id: &str) -> Option<u32> {
    match find(operation_id)?.body {
        BodyValidation::Json(node) => Some(node),
        _ => None,
    }
}

/// Resolves the query-params `Obj` node index for an operation, if it
/// declares any query parameters.
pub fn query_node(operation_id: &str) -> Option<u32> {
    match find(operation_id)?.query {
        QueryValidation::Params(node) => Some(node),
        QueryValidation::None => None,
    }
}

/// Resolves the pattern-constrained path parameters for an operation
/// (empty slice when none declare a `^literal` pattern).
pub fn path_params(operation_id: &str) -> &'static [ParamSpec] {
    match find(operation_id).map(|row| row.params) {
        Some(ParamsValidation::Patterns(specs)) => specs,
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every generated route must have exactly one validation row.
    #[test]
    fn covers_all_operations() {
        // No schema degraded to `Any` by the generator caps (oracle
        // condition 3) — any drift here must be reviewed with the
        // regeneration commit.
        assert_eq!(CAPPED_NODES, 0);
        assert_eq!(ROUTES.len(), OPERATION_COUNT);
        assert_eq!(ROUTES.len(), crate::routes_gen::ROUTES.len());
        let table: std::collections::BTreeSet<&str> =
            ROUTES.iter().map(|r| r.operation_id).collect();
        let routes: std::collections::BTreeSet<&str> =
            crate::routes_gen::ROUTES.iter().map(|r| r.operation_id).collect();
        assert_eq!(table, routes, "validation rows must mirror routes.gen.rs");
    }

    #[test]
    fn rows_sorted_for_binary_search() {
        assert!(ROUTES.windows(2).all(|w| w[0].operation_id < w[1].operation_id));
        assert!(find("shell.create").is_some());
        assert!(find("no.such.op").is_none());
    }

    /// All child indices (and field ty indices) must point into NODES.
    #[test]
    fn arena_indices_in_range() {
        fn visit(node: u32, seen: &mut std::collections::BTreeSet<u32>) {
            assert!((node as usize) < NODES.len(), "node index {node} out of range");
            if !seen.insert(node) {
                return; // shared subgraph
            }
            match &NODES[node as usize] {
                SchemaNode::Ref { node, .. }
                | SchemaNode::Nullable(node)
                | SchemaNode::Arr(node)
                | SchemaNode::Record(node) => visit(*node, seen),
                SchemaNode::Union(members) => {
                    for member in *members {
                        visit(*member, seen);
                    }
                }
                SchemaNode::Obj { fields } => {
                    for field in *fields {
                        assert!(
                            (field.ty as usize) < NODES.len(),
                            "field {} ty out of range",
                            field.name
                        );
                        visit(field.ty, seen);
                    }
                }
                _ => {}
            }
        }
        for row in ROUTES {
            if let BodyValidation::Json(node) = row.body {
                visit(node, &mut std::collections::BTreeSet::new());
            }
            if let QueryValidation::Params(node) = row.query {
                visit(node, &mut std::collections::BTreeSet::new());
            }
        }
    }

    /// Slice pins: constraint shapes this lane's seam enforces, frozen
    /// against accidental regeneration drift.
    #[test]
    fn slice_pins() {
        fn fields(node: u32) -> &'static [FieldSpec] {
            match &NODES[node as usize] {
                SchemaNode::Obj { fields } => fields,
                other => panic!("node {node} is not an Obj: {other:?}"),
            }
        }
        fn field_of(op: &str, field: &str) -> &'static FieldSpec {
            let root = body_node(op).unwrap_or_else(|| panic!("{op} has no JSON body"));
            fields(root)
                .iter()
                .find(|f| f.name == field)
                .unwrap_or_else(|| panic!("{op} has no field {field}"))
        }

        // shell.create: command required string; timeout Int minimum 0.
        assert_eq!(NODES[field_of("shell.create", "command").ty as usize], SchemaNode::Str);
        assert!(field_of("shell.create", "command").required);
        assert_eq!(
            NODES[field_of("shell.create", "timeout").ty as usize],
            SchemaNode::Int { minimum: Some(0.0), exclusive_minimum: None }
        );

        // plugin.update: targets required array-of-string.
        assert_eq!(
            NODES[field_of("plugin.update", "targets").ty as usize],
            SchemaNode::Arr(
                u32::try_from(NODES.iter().position(|n| matches!(n, SchemaNode::Str)).unwrap())
                    .unwrap()
            )
        );
        assert!(field_of("plugin.update", "targets").required);

        // session.move: directory required; delivery Nullable(Ref labeled).
        assert!(field_of("session.move", "directory").required);
        let delivery = field_of("session.move", "delivery").ty;
        match &NODES[delivery as usize] {
            SchemaNode::Nullable(inner) => match &NODES[*inner as usize] {
                SchemaNode::Ref { label, .. } => assert_eq!(*label, "Session.Inbox.Delivery"),
                other => panic!("delivery inner not a Ref: {other:?}"),
            },
            other => panic!("delivery not Nullable: {other:?}"),
        }

        // pty.update: inline size struct, both members required integers.
        let size = field_of("pty.update", "size").ty;
        let size_fields = fields(size);
        assert_eq!(size_fields.len(), 2);
        assert!(size_fields.iter().all(|f| f.required));

        // session.create: title nullable string (Effect `| null` label);
        // id/parentID nullable `^ses` startsWith patterns.
        match &NODES[field_of("session.create", "title").ty as usize] {
            SchemaNode::Nullable(inner) => assert_eq!(NODES[*inner as usize], SchemaNode::Str),
            other => panic!("title not nullable: {other:?}"),
        }
        for pattern_field in ["id", "parentID"] {
            match &NODES[field_of("session.create", pattern_field).ty as usize] {
                SchemaNode::Nullable(inner) => assert_eq!(
                    NODES[*inner as usize],
                    SchemaNode::Pattern { prefix: "ses" },
                    "session.create {pattern_field} must be a nullable ^ses pattern"
                ),
                other => panic!("{pattern_field} not nullable: {other:?}"),
            }
        }

        // experimental.mcp.add: required config as a discriminator-struct
        // union (probe-pinned members local/remote).
        match &NODES[field_of("experimental.mcp.add", "config").ty as usize] {
            SchemaNode::Union(members) => {
                assert_eq!(members.len(), 2, "config union members: {members:?}");
                for member in *members {
                    match &NODES[*member as usize] {
                        SchemaNode::Ref { node, .. } => {
                            let type_field = fields(*node)
                                .iter()
                                .find(|f| f.name == "type")
                                .unwrap_or_else(|| panic!("union member has no type field"));
                            match &NODES[type_field.ty as usize] {
                                SchemaNode::Literal(values) => assert_eq!(values.len(), 1),
                                other => panic!("type field not a literal: {other:?}"),
                            }
                        }
                        other => panic!("config union member not a Ref: {other:?}"),
                    }
                }
            }
            other => panic!("config not a Union: {other:?}"),
        }

        // rpc.call: root is the annotated Rpc.Input (probe: whole-root
        // mismatch prints the identifier, not `Expected object`).
        match &NODES[body_node("rpc.call").unwrap() as usize] {
            SchemaNode::Ref { label, .. } => assert_eq!(*label, "Rpc.Input"),
            other => panic!("rpc.call root not a Ref: {other:?}"),
        }

        // Routes without JSON bodies stay pass-through.
        assert_eq!(find("session.list").map(|r| r.body), Some(BodyValidation::None));
        assert_eq!(find("fs.read").map(|r| r.body), Some(BodyValidation::None));
    }

    /// Query-table pins: declaration-order fields and the constraint
    /// classes the seam interprets (probe evidence rollout-probe*.json).
    #[test]
    fn query_slice_pins() {
        fn params(op: &str) -> &'static [FieldSpec] {
            let node = query_node(op).unwrap_or_else(|| panic!("{op} has no query row"));
            match &NODES[node as usize] {
                SchemaNode::Obj { fields } => fields,
                other => panic!("{op} query node not an Obj: {other:?}"),
            }
        }
        fn param_of(op: &str, name: &str) -> &'static FieldSpec {
            params(op)
                .iter()
                .find(|f| f.name == name)
                .unwrap_or_else(|| panic!("{op} has no query param {name}"))
        }

        // Count: 71 ops declare query parameters (QUERY_PARAM_ROUTES).
        assert_eq!(
            ROUTES.iter().filter(|r| matches!(r.query, QueryValidation::Params(_))).count(),
            QUERY_PARAM_ROUTES
        );

        // session.list: limit/order/search/parentID… in declaration order;
        // limit is a plain string in the spec (the NumberFromString
        // integer filter is seam-side, probe-pinned); order a literal
        // union; parentID the string-union [^ses, "null"].
        let names: Vec<&str> = params("session.list").iter().map(|f| f.name).collect();
        assert_eq!(
            names,
            ["limit", "order", "search", "parentID", "directory", "project", "subpath", "cursor"]
        );
        assert_eq!(NODES[param_of("session.list", "limit").ty as usize], SchemaNode::Str);
        match &NODES[param_of("session.list", "order").ty as usize] {
            SchemaNode::Literal(values) => {
                assert_eq!(values, &["asc", "desc"]);
            }
            other => panic!("order not a Literal: {other:?}"),
        }
        match &NODES[param_of("session.list", "parentID").ty as usize] {
            SchemaNode::Union(members) => {
                assert_eq!(members.len(), 2);
                match &NODES[members[0] as usize] {
                    SchemaNode::Pattern { prefix } => assert_eq!(*prefix, "ses"),
                    other => panic!("parentID first member not ^ses: {other:?}"),
                }
                match &NODES[members[1] as usize] {
                    SchemaNode::Literal(values) => assert_eq!(values, &["null"]),
                    other => panic!("parentID second member not \"null\": {other:?}"),
                }
            }
            other => panic!("parentID not a Union: {other:?}"),
        }

        // vcs.diff: REQUIRED mode as a $ref'd literal union (probe: whole
        // mismatch prints the identifier `Expected Vcs.Mode`).
        let mode = param_of("vcs.diff", "mode");
        assert!(mode.required);
        match &NODES[mode.ty as usize] {
            SchemaNode::Ref { label, node } => {
                assert_eq!(*label, "Vcs.Mode");
                match &NODES[*node as usize] {
                    SchemaNode::Literal(values) => {
                        assert_eq!(values, &["working", "branch", "committed"]);
                    }
                    other => panic!("Vcs.Mode not a Literal: {other:?}"),
                }
            }
            other => panic!("mode not a Ref: {other:?}"),
        }

        // fs.find: required `query` string; `type` file/directory union.
        assert!(param_of("fs.find", "query").required);
        match &NODES[param_of("fs.find", "type").ty as usize] {
            SchemaNode::Literal(values) => assert_eq!(values, &["file", "directory"]),
            other => panic!("fs.find type not a Literal: {other:?}"),
        }

        // session.diff: `from`/`to` are `^msg_` patterns.
        for name in ["from", "to"] {
            match &NODES[param_of("session.diff", name).ty as usize] {
                SchemaNode::Pattern { prefix } => assert_eq!(*prefix, "msg_"),
                other => panic!("session.diff {name} not a ^msg_ pattern: {other:?}"),
            }
        }

        // worktree.list / experimental.fs.write: required plain strings.
        assert!(param_of("worktree.list", "projectID").required);
        assert!(param_of("experimental.fs.write", "path").required);
        assert!(query_node("session.list").is_some());
        assert_eq!(query_node("session.create"), None, "session.create declares no query");
        // pty.connect's raw flat params (location[directory]/cursor/ticket)
        // are plain strings — nothing can fail.
        for name in ["location[directory]", "cursor", "ticket"] {
            assert_eq!(
                NODES[param_of("pty.connect", name).ty as usize],
                SchemaNode::Str,
                "pty.connect {name}"
            );
        }
    }

    /// Path-param pattern pins (RA-01 slice 2): the `^literal` id
    /// filters the seam's Params validation interprets.
    #[test]
    fn path_param_pins() {
        fn specs(op: &str) -> Vec<(&'static str, &'static str)> {
            path_params(op).iter().map(|s| (s.name, s.prefix)).collect()
        }
        assert_eq!(specs("session.get"), [("sessionID", "ses")]);
        assert_eq!(specs("session.message.get"), [("sessionID", "ses"), ("messageID", "msg_")]);
        assert_eq!(specs("session.form.get"), [("formID", "frm_")]);
        assert_eq!(specs("session.permission.get"), [("sessionID", "ses"), ("requestID", "per")]);
        assert_eq!(specs("pty.get"), [("ptyID", "pty")]);
        assert_eq!(specs("shell.get"), [("id", "sh_")]);
        // session.form.* carries NO sessionID pattern (formLocation group).
        assert_eq!(specs("session.list"), Vec::<(&str, &str)>::new());
        assert_eq!(specs("session.create"), Vec::<(&str, &str)>::new());
    }
}

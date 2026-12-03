//! models.dev catalog source shapes (wire structs for `api.json`, port of
//! `packages/core/src/models-dev.ts` `SourceProvider`/`SourceModel`).
//!
//! Unknown fields are ignored; known-absent fields default. Numbers arrive
//! as JS numbers — limits/costs deserialize `f64` and convert with explicit
//! truncation helpers.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

/// `api.json` root: `{ [providerID]: SourceProvider }`.
pub type SourceCatalog = BTreeMap<String, SourceProvider>;

/// A provider record in `api.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct SourceProvider {
    #[serde(default)]
    pub api: Option<String>,
    pub name: String,
    #[serde(default)]
    pub env: Vec<String>,
    pub id: String,
    #[serde(default)]
    pub npm: String,
    #[serde(default)]
    pub models: BTreeMap<String, SourceModel>,
}

/// A model record in `api.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct SourceModel {
    pub id: String,
    pub name: String,
    /// Catalog `type`: `chat`, `image`, `embedding`, `video`, ...
    #[serde(rename = "type", default = "default_model_type")]
    pub model_type: String,
    #[serde(default)]
    pub family: Option<String>,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub attachment: bool,
    #[serde(default)]
    pub reasoning: bool,
    #[serde(default)]
    pub reasoning_options: Vec<SourceReasoningOption>,
    #[serde(default)]
    pub temperature: Option<bool>,
    #[serde(default)]
    pub tool_call: bool,
    /// `boolean | string | { field }` — resolved through
    /// [`crate::provider_catalog::compat_from_interleaved`].
    #[serde(default)]
    pub interleaved: Option<Value>,
    #[serde(default)]
    pub cost: Option<SourceCost>,
    #[serde(default)]
    pub limit: SourceLimit,
    #[serde(default)]
    pub modalities: Option<SourceModalities>,
    #[serde(default)]
    pub experimental: Option<SourceExperimental>,
    #[serde(default)]
    pub status: Option<SourceStatus>,
    #[serde(default)]
    pub provider: Option<SourceModelProvider>,
}

/// Per-model provider override (`model.provider`).
#[derive(Debug, Clone, Deserialize)]
pub struct SourceModelProvider {
    #[serde(default)]
    pub npm: Option<String>,
    #[serde(default)]
    pub api: Option<String>,
    #[serde(default)]
    pub shape: Option<String>,
}

/// `reasoning_options` entries: `effort`, `toggle`, or `budget_tokens`
/// (v2 `Variant.Support`, source side — effort values may be null).
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SourceReasoningOption {
    Effort {
        #[serde(default)]
        values: Option<Vec<Option<String>>>,
    },
    Toggle,
    BudgetTokens {
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
}

/// Cost record (USD per million tokens).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SourceCost {
    #[serde(default)]
    pub input: Option<f64>,
    #[serde(default)]
    pub output: Option<f64>,
    #[serde(default)]
    pub cache_read: Option<f64>,
    #[serde(default)]
    pub cache_write: Option<f64>,
    #[serde(default)]
    pub tiers: Vec<SourceCostTier>,
}

/// Context-tier cost override.
#[derive(Debug, Clone, Deserialize)]
pub struct SourceCostTier {
    pub tier: SourceCostTierTag,
    #[serde(default)]
    pub input: Option<f64>,
    #[serde(default)]
    pub output: Option<f64>,
    #[serde(default)]
    pub cache_read: Option<f64>,
    #[serde(default)]
    pub cache_write: Option<f64>,
}

/// `tier: { type: "context", size }`.
#[derive(Debug, Clone, Deserialize)]
pub struct SourceCostTierTag {
    #[serde(rename = "type")]
    pub tier_type: String,
    pub size: f64,
}

/// Context-window limits.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SourceLimit {
    #[serde(default)]
    pub context: Option<f64>,
    #[serde(default)]
    pub input: Option<f64>,
    #[serde(default)]
    pub output: Option<f64>,
}

/// Input/output modalities.
#[derive(Debug, Clone, Deserialize)]
pub struct SourceModalities {
    #[serde(default)]
    pub input: Vec<String>,
    #[serde(default)]
    pub output: Vec<String>,
}

/// Experimental mode blocks.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SourceExperimental {
    #[serde(default)]
    pub modes: BTreeMap<String, SourceModeOptions>,
}

/// `experimental.modes[mode]`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SourceModeOptions {
    #[serde(default)]
    pub cost: Option<SourceCost>,
    #[serde(default)]
    pub provider: Option<SourceModeProvider>,
}

/// `experimental.modes[mode].provider` — per-mode request overlay.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SourceModeProvider {
    #[serde(default)]
    pub body: Option<Value>,
    #[serde(default)]
    pub headers: Option<BTreeMap<String, String>>,
}

/// Catalog model status (`alpha | beta | deprecated`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceStatus {
    Alpha,
    Beta,
    Deprecated,
}

fn default_model_type() -> String {
    "chat".to_owned()
}

/// Parse an `api.json` body into source providers.
///
/// Two layouts are accepted:
/// * the legacy flat layout (`tool_call`, `reasoning`, `attachment`);
/// * the v2 layout (`type`, nested `capabilities`, mime modalities), which is
///   what the 2.4.3 snapshot ships. The v2 layout is normalised into the same
///   in-memory shape so every downstream consumer keeps working unchanged.
pub fn parse_catalog(text: &str) -> Result<SourceCatalog, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|error| format!("invalid catalog JSON: {error}"))?;
    if is_v2_catalog(&value) {
        v2_to_source(&value)
    } else {
        serde_json::from_value::<SourceCatalog>(value)
            .map_err(|error| format!("invalid catalog JSON: {error}"))
    }
}

fn is_v2_catalog(value: &Value) -> bool {
    value
        .as_object()
        .map(|providers| {
            providers
                .values()
                .filter_map(|provider| provider.get("models"))
                .filter_map(Value::as_object)
                .flat_map(|models| models.values())
                .any(|model| model.get("capabilities").is_some_and(Value::is_object))
        })
        .unwrap_or(false)
}

fn as_f64(value: Option<&Value>) -> Option<f64> {
    value.and_then(Value::as_f64)
}

fn as_str(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).map(str::to_owned)
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Map a mime type (or bare modality) onto the catalog's broad kind.
fn modality_kind(mime: &str) -> String {
    let lower = mime.to_ascii_lowercase();
    if lower == "pdf" || lower == "application/pdf" {
        return "pdf".to_owned();
    }
    match lower.split('/').next().unwrap_or(&lower) {
        "text" => "text".to_owned(),
        "image" => "image".to_owned(),
        "audio" => "audio".to_owned(),
        "video" => "video".to_owned(),
        other => other.to_owned(),
    }
}

fn dedupe_kinds(values: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for value in values {
        let kind = modality_kind(value);
        if !out.contains(&kind) {
            out.push(kind);
        }
    }
    out
}

fn v2_cost(cost: &Value) -> Option<SourceCost> {
    let text = cost.get("text")?;
    let input = text.get("input");
    let output = text.get("output");
    let mut source = SourceCost {
        input: as_f64(input.and_then(|value| value.get("price"))),
        output: as_f64(output.and_then(|value| value.get("price"))),
        cache_read: as_f64(
            input.and_then(|value| value.get("cache")).and_then(|value| value.get("read")),
        ),
        cache_write: as_f64(
            text.get("cache_write")
                .and_then(|value| value.get("price"))
                .and_then(|value| value.get("price")),
        )
        .or_else(|| as_f64(text.get("cache_write"))),
        tiers: Vec::new(),
    };
    // Context overrides live under input/output as `when.context.gt`.
    if let Some(overrides) =
        input.and_then(|value| value.get("overrides")).and_then(Value::as_array)
    {
        for entry in overrides {
            let Some(size) = entry
                .get("when")
                .and_then(|value| value.get("context"))
                .and_then(|value| value.get("gt"))
                .and_then(Value::as_f64)
            else {
                continue;
            };
            let output_price = output
                .and_then(|value| value.get("overrides"))
                .and_then(Value::as_array)
                .and_then(|entries| {
                    entries.iter().find(|candidate| {
                        candidate
                            .get("when")
                            .and_then(|value| value.get("context"))
                            .and_then(|value| value.get("gt"))
                            .and_then(Value::as_f64)
                            == Some(size)
                    })
                })
                .and_then(|candidate| as_f64(candidate.get("price")));
            source.tiers.push(SourceCostTier {
                tier: SourceCostTierTag { tier_type: "context".to_owned(), size },
                input: as_f64(entry.get("price")),
                output: output_price,
                cache_read: as_f64(entry.get("cache").and_then(|value| value.get("read"))),
                cache_write: None,
            });
        }
    }
    Some(source)
}

fn v2_reasoning_options(reasoning: &Value) -> Vec<SourceReasoningOption> {
    match reasoning.get("effort").and_then(Value::as_array) {
        Some(values) if !values.is_empty() => vec![SourceReasoningOption::Effort {
            values: Some(values.iter().map(|value| value.as_str().map(str::to_owned)).collect()),
        }],
        _ if reasoning.get("supported").and_then(Value::as_bool).unwrap_or(false) => {
            vec![SourceReasoningOption::Toggle]
        }
        _ => Vec::new(),
    }
}

fn v2_model(id: &str, model: &Value) -> SourceModel {
    let capabilities = model.get("capabilities").cloned().unwrap_or(Value::Null);
    let modalities = model.get("modalities");
    let input_modalities = string_list(modalities.and_then(|value| value.get("input")));
    let output_modalities = string_list(modalities.and_then(|value| value.get("output")));
    let kinds = dedupe_kinds(&input_modalities);
    let attachment = kinds.iter().any(|kind| !matches!(kind.as_str(), "text"));

    let api = model.get("api").and_then(Value::as_object);
    let chosen = model
        .get("recommended_api")
        .and_then(Value::as_str)
        .and_then(|key| api.and_then(|routes| routes.get(key)))
        .or_else(|| api.and_then(|routes| routes.values().next()));
    let provider = chosen.map(|route| SourceModelProvider {
        npm: as_str(route.get("sdk").and_then(|sdk| sdk.get("aisdk"))),
        api: as_str(route.get("base_url")),
        shape: None,
    });

    let experimental = model.get("experimental").and_then(Value::as_object).map(|block| {
        let mut modes = BTreeMap::new();
        if let Some(entries) = block.get("modes").and_then(Value::as_object) {
            for (name, mode) in entries {
                modes.insert(
                    name.clone(),
                    SourceModeOptions {
                        cost: mode.get("cost").and_then(v2_cost),
                        provider: Some(SourceModeProvider {
                            body: mode.get("body").cloned(),
                            headers: mode.get("headers").and_then(Value::as_object).map(
                                |headers| {
                                    headers
                                        .iter()
                                        .filter_map(|(key, value)| {
                                            value
                                                .as_str()
                                                .map(|text| (key.clone(), text.to_owned()))
                                        })
                                        .collect()
                                },
                            ),
                        }),
                    },
                );
            }
        }
        SourceExperimental { modes }
    });

    SourceModel {
        id: id.to_owned(),
        name: as_str(model.get("name")).unwrap_or_else(|| id.to_owned()),
        model_type: as_str(model.get("type")).unwrap_or_else(default_model_type),
        family: as_str(model.get("family")),
        release_date: as_str(model.get("release_date")),
        attachment,
        reasoning: capabilities
            .get("reasoning")
            .and_then(|value| value.get("supported"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        reasoning_options: capabilities
            .get("reasoning")
            .map(v2_reasoning_options)
            .unwrap_or_default(),
        temperature: capabilities.get("temperature").and_then(Value::as_bool),
        tool_call: capabilities
            .get("tools")
            .and_then(|value| value.get("supported"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        interleaved: None,
        cost: model.get("cost").and_then(v2_cost),
        limit: SourceLimit {
            context: as_f64(model.get("limit").and_then(|value| value.get("context"))),
            input: as_f64(model.get("limit").and_then(|value| value.get("input"))),
            output: as_f64(model.get("limit").and_then(|value| value.get("output"))),
        },
        modalities: modalities
            .map(|_| SourceModalities { input: kinds, output: dedupe_kinds(&output_modalities) }),
        experimental,
        status: as_str(model.get("status")).and_then(|status| match status.as_str() {
            "alpha" => Some(SourceStatus::Alpha),
            "beta" => Some(SourceStatus::Beta),
            "deprecated" => Some(SourceStatus::Deprecated),
            _ => None,
        }),
        provider,
    }
}

fn v2_to_source(value: &Value) -> Result<SourceCatalog, String> {
    let providers =
        value.as_object().ok_or_else(|| "invalid catalog JSON: expected an object".to_owned())?;
    let mut catalog = SourceCatalog::new();
    for (key, provider) in providers {
        let Some(record) = provider.as_object() else {
            continue;
        };
        let mut models = BTreeMap::new();
        if let Some(entries) = record.get("models").and_then(Value::as_object) {
            for (model_id, model) in entries {
                models.insert(model_id.clone(), v2_model(model_id, model));
            }
        }
        catalog.insert(
            key.clone(),
            SourceProvider {
                api: as_str(record.get("api")),
                name: as_str(record.get("name")).unwrap_or_else(|| key.clone()),
                env: string_list(record.get("env")),
                id: as_str(record.get("id")).unwrap_or_else(|| key.clone()),
                npm: as_str(record.get("npm")).unwrap_or_default(),
                models,
            },
        );
    }
    Ok(catalog)
}

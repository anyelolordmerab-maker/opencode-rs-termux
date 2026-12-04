// Generated file — DO NOT EDIT by hand.
// Regenerate with: cargo run -p openapi-gen
// Source: tools/openapi-gen/openapi.json (sha256 bc555d388c3f484b42544a012652fdd915fba1b00309881570ae176f09b1e6da)
//! Wire types for the opencode HttpApi (1626 generated types).
//! Field names use exact wire spellings via `#[serde(rename)]` — camelCase,
//! including `ID` suffixes (`sessionID`, `parentID`, ...).
//! Unions: discriminated where the schema provides a singleton-enum tag,
//! `#[serde(untagged)]` otherwise (variant order follows the spec).
#![allow(clippy::large_enum_variant, clippy::struct_excessive_bools)]
#![allow(clippy::doc_markdown, clippy::must_use_candidate)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueryLocation {
    /// Wire field: `directory`.
    pub directory: Option<String>,
}

/// Wire schema: `AbsolutePath`.
pub type AbsolutePath = String;

/// Wire schema: `Agent.Color`.
pub type AgentColor = String;

/// Wire schema: `Agent.ID`.
pub type AgentId = String;

/// Wire schema: `Provider.ID`.
pub type ProviderId = String;

/// Wire schema: `Model.Ref`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelRef {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: ProviderId,
    /// Wire field: `variant`.
    #[serde(default, rename = "variant", skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ProviderSettingsTimeout`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ProviderSettingsTimeout {
    Number(f64),
    Boolean(bool),
}

/// Untagged union; serde matches variants in declared order (wire schema `ProviderSettingsHeaderTimeout`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ProviderSettingsHeaderTimeout {
    Number(f64),
    Boolean(bool),
}

/// Untagged union; serde matches variants in declared order (wire schema `ProviderSettingsChunkTimeout`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ProviderSettingsChunkTimeout {
    Number(f64),
    Boolean(bool),
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ProviderCompactionVariant1Type {
    #[default]
    #[serde(rename = "summary")]
    Summary,
}

impl ProviderCompactionVariant1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Summary => "summary",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderCompactionVariant1 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ProviderCompactionVariant1Type,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ProviderCompactionVariant2Type {
    #[default]
    #[serde(rename = "native")]
    Native,
}

impl ProviderCompactionVariant2Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Native => "native",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderCompactionVariant2 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ProviderCompactionVariant2Type,
}

/// Wire schema: `Provider.Compaction`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Provider.Compaction`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ProviderCompaction {
    Summary(ProviderCompactionVariant1),
    Native(ProviderCompactionVariant2),
}

/// Wire schema: `Provider.CacheTTL`.
pub type ProviderCacheTtl = String;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderCacheWarmingVariant2 {
    /// Wire field: `interval`.
    #[serde(default, rename = "interval", skip_serializing_if = "Option::is_none")]
    pub interval: Option<String>,
    /// Wire field: `duration`.
    #[serde(default, rename = "duration", skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
}

/// Wire schema: `Provider.CacheWarming`.
/// Untagged union; serde matches variants in declared order (wire schema `Provider.CacheWarming`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ProviderCacheWarming {
    Boolean(bool),
    ProviderCacheWarmingVariant2(ProviderCacheWarmingVariant2),
}

/// Wire schema: `Provider.Cache`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderCache {
    /// Wire field: `ttl`.
    #[serde(default, rename = "ttl", skip_serializing_if = "Option::is_none")]
    pub ttl: Option<ProviderCacheTtl>,
    /// Wire field: `warming`.
    #[serde(default, rename = "warming", skip_serializing_if = "Option::is_none")]
    pub warming: Option<ProviderCacheWarming>,
}

/// Wire schema: `Provider.Transport`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ProviderTransport {
    #[serde(rename = "http")]
    Http,
    #[serde(rename = "websocket")]
    Websocket,
}

impl ProviderTransport {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Websocket => "websocket",
        }
    }
}

/// Wire schema: `Provider.Encoding`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ProviderEncoding {
    #[serde(rename = "zstd")]
    Zstd,
    #[serde(rename = "gzip")]
    Gzip,
    #[serde(rename = "none")]
    None,
}

impl ProviderEncoding {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Zstd => "zstd",
            Self::Gzip => "gzip",
            Self::None => "none",
        }
    }
}

/// Wire schema: `Provider.Tls`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderTls {
    /// PEM client certificate, usually `{file:/path/to/client.pem}`
    #[serde(rename = "cert")]
    pub cert: String,
    /// PEM private key, usually `{file:/path/to/client.key}`
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `passphrase`.
    #[serde(default, rename = "passphrase", skip_serializing_if = "Option::is_none")]
    pub passphrase: Option<String>,
}

/// Wire schema: `Provider.Settings`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderSettings {
    /// Wire field: `timeout`.
    #[serde(default, rename = "timeout", skip_serializing_if = "Option::is_none")]
    pub timeout: Option<ProviderSettingsTimeout>,
    /// Wire field: `headerTimeout`.
    #[serde(default, rename = "headerTimeout", skip_serializing_if = "Option::is_none")]
    pub header_timeout: Option<ProviderSettingsHeaderTimeout>,
    /// Wire field: `chunkTimeout`.
    #[serde(default, rename = "chunkTimeout", skip_serializing_if = "Option::is_none")]
    pub chunk_timeout: Option<ProviderSettingsChunkTimeout>,
    /// Wire field: `compaction`.
    #[serde(default, rename = "compaction", skip_serializing_if = "Option::is_none")]
    pub compaction: Option<ProviderCompaction>,
    /// Wire field: `cache`.
    #[serde(default, rename = "cache", skip_serializing_if = "Option::is_none")]
    pub cache: Option<ProviderCache>,
    /// Wire field: `transport`.
    #[serde(default, rename = "transport", skip_serializing_if = "Option::is_none")]
    pub transport: Option<ProviderTransport>,
    /// Wire field: `encoding`.
    #[serde(default, rename = "encoding", skip_serializing_if = "Option::is_none")]
    pub encoding: Option<ProviderEncoding>,
    /// Wire field: `tls`.
    #[serde(default, rename = "tls", skip_serializing_if = "Option::is_none")]
    pub tls: Option<ProviderTls>,
}

/// Wire schema: `Provider.Request`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderRequest {
    /// Wire field: `settings`.
    #[serde(rename = "settings")]
    pub settings: ProviderSettings,
    /// Wire field: `headers`.
    #[serde(rename = "headers")]
    pub headers: std::collections::BTreeMap<String, String>,
    /// Wire field: `body`.
    #[serde(rename = "body")]
    pub body: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AgentInfoInstructionsVariant2 {
    /// Wire field: `selected`.
    #[serde(rename = "selected")]
    pub selected: String,
    /// Wire field: `unselected`.
    #[serde(rename = "unselected")]
    pub unselected: String,
}

/// Untagged union; serde matches variants in declared order (wire schema `AgentInfoInstructions`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum AgentInfoInstructions {
    String(String),
    AgentInfoInstructionsVariant2(AgentInfoInstructionsVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum AgentInfoMode {
    #[serde(rename = "subagent")]
    Subagent,
    #[serde(rename = "primary")]
    Primary,
    #[serde(rename = "all")]
    All,
}

impl AgentInfoMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Subagent => "subagent",
            Self::Primary => "primary",
            Self::All => "all",
        }
    }
}

/// Wire schema: `Permission.Effect`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PermissionEffect {
    #[serde(rename = "allow")]
    Allow,
    #[serde(rename = "deny")]
    Deny,
    #[serde(rename = "ask")]
    Ask,
}

impl PermissionEffect {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
            Self::Ask => "ask",
        }
    }
}

/// Wire schema: `Permission.Rule`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionRule {
    /// Wire field: `action`.
    #[serde(rename = "action")]
    pub action: String,
    /// Wire field: `resource`.
    #[serde(rename = "resource")]
    pub resource: String,
    /// Wire field: `effect`.
    #[serde(rename = "effect")]
    pub effect: PermissionEffect,
}

/// Wire schema: `Permission.Ruleset`.
pub type PermissionRuleset = Vec<PermissionRule>;

/// Wire schema: `Agent.Info`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AgentInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: AgentId,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRef>,
    /// Wire field: `request`.
    #[serde(rename = "request")]
    pub request: ProviderRequest,
    /// Wire field: `system`.
    #[serde(default, rename = "system", skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    /// Wire field: `instructions`.
    #[serde(default, rename = "instructions", skip_serializing_if = "Option::is_none")]
    pub instructions: Option<AgentInfoInstructions>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `mode`.
    #[serde(rename = "mode")]
    pub mode: AgentInfoMode,
    /// Wire field: `hidden`.
    #[serde(rename = "hidden")]
    pub hidden: bool,
    /// Wire field: `color`.
    #[serde(default, rename = "color", skip_serializing_if = "Option::is_none")]
    pub color: Option<AgentColor>,
    /// Wire field: `steps`.
    #[serde(default, rename = "steps", skip_serializing_if = "Option::is_none")]
    pub steps: Option<i64>,
    /// Wire field: `permissions`.
    #[serde(rename = "permissions")]
    pub permissions: PermissionRuleset,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AgentNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "AgentNotFoundError")]
    AgentNotFoundError,
}

impl AgentNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AgentNotFoundError => "AgentNotFoundError",
        }
    }
}

/// Wire schema: `AgentNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AgentNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: AgentNotFoundErrorEncodedTag,
    /// Wire field: `agentID`.
    #[serde(rename = "agentID")]
    pub agent_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `Artifact.Capability`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ArtifactCapability {
    #[serde(rename = "static")]
    Static,
    #[serde(rename = "server-code")]
    ServerCode,
    #[serde(rename = "sqlite")]
    Sqlite,
    #[serde(rename = "durable-objects")]
    DurableObjects,
}

impl ArtifactCapability {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Static => "static",
            Self::ServerCode => "server-code",
            Self::Sqlite => "sqlite",
            Self::DurableObjects => "durable-objects",
        }
    }
}

/// Wire schema: `Artifact.ID`.
pub type ArtifactId = String;

/// Wire schema: `Artifact.ProviderIDEncoded`.
pub type ArtifactProviderIdEncoded = String;

/// Wire schema: `Session.ID`.
pub type SessionId = String;

/// Wire schema: `Artifact.Time`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ArtifactTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `updated`.
    #[serde(rename = "updated")]
    pub updated: f64,
}

/// Wire schema: `Artifact.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ArtifactInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: ArtifactId,
    /// Wire field: `provider`.
    #[serde(rename = "provider")]
    pub provider: ArtifactProviderIdEncoded,
    /// Wire field: `sessionID`.
    #[serde(default, rename = "sessionID", skip_serializing_if = "Option::is_none")]
    pub session_id: Option<SessionId>,
    /// Wire field: `title`.
    #[serde(rename = "title")]
    pub title: String,
    /// Wire field: `entry`.
    #[serde(rename = "entry")]
    pub entry: String,
    /// Wire field: `url`.
    #[serde(rename = "url")]
    pub url: String,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: ArtifactTime,
}

/// Wire schema: `Artifact.Content`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ArtifactContent {
    /// Wire field: `info`.
    #[serde(rename = "info")]
    pub info: ArtifactInfo,
    /// Wire field: `files`.
    #[serde(rename = "files")]
    pub files: std::collections::BTreeMap<String, String>,
}

/// Wire schema: `Artifact.CreateInput`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ArtifactCreateInput {
    /// Wire field: `title`.
    #[serde(rename = "title")]
    pub title: String,
    /// Wire field: `files`.
    #[serde(rename = "files")]
    pub files: std::collections::BTreeMap<String, String>,
    /// Wire field: `entry`.
    #[serde(default, rename = "entry", skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    /// Wire field: `provider`.
    #[serde(default, rename = "provider", skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Wire field: `sessionID`.
    #[serde(default, rename = "sessionID", skip_serializing_if = "Option::is_none")]
    pub session_id: Option<SessionId>,
}

/// Wire schema: `Artifact.Provider`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ArtifactProvider {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: ArtifactProviderIdEncoded,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `capabilities`.
    #[serde(rename = "capabilities")]
    pub capabilities: Vec<ArtifactCapability>,
    /// Wire field: `default`.
    #[serde(rename = "default")]
    pub default: bool,
}

/// Wire schema: `Artifact.UpdateInput`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ArtifactUpdateInput {
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `files`.
    #[serde(rename = "files")]
    pub files: std::collections::BTreeMap<String, String>,
    /// Wire field: `entry`.
    #[serde(default, rename = "entry", skip_serializing_if = "Option::is_none")]
    pub entry: Option<String>,
    /// Wire field: `sessionID`.
    #[serde(default, rename = "sessionID", skip_serializing_if = "Option::is_none")]
    pub session_id: Option<SessionId>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ArtifactNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "ArtifactNotFoundError")]
    ArtifactNotFoundError,
}

impl ArtifactNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ArtifactNotFoundError => "ArtifactNotFoundError",
        }
    }
}

/// Wire schema: `ArtifactNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ArtifactNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: ArtifactNotFoundErrorEncodedTag,
    /// Wire field: `artifactID`.
    #[serde(rename = "artifactID")]
    pub artifact_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AutomationActionPromptType {
    #[default]
    #[serde(rename = "prompt")]
    Prompt,
}

impl AutomationActionPromptType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Prompt => "prompt",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationTargetVariant1 {
    /// Wire field: `session`.
    #[serde(rename = "session")]
    pub session: SessionId,
    /// Wire field: `subagent`.
    #[serde(default, rename = "subagent", skip_serializing_if = "Option::is_none")]
    pub subagent: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationTargetVariant2 {
    /// Wire field: `subagent`.
    #[serde(rename = "subagent")]
    pub subagent: AgentId,
    /// Wire field: `session`.
    #[serde(default, rename = "session", skip_serializing_if = "Option::is_none")]
    pub session: Option<serde_json::Value>,
}

/// Wire schema: `Automation.Target`.
/// Untagged union; serde matches variants in declared order (wire schema `Automation.Target`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum AutomationTarget {
    AutomationTargetVariant1(AutomationTargetVariant1),
    AutomationTargetVariant2(AutomationTargetVariant2),
}

/// Wire schema: `Automation.Action.Prompt`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationActionPrompt {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: AutomationActionPromptType,
    /// Wire field: `prompt`.
    #[serde(rename = "prompt")]
    pub prompt: String,
    /// Wire field: `to`.
    #[serde(rename = "to")]
    pub to: AutomationTarget,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AutomationActionCodeType {
    #[default]
    #[serde(rename = "code")]
    Code,
}

impl AutomationActionCodeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Code => "code",
        }
    }
}

/// Wire schema: `Automation.Action.Code`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationActionCode {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: AutomationActionCodeType,
    /// Wire field: `code`.
    #[serde(rename = "code")]
    pub code: String,
    /// Wire field: `args`.
    #[serde(default, rename = "args", skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AutomationActionShellType {
    #[default]
    #[serde(rename = "shell")]
    Shell,
}

impl AutomationActionShellType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Shell => "shell",
        }
    }
}

/// Wire schema: `Automation.Action.Shell`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationActionShell {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: AutomationActionShellType,
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: String,
}

/// Wire schema: `Automation.Action`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Automation.Action`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum AutomationAction {
    Prompt(AutomationActionPrompt),
    Code(AutomationActionCode),
    Shell(AutomationActionShell),
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AutomationPromptActionInputType {
    #[default]
    #[serde(rename = "prompt")]
    Prompt,
}

impl AutomationPromptActionInputType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Prompt => "prompt",
        }
    }
}

/// Wire schema: `Automation.PromptActionInput`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationPromptActionInput {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: AutomationPromptActionInputType,
    /// The message the target Session receives, with enough context to act on it without this conversation.
    #[serde(rename = "prompt")]
    pub prompt: String,
    /// Wire field: `to`.
    #[serde(default, rename = "to", skip_serializing_if = "Option::is_none")]
    pub to: Option<AutomationTarget>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AutomationCodeActionInputType {
    #[default]
    #[serde(rename = "code")]
    Code,
}

impl AutomationCodeActionInputType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Code => "code",
        }
    }
}

/// Wire schema: `Automation.CodeActionInput`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationCodeActionInput {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: AutomationCodeActionInputType,
    /// Code Mode JavaScript run on each trigger with no model (32 KB output cap). Call tools statically as tools.<ns>.<tool>(...) or tools["ns-name"].tool(...); each is authorized once at...
    #[serde(rename = "code")]
    pub code: String,
    /// Wire field: `args`.
    #[serde(default, rename = "args", skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AutomationShellActionInputType {
    #[default]
    #[serde(rename = "shell")]
    Shell,
}

impl AutomationShellActionInputType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Shell => "shell",
        }
    }
}

/// Wire schema: `Automation.ShellActionInput`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationShellActionInput {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: AutomationShellActionInputType,
    /// The fixed shell command to run on each trigger without a model.
    #[serde(rename = "command")]
    pub command: String,
}

/// What it does: { type: "prompt", prompt, to? } sends a prompt; { type: "code", code, args? } runs Code Mode; { type: "shell", command } runs a fixed shell command.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Automation.ActionInput`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum AutomationActionInput {
    PromptActionInput(AutomationPromptActionInput),
    CodeActionInput(AutomationCodeActionInput),
    ShellActionInput(AutomationShellActionInput),
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AutomationTriggerAtType {
    #[default]
    #[serde(rename = "at")]
    At,
}

impl AutomationTriggerAtType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::At => "at",
        }
    }
}

/// Wire schema: `Automation.Trigger.At`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationTriggerAt {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: AutomationTriggerAtType,
    /// An instant with an offset, a wall-clock time in tz such as "2026-10-27T09:00", or "in 10 minutes".
    #[serde(rename = "at")]
    pub at: String,
    /// Wire field: `tz`.
    #[serde(default, rename = "tz", skip_serializing_if = "Option::is_none")]
    pub tz: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AutomationTriggerEveryType {
    #[default]
    #[serde(rename = "every")]
    Every,
}

impl AutomationTriggerEveryType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Every => "every",
        }
    }
}

/// A duration such as "90 seconds", "5 minutes" or "2 hours".
pub type AutomationDuration = String;

/// Wire schema: `Automation.Trigger.Every`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationTriggerEvery {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: AutomationTriggerEveryType,
    /// Wire field: `every`.
    #[serde(rename = "every")]
    pub every: AutomationDuration,
    /// Wire field: `tz`.
    #[serde(default, rename = "tz", skip_serializing_if = "Option::is_none")]
    pub tz: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AutomationTriggerCronType {
    #[default]
    #[serde(rename = "cron")]
    Cron,
}

impl AutomationTriggerCronType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Cron => "cron",
        }
    }
}

/// Wire schema: `Automation.Trigger.Cron`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationTriggerCron {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: AutomationTriggerCronType,
    /// Wire field: `cron`.
    #[serde(rename = "cron")]
    pub cron: String,
    /// Wire field: `tz`.
    #[serde(default, rename = "tz", skip_serializing_if = "Option::is_none")]
    pub tz: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AutomationTriggerEventType {
    #[default]
    #[serde(rename = "event")]
    Event,
}

impl AutomationTriggerEventType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Event => "event",
        }
    }
}

/// Wire schema: `Automation.Trigger.Event`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationTriggerEvent {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: AutomationTriggerEventType,
    /// Wire field: `server`.
    #[serde(rename = "server")]
    pub server: String,
    /// Wire field: `event`.
    #[serde(rename = "event")]
    pub event: String,
    /// Wire field: `args`.
    #[serde(default, rename = "args", skip_serializing_if = "Option::is_none")]
    pub args: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

/// When it runs: { type: "at", at: "in 20 minutes" | "2026-10-27T09:00" }, { type: "every", every: "1 hour" } or { type: "cron", cron: "0 9 * * 1-5" }, each with an optional tz. Or { ...
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Automation.Trigger`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum AutomationTrigger {
    At(AutomationTriggerAt),
    Every(AutomationTriggerEvery),
    Cron(AutomationTriggerCron),
    Event(AutomationTriggerEvent),
}

/// Wire schema: `Automation.CreatePayload`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationCreatePayload {
    /// Wire field: `sessionID`.
    #[serde(default, rename = "sessionID", skip_serializing_if = "Option::is_none")]
    pub session_id: Option<SessionId>,
    /// Where it runs when there is no Session. Defaults to the server user's home folder.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
    /// A short label shown in lists.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `trigger`.
    #[serde(rename = "trigger")]
    pub trigger: AutomationTrigger,
    /// Wire field: `action`.
    #[serde(rename = "action")]
    pub action: AutomationActionInput,
    /// Wire field: `expires`.
    #[serde(default, rename = "expires", skip_serializing_if = "Option::is_none")]
    pub expires: Option<String>,
}

/// Wire schema: `Automation.ID`.
pub type AutomationId = String;

/// Wire schema: `Project.ID`.
pub type ProjectId = String;

/// Wire schema: `Automation.Trigger_1`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Automation.Trigger_1`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum AutomationTrigger1 {
    At(AutomationTriggerAt),
    Every(AutomationTriggerEvery),
    Cron(AutomationTriggerCron),
    Event(AutomationTriggerEvent),
}

/// Wire schema: `Automation.Status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum AutomationStatus {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "paused")]
    Paused,
    #[serde(rename = "done")]
    Done,
}

impl AutomationStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Done => "done",
        }
    }
}

/// Wire schema: `Automation.Outcome`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum AutomationOutcome {
    #[serde(rename = "fired")]
    Fired,
    #[serde(rename = "late")]
    Late,
    #[serde(rename = "skipped")]
    Skipped,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "expired")]
    Expired,
}

impl AutomationOutcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Fired => "fired",
            Self::Late => "late",
            Self::Skipped => "skipped",
            Self::Disabled => "disabled",
            Self::Failed => "failed",
            Self::Expired => "expired",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationInfoTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `updated`.
    #[serde(rename = "updated")]
    pub updated: f64,
}

/// Wire schema: `Automation.Info`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: AutomationId,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: ProjectId,
    /// Wire field: `sessionID`.
    #[serde(default, rename = "sessionID", skip_serializing_if = "Option::is_none")]
    pub session_id: Option<SessionId>,
    /// Wire field: `directory`.
    #[serde(rename = "directory")]
    pub directory: String,
    /// Wire field: `trigger`.
    #[serde(rename = "trigger")]
    pub trigger: AutomationTrigger1,
    /// Wire field: `tz`.
    #[serde(rename = "tz")]
    pub tz: String,
    /// Wire field: `action`.
    #[serde(rename = "action")]
    pub action: AutomationAction,
    /// Wire field: `expires`.
    #[serde(default, rename = "expires", skip_serializing_if = "Option::is_none")]
    pub expires: Option<f64>,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: AutomationStatus,
    /// Wire field: `nextDueAt`.
    #[serde(default, rename = "nextDueAt", skip_serializing_if = "Option::is_none")]
    pub next_due_at: Option<f64>,
    /// Wire field: `runCount`.
    #[serde(rename = "runCount")]
    pub run_count: i64,
    /// Wire field: `lastRunAt`.
    #[serde(default, rename = "lastRunAt", skip_serializing_if = "Option::is_none")]
    pub last_run_at: Option<f64>,
    /// Wire field: `lastOutcome`.
    #[serde(default, rename = "lastOutcome", skip_serializing_if = "Option::is_none")]
    pub last_outcome: Option<AutomationOutcome>,
    /// Wire field: `lastOutput`.
    #[serde(default, rename = "lastOutput", skip_serializing_if = "Option::is_none")]
    pub last_output: Option<String>,
    /// Wire field: `state`.
    #[serde(default, rename = "state", skip_serializing_if = "Option::is_none")]
    pub state: Option<serde_json::Value>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: AutomationInfoTime,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AutomationNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "AutomationNotFoundError")]
    AutomationNotFoundError,
}

impl AutomationNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AutomationNotFoundError => "AutomationNotFoundError",
        }
    }
}

/// Wire schema: `AutomationNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: AutomationNotFoundErrorEncodedTag,
    /// Wire field: `automationID`.
    #[serde(rename = "automationID")]
    pub automation_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// A stored blob, such as a generated video, which outlives the job that made it
pub type BlobId = String;

/// Wire schema: `Blob.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BlobInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: BlobId,
    /// Wire field: `mime`.
    #[serde(rename = "mime")]
    pub mime: String,
    /// Wire field: `bytes`.
    #[serde(rename = "bytes")]
    pub bytes: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum BlobNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "BlobNotFoundError")]
    BlobNotFoundError,
}

impl BlobNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::BlobNotFoundError => "BlobNotFoundError",
        }
    }
}

/// Wire schema: `BlobNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BlobNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: BlobNotFoundErrorEncodedTag,
    /// Wire field: `blobID`.
    #[serde(rename = "blobID")]
    pub blob_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `Command.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CommandInfo {
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum CommandExecutionErrorEncodedTag {
    #[default]
    #[serde(rename = "CommandExecutionError")]
    CommandExecutionError,
}

impl CommandExecutionErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CommandExecutionError => "CommandExecutionError",
        }
    }
}

/// Wire schema: `CommandExecutionErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CommandExecutionErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: CommandExecutionErrorEncodedTag,
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum CommandNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "CommandNotFoundError")]
    CommandNotFoundError,
}

impl CommandNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CommandNotFoundError => "CommandNotFoundError",
        }
    }
}

/// Wire schema: `CommandNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CommandNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: CommandNotFoundErrorEncodedTag,
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigAgentEncodedModelVariant2 {
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: String,
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: String,
    /// Wire field: `variant`.
    #[serde(default, rename = "variant", skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigAgentEncodedModel`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigAgentEncodedModel {
    String(String),
    ConfigAgentEncodedModelVariant2(ConfigAgentEncodedModelVariant2),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigAgentEncodedRequest {
    /// Wire field: `headers`.
    #[serde(default, rename = "headers", skip_serializing_if = "Option::is_none")]
    pub headers: Option<std::collections::BTreeMap<String, String>>,
    /// Wire field: `body`.
    #[serde(default, rename = "body", skip_serializing_if = "Option::is_none")]
    pub body: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ConfigAgentEncodedMode {
    #[serde(rename = "subagent")]
    Subagent,
    #[serde(rename = "primary")]
    Primary,
    #[serde(rename = "all")]
    All,
}

impl ConfigAgentEncodedMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Subagent => "subagent",
            Self::Primary => "primary",
            Self::All => "all",
        }
    }
}

/// Wire schema: `Config.AgentEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigAgentEncoded {
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ConfigAgentEncodedModel>,
    /// Wire field: `request`.
    #[serde(default, rename = "request", skip_serializing_if = "Option::is_none")]
    pub request: Option<ConfigAgentEncodedRequest>,
    /// Wire field: `system`.
    #[serde(default, rename = "system", skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `mode`.
    #[serde(default, rename = "mode", skip_serializing_if = "Option::is_none")]
    pub mode: Option<ConfigAgentEncodedMode>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Wire field: `color`.
    #[serde(default, rename = "color", skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Wire field: `steps`.
    #[serde(default, rename = "steps", skip_serializing_if = "Option::is_none")]
    pub steps: Option<i64>,
    /// Wire field: `disabled`.
    #[serde(default, rename = "disabled", skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    /// Wire field: `permissions`.
    #[serde(default, rename = "permissions", skip_serializing_if = "Option::is_none")]
    pub permissions: Option<PermissionRuleset>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigCommandEncodedModelVariant2 {
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: String,
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: String,
    /// Wire field: `variant`.
    #[serde(default, rename = "variant", skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigCommandEncodedModel`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigCommandEncodedModel {
    String(String),
    ConfigCommandEncodedModelVariant2(ConfigCommandEncodedModelVariant2),
}

/// Wire schema: `Config.CommandEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigCommandEncoded {
    /// Wire field: `template`.
    #[serde(rename = "template")]
    pub template: String,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `agent`.
    #[serde(default, rename = "agent", skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ConfigCommandEncodedModel>,
    /// Wire field: `subagent`.
    #[serde(default, rename = "subagent", skip_serializing_if = "Option::is_none")]
    pub subagent: Option<bool>,
    /// Deprecated alias for subagent.
    #[serde(default, rename = "subtask", skip_serializing_if = "Option::is_none")]
    pub subtask: Option<bool>,
}

/// Wire schema: `Config.Compaction.Percent`.
pub type ConfigCompactionPercent = String;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ConfigDirectoryEncodedType {
    #[default]
    #[serde(rename = "directory")]
    Directory,
}

impl ConfigDirectoryEncodedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Directory => "directory",
        }
    }
}

/// Wire schema: `Config.DirectoryEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigDirectoryEncoded {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ConfigDirectoryEncodedType,
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: AbsolutePath,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ConfigDocumentEncodedType {
    #[default]
    #[serde(rename = "document")]
    Document,
}

impl ConfigDocumentEncodedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Document => "document",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedModelVariant2 {
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: String,
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: String,
    /// Wire field: `variant`.
    #[serde(default, rename = "variant", skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedModel`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedModel {
    String(String),
    ConfigInfoEncodedModelVariant2(ConfigInfoEncodedModelVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ConfigInfoEncodedUpdate {
    #[serde(rename = "disable")]
    Disable,
    #[serde(rename = "notify")]
    Notify,
    #[serde(rename = "auto")]
    Auto,
}

impl ConfigInfoEncodedUpdate {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Disable => "disable",
            Self::Notify => "notify",
            Self::Auto => "auto",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ConfigInfoEncodedShare {
    #[serde(rename = "manual")]
    Manual,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

impl ConfigInfoEncodedShare {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Auto => "auto",
            Self::Disabled => "disabled",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedEnterprise {
    /// Wire field: `url`.
    #[serde(default, rename = "url", skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ConfigInfoEncodedPoliciesItemAction {
    #[serde(rename = "provider.use")]
    ProviderUse,
    #[serde(rename = "tool.use")]
    ToolUse,
    #[serde(rename = "integration.connect")]
    IntegrationConnect,
    #[serde(rename = "integration.use")]
    IntegrationUse,
    #[serde(rename = "mcp.use")]
    McpUse,
    #[serde(rename = "skill.use")]
    SkillUse,
    #[serde(rename = "plugin.use")]
    PluginUse,
    #[serde(rename = "websearch.use")]
    WebsearchUse,
}

impl ConfigInfoEncodedPoliciesItemAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ProviderUse => "provider.use",
            Self::ToolUse => "tool.use",
            Self::IntegrationConnect => "integration.connect",
            Self::IntegrationUse => "integration.use",
            Self::McpUse => "mcp.use",
            Self::SkillUse => "skill.use",
            Self::PluginUse => "plugin.use",
            Self::WebsearchUse => "websearch.use",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ConfigInfoEncodedPoliciesItemEffect {
    #[serde(rename = "allow")]
    Allow,
    #[serde(rename = "deny")]
    Deny,
}

impl ConfigInfoEncodedPoliciesItemEffect {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedPoliciesItem {
    /// Wire field: `action`.
    #[serde(rename = "action")]
    pub action: ConfigInfoEncodedPoliciesItemAction,
    /// Wire field: `resource`.
    #[serde(rename = "resource")]
    pub resource: String,
    /// Wire field: `effect`.
    #[serde(rename = "effect")]
    pub effect: ConfigInfoEncodedPoliciesItemEffect,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedWatcher {
    /// Wire field: `ignore`.
    #[serde(default, rename = "ignore", skip_serializing_if = "Option::is_none")]
    pub ignore: Option<Vec<String>>,
}

/// Wire schema: `Config.Formatter.EntryEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigFormatterEntryEncoded {
    /// Wire field: `disabled`.
    #[serde(default, rename = "disabled", skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    /// Wire field: `command`.
    #[serde(default, rename = "command", skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    /// Wire field: `environment`.
    #[serde(default, rename = "environment", skip_serializing_if = "Option::is_none")]
    pub environment: Option<std::collections::BTreeMap<String, String>>,
    /// Wire field: `extensions`.
    #[serde(default, rename = "extensions", skip_serializing_if = "Option::is_none")]
    pub extensions: Option<Vec<String>>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedFormatter`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedFormatter {
    Boolean(bool),
    Map(std::collections::BTreeMap<String, ConfigFormatterEntryEncoded>),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedLspVariant2ValueVariant1 {
    /// Wire field: `disabled`.
    #[serde(rename = "disabled")]
    pub disabled: bool,
}

/// Wire schema: `Config.LSP.ServerEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigLspServerEncoded {
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: Vec<String>,
    /// Wire field: `extensions`.
    #[serde(default, rename = "extensions", skip_serializing_if = "Option::is_none")]
    pub extensions: Option<Vec<String>>,
    /// Wire field: `disabled`.
    #[serde(default, rename = "disabled", skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    /// Wire field: `env`.
    #[serde(default, rename = "env", skip_serializing_if = "Option::is_none")]
    pub env: Option<std::collections::BTreeMap<String, String>>,
    /// Wire field: `initialization`.
    #[serde(default, rename = "initialization", skip_serializing_if = "Option::is_none")]
    pub initialization: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedLspVariant2Value`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedLspVariant2Value {
    ConfigInfoEncodedLspVariant2ValueVariant1(ConfigInfoEncodedLspVariant2ValueVariant1),
    ServerEncoded(ConfigLspServerEncoded),
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedLsp`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedLsp {
    Boolean(bool),
    Map(std::collections::BTreeMap<String, ConfigInfoEncodedLspVariant2Value>),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedMediaImage {
    /// Wire field: `auto_resize`.
    #[serde(default, rename = "auto_resize", skip_serializing_if = "Option::is_none")]
    pub auto_resize: Option<bool>,
    /// Wire field: `max_width`.
    #[serde(default, rename = "max_width", skip_serializing_if = "Option::is_none")]
    pub max_width: Option<i64>,
    /// Wire field: `max_height`.
    #[serde(default, rename = "max_height", skip_serializing_if = "Option::is_none")]
    pub max_height: Option<i64>,
    /// Wire field: `max_base64_bytes`.
    #[serde(default, rename = "max_base64_bytes", skip_serializing_if = "Option::is_none")]
    pub max_base64_bytes: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedMedia {
    /// Wire field: `image`.
    #[serde(default, rename = "image", skip_serializing_if = "Option::is_none")]
    pub image: Option<ConfigInfoEncodedMediaImage>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedToolOutput {
    /// Wire field: `max_lines`.
    #[serde(default, rename = "max_lines", skip_serializing_if = "Option::is_none")]
    pub max_lines: Option<i64>,
    /// Wire field: `max_bytes`.
    #[serde(default, rename = "max_bytes", skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedMcpTimeout {
    /// Wire field: `startup`.
    #[serde(default, rename = "startup", skip_serializing_if = "Option::is_none")]
    pub startup: Option<i64>,
    /// Wire field: `catalog`.
    #[serde(default, rename = "catalog", skip_serializing_if = "Option::is_none")]
    pub catalog: Option<i64>,
    /// Wire field: `execution`.
    #[serde(default, rename = "execution", skip_serializing_if = "Option::is_none")]
    pub execution: Option<i64>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum McpLocalConfigEncodedType {
    #[default]
    #[serde(rename = "local")]
    Local,
}

impl McpLocalConfigEncodedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Local => "local",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpLocalConfigEncodedTimeout {
    /// Wire field: `startup`.
    #[serde(default, rename = "startup", skip_serializing_if = "Option::is_none")]
    pub startup: Option<i64>,
    /// Wire field: `catalog`.
    #[serde(default, rename = "catalog", skip_serializing_if = "Option::is_none")]
    pub catalog: Option<i64>,
    /// Wire field: `execution`.
    #[serde(default, rename = "execution", skip_serializing_if = "Option::is_none")]
    pub execution: Option<i64>,
}

/// MCP protocol negotiation. "auto" (default) probes for the 2026-07-28 revision and falls back to legacy when the server does not support it. "legacy" opens with the initialize hands...
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum McpProtocol {
    #[serde(rename = "legacy")]
    Legacy,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "2026-07-28")]
    X20260728,
}

impl McpProtocol {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Legacy => "legacy",
            Self::Auto => "auto",
            Self::X20260728 => "2026-07-28",
        }
    }
}

/// Wire schema: `Mcp.LocalConfigEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpLocalConfigEncoded {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: McpLocalConfigEncodedType,
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: Vec<String>,
    /// Wire field: `cwd`.
    #[serde(default, rename = "cwd", skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// Wire field: `environment`.
    #[serde(default, rename = "environment", skip_serializing_if = "Option::is_none")]
    pub environment: Option<std::collections::BTreeMap<String, String>>,
    /// Wire field: `disabled`.
    #[serde(default, rename = "disabled", skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    /// Wire field: `codemode`.
    #[serde(default, rename = "codemode", skip_serializing_if = "Option::is_none")]
    pub codemode: Option<bool>,
    /// Wire field: `timeout`.
    #[serde(default, rename = "timeout", skip_serializing_if = "Option::is_none")]
    pub timeout: Option<McpLocalConfigEncodedTimeout>,
    /// Wire field: `protocol`.
    #[serde(default, rename = "protocol", skip_serializing_if = "Option::is_none")]
    pub protocol: Option<McpProtocol>,
    /// Wire field: `pool`.
    #[serde(default, rename = "pool", skip_serializing_if = "Option::is_none")]
    pub pool: Option<bool>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum McpRemoteConfigEncodedType {
    #[default]
    #[serde(rename = "remote")]
    Remote,
}

impl McpRemoteConfigEncodedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Remote => "remote",
        }
    }
}

/// Wire schema: `Mcp.OAuthConfigEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpOAuthConfigEncoded {
    /// Wire field: `client_id`.
    #[serde(default, rename = "client_id", skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Wire field: `client_secret`.
    #[serde(default, rename = "client_secret", skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    /// Wire field: `scope`.
    #[serde(default, rename = "scope", skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// Wire field: `callback_port`.
    #[serde(default, rename = "callback_port", skip_serializing_if = "Option::is_none")]
    pub callback_port: Option<i64>,
    /// Wire field: `redirect_uri`.
    #[serde(default, rename = "redirect_uri", skip_serializing_if = "Option::is_none")]
    pub redirect_uri: Option<String>,
    /// Wire field: `auth_server_metadata_url`.
    #[serde(default, rename = "auth_server_metadata_url", skip_serializing_if = "Option::is_none")]
    pub auth_server_metadata_url: Option<String>,
}

/// Untagged union; serde matches variants in declared order (wire schema `McpRemoteConfigEncodedOauth`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum McpRemoteConfigEncodedOauth {
    OAuthConfigEncoded(McpOAuthConfigEncoded),
    Boolean(bool),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpRemoteConfigEncodedTimeout {
    /// Wire field: `startup`.
    #[serde(default, rename = "startup", skip_serializing_if = "Option::is_none")]
    pub startup: Option<i64>,
    /// Wire field: `catalog`.
    #[serde(default, rename = "catalog", skip_serializing_if = "Option::is_none")]
    pub catalog: Option<i64>,
    /// Wire field: `execution`.
    #[serde(default, rename = "execution", skip_serializing_if = "Option::is_none")]
    pub execution: Option<i64>,
}

/// Wire schema: `Mcp.RemoteConfigEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpRemoteConfigEncoded {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: McpRemoteConfigEncodedType,
    /// Wire field: `url`.
    #[serde(rename = "url")]
    pub url: String,
    /// Wire field: `headers`.
    #[serde(default, rename = "headers", skip_serializing_if = "Option::is_none")]
    pub headers: Option<std::collections::BTreeMap<String, String>>,
    /// Wire field: `oauth`.
    #[serde(default, rename = "oauth", skip_serializing_if = "Option::is_none")]
    pub oauth: Option<McpRemoteConfigEncodedOauth>,
    /// Wire field: `disabled`.
    #[serde(default, rename = "disabled", skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    /// Wire field: `codemode`.
    #[serde(default, rename = "codemode", skip_serializing_if = "Option::is_none")]
    pub codemode: Option<bool>,
    /// Wire field: `timeout`.
    #[serde(default, rename = "timeout", skip_serializing_if = "Option::is_none")]
    pub timeout: Option<McpRemoteConfigEncodedTimeout>,
    /// Wire field: `protocol`.
    #[serde(default, rename = "protocol", skip_serializing_if = "Option::is_none")]
    pub protocol: Option<McpProtocol>,
    /// Wire field: `pool`.
    #[serde(default, rename = "pool", skip_serializing_if = "Option::is_none")]
    pub pool: Option<bool>,
}

/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `ConfigInfoEncodedMcpServersValue`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedMcpServersValue {
    LocalConfigEncoded(McpLocalConfigEncoded),
    RemoteConfigEncoded(McpRemoteConfigEncoded),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedMcp {
    /// Wire field: `timeout`.
    #[serde(default, rename = "timeout", skip_serializing_if = "Option::is_none")]
    pub timeout: Option<ConfigInfoEncodedMcpTimeout>,
    /// Wire field: `servers`.
    #[serde(default, rename = "servers", skip_serializing_if = "Option::is_none")]
    pub servers: Option<std::collections::BTreeMap<String, ConfigInfoEncodedMcpServersValue>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedCompactionKeep {
    /// Wire field: `tokens`.
    #[serde(default, rename = "tokens", skip_serializing_if = "Option::is_none")]
    pub tokens: Option<i64>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedCompactionBuffer`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedCompactionBuffer {
    Percent(ConfigCompactionPercent),
    Integer(i64),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedCompaction {
    /// Wire field: `auto`.
    #[serde(default, rename = "auto", skip_serializing_if = "Option::is_none")]
    pub auto: Option<bool>,
    /// Wire field: `background`.
    #[serde(default, rename = "background", skip_serializing_if = "Option::is_none")]
    pub background: Option<bool>,
    /// Wire field: `keep`.
    #[serde(default, rename = "keep", skip_serializing_if = "Option::is_none")]
    pub keep: Option<ConfigInfoEncodedCompactionKeep>,
    /// Wire field: `buffer`.
    #[serde(default, rename = "buffer", skip_serializing_if = "Option::is_none")]
    pub buffer: Option<ConfigInfoEncodedCompactionBuffer>,
}

/// Wire schema: `Config.Reference.GitEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigReferenceGitEncoded {
    /// Wire field: `repository`.
    #[serde(rename = "repository")]
    pub repository: String,
    /// Wire field: `branch`.
    #[serde(default, rename = "branch", skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
}

/// Wire schema: `Config.Reference.LocalEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigReferenceLocalEncoded {
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: String,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedReferencesValue`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedReferencesValue {
    String(String),
    GitEncoded(ConfigReferenceGitEncoded),
    LocalEncoded(ConfigReferenceLocalEncoded),
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ConfigWebSearchInfoEncodedProviderVariant1 {
    #[default]
    #[serde(rename = "random")]
    Random,
}

impl ConfigWebSearchInfoEncodedProviderVariant1 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Random => "random",
        }
    }
}

/// Wire schema: `WebSearch.ID`.
pub type WebSearchId = String;

/// Untagged union; serde matches variants in declared order (wire schema `ConfigWebSearchInfoEncodedProvider`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigWebSearchInfoEncodedProvider {
    ConfigWebSearchInfoEncodedProviderVariant1(ConfigWebSearchInfoEncodedProviderVariant1),
    Id(WebSearchId),
}

/// Wire schema: `ConfigWebSearch.InfoEncoded`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigWebSearchInfoEncoded {
    /// Wire field: `provider`.
    #[serde(rename = "provider")]
    pub provider: ConfigWebSearchInfoEncodedProvider,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedWebsearch`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedWebsearch {
    Boolean(bool),
    InfoEncoded(ConfigWebSearchInfoEncoded),
}

/// Wire schema: `Config.Plugin.EntryEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigPluginEntryEncoded {
    /// Wire field: `package`.
    #[serde(rename = "package")]
    pub package: String,
    /// Wire field: `options`.
    #[serde(default, rename = "options", skip_serializing_if = "Option::is_none")]
    pub options: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedPluginsItem`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedPluginsItem {
    String(String),
    EntryEncoded(ConfigPluginEntryEncoded),
}

/// Wire schema: `Config.Worktree`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigWorktree {
    /// Wire field: `directory`.
    #[serde(rename = "directory")]
    pub directory: String,
}

/// Wire schema: `Config.WarmingEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigWarmingEncoded {
    /// Wire field: `prompt`.
    #[serde(default, rename = "prompt", skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// Wire field: `interval`.
    #[serde(default, rename = "interval", skip_serializing_if = "Option::is_none")]
    pub interval: Option<String>,
    /// Wire field: `duration`.
    #[serde(default, rename = "duration", skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedWarming`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedWarming {
    Boolean(bool),
    WarmingEncoded(ConfigWarmingEncoded),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ModelReasoningFieldVariant1 {
    #[serde(rename = "reasoning")]
    Reasoning,
    #[serde(rename = "reasoning_content")]
    ReasoningContent,
    #[serde(rename = "reasoning_text")]
    ReasoningText,
}

impl ModelReasoningFieldVariant1 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Reasoning => "reasoning",
            Self::ReasoningContent => "reasoning_content",
            Self::ReasoningText => "reasoning_text",
        }
    }
}

/// Wire schema: `Model.ReasoningField`.
/// Untagged union; serde matches variants in declared order (wire schema `Model.ReasoningField`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ModelReasoningField {
    ModelReasoningFieldVariant1(ModelReasoningFieldVariant1),
    String(String),
}

/// Wire schema: `Model.MaxTokensField`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ModelMaxTokensField {
    #[serde(rename = "max_completion_tokens")]
    MaxCompletionTokens,
    #[serde(rename = "max_tokens")]
    MaxTokens,
}

impl ModelMaxTokensField {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::MaxCompletionTokens => "max_completion_tokens",
            Self::MaxTokens => "max_tokens",
        }
    }
}

/// Wire schema: `Model.CacheFormat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ModelCacheFormat {
    #[serde(rename = "anthropic")]
    Anthropic,
    #[serde(rename = "alibaba")]
    Alibaba,
}

impl ModelCacheFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::Alibaba => "alibaba",
        }
    }
}

/// Wire schema: `Model.MediaInput`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ModelMediaInput {
    #[serde(rename = "assets")]
    Assets,
    #[serde(rename = "state")]
    State,
    #[serde(rename = "root")]
    Root,
}

impl ModelMediaInput {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Assets => "assets",
            Self::State => "state",
            Self::Root => "root",
        }
    }
}

/// Wire schema: `Provider.Compatibility`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderCompatibility {
    /// Wire field: `reasoningField`.
    #[serde(default, rename = "reasoningField", skip_serializing_if = "Option::is_none")]
    pub reasoning_field: Option<ModelReasoningField>,
    /// Wire field: `requireReasoning`.
    #[serde(default, rename = "requireReasoning", skip_serializing_if = "Option::is_none")]
    pub require_reasoning: Option<bool>,
    /// Wire field: `maxTokensField`.
    #[serde(default, rename = "maxTokensField", skip_serializing_if = "Option::is_none")]
    pub max_tokens_field: Option<ModelMaxTokensField>,
    /// Wire field: `requireFinishReason`.
    #[serde(default, rename = "requireFinishReason", skip_serializing_if = "Option::is_none")]
    pub require_finish_reason: Option<bool>,
    /// Wire field: `requireAssistantAfterTool`.
    #[serde(
        default,
        rename = "requireAssistantAfterTool",
        skip_serializing_if = "Option::is_none"
    )]
    pub require_assistant_after_tool: Option<bool>,
    /// Wire field: `supportsPromptCacheKey`.
    #[serde(default, rename = "supportsPromptCacheKey", skip_serializing_if = "Option::is_none")]
    pub supports_prompt_cache_key: Option<bool>,
    /// Wire field: `streamUsage`.
    #[serde(default, rename = "streamUsage", skip_serializing_if = "Option::is_none")]
    pub stream_usage: Option<bool>,
    /// Wire field: `cacheFormat`.
    #[serde(default, rename = "cacheFormat", skip_serializing_if = "Option::is_none")]
    pub cache_format: Option<ModelCacheFormat>,
    /// Wire field: `mediaInput`.
    #[serde(default, rename = "mediaInput", skip_serializing_if = "Option::is_none")]
    pub media_input: Option<ModelMediaInput>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigProviderSettingsTimeout`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigProviderSettingsTimeout {
    Number(f64),
    Boolean(bool),
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigProviderSettingsHeaderTimeout`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigProviderSettingsHeaderTimeout {
    Number(f64),
    Boolean(bool),
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigProviderSettingsChunkTimeout`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigProviderSettingsChunkTimeout {
    Number(f64),
    Boolean(bool),
}

/// Wire schema: `Config.Provider.Settings`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigProviderSettings {
    /// Wire field: `timeout`.
    #[serde(default, rename = "timeout", skip_serializing_if = "Option::is_none")]
    pub timeout: Option<ConfigProviderSettingsTimeout>,
    /// Wire field: `headerTimeout`.
    #[serde(default, rename = "headerTimeout", skip_serializing_if = "Option::is_none")]
    pub header_timeout: Option<ConfigProviderSettingsHeaderTimeout>,
    /// Wire field: `chunkTimeout`.
    #[serde(default, rename = "chunkTimeout", skip_serializing_if = "Option::is_none")]
    pub chunk_timeout: Option<ConfigProviderSettingsChunkTimeout>,
    /// Wire field: `compaction`.
    #[serde(default, rename = "compaction", skip_serializing_if = "Option::is_none")]
    pub compaction: Option<ProviderCompaction>,
    /// Wire field: `cache`.
    #[serde(default, rename = "cache", skip_serializing_if = "Option::is_none")]
    pub cache: Option<ProviderCache>,
    /// Wire field: `transport`.
    #[serde(default, rename = "transport", skip_serializing_if = "Option::is_none")]
    pub transport: Option<ProviderTransport>,
    /// Wire field: `encoding`.
    #[serde(default, rename = "encoding", skip_serializing_if = "Option::is_none")]
    pub encoding: Option<ProviderEncoding>,
    /// Wire field: `tls`.
    #[serde(default, rename = "tls", skip_serializing_if = "Option::is_none")]
    pub tls: Option<ProviderTls>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ModelTypeVariant1 {
    #[serde(rename = "chat")]
    Chat,
    #[serde(rename = "decision")]
    Decision,
    #[serde(rename = "image")]
    Image,
    #[serde(rename = "video")]
    Video,
    #[serde(rename = "realtime")]
    Realtime,
    #[serde(rename = "embedding")]
    Embedding,
    #[serde(rename = "transcription")]
    Transcription,
}

impl ModelTypeVariant1 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Chat => "chat",
            Self::Decision => "decision",
            Self::Image => "image",
            Self::Video => "video",
            Self::Realtime => "realtime",
            Self::Embedding => "embedding",
            Self::Transcription => "transcription",
        }
    }
}

/// Wire schema: `Model.Type`.
/// Untagged union; serde matches variants in declared order (wire schema `Model.Type`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ModelType {
    ModelTypeVariant1(ModelTypeVariant1),
    String(String),
}

/// Wire schema: `Model.Compatibility`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelCompatibility {
    /// Wire field: `reasoningField`.
    #[serde(default, rename = "reasoningField", skip_serializing_if = "Option::is_none")]
    pub reasoning_field: Option<ModelReasoningField>,
    /// Wire field: `requireReasoning`.
    #[serde(default, rename = "requireReasoning", skip_serializing_if = "Option::is_none")]
    pub require_reasoning: Option<bool>,
    /// Wire field: `maxTokensField`.
    #[serde(default, rename = "maxTokensField", skip_serializing_if = "Option::is_none")]
    pub max_tokens_field: Option<ModelMaxTokensField>,
    /// Wire field: `requireFinishReason`.
    #[serde(default, rename = "requireFinishReason", skip_serializing_if = "Option::is_none")]
    pub require_finish_reason: Option<bool>,
    /// Wire field: `requireAssistantAfterTool`.
    #[serde(
        default,
        rename = "requireAssistantAfterTool",
        skip_serializing_if = "Option::is_none"
    )]
    pub require_assistant_after_tool: Option<bool>,
    /// Wire field: `supportsPromptCacheKey`.
    #[serde(default, rename = "supportsPromptCacheKey", skip_serializing_if = "Option::is_none")]
    pub supports_prompt_cache_key: Option<bool>,
    /// Wire field: `streamUsage`.
    #[serde(default, rename = "streamUsage", skip_serializing_if = "Option::is_none")]
    pub stream_usage: Option<bool>,
    /// Wire field: `cacheFormat`.
    #[serde(default, rename = "cacheFormat", skip_serializing_if = "Option::is_none")]
    pub cache_format: Option<ModelCacheFormat>,
    /// Wire field: `supportsThinkingBlockBinding`.
    #[serde(
        default,
        rename = "supportsThinkingBlockBinding",
        skip_serializing_if = "Option::is_none"
    )]
    pub supports_thinking_block_binding: Option<bool>,
    /// Wire field: `supportsEffortUpdates`.
    #[serde(default, rename = "supportsEffortUpdates", skip_serializing_if = "Option::is_none")]
    pub supports_effort_updates: Option<bool>,
    /// Wire field: `supportsSystemUpdates`.
    #[serde(default, rename = "supportsSystemUpdates", skip_serializing_if = "Option::is_none")]
    pub supports_system_updates: Option<bool>,
    /// Wire field: `mediaInput`.
    #[serde(default, rename = "mediaInput", skip_serializing_if = "Option::is_none")]
    pub media_input: Option<ModelMediaInput>,
}

/// Wire schema: `Config.Model.Settings`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigModelSettings {
    /// Wire field: `compaction`.
    #[serde(default, rename = "compaction", skip_serializing_if = "Option::is_none")]
    pub compaction: Option<ProviderCompaction>,
    /// Wire field: `cache`.
    #[serde(default, rename = "cache", skip_serializing_if = "Option::is_none")]
    pub cache: Option<ProviderCache>,
    /// Wire field: `encoding`.
    #[serde(default, rename = "encoding", skip_serializing_if = "Option::is_none")]
    pub encoding: Option<ProviderEncoding>,
}

/// Wire schema: `Tool.FreeformFormat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ToolFreeformFormat {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "regex")]
    Regex,
    #[serde(rename = "lark")]
    Lark,
}

impl ToolFreeformFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Regex => "regex",
            Self::Lark => "lark",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigModelReasoningVariant1 {
    /// Wire field: `supported`.
    #[serde(rename = "supported")]
    pub supported: bool,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigModelReasoningVariant2Budget {
    /// Wire field: `min`.
    #[serde(default, rename = "min", skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
    /// Wire field: `max`.
    #[serde(default, rename = "max", skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigModelReasoningVariant2 {
    /// Wire field: `supported`.
    #[serde(rename = "supported")]
    pub supported: bool,
    /// Wire field: `toggle`.
    #[serde(default, rename = "toggle", skip_serializing_if = "Option::is_none")]
    pub toggle: Option<bool>,
    /// Wire field: `effort`.
    #[serde(default, rename = "effort", skip_serializing_if = "Option::is_none")]
    pub effort: Option<Vec<String>>,
    /// Wire field: `budget`.
    #[serde(default, rename = "budget", skip_serializing_if = "Option::is_none")]
    pub budget: Option<ConfigModelReasoningVariant2Budget>,
}

/// Wire schema: `Config.Model.Reasoning`.
/// Untagged union; serde matches variants in declared order (wire schema `Config.Model.Reasoning`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigModelReasoning {
    ConfigModelReasoningVariant1(ConfigModelReasoningVariant1),
    ConfigModelReasoningVariant2(ConfigModelReasoningVariant2),
}

/// Wire schema: `Config.Model.Capabilities`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigModelCapabilities {
    /// Wire field: `tools`.
    #[serde(default, rename = "tools", skip_serializing_if = "Option::is_none")]
    pub tools: Option<bool>,
    /// Wire field: `freeform`.
    #[serde(default, rename = "freeform", skip_serializing_if = "Option::is_none")]
    pub freeform: Option<Vec<ToolFreeformFormat>>,
    /// Wire field: `input`.
    #[serde(default, rename = "input", skip_serializing_if = "Option::is_none")]
    pub input: Option<Vec<String>>,
    /// Wire field: `output`.
    #[serde(default, rename = "output", skip_serializing_if = "Option::is_none")]
    pub output: Option<Vec<String>>,
    /// Wire field: `temperature`.
    #[serde(default, rename = "temperature", skip_serializing_if = "Option::is_none")]
    pub temperature: Option<bool>,
    /// Wire field: `reasoning`.
    #[serde(default, rename = "reasoning", skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<ConfigModelReasoning>,
}

/// Wire schema: `Config.Model.VariantSettings`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigModelVariantSettings {
    /// Wire field: `compaction`.
    #[serde(default, rename = "compaction", skip_serializing_if = "Option::is_none")]
    pub compaction: Option<ProviderCompaction>,
    /// Wire field: `encoding`.
    #[serde(default, rename = "encoding", skip_serializing_if = "Option::is_none")]
    pub encoding: Option<ProviderEncoding>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigModelEncodedVariantsItem {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `settings`.
    #[serde(default, rename = "settings", skip_serializing_if = "Option::is_none")]
    pub settings: Option<ConfigModelVariantSettings>,
    /// Wire field: `headers`.
    #[serde(default, rename = "headers", skip_serializing_if = "Option::is_none")]
    pub headers: Option<std::collections::BTreeMap<String, String>>,
    /// Wire field: `body`.
    #[serde(default, rename = "body", skip_serializing_if = "Option::is_none")]
    pub body: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ConfigModelCostEncodedTierType {
    #[default]
    #[serde(rename = "context")]
    Context,
}

impl ConfigModelCostEncodedTierType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Context => "context",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigModelCostEncodedTier {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ConfigModelCostEncodedTierType,
    /// Wire field: `size`.
    #[serde(rename = "size")]
    pub size: i64,
}

/// Wire schema: `Money.USDPerMillionTokens`.
pub type MoneyUsdPerMillionTokens = f64;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigModelCostEncodedCache {
    /// Wire field: `read`.
    #[serde(default, rename = "read", skip_serializing_if = "Option::is_none")]
    pub read: Option<MoneyUsdPerMillionTokens>,
    /// Wire field: `write`.
    #[serde(default, rename = "write", skip_serializing_if = "Option::is_none")]
    pub write: Option<MoneyUsdPerMillionTokens>,
}

/// Wire schema: `Config.Model.CostEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigModelCostEncoded {
    /// Wire field: `tier`.
    #[serde(default, rename = "tier", skip_serializing_if = "Option::is_none")]
    pub tier: Option<ConfigModelCostEncodedTier>,
    /// Wire field: `input`.
    #[serde(rename = "input")]
    pub input: MoneyUsdPerMillionTokens,
    /// Wire field: `output`.
    #[serde(rename = "output")]
    pub output: MoneyUsdPerMillionTokens,
    /// Wire field: `cache`.
    #[serde(default, rename = "cache", skip_serializing_if = "Option::is_none")]
    pub cache: Option<ConfigModelCostEncodedCache>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigModelEncodedCost`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigModelEncodedCost {
    CostEncoded(ConfigModelCostEncoded),
    Array(Vec<ConfigModelCostEncoded>),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigModelEncodedLimit {
    /// Wire field: `context`.
    #[serde(default, rename = "context", skip_serializing_if = "Option::is_none")]
    pub context: Option<i64>,
    /// Wire field: `input`.
    #[serde(default, rename = "input", skip_serializing_if = "Option::is_none")]
    pub input: Option<i64>,
    /// Wire field: `output`.
    #[serde(default, rename = "output", skip_serializing_if = "Option::is_none")]
    pub output: Option<i64>,
}

/// Wire schema: `Config.ModelEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigModelEncoded {
    /// Wire field: `modelID`.
    #[serde(default, rename = "modelID", skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    /// Wire field: `type`.
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<ModelType>,
    /// Wire field: `family`.
    #[serde(default, rename = "family", skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Release date as YYYY-MM-DD or YYYY-MM
    #[serde(default, rename = "releaseDate", skip_serializing_if = "Option::is_none")]
    pub release_date: Option<String>,
    /// Wire field: `compatibility`.
    #[serde(default, rename = "compatibility", skip_serializing_if = "Option::is_none")]
    pub compatibility: Option<ModelCompatibility>,
    /// Wire field: `package`.
    #[serde(default, rename = "package", skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    /// Wire field: `settings`.
    #[serde(default, rename = "settings", skip_serializing_if = "Option::is_none")]
    pub settings: Option<ConfigModelSettings>,
    /// Wire field: `headers`.
    #[serde(default, rename = "headers", skip_serializing_if = "Option::is_none")]
    pub headers: Option<std::collections::BTreeMap<String, String>>,
    /// Wire field: `body`.
    #[serde(default, rename = "body", skip_serializing_if = "Option::is_none")]
    pub body: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `capabilities`.
    #[serde(default, rename = "capabilities", skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<ConfigModelCapabilities>,
    /// Wire field: `variants`.
    #[serde(default, rename = "variants", skip_serializing_if = "Option::is_none")]
    pub variants: Option<Vec<ConfigModelEncodedVariantsItem>>,
    /// Wire field: `cost`.
    #[serde(default, rename = "cost", skip_serializing_if = "Option::is_none")]
    pub cost: Option<ConfigModelEncodedCost>,
    /// Wire field: `disabled`.
    #[serde(default, rename = "disabled", skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    /// Wire field: `limit`.
    #[serde(default, rename = "limit", skip_serializing_if = "Option::is_none")]
    pub limit: Option<ConfigModelEncodedLimit>,
}

/// Wire schema: `Config.ProviderEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigProviderEncoded {
    /// Wire field: `canonical`.
    #[serde(default, rename = "canonical", skip_serializing_if = "Option::is_none")]
    pub canonical: Option<ProviderId>,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Wire field: `env`.
    #[serde(default, rename = "env", skip_serializing_if = "Option::is_none")]
    pub env: Option<Vec<String>>,
    /// Wire field: `package`.
    #[serde(default, rename = "package", skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    /// Wire field: `compatibility`.
    #[serde(default, rename = "compatibility", skip_serializing_if = "Option::is_none")]
    pub compatibility: Option<ProviderCompatibility>,
    /// Wire field: `settings`.
    #[serde(default, rename = "settings", skip_serializing_if = "Option::is_none")]
    pub settings: Option<ConfigProviderSettings>,
    /// Wire field: `headers`.
    #[serde(default, rename = "headers", skip_serializing_if = "Option::is_none")]
    pub headers: Option<std::collections::BTreeMap<String, String>>,
    /// Wire field: `body`.
    #[serde(default, rename = "body", skip_serializing_if = "Option::is_none")]
    pub body: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `models`.
    #[serde(default, rename = "models", skip_serializing_if = "Option::is_none")]
    pub models: Option<std::collections::BTreeMap<String, ConfigModelEncoded>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedExperimentalVideoGenerateVariant2ModelVariant2 {
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: String,
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: String,
    /// Wire field: `variant`.
    #[serde(default, rename = "variant", skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedExperimentalVideoGenerateVariant2Model`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedExperimentalVideoGenerateVariant2Model {
    String(String),
    ConfigInfoEncodedExperimentalVideoGenerateVariant2ModelVariant2(
        ConfigInfoEncodedExperimentalVideoGenerateVariant2ModelVariant2,
    ),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedExperimentalVideoGenerateVariant2 {
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ConfigInfoEncodedExperimentalVideoGenerateVariant2Model>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedExperimentalVideoGenerate`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedExperimentalVideoGenerate {
    Boolean(bool),
    ConfigInfoEncodedExperimentalVideoGenerateVariant2(
        ConfigInfoEncodedExperimentalVideoGenerateVariant2,
    ),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedExperimentalImageGenerateVariant2ModelVariant2 {
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: String,
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: String,
    /// Wire field: `variant`.
    #[serde(default, rename = "variant", skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedExperimentalImageGenerateVariant2Model`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedExperimentalImageGenerateVariant2Model {
    String(String),
    ConfigInfoEncodedExperimentalImageGenerateVariant2ModelVariant2(
        ConfigInfoEncodedExperimentalImageGenerateVariant2ModelVariant2,
    ),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedExperimentalImageGenerateVariant2 {
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ConfigInfoEncodedExperimentalImageGenerateVariant2Model>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedExperimentalImageGenerate`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedExperimentalImageGenerate {
    Boolean(bool),
    ConfigInfoEncodedExperimentalImageGenerateVariant2(
        ConfigInfoEncodedExperimentalImageGenerateVariant2,
    ),
}

/// Untagged union; serde matches variants in declared order (wire schema `ConfigInfoEncodedExperimentalLocationIdleTimeout`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigInfoEncodedExperimentalLocationIdleTimeout {
    String(String),
    Boolean(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ConfigInfoEncodedExperimentalPoliciesItemAction {
    #[serde(rename = "provider.use")]
    ProviderUse,
    #[serde(rename = "tool.use")]
    ToolUse,
    #[serde(rename = "integration.connect")]
    IntegrationConnect,
    #[serde(rename = "integration.use")]
    IntegrationUse,
    #[serde(rename = "mcp.use")]
    McpUse,
    #[serde(rename = "skill.use")]
    SkillUse,
    #[serde(rename = "plugin.use")]
    PluginUse,
    #[serde(rename = "websearch.use")]
    WebsearchUse,
}

impl ConfigInfoEncodedExperimentalPoliciesItemAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ProviderUse => "provider.use",
            Self::ToolUse => "tool.use",
            Self::IntegrationConnect => "integration.connect",
            Self::IntegrationUse => "integration.use",
            Self::McpUse => "mcp.use",
            Self::SkillUse => "skill.use",
            Self::PluginUse => "plugin.use",
            Self::WebsearchUse => "websearch.use",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ConfigInfoEncodedExperimentalPoliciesItemEffect {
    #[serde(rename = "allow")]
    Allow,
    #[serde(rename = "deny")]
    Deny,
}

impl ConfigInfoEncodedExperimentalPoliciesItemEffect {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedExperimentalPoliciesItem {
    /// Wire field: `action`.
    #[serde(rename = "action")]
    pub action: ConfigInfoEncodedExperimentalPoliciesItemAction,
    /// Wire field: `resource`.
    #[serde(rename = "resource")]
    pub resource: String,
    /// Wire field: `effect`.
    #[serde(rename = "effect")]
    pub effect: ConfigInfoEncodedExperimentalPoliciesItemEffect,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncodedExperimental {
    /// Wire field: `portable_shell_scanner`.
    #[serde(default, rename = "portable_shell_scanner", skip_serializing_if = "Option::is_none")]
    pub portable_shell_scanner: Option<bool>,
    /// Wire field: `codemode_vm`.
    #[serde(default, rename = "codemode_vm", skip_serializing_if = "Option::is_none")]
    pub codemode_vm: Option<bool>,
    /// Wire field: `all_flags`.
    #[serde(default, rename = "all_flags", skip_serializing_if = "Option::is_none")]
    pub all_flags: Option<bool>,
    /// Wire field: `todo`.
    #[serde(default, rename = "todo", skip_serializing_if = "Option::is_none")]
    pub todo: Option<bool>,
    /// Wire field: `media_blob`.
    #[serde(default, rename = "media_blob", skip_serializing_if = "Option::is_none")]
    pub media_blob: Option<bool>,
    /// Wire field: `artifacts`.
    #[serde(default, rename = "artifacts", skip_serializing_if = "Option::is_none")]
    pub artifacts: Option<bool>,
    /// Wire field: `console_watches`.
    #[serde(default, rename = "console_watches", skip_serializing_if = "Option::is_none")]
    pub console_watches: Option<bool>,
    /// Wire field: `recommended_api`.
    #[serde(default, rename = "recommended_api", skip_serializing_if = "Option::is_none")]
    pub recommended_api: Option<bool>,
    /// Wire field: `model_speeds`.
    #[serde(default, rename = "model_speeds", skip_serializing_if = "Option::is_none")]
    pub model_speeds: Option<bool>,
    /// Wire field: `full_codemode`.
    #[serde(default, rename = "full_codemode", skip_serializing_if = "Option::is_none")]
    pub full_codemode: Option<bool>,
    /// Wire field: `codemode_agents`.
    #[serde(default, rename = "codemode_agents", skip_serializing_if = "Option::is_none")]
    pub codemode_agents: Option<bool>,
    /// Wire field: `machines`.
    #[serde(default, rename = "machines", skip_serializing_if = "Option::is_none")]
    pub machines: Option<bool>,
    /// Wire field: `home_memory`.
    #[serde(default, rename = "home_memory", skip_serializing_if = "Option::is_none")]
    pub home_memory: Option<bool>,
    /// Wire field: `project_overlay`.
    #[serde(default, rename = "project_overlay", skip_serializing_if = "Option::is_none")]
    pub project_overlay: Option<bool>,
    /// Wire field: `opencode_api`.
    #[serde(default, rename = "opencode_api", skip_serializing_if = "Option::is_none")]
    pub opencode_api: Option<bool>,
    /// Wire field: `mcp_skills`.
    #[serde(default, rename = "mcp_skills", skip_serializing_if = "Option::is_none")]
    pub mcp_skills: Option<bool>,
    /// Wire field: `compaction_jobs`.
    #[serde(default, rename = "compaction_jobs", skip_serializing_if = "Option::is_none")]
    pub compaction_jobs: Option<bool>,
    /// Wire field: `sqlite_fts`.
    #[serde(default, rename = "sqlite_fts", skip_serializing_if = "Option::is_none")]
    pub sqlite_fts: Option<bool>,
    /// Wire field: `browser_stream_tunnel`.
    #[serde(default, rename = "browser_stream_tunnel", skip_serializing_if = "Option::is_none")]
    pub browser_stream_tunnel: Option<bool>,
    /// Wire field: `video_generate`.
    #[serde(default, rename = "video_generate", skip_serializing_if = "Option::is_none")]
    pub video_generate: Option<ConfigInfoEncodedExperimentalVideoGenerate>,
    /// Wire field: `part_rows`.
    #[serde(default, rename = "part_rows", skip_serializing_if = "Option::is_none")]
    pub part_rows: Option<bool>,
    /// Wire field: `image_generate`.
    #[serde(default, rename = "image_generate", skip_serializing_if = "Option::is_none")]
    pub image_generate: Option<ConfigInfoEncodedExperimentalImageGenerate>,
    /// Wire field: `subagent_depth`.
    #[serde(default, rename = "subagent_depth", skip_serializing_if = "Option::is_none")]
    pub subagent_depth: Option<i64>,
    /// Wire field: `location_idle_timeout`.
    #[serde(default, rename = "location_idle_timeout", skip_serializing_if = "Option::is_none")]
    pub location_idle_timeout: Option<ConfigInfoEncodedExperimentalLocationIdleTimeout>,
    /// Wire field: `policies`.
    #[serde(default, rename = "policies", skip_serializing_if = "Option::is_none")]
    pub policies: Option<Vec<ConfigInfoEncodedExperimentalPoliciesItem>>,
}

/// Wire schema: `Config.InfoEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigInfoEncoded {
    /// Wire field: `$schema`.
    #[serde(default, rename = "$schema", skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    /// Wire field: `shell`.
    #[serde(default, rename = "shell", skip_serializing_if = "Option::is_none")]
    pub shell: Option<String>,
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ConfigInfoEncodedModel>,
    /// Wire field: `default_agent`.
    #[serde(default, rename = "default_agent", skip_serializing_if = "Option::is_none")]
    pub default_agent: Option<String>,
    /// Wire field: `update`.
    #[serde(default, rename = "update", skip_serializing_if = "Option::is_none")]
    pub update: Option<ConfigInfoEncodedUpdate>,
    /// Wire field: `share`.
    #[serde(default, rename = "share", skip_serializing_if = "Option::is_none")]
    pub share: Option<ConfigInfoEncodedShare>,
    /// Wire field: `enterprise`.
    #[serde(default, rename = "enterprise", skip_serializing_if = "Option::is_none")]
    pub enterprise: Option<ConfigInfoEncodedEnterprise>,
    /// Wire field: `username`.
    #[serde(default, rename = "username", skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Wire field: `timezone`.
    #[serde(default, rename = "timezone", skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Wire field: `automations`.
    #[serde(default, rename = "automations", skip_serializing_if = "Option::is_none")]
    pub automations: Option<bool>,
    /// Wire field: `permissions`.
    #[serde(default, rename = "permissions", skip_serializing_if = "Option::is_none")]
    pub permissions: Option<PermissionRuleset>,
    /// Wire field: `policies`.
    #[serde(default, rename = "policies", skip_serializing_if = "Option::is_none")]
    pub policies: Option<Vec<ConfigInfoEncodedPoliciesItem>>,
    /// Wire field: `agents`.
    #[serde(default, rename = "agents", skip_serializing_if = "Option::is_none")]
    pub agents: Option<std::collections::BTreeMap<String, ConfigAgentEncoded>>,
    /// Wire field: `snapshots`.
    #[serde(default, rename = "snapshots", skip_serializing_if = "Option::is_none")]
    pub snapshots: Option<bool>,
    /// Wire field: `watcher`.
    #[serde(default, rename = "watcher", skip_serializing_if = "Option::is_none")]
    pub watcher: Option<ConfigInfoEncodedWatcher>,
    /// Wire field: `formatter`.
    #[serde(default, rename = "formatter", skip_serializing_if = "Option::is_none")]
    pub formatter: Option<ConfigInfoEncodedFormatter>,
    /// Wire field: `lsp`.
    #[serde(default, rename = "lsp", skip_serializing_if = "Option::is_none")]
    pub lsp: Option<ConfigInfoEncodedLsp>,
    /// Wire field: `media`.
    #[serde(default, rename = "media", skip_serializing_if = "Option::is_none")]
    pub media: Option<ConfigInfoEncodedMedia>,
    /// Wire field: `tool_output`.
    #[serde(default, rename = "tool_output", skip_serializing_if = "Option::is_none")]
    pub tool_output: Option<ConfigInfoEncodedToolOutput>,
    /// Wire field: `mcp`.
    #[serde(default, rename = "mcp", skip_serializing_if = "Option::is_none")]
    pub mcp: Option<ConfigInfoEncodedMcp>,
    /// Wire field: `compaction`.
    #[serde(default, rename = "compaction", skip_serializing_if = "Option::is_none")]
    pub compaction: Option<ConfigInfoEncodedCompaction>,
    /// Wire field: `skills`.
    #[serde(default, rename = "skills", skip_serializing_if = "Option::is_none")]
    pub skills: Option<Vec<String>>,
    /// Wire field: `commands`.
    #[serde(default, rename = "commands", skip_serializing_if = "Option::is_none")]
    pub commands: Option<std::collections::BTreeMap<String, ConfigCommandEncoded>>,
    /// Wire field: `instructions`.
    #[serde(default, rename = "instructions", skip_serializing_if = "Option::is_none")]
    pub instructions: Option<Vec<String>>,
    /// Wire field: `references`.
    #[serde(default, rename = "references", skip_serializing_if = "Option::is_none")]
    pub references: Option<std::collections::BTreeMap<String, ConfigInfoEncodedReferencesValue>>,
    /// Wire field: `websearch`.
    #[serde(default, rename = "websearch", skip_serializing_if = "Option::is_none")]
    pub websearch: Option<ConfigInfoEncodedWebsearch>,
    /// Wire field: `plugins`.
    #[serde(default, rename = "plugins", skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Vec<ConfigInfoEncodedPluginsItem>>,
    /// Wire field: `worktree`.
    #[serde(default, rename = "worktree", skip_serializing_if = "Option::is_none")]
    pub worktree: Option<ConfigWorktree>,
    /// Wire field: `warming`.
    #[serde(default, rename = "warming", skip_serializing_if = "Option::is_none")]
    pub warming: Option<ConfigInfoEncodedWarming>,
    /// Wire field: `providers`.
    #[serde(default, rename = "providers", skip_serializing_if = "Option::is_none")]
    pub providers: Option<std::collections::BTreeMap<String, ConfigProviderEncoded>>,
    /// Wire field: `experimental`.
    #[serde(default, rename = "experimental", skip_serializing_if = "Option::is_none")]
    pub experimental: Option<ConfigInfoEncodedExperimental>,
}

/// Wire schema: `Config.DocumentEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigDocumentEncoded {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ConfigDocumentEncodedType,
    /// Wire field: `path`.
    #[serde(default, rename = "path", skip_serializing_if = "Option::is_none")]
    pub path: Option<AbsolutePath>,
    /// Wire field: `info`.
    #[serde(rename = "info")]
    pub info: ConfigInfoEncoded,
}

/// Wire schema: `Config.Entry`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Config.Entry`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConfigEntry {
    DocumentEncoded(ConfigDocumentEncoded),
    DirectoryEncoded(ConfigDirectoryEncoded),
}

/// Wire schema: `Config.Patch`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigPatch {
    /// Wire field: `shell`.
    #[serde(rename = "shell")]
    pub shell: Option<String>,
}

/// Wire schema: `ConfigShell.Option`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigShellOption {
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: String,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `acceptable`.
    #[serde(rename = "acceptable")]
    pub acceptable: bool,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ConflictErrorEncodedTag {
    #[default]
    #[serde(rename = "ConflictError")]
    ConflictError,
}

impl ConflictErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ConflictError => "ConflictError",
        }
    }
}

/// Wire schema: `ConflictErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConflictErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: ConflictErrorEncodedTag,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `resource`.
    #[serde(default, rename = "resource", skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ConnectionCredentialInfoType {
    #[default]
    #[serde(rename = "credential")]
    Credential,
}

impl ConnectionCredentialInfoType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Credential => "credential",
        }
    }
}

/// Wire schema: `Credential.ID`.
pub type CredentialId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ConnectionCredentialInfoMethod {
    #[serde(rename = "key")]
    Key,
    #[serde(rename = "oauth")]
    Oauth,
    #[serde(rename = "external")]
    External,
}

impl ConnectionCredentialInfoMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Key => "key",
            Self::Oauth => "oauth",
            Self::External => "external",
        }
    }
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ConnectionStatusStatus {
    #[default]
    #[serde(rename = "needs_auth")]
    NeedsAuth,
}

impl ConnectionStatusStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NeedsAuth => "needs_auth",
        }
    }
}

/// Wire schema: `Connection.Status`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConnectionStatus {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: Option<ConnectionStatusStatus>,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `url`.
    #[serde(default, rename = "url", skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Wire schema: `Connection.CredentialInfo`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConnectionCredentialInfo {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ConnectionCredentialInfoType,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: CredentialId,
    /// Wire field: `label`.
    #[serde(rename = "label")]
    pub label: String,
    /// Wire field: `method`.
    #[serde(rename = "method")]
    pub method: ConnectionCredentialInfoMethod,
    /// Wire field: `status`.
    #[serde(default, rename = "status", skip_serializing_if = "Option::is_none")]
    pub status: Option<ConnectionStatus>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ConnectionEnvInfoType {
    #[default]
    #[serde(rename = "env")]
    Env,
}

impl ConnectionEnvInfoType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Env => "env",
        }
    }
}

/// Wire schema: `Connection.EnvInfo`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConnectionEnvInfo {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ConnectionEnvInfoType,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `status`.
    #[serde(default, rename = "status", skip_serializing_if = "Option::is_none")]
    pub status: Option<ConnectionStatus>,
}

/// Wire schema: `Connection.Info`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Connection.Info`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ConnectionInfo {
    CredentialInfo(ConnectionCredentialInfo),
    EnvInfo(ConnectionEnvInfo),
}

/// Wire schema: `Integration.ID`.
pub type IntegrationId = String;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum CredentialOAuthType {
    #[default]
    #[serde(rename = "oauth")]
    Oauth,
}

impl CredentialOAuthType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Oauth => "oauth",
        }
    }
}

/// Wire schema: `Integration.MethodID`.
pub type IntegrationMethodId = String;

/// Wire schema: `Credential.OAuth`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialOAuth {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: CredentialOAuthType,
    /// Wire field: `methodID`.
    #[serde(rename = "methodID")]
    pub method_id: IntegrationMethodId,
    /// Wire field: `refresh`.
    #[serde(rename = "refresh")]
    pub refresh: String,
    /// Wire field: `access`.
    #[serde(rename = "access")]
    pub access: String,
    /// Wire field: `expires`.
    #[serde(rename = "expires")]
    pub expires: i64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum CredentialKeyType {
    #[default]
    #[serde(rename = "key")]
    Key,
}

impl CredentialKeyType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Key => "key",
        }
    }
}

/// Wire schema: `Credential.Key`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialKey {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: CredentialKeyType,
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum CredentialExternalType {
    #[default]
    #[serde(rename = "external")]
    External,
}

impl CredentialExternalType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::External => "external",
        }
    }
}

/// Wire schema: `Credential.External`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialExternal {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: CredentialExternalType,
    /// Wire field: `methodID`.
    #[serde(rename = "methodID")]
    pub method_id: IntegrationMethodId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

/// Wire schema: `Credential.Value`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Credential.Value`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CredentialValue {
    OAuth(CredentialOAuth),
    Key(CredentialKey),
    External(CredentialExternal),
}

/// Wire schema: `Credential.CreateInput`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialCreateInput {
    /// Wire field: `id`.
    #[serde(default, rename = "id", skip_serializing_if = "Option::is_none")]
    pub id: Option<CredentialId>,
    /// Wire field: `integrationID`.
    #[serde(rename = "integrationID")]
    pub integration_id: IntegrationId,
    /// Wire field: `label`.
    #[serde(default, rename = "label", skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: CredentialValue,
    /// Wire field: `activate`.
    #[serde(default, rename = "activate", skip_serializing_if = "Option::is_none")]
    pub activate: Option<bool>,
}

/// Wire schema: `Credential.Entry`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialEntry {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: CredentialId,
    /// Wire field: `integrationID`.
    #[serde(rename = "integrationID")]
    pub integration_id: IntegrationId,
    /// Wire field: `label`.
    #[serde(rename = "label")]
    pub label: String,
    /// Wire field: `active`.
    #[serde(rename = "active")]
    pub active: bool,
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: CredentialValue,
}

/// Wire schema: `Event.ID`.
pub type EventId = String;

/// Wire schema: `Event.Seq`.
pub type EventSeq = i64;

/// Wire schema: `Event.VersionEncoded_c3ea984aceae`.
pub type EventVersionEncodedC3ea984aceae = f64;

/// Wire schema: `Event.VersionEncoded_c77c5abcb68d`.
pub type EventVersionEncodedC77c5abcb68d = f64;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum EventLogSyncedType {
    #[default]
    #[serde(rename = "log.synced")]
    LogSynced,
}

impl EventLogSyncedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::LogSynced => "log.synced",
        }
    }
}

/// Marker emitted once when a log read reaches its captured watermark. The reader holds every event committed at or below seq.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EventLogSynced {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: EventLogSyncedType,
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(default, rename = "seq", skip_serializing_if = "Option::is_none")]
    pub seq: Option<EventSeq>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FileDiffInfoStatus {
    #[serde(rename = "added")]
    Added,
    #[serde(rename = "deleted")]
    Deleted,
    #[serde(rename = "modified")]
    Modified,
}

impl FileDiffInfoStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Deleted => "deleted",
            Self::Modified => "modified",
        }
    }
}

/// Wire schema: `FileDiff.Info`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FileDiffInfo {
    /// Wire field: `file`.
    #[serde(rename = "file")]
    pub file: String,
    /// Wire field: `patch`.
    #[serde(rename = "patch")]
    pub patch: String,
    /// Wire field: `additions`.
    #[serde(rename = "additions")]
    pub additions: i64,
    /// Wire field: `deletions`.
    #[serde(rename = "deletions")]
    pub deletions: i64,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: FileDiffInfoStatus,
    /// Wire field: `more`.
    #[serde(default, rename = "more", skip_serializing_if = "Option::is_none")]
    pub more: Option<bool>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FileNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "FileNotFoundError")]
    FileNotFoundError,
}

impl FileNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FileNotFoundError => "FileNotFoundError",
        }
    }
}

/// Wire schema: `FileNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FileNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: FileNotFoundErrorEncodedTag,
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `RelativePath`.
pub type RelativePath = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FileSystemEntryType {
    #[serde(rename = "file")]
    File,
    #[serde(rename = "directory")]
    Directory,
}

impl FileSystemEntryType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Directory => "directory",
        }
    }
}

/// Wire schema: `FileSystem.Entry`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FileSystemEntry {
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: RelativePath,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FileSystemEntryType,
}

/// Wire schema: `FileSystem.Write`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FileSystemWrite {
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: AbsolutePath,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ForbiddenErrorEncodedTag {
    #[default]
    #[serde(rename = "ForbiddenError")]
    ForbiddenError,
}

impl ForbiddenErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ForbiddenError => "ForbiddenError",
        }
    }
}

/// Wire schema: `ForbiddenErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ForbiddenErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: ForbiddenErrorEncodedTag,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormValueVariant3 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl FormValueVariant3 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Wire schema: `Form.Value`.
/// Untagged union; serde matches variants in declared order (wire schema `Form.Value`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormValue {
    String(String),
    Number(f64),
    FormValueVariant3(FormValueVariant3),
    Boolean(bool),
    Array(Vec<String>),
}

/// Wire schema: `Form.Answer`.
pub type FormAnswer = std::collections::BTreeMap<String, FormValue>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormValue1Variant3 {
    #[serde(rename = "NaN")]
    NaN,
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
}

impl FormValue1Variant3 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NaN => "NaN",
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
        }
    }
}

/// Wire schema: `Form.Value_1`.
/// Untagged union; serde matches variants in declared order (wire schema `Form.Value_1`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormValue1 {
    String(String),
    Number(f64),
    FormValue1Variant3(FormValue1Variant3),
    Boolean(bool),
    Array(Vec<String>),
}

/// Wire schema: `Form.Answer_1`.
pub type FormAnswer1 = std::collections::BTreeMap<String, FormValue1>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormWhenOp {
    #[serde(rename = "eq")]
    Eq,
    #[serde(rename = "neq")]
    Neq,
}

impl FormWhenOp {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Neq => "neq",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormWhenValueVariant3 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl FormWhenValueVariant3 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormWhenValue`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormWhenValue {
    String(String),
    Number(f64),
    FormWhenValueVariant3(FormWhenValueVariant3),
    Boolean(bool),
}

/// Wire schema: `Form.When`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormWhen {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `op`.
    #[serde(rename = "op")]
    pub op: FormWhenOp,
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: FormWhenValue,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormBooleanFieldType {
    #[default]
    #[serde(rename = "boolean")]
    Boolean,
}

impl FormBooleanFieldType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Boolean => "boolean",
        }
    }
}

/// Wire schema: `Form.BooleanField`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormBooleanField {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `required`.
    #[serde(default, rename = "required", skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Wire field: `when`.
    #[serde(default, rename = "when", skip_serializing_if = "Option::is_none")]
    pub when: Option<Vec<FormWhen>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormBooleanFieldType,
    /// Wire field: `default`.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormWhen1Op {
    #[serde(rename = "eq")]
    Eq,
    #[serde(rename = "neq")]
    Neq,
}

impl FormWhen1Op {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Neq => "neq",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormWhen1ValueVariant3 {
    #[serde(rename = "NaN")]
    NaN,
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
}

impl FormWhen1ValueVariant3 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NaN => "NaN",
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormWhen1Value`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormWhen1Value {
    String(String),
    Number(f64),
    FormWhen1ValueVariant3(FormWhen1ValueVariant3),
    Boolean(bool),
}

/// Wire schema: `Form.When_1`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormWhen1 {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `op`.
    #[serde(rename = "op")]
    pub op: FormWhen1Op,
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: FormWhen1Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormBooleanField1Type {
    #[default]
    #[serde(rename = "boolean")]
    Boolean,
}

impl FormBooleanField1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Boolean => "boolean",
        }
    }
}

/// Wire schema: `Form.BooleanField_1`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormBooleanField1 {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `required`.
    #[serde(default, rename = "required", skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Wire field: `when`.
    #[serde(default, rename = "when", skip_serializing_if = "Option::is_none")]
    pub when: Option<Vec<FormWhen1>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormBooleanField1Type,
    /// Wire field: `default`.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default: Option<bool>,
}

/// Wire schema: `Form.ID`.
pub type FormId = String;

/// Wire schema: `Form.Metadata`.
pub type FormMetadata = std::collections::BTreeMap<String, serde_json::Value>;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormStringFieldType {
    #[default]
    #[serde(rename = "string")]
    String,
}

impl FormStringFieldType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::String => "string",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormStringFieldFormat {
    #[serde(rename = "email")]
    Email,
    #[serde(rename = "uri")]
    Uri,
    #[serde(rename = "date")]
    Date,
    #[serde(rename = "date-time")]
    DateTime,
}

impl FormStringFieldFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Email => "email",
            Self::Uri => "uri",
            Self::Date => "date",
            Self::DateTime => "date-time",
        }
    }
}

/// Wire schema: `Form.Option`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormOption {
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: String,
    /// Wire field: `label`.
    #[serde(rename = "label")]
    pub label: String,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Wire schema: `Form.StringField`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormStringField {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `required`.
    #[serde(default, rename = "required", skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Wire field: `when`.
    #[serde(default, rename = "when", skip_serializing_if = "Option::is_none")]
    pub when: Option<Vec<FormWhen>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormStringFieldType,
    /// Wire field: `format`.
    #[serde(default, rename = "format", skip_serializing_if = "Option::is_none")]
    pub format: Option<FormStringFieldFormat>,
    /// Wire field: `minLength`.
    #[serde(default, rename = "minLength", skip_serializing_if = "Option::is_none")]
    pub min_length: Option<i64>,
    /// Wire field: `maxLength`.
    #[serde(default, rename = "maxLength", skip_serializing_if = "Option::is_none")]
    pub max_length: Option<i64>,
    /// Wire field: `pattern`.
    #[serde(default, rename = "pattern", skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// Wire field: `placeholder`.
    #[serde(default, rename = "placeholder", skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// Wire field: `default`.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    /// Wire field: `options`.
    #[serde(default, rename = "options", skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<FormOption>>,
    /// Wire field: `custom`.
    #[serde(default, rename = "custom", skip_serializing_if = "Option::is_none")]
    pub custom: Option<bool>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormNumberFieldType {
    #[default]
    #[serde(rename = "number")]
    Number,
}

impl FormNumberFieldType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Number => "number",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormNumberFieldMinimumVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl FormNumberFieldMinimumVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormNumberFieldMinimum`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormNumberFieldMinimum {
    Number(f64),
    FormNumberFieldMinimumVariant2(FormNumberFieldMinimumVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormNumberFieldMaximumVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl FormNumberFieldMaximumVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormNumberFieldMaximum`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormNumberFieldMaximum {
    Number(f64),
    FormNumberFieldMaximumVariant2(FormNumberFieldMaximumVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormNumberFieldDefaultVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl FormNumberFieldDefaultVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormNumberFieldDefault`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormNumberFieldDefault {
    Number(f64),
    FormNumberFieldDefaultVariant2(FormNumberFieldDefaultVariant2),
}

/// Wire schema: `Form.NumberField`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormNumberField {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `required`.
    #[serde(default, rename = "required", skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Wire field: `when`.
    #[serde(default, rename = "when", skip_serializing_if = "Option::is_none")]
    pub when: Option<Vec<FormWhen>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormNumberFieldType,
    /// Wire field: `minimum`.
    #[serde(default, rename = "minimum", skip_serializing_if = "Option::is_none")]
    pub minimum: Option<FormNumberFieldMinimum>,
    /// Wire field: `maximum`.
    #[serde(default, rename = "maximum", skip_serializing_if = "Option::is_none")]
    pub maximum: Option<FormNumberFieldMaximum>,
    /// Wire field: `default`.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default: Option<FormNumberFieldDefault>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormIntegerFieldType {
    #[default]
    #[serde(rename = "integer")]
    Integer,
}

impl FormIntegerFieldType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Integer => "integer",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormIntegerFieldMinimumVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl FormIntegerFieldMinimumVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormIntegerFieldMinimum`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormIntegerFieldMinimum {
    Number(f64),
    FormIntegerFieldMinimumVariant2(FormIntegerFieldMinimumVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormIntegerFieldMaximumVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl FormIntegerFieldMaximumVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormIntegerFieldMaximum`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormIntegerFieldMaximum {
    Number(f64),
    FormIntegerFieldMaximumVariant2(FormIntegerFieldMaximumVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormIntegerFieldDefaultVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl FormIntegerFieldDefaultVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormIntegerFieldDefault`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormIntegerFieldDefault {
    Number(f64),
    FormIntegerFieldDefaultVariant2(FormIntegerFieldDefaultVariant2),
}

/// Wire schema: `Form.IntegerField`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormIntegerField {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `required`.
    #[serde(default, rename = "required", skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Wire field: `when`.
    #[serde(default, rename = "when", skip_serializing_if = "Option::is_none")]
    pub when: Option<Vec<FormWhen>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormIntegerFieldType,
    /// Wire field: `minimum`.
    #[serde(default, rename = "minimum", skip_serializing_if = "Option::is_none")]
    pub minimum: Option<FormIntegerFieldMinimum>,
    /// Wire field: `maximum`.
    #[serde(default, rename = "maximum", skip_serializing_if = "Option::is_none")]
    pub maximum: Option<FormIntegerFieldMaximum>,
    /// Wire field: `default`.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default: Option<FormIntegerFieldDefault>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormMultiselectFieldType {
    #[default]
    #[serde(rename = "multiselect")]
    Multiselect,
}

impl FormMultiselectFieldType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Multiselect => "multiselect",
        }
    }
}

/// Wire schema: `Form.MultiselectField`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormMultiselectField {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `required`.
    #[serde(default, rename = "required", skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Wire field: `when`.
    #[serde(default, rename = "when", skip_serializing_if = "Option::is_none")]
    pub when: Option<Vec<FormWhen>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormMultiselectFieldType,
    /// Wire field: `options`.
    #[serde(rename = "options")]
    pub options: Vec<FormOption>,
    /// Wire field: `minItems`.
    #[serde(default, rename = "minItems", skip_serializing_if = "Option::is_none")]
    pub min_items: Option<i64>,
    /// Wire field: `maxItems`.
    #[serde(default, rename = "maxItems", skip_serializing_if = "Option::is_none")]
    pub max_items: Option<i64>,
    /// Wire field: `custom`.
    #[serde(default, rename = "custom", skip_serializing_if = "Option::is_none")]
    pub custom: Option<bool>,
    /// Wire field: `default`.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default: Option<Vec<String>>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormExternalFieldType {
    #[default]
    #[serde(rename = "external")]
    External,
}

impl FormExternalFieldType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::External => "external",
        }
    }
}

/// Wire schema: `Form.ExternalField`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormExternalField {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormExternalFieldType,
    /// Wire field: `url`.
    #[serde(rename = "url")]
    pub url: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Wire schema: `Form.Field`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Form.Field`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormField {
    StringField(FormStringField),
    NumberField(FormNumberField),
    IntegerField(FormIntegerField),
    BooleanField(FormBooleanField),
    MultiselectField(FormMultiselectField),
    ExternalField(FormExternalField),
}

/// Wire schema: `Form.Fields`.
pub type FormFields = Vec<FormField>;

/// Wire schema: `Form.CreatePayload`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormCreatePayload {
    /// Wire field: `id`.
    #[serde(default, rename = "id", skip_serializing_if = "Option::is_none")]
    pub id: Option<FormId>,
    /// Wire field: `title`.
    #[serde(rename = "title")]
    pub title: String,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<FormMetadata>,
    /// Wire field: `fields`.
    #[serde(rename = "fields")]
    pub fields: FormFields,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormStateVariant1Status {
    #[default]
    #[serde(rename = "pending")]
    Pending,
}

impl FormStateVariant1Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormStateVariant1 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: FormStateVariant1Status,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormStateVariant2Status {
    #[default]
    #[serde(rename = "answered")]
    Answered,
}

impl FormStateVariant2Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Answered => "answered",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormStateVariant2 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: FormStateVariant2Status,
    /// Wire field: `answer`.
    #[serde(rename = "answer")]
    pub answer: FormAnswer,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormStateVariant3Status {
    #[default]
    #[serde(rename = "cancelled")]
    Cancelled,
}

impl FormStateVariant3Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormStateVariant3 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: FormStateVariant3Status,
    /// Wire field: `message`.
    #[serde(default, rename = "message", skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Wire schema: `Form.State`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Form.State`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormState {
    Pending(FormStateVariant1),
    Answered(FormStateVariant2),
    Cancelled(FormStateVariant3),
}

/// Wire schema: `Form.Detail`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormDetail {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: FormId,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: String,
    /// Wire field: `title`.
    #[serde(rename = "title")]
    pub title: String,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<FormMetadata>,
    /// Wire field: `fields`.
    #[serde(rename = "fields")]
    pub fields: FormFields,
    /// Wire field: `state`.
    #[serde(rename = "state")]
    pub state: FormState,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormStringField1Type {
    #[default]
    #[serde(rename = "string")]
    String,
}

impl FormStringField1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::String => "string",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormStringField1Format {
    #[serde(rename = "email")]
    Email,
    #[serde(rename = "uri")]
    Uri,
    #[serde(rename = "date")]
    Date,
    #[serde(rename = "date-time")]
    DateTime,
}

impl FormStringField1Format {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Email => "email",
            Self::Uri => "uri",
            Self::Date => "date",
            Self::DateTime => "date-time",
        }
    }
}

/// Wire schema: `Form.StringField_1`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormStringField1 {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `required`.
    #[serde(default, rename = "required", skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Wire field: `when`.
    #[serde(default, rename = "when", skip_serializing_if = "Option::is_none")]
    pub when: Option<Vec<FormWhen1>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormStringField1Type,
    /// Wire field: `format`.
    #[serde(default, rename = "format", skip_serializing_if = "Option::is_none")]
    pub format: Option<FormStringField1Format>,
    /// Wire field: `minLength`.
    #[serde(default, rename = "minLength", skip_serializing_if = "Option::is_none")]
    pub min_length: Option<i64>,
    /// Wire field: `maxLength`.
    #[serde(default, rename = "maxLength", skip_serializing_if = "Option::is_none")]
    pub max_length: Option<i64>,
    /// Wire field: `pattern`.
    #[serde(default, rename = "pattern", skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// Wire field: `placeholder`.
    #[serde(default, rename = "placeholder", skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// Wire field: `default`.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    /// Wire field: `options`.
    #[serde(default, rename = "options", skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<FormOption>>,
    /// Wire field: `custom`.
    #[serde(default, rename = "custom", skip_serializing_if = "Option::is_none")]
    pub custom: Option<bool>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormNumberField1Type {
    #[default]
    #[serde(rename = "number")]
    Number,
}

impl FormNumberField1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Number => "number",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormNumberField1MinimumVariant2 {
    #[serde(rename = "NaN")]
    NaN,
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
}

impl FormNumberField1MinimumVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NaN => "NaN",
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormNumberField1Minimum`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormNumberField1Minimum {
    Number(f64),
    FormNumberField1MinimumVariant2(FormNumberField1MinimumVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormNumberField1MaximumVariant2 {
    #[serde(rename = "NaN")]
    NaN,
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
}

impl FormNumberField1MaximumVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NaN => "NaN",
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormNumberField1Maximum`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormNumberField1Maximum {
    Number(f64),
    FormNumberField1MaximumVariant2(FormNumberField1MaximumVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormNumberField1DefaultVariant2 {
    #[serde(rename = "NaN")]
    NaN,
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
}

impl FormNumberField1DefaultVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NaN => "NaN",
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormNumberField1Default`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormNumberField1Default {
    Number(f64),
    FormNumberField1DefaultVariant2(FormNumberField1DefaultVariant2),
}

/// Wire schema: `Form.NumberField_1`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormNumberField1 {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `required`.
    #[serde(default, rename = "required", skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Wire field: `when`.
    #[serde(default, rename = "when", skip_serializing_if = "Option::is_none")]
    pub when: Option<Vec<FormWhen1>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormNumberField1Type,
    /// Wire field: `minimum`.
    #[serde(default, rename = "minimum", skip_serializing_if = "Option::is_none")]
    pub minimum: Option<FormNumberField1Minimum>,
    /// Wire field: `maximum`.
    #[serde(default, rename = "maximum", skip_serializing_if = "Option::is_none")]
    pub maximum: Option<FormNumberField1Maximum>,
    /// Wire field: `default`.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default: Option<FormNumberField1Default>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormIntegerField1Type {
    #[default]
    #[serde(rename = "integer")]
    Integer,
}

impl FormIntegerField1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Integer => "integer",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormIntegerField1MinimumVariant2 {
    #[serde(rename = "NaN")]
    NaN,
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
}

impl FormIntegerField1MinimumVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NaN => "NaN",
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormIntegerField1Minimum`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormIntegerField1Minimum {
    Number(f64),
    FormIntegerField1MinimumVariant2(FormIntegerField1MinimumVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormIntegerField1MaximumVariant2 {
    #[serde(rename = "NaN")]
    NaN,
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
}

impl FormIntegerField1MaximumVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NaN => "NaN",
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormIntegerField1Maximum`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormIntegerField1Maximum {
    Number(f64),
    FormIntegerField1MaximumVariant2(FormIntegerField1MaximumVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FormIntegerField1DefaultVariant2 {
    #[serde(rename = "NaN")]
    NaN,
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
}

impl FormIntegerField1DefaultVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NaN => "NaN",
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `FormIntegerField1Default`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormIntegerField1Default {
    Number(f64),
    FormIntegerField1DefaultVariant2(FormIntegerField1DefaultVariant2),
}

/// Wire schema: `Form.IntegerField_1`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormIntegerField1 {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `required`.
    #[serde(default, rename = "required", skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Wire field: `when`.
    #[serde(default, rename = "when", skip_serializing_if = "Option::is_none")]
    pub when: Option<Vec<FormWhen1>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormIntegerField1Type,
    /// Wire field: `minimum`.
    #[serde(default, rename = "minimum", skip_serializing_if = "Option::is_none")]
    pub minimum: Option<FormIntegerField1Minimum>,
    /// Wire field: `maximum`.
    #[serde(default, rename = "maximum", skip_serializing_if = "Option::is_none")]
    pub maximum: Option<FormIntegerField1Maximum>,
    /// Wire field: `default`.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default: Option<FormIntegerField1Default>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormMultiselectField1Type {
    #[default]
    #[serde(rename = "multiselect")]
    Multiselect,
}

impl FormMultiselectField1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Multiselect => "multiselect",
        }
    }
}

/// Wire schema: `Form.MultiselectField_1`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormMultiselectField1 {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `required`.
    #[serde(default, rename = "required", skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Wire field: `when`.
    #[serde(default, rename = "when", skip_serializing_if = "Option::is_none")]
    pub when: Option<Vec<FormWhen1>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormMultiselectField1Type,
    /// Wire field: `options`.
    #[serde(rename = "options")]
    pub options: Vec<FormOption>,
    /// Wire field: `minItems`.
    #[serde(default, rename = "minItems", skip_serializing_if = "Option::is_none")]
    pub min_items: Option<i64>,
    /// Wire field: `maxItems`.
    #[serde(default, rename = "maxItems", skip_serializing_if = "Option::is_none")]
    pub max_items: Option<i64>,
    /// Wire field: `custom`.
    #[serde(default, rename = "custom", skip_serializing_if = "Option::is_none")]
    pub custom: Option<bool>,
    /// Wire field: `default`.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default: Option<Vec<String>>,
}

/// Wire schema: `Form.Field_1`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Form.Field_1`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum FormField1 {
    StringField1(FormStringField1),
    NumberField1(FormNumberField1),
    IntegerField1(FormIntegerField1),
    BooleanField1(FormBooleanField1),
    MultiselectField1(FormMultiselectField1),
    ExternalField(FormExternalField),
}

/// Wire schema: `Form.Fields_1`.
pub type FormFields1 = Vec<FormField1>;

/// Wire schema: `Form.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: FormId,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: String,
    /// Wire field: `title`.
    #[serde(rename = "title")]
    pub title: String,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<FormMetadata>,
    /// Wire field: `fields`.
    #[serde(rename = "fields")]
    pub fields: FormFields,
}

/// Wire schema: `Form.Info_1`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormInfo1 {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: FormId,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: String,
    /// Wire field: `title`.
    #[serde(rename = "title")]
    pub title: String,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<FormMetadata>,
    /// Wire field: `fields`.
    #[serde(rename = "fields")]
    pub fields: FormFields1,
}

/// Wire schema: `Form.Reply`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormReply {
    /// Wire field: `answer`.
    #[serde(rename = "answer")]
    pub answer: FormAnswer,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormAlreadySettledErrorEncodedTag {
    #[default]
    #[serde(rename = "FormAlreadySettledError")]
    FormAlreadySettledError,
}

impl FormAlreadySettledErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FormAlreadySettledError => "FormAlreadySettledError",
        }
    }
}

/// Wire schema: `FormAlreadySettledErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormAlreadySettledErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: FormAlreadySettledErrorEncodedTag,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormInvalidAnswerErrorEncodedTag {
    #[default]
    #[serde(rename = "FormInvalidAnswerError")]
    FormInvalidAnswerError,
}

impl FormInvalidAnswerErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FormInvalidAnswerError => "FormInvalidAnswerError",
        }
    }
}

/// Wire schema: `FormInvalidAnswerErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormInvalidAnswerErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: FormInvalidAnswerErrorEncodedTag,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "FormNotFoundError")]
    FormNotFoundError,
}

impl FormNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FormNotFoundError => "FormNotFoundError",
        }
    }
}

/// Wire schema: `FormNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: FormNotFoundErrorEncodedTag,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateChoiceAnswerType {
    #[default]
    #[serde(rename = "choice")]
    Choice,
}

impl GenerateChoiceAnswerType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Choice => "choice",
        }
    }
}

/// Choice values are typed: true and "true" are different values
/// Untagged union; serde matches variants in declared order (wire schema `Generate.ChoiceValue`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum GenerateChoiceValue {
    String(String),
    Boolean(bool),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateChoiceAnswerProbabilitiesItem {
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: GenerateChoiceValue,
    /// Wire field: `probability`.
    #[serde(rename = "probability")]
    pub probability: f64,
}

/// Wire schema: `Generate.ChoiceAnswer`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateChoiceAnswer {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: GenerateChoiceAnswerType,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `choice`.
    #[serde(rename = "choice")]
    pub choice: GenerateChoiceValue,
    /// Wire field: `probabilities`.
    #[serde(rename = "probabilities")]
    pub probabilities: Vec<GenerateChoiceAnswerProbabilitiesItem>,
    /// Wire field: `confidence`.
    #[serde(rename = "confidence")]
    pub confidence: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateChoiceQuestionType {
    #[default]
    #[serde(rename = "choice")]
    Choice,
}

impl GenerateChoiceQuestionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Choice => "choice",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateChoiceQuestionChoicesItem {
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: GenerateChoiceValue,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Pick one value from a fixed set
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateChoiceQuestion {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: GenerateChoiceQuestionType,
    /// Unique within the request; echoed on the matching answer
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `instructions`.
    #[serde(rename = "instructions")]
    pub instructions: String,
    /// Wire field: `choices`.
    #[serde(rename = "choices")]
    pub choices: Vec<GenerateChoiceQuestionChoicesItem>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GeneratePredicateAnswerType {
    #[default]
    #[serde(rename = "predicate")]
    Predicate,
}

impl GeneratePredicateAnswerType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Predicate => "predicate",
        }
    }
}

/// Wire schema: `Generate.PredicateAnswer`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GeneratePredicateAnswer {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: GeneratePredicateAnswerType,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `probability`.
    #[serde(rename = "probability")]
    pub probability: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateScoreAnswerType {
    #[default]
    #[serde(rename = "score")]
    Score,
}

impl GenerateScoreAnswerType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Score => "score",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateScoreAnswerProbabilitiesItem {
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: i64,
    /// Wire field: `label`.
    #[serde(rename = "label")]
    pub label: String,
    /// Wire field: `probability`.
    #[serde(rename = "probability")]
    pub probability: f64,
}

/// Wire schema: `Generate.ScoreAnswer`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateScoreAnswer {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: GenerateScoreAnswerType,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Probability-weighted level index, so it can fall between levels
    #[serde(rename = "score")]
    pub score: f64,
    /// Wire field: `probabilities`.
    #[serde(rename = "probabilities")]
    pub probabilities: Vec<GenerateScoreAnswerProbabilitiesItem>,
    /// Wire field: `confidence`.
    #[serde(rename = "confidence")]
    pub confidence: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateErrorAnswerType {
    #[default]
    #[serde(rename = "error")]
    Error,
}

impl GenerateErrorAnswerType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Error => "error",
        }
    }
}

/// This one question has no answer; the other answers still came back
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateErrorAnswer {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: GenerateErrorAnswerType,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Why the question has no answer, for example refusal
    #[serde(rename = "reason")]
    pub reason: String,
    /// Wire field: `message`.
    #[serde(default, rename = "message", skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Wire schema: `Generate.DecisionAnswer`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Generate.DecisionAnswer`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum GenerateDecisionAnswer {
    PredicateAnswer(GeneratePredicateAnswer),
    ChoiceAnswer(GenerateChoiceAnswer),
    ScoreAnswer(GenerateScoreAnswer),
    ErrorAnswer(GenerateErrorAnswer),
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateDecisionFilePartType {
    #[default]
    #[serde(rename = "file")]
    File,
}

impl GenerateDecisionFilePartType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::File => "file",
        }
    }
}

/// Wire schema: `Prompt.Base64`.
pub type PromptBase64 = String;

/// Wire schema: `Generate.DecisionFilePart`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateDecisionFilePart {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: GenerateDecisionFilePartType,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PromptBase64,
    /// Wire field: `mime`.
    #[serde(rename = "mime")]
    pub mime: String,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateDecisionJsonPartType {
    #[default]
    #[serde(rename = "json")]
    Json,
}

impl GenerateDecisionJsonPartType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Json => "json",
        }
    }
}

/// Wire schema: `Generate.DecisionJsonPart`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateDecisionJsonPart {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: GenerateDecisionJsonPartType,
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateDecisionTextPartType {
    #[default]
    #[serde(rename = "text")]
    Text,
}

impl GenerateDecisionTextPartType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Text => "text",
        }
    }
}

/// Wire schema: `Generate.DecisionTextPart`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateDecisionTextPart {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: GenerateDecisionTextPartType,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
}

/// Wire schema: `Generate.DecisionPart`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Generate.DecisionPart`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum GenerateDecisionPart {
    DecisionTextPart(GenerateDecisionTextPart),
    DecisionJsonPart(GenerateDecisionJsonPart),
    DecisionFilePart(GenerateDecisionFilePart),
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GeneratePredicateQuestionType {
    #[default]
    #[serde(rename = "predicate")]
    Predicate,
}

impl GeneratePredicateQuestionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Predicate => "predicate",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GeneratePredicateQuestionCriteria {
    /// Wire field: `true`.
    #[serde(default, rename = "true", skip_serializing_if = "Option::is_none")]
    pub true_: Option<String>,
    /// Wire field: `false`.
    #[serde(default, rename = "false", skip_serializing_if = "Option::is_none")]
    pub false_: Option<String>,
}

/// The probability that a statement is true
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GeneratePredicateQuestion {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: GeneratePredicateQuestionType,
    /// Unique within the request; echoed on the matching answer
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `instructions`.
    #[serde(rename = "instructions")]
    pub instructions: String,
    /// Wire field: `criteria`.
    #[serde(default, rename = "criteria", skip_serializing_if = "Option::is_none")]
    pub criteria: Option<GeneratePredicateQuestionCriteria>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateScoreQuestionType {
    #[default]
    #[serde(rename = "score")]
    Score,
}

impl GenerateScoreQuestionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Score => "score",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateScoreQuestionLevelsItem {
    /// Wire field: `label`.
    #[serde(rename = "label")]
    pub label: String,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Place the input on ordered levels, lowest first
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateScoreQuestion {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: GenerateScoreQuestionType,
    /// Unique within the request; echoed on the matching answer
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `instructions`.
    #[serde(rename = "instructions")]
    pub instructions: String,
    /// Wire field: `levels`.
    #[serde(rename = "levels")]
    pub levels: Vec<GenerateScoreQuestionLevelsItem>,
}

/// Wire schema: `Generate.DecisionQuestion`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Generate.DecisionQuestion`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum GenerateDecisionQuestion {
    PredicateQuestion(GeneratePredicateQuestion),
    ChoiceQuestion(GenerateChoiceQuestion),
    ScoreQuestion(GenerateScoreQuestion),
}

/// Wire schema: `Generate.DecisionRequest`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateDecisionRequest {
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: ModelRef,
    /// The evidence every question is asked about, in order
    #[serde(rename = "input")]
    pub input: Vec<GenerateDecisionPart>,
    /// Question names must be unique; duplicates fail with InvalidRequestError
    #[serde(rename = "questions")]
    pub questions: Vec<GenerateDecisionQuestion>,
}

/// Wire schema: `Money.USD`.
pub type MoneyUsd = f64;

/// Token counts, when the provider reports them
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateUsage {
    /// Wire field: `input`.
    #[serde(default, rename = "input", skip_serializing_if = "Option::is_none")]
    pub input: Option<f64>,
    /// Wire field: `output`.
    #[serde(default, rename = "output", skip_serializing_if = "Option::is_none")]
    pub output: Option<f64>,
}

/// Provider-specific data the shared fields do not cover
pub type GenerateNative = std::collections::BTreeMap<String, serde_json::Value>;

/// Wire schema: `Generate.DecisionResult`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateDecisionResult {
    /// One answer per question, in question order
    #[serde(rename = "answers")]
    pub answers: Vec<GenerateDecisionAnswer>,
    /// Wire field: `cost`.
    #[serde(default, rename = "cost", skip_serializing_if = "Option::is_none")]
    pub cost: Option<MoneyUsd>,
    /// Wire field: `tokens`.
    #[serde(default, rename = "tokens", skip_serializing_if = "Option::is_none")]
    pub tokens: Option<GenerateUsage>,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<GenerateNative>,
}

/// Wire schema: `Generate.File`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateFile {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PromptBase64,
    /// Wire field: `mime`.
    #[serde(rename = "mime")]
    pub mime: String,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Aspect ratio as width:height, for example 16:9
pub type GenerateImageAspect = String;

/// Wire schema: `Generate.ImageFile`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateImageFile {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PromptBase64,
    /// Wire field: `mime`.
    #[serde(rename = "mime")]
    pub mime: String,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateImageOutputType {
    #[default]
    #[serde(rename = "image")]
    Image,
}

impl GenerateImageOutputType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Image => "image",
        }
    }
}

/// Wire schema: `Generate.ImageOutput`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateImageOutput {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: GenerateImageOutputType,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PromptBase64,
    /// Wire field: `mime`.
    #[serde(rename = "mime")]
    pub mime: String,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum GenerateImageResolutionVariant1 {
    #[serde(rename = "1K")]
    X1K,
    #[serde(rename = "2K")]
    X2K,
    #[serde(rename = "4K")]
    X4K,
}

impl GenerateImageResolutionVariant1 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::X1K => "1K",
            Self::X2K => "2K",
            Self::X4K => "4K",
        }
    }
}

/// Size tier such as 1K, 2K or 4K; 1K is about as many pixels as 1024x1024 at the requested aspect
/// Untagged union; serde matches variants in declared order (wire schema `Generate.ImageResolution`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum GenerateImageResolution {
    GenerateImageResolutionVariant1(GenerateImageResolutionVariant1),
    String(String),
}

/// Wire schema: `Generate.ImageRequest`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateImageRequest {
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: ModelRef,
    /// Wire field: `prompt`.
    #[serde(rename = "prompt")]
    pub prompt: String,
    /// Wire field: `images`.
    #[serde(default, rename = "images", skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<GenerateFile>>,
    /// Wire field: `n`.
    #[serde(default, rename = "n", skip_serializing_if = "Option::is_none")]
    pub n: Option<i64>,
    /// Wire field: `aspect`.
    #[serde(default, rename = "aspect", skip_serializing_if = "Option::is_none")]
    pub aspect: Option<GenerateImageAspect>,
    /// Wire field: `resolution`.
    #[serde(default, rename = "resolution", skip_serializing_if = "Option::is_none")]
    pub resolution: Option<GenerateImageResolution>,
}

/// Wire schema: `Generate.ImageResult`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateImageResult {
    /// Wire field: `images`.
    #[serde(rename = "images")]
    pub images: Vec<GenerateImageOutput>,
    /// Wire field: `cost`.
    #[serde(default, rename = "cost", skip_serializing_if = "Option::is_none")]
    pub cost: Option<MoneyUsd>,
    /// Wire field: `tokens`.
    #[serde(default, rename = "tokens", skip_serializing_if = "Option::is_none")]
    pub tokens: Option<GenerateUsage>,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<GenerateNative>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateVideoAspectVariant2 {
    #[default]
    #[serde(rename = "auto")]
    Auto,
}

impl GenerateVideoAspectVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
        }
    }
}

/// Aspect ratio as width:height, or auto to follow the start image
/// Untagged union; serde matches variants in declared order (wire schema `Generate.VideoAspect`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum GenerateVideoAspect {
    ImageAspect(GenerateImageAspect),
    GenerateVideoAspectVariant2(GenerateVideoAspectVariant2),
}

/// Wire schema: `Generate.VideoID`.
pub type GenerateVideoId = String;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateVideoCompletedStatus {
    #[default]
    #[serde(rename = "completed")]
    Completed,
}

impl GenerateVideoCompletedStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Completed => "completed",
        }
    }
}

/// Wire schema: `Generate.VideoCompleted`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateVideoCompleted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: GenerateVideoId,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: GenerateVideoCompletedStatus,
    /// The finished videos, usually one. Read each with GET /api/experimental/blob/:id
    #[serde(rename = "blobs")]
    pub blobs: Vec<BlobInfo>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateVideoErrorStatus {
    #[default]
    #[serde(rename = "error")]
    Error,
}

impl GenerateVideoErrorStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Error => "error",
        }
    }
}

/// failed: the provider failed the job. cancelled: the provider cancelled it. expired: the provider expired it. unknown: the provider gave no result in time
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum GenerateVideoErrorReason {
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "unknown")]
    Unknown,
}

impl GenerateVideoErrorReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
            Self::Unknown => "unknown",
        }
    }
}

/// Wire schema: `Generate.VideoError`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateVideoError {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: GenerateVideoId,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: GenerateVideoErrorStatus,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: String,
    /// Wire field: `reason`.
    #[serde(rename = "reason")]
    pub reason: GenerateVideoErrorReason,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GenerateVideoRunningStatus {
    #[default]
    #[serde(rename = "running")]
    Running,
}

impl GenerateVideoRunningStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
        }
    }
}

/// Wire schema: `Generate.VideoRunning`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateVideoRunning {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: GenerateVideoId,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: GenerateVideoRunningStatus,
}

/// Wire schema: `Generate.VideoJob`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Generate.VideoJob`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum GenerateVideoJob {
    VideoRunning(GenerateVideoRunning),
    VideoCompleted(GenerateVideoCompleted),
    VideoError(GenerateVideoError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum GenerateVideoResolutionVariant1 {
    #[serde(rename = "480p")]
    X480p,
    #[serde(rename = "720p")]
    X720p,
    #[serde(rename = "1080p")]
    X1080p,
    #[serde(rename = "4k")]
    X4k,
}

impl GenerateVideoResolutionVariant1 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::X480p => "480p",
            Self::X720p => "720p",
            Self::X1080p => "1080p",
            Self::X4k => "4k",
        }
    }
}

/// Wire schema: `Generate.VideoResolution`.
/// Untagged union; serde matches variants in declared order (wire schema `Generate.VideoResolution`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum GenerateVideoResolution {
    GenerateVideoResolutionVariant1(GenerateVideoResolutionVariant1),
    String(String),
}

/// Wire schema: `Generate.VideoRequest`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateVideoRequest {
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: ModelRef,
    /// Wire field: `prompt`.
    #[serde(rename = "prompt")]
    pub prompt: String,
    /// Wire field: `start`.
    #[serde(default, rename = "start", skip_serializing_if = "Option::is_none")]
    pub start: Option<GenerateImageFile>,
    /// Wire field: `end`.
    #[serde(default, rename = "end", skip_serializing_if = "Option::is_none")]
    pub end: Option<GenerateImageFile>,
    /// Wire field: `references`.
    #[serde(default, rename = "references", skip_serializing_if = "Option::is_none")]
    pub references: Option<Vec<GenerateFile>>,
    /// Wire field: `duration`.
    #[serde(default, rename = "duration", skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Wire field: `aspect`.
    #[serde(default, rename = "aspect", skip_serializing_if = "Option::is_none")]
    pub aspect: Option<GenerateVideoAspect>,
    /// Wire field: `resolution`.
    #[serde(default, rename = "resolution", skip_serializing_if = "Option::is_none")]
    pub resolution: Option<GenerateVideoResolution>,
    /// Wire field: `sound`.
    #[serde(default, rename = "sound", skip_serializing_if = "Option::is_none")]
    pub sound: Option<bool>,
}

/// Wire schema: `GenerateDecisionsResponse`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateDecisionsResponse {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: GenerateDecisionResult,
}

/// Wire schema: `GenerateImageResponse`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateImageResponse {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: GenerateImageResult,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateTextResponseData {
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
}

/// Wire schema: `GenerateTextResponse`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateTextResponse {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: GenerateTextResponseData,
}

/// Wire schema: `GenerateVideoCreateResponse`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateVideoCreateResponse {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: GenerateVideoRunning,
}

/// Wire schema: `GenerateVideoGetResponse`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GenerateVideoGetResponse {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: GenerateVideoJob,
}

/// Wire schema: `Instruction.Hash`.
pub type InstructionHash = String;

/// Wire schema: `Instruction.Key`.
pub type InstructionKey = String;

/// Instruction entry key (lowercase alphanumerics plus . _ -)
pub type InstructionEntryKey = String;

/// Wire schema: `InstructionEntry.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InstructionEntryInfo {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: InstructionEntryKey,
    /// JSON value attached to the session's instructions
    #[serde(rename = "value")]
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InstructionEntrySnapshotItem {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: InstructionEntryKey,
    /// JSON value attached to the session's instructions
    #[serde(rename = "value")]
    pub value: serde_json::Value,
    /// Wire field: `removed`.
    #[serde(rename = "removed")]
    pub removed: bool,
}

/// Wire schema: `InstructionEntry.Snapshot`.
pub type InstructionEntrySnapshot = Vec<InstructionEntrySnapshotItem>;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum InstructionEntryValueTooLargeErrorEncodedTag {
    #[default]
    #[serde(rename = "InstructionEntryValueTooLargeError")]
    InstructionEntryValueTooLargeError,
}

impl InstructionEntryValueTooLargeErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InstructionEntryValueTooLargeError => "InstructionEntryValueTooLargeError",
        }
    }
}

/// Wire schema: `InstructionEntryValueTooLargeErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InstructionEntryValueTooLargeErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: InstructionEntryValueTooLargeErrorEncodedTag,
    /// Wire field: `actualBytes`.
    #[serde(rename = "actualBytes")]
    pub actual_bytes: i64,
    /// Wire field: `maxBytes`.
    #[serde(rename = "maxBytes")]
    pub max_bytes: i64,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `Integration.AttemptID`.
pub type IntegrationAttemptId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationAttemptEncodedMode {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "code")]
    Code,
}

impl IntegrationAttemptEncodedMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Code => "code",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationAttemptEncodedTimeCreatedVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationAttemptEncodedTimeCreatedVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationAttemptEncodedTimeCreated`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationAttemptEncodedTimeCreated {
    Number(f64),
    IntegrationAttemptEncodedTimeCreatedVariant2(IntegrationAttemptEncodedTimeCreatedVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationAttemptEncodedTimeExpiresVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationAttemptEncodedTimeExpiresVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationAttemptEncodedTimeExpires`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationAttemptEncodedTimeExpires {
    Number(f64),
    IntegrationAttemptEncodedTimeExpiresVariant2(IntegrationAttemptEncodedTimeExpiresVariant2),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationAttemptEncodedTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: IntegrationAttemptEncodedTimeCreated,
    /// Wire field: `expires`.
    #[serde(rename = "expires")]
    pub expires: IntegrationAttemptEncodedTimeExpires,
}

/// Wire schema: `Integration.AttemptEncoded`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationAttemptEncoded {
    /// Wire field: `attemptID`.
    #[serde(rename = "attemptID")]
    pub attempt_id: IntegrationAttemptId,
    /// Wire field: `url`.
    #[serde(rename = "url")]
    pub url: String,
    /// Wire field: `instructions`.
    #[serde(rename = "instructions")]
    pub instructions: String,
    /// Wire field: `mode`.
    #[serde(rename = "mode")]
    pub mode: IntegrationAttemptEncodedMode,
    /// Wire field: `paste`.
    #[serde(default, rename = "paste", skip_serializing_if = "Option::is_none")]
    pub paste: Option<bool>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: IntegrationAttemptEncodedTime,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationAttemptStatusVariant1Status {
    #[default]
    #[serde(rename = "pending")]
    Pending,
}

impl IntegrationAttemptStatusVariant1Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationAttemptStatusVariant1TimeCreatedVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationAttemptStatusVariant1TimeCreatedVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationAttemptStatusVariant1TimeCreated`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationAttemptStatusVariant1TimeCreated {
    Number(f64),
    IntegrationAttemptStatusVariant1TimeCreatedVariant2(
        IntegrationAttemptStatusVariant1TimeCreatedVariant2,
    ),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationAttemptStatusVariant1TimeExpiresVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationAttemptStatusVariant1TimeExpiresVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationAttemptStatusVariant1TimeExpires`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationAttemptStatusVariant1TimeExpires {
    Number(f64),
    IntegrationAttemptStatusVariant1TimeExpiresVariant2(
        IntegrationAttemptStatusVariant1TimeExpiresVariant2,
    ),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationAttemptStatusVariant1Time {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: IntegrationAttemptStatusVariant1TimeCreated,
    /// Wire field: `expires`.
    #[serde(rename = "expires")]
    pub expires: IntegrationAttemptStatusVariant1TimeExpires,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationAttemptStatusVariant1 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: IntegrationAttemptStatusVariant1Status,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: IntegrationAttemptStatusVariant1Time,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationAttemptStatusVariant2Status {
    #[default]
    #[serde(rename = "complete")]
    Complete,
}

impl IntegrationAttemptStatusVariant2Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Complete => "complete",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationAttemptStatusVariant2TimeCreatedVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationAttemptStatusVariant2TimeCreatedVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationAttemptStatusVariant2TimeCreated`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationAttemptStatusVariant2TimeCreated {
    Number(f64),
    IntegrationAttemptStatusVariant2TimeCreatedVariant2(
        IntegrationAttemptStatusVariant2TimeCreatedVariant2,
    ),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationAttemptStatusVariant2TimeExpiresVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationAttemptStatusVariant2TimeExpiresVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationAttemptStatusVariant2TimeExpires`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationAttemptStatusVariant2TimeExpires {
    Number(f64),
    IntegrationAttemptStatusVariant2TimeExpiresVariant2(
        IntegrationAttemptStatusVariant2TimeExpiresVariant2,
    ),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationAttemptStatusVariant2Time {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: IntegrationAttemptStatusVariant2TimeCreated,
    /// Wire field: `expires`.
    #[serde(rename = "expires")]
    pub expires: IntegrationAttemptStatusVariant2TimeExpires,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationAttemptStatusVariant2 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: IntegrationAttemptStatusVariant2Status,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: IntegrationAttemptStatusVariant2Time,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationAttemptStatusVariant3Status {
    #[default]
    #[serde(rename = "failed")]
    Failed,
}

impl IntegrationAttemptStatusVariant3Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationAttemptStatusVariant3TimeCreatedVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationAttemptStatusVariant3TimeCreatedVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationAttemptStatusVariant3TimeCreated`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationAttemptStatusVariant3TimeCreated {
    Number(f64),
    IntegrationAttemptStatusVariant3TimeCreatedVariant2(
        IntegrationAttemptStatusVariant3TimeCreatedVariant2,
    ),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationAttemptStatusVariant3TimeExpiresVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationAttemptStatusVariant3TimeExpiresVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationAttemptStatusVariant3TimeExpires`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationAttemptStatusVariant3TimeExpires {
    Number(f64),
    IntegrationAttemptStatusVariant3TimeExpiresVariant2(
        IntegrationAttemptStatusVariant3TimeExpiresVariant2,
    ),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationAttemptStatusVariant3Time {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: IntegrationAttemptStatusVariant3TimeCreated,
    /// Wire field: `expires`.
    #[serde(rename = "expires")]
    pub expires: IntegrationAttemptStatusVariant3TimeExpires,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationAttemptStatusVariant3 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: IntegrationAttemptStatusVariant3Status,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: IntegrationAttemptStatusVariant3Time,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationAttemptStatusVariant4Status {
    #[default]
    #[serde(rename = "expired")]
    Expired,
}

impl IntegrationAttemptStatusVariant4Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Expired => "expired",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationAttemptStatusVariant4TimeCreatedVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationAttemptStatusVariant4TimeCreatedVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationAttemptStatusVariant4TimeCreated`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationAttemptStatusVariant4TimeCreated {
    Number(f64),
    IntegrationAttemptStatusVariant4TimeCreatedVariant2(
        IntegrationAttemptStatusVariant4TimeCreatedVariant2,
    ),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationAttemptStatusVariant4TimeExpiresVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationAttemptStatusVariant4TimeExpiresVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationAttemptStatusVariant4TimeExpires`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationAttemptStatusVariant4TimeExpires {
    Number(f64),
    IntegrationAttemptStatusVariant4TimeExpiresVariant2(
        IntegrationAttemptStatusVariant4TimeExpiresVariant2,
    ),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationAttemptStatusVariant4Time {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: IntegrationAttemptStatusVariant4TimeCreated,
    /// Wire field: `expires`.
    #[serde(rename = "expires")]
    pub expires: IntegrationAttemptStatusVariant4TimeExpires,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationAttemptStatusVariant4 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: IntegrationAttemptStatusVariant4Status,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: IntegrationAttemptStatusVariant4Time,
}

/// Wire schema: `Integration.AttemptStatus`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Integration.AttemptStatus`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationAttemptStatus {
    Pending(IntegrationAttemptStatusVariant1),
    Complete(IntegrationAttemptStatusVariant2),
    Failed(IntegrationAttemptStatusVariant3),
    Expired(IntegrationAttemptStatusVariant4),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationCommandAttemptTimeCreatedVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationCommandAttemptTimeCreatedVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationCommandAttemptTimeCreated`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationCommandAttemptTimeCreated {
    Number(f64),
    IntegrationCommandAttemptTimeCreatedVariant2(IntegrationCommandAttemptTimeCreatedVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationCommandAttemptTimeExpiresVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationCommandAttemptTimeExpiresVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationCommandAttemptTimeExpires`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationCommandAttemptTimeExpires {
    Number(f64),
    IntegrationCommandAttemptTimeExpiresVariant2(IntegrationCommandAttemptTimeExpiresVariant2),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandAttemptTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: IntegrationCommandAttemptTimeCreated,
    /// Wire field: `expires`.
    #[serde(rename = "expires")]
    pub expires: IntegrationCommandAttemptTimeExpires,
}

/// Wire schema: `Integration.CommandAttempt`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandAttempt {
    /// Wire field: `attemptID`.
    #[serde(rename = "attemptID")]
    pub attempt_id: IntegrationAttemptId,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: IntegrationCommandAttemptTime,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationCommandAttemptStatusVariant1Status {
    #[default]
    #[serde(rename = "pending")]
    Pending,
}

impl IntegrationCommandAttemptStatusVariant1Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationCommandAttemptStatusVariant1TimeCreatedVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationCommandAttemptStatusVariant1TimeCreatedVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationCommandAttemptStatusVariant1TimeCreated`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationCommandAttemptStatusVariant1TimeCreated {
    Number(f64),
    IntegrationCommandAttemptStatusVariant1TimeCreatedVariant2(
        IntegrationCommandAttemptStatusVariant1TimeCreatedVariant2,
    ),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationCommandAttemptStatusVariant1TimeExpiresVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationCommandAttemptStatusVariant1TimeExpiresVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationCommandAttemptStatusVariant1TimeExpires`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationCommandAttemptStatusVariant1TimeExpires {
    Number(f64),
    IntegrationCommandAttemptStatusVariant1TimeExpiresVariant2(
        IntegrationCommandAttemptStatusVariant1TimeExpiresVariant2,
    ),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandAttemptStatusVariant1Time {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: IntegrationCommandAttemptStatusVariant1TimeCreated,
    /// Wire field: `expires`.
    #[serde(rename = "expires")]
    pub expires: IntegrationCommandAttemptStatusVariant1TimeExpires,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandAttemptStatusVariant1 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: IntegrationCommandAttemptStatusVariant1Status,
    /// Wire field: `message`.
    #[serde(default, rename = "message", skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: IntegrationCommandAttemptStatusVariant1Time,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationCommandAttemptStatusVariant2Status {
    #[default]
    #[serde(rename = "complete")]
    Complete,
}

impl IntegrationCommandAttemptStatusVariant2Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Complete => "complete",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationCommandAttemptStatusVariant2TimeCreatedVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationCommandAttemptStatusVariant2TimeCreatedVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationCommandAttemptStatusVariant2TimeCreated`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationCommandAttemptStatusVariant2TimeCreated {
    Number(f64),
    IntegrationCommandAttemptStatusVariant2TimeCreatedVariant2(
        IntegrationCommandAttemptStatusVariant2TimeCreatedVariant2,
    ),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationCommandAttemptStatusVariant2TimeExpiresVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationCommandAttemptStatusVariant2TimeExpiresVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationCommandAttemptStatusVariant2TimeExpires`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationCommandAttemptStatusVariant2TimeExpires {
    Number(f64),
    IntegrationCommandAttemptStatusVariant2TimeExpiresVariant2(
        IntegrationCommandAttemptStatusVariant2TimeExpiresVariant2,
    ),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandAttemptStatusVariant2Time {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: IntegrationCommandAttemptStatusVariant2TimeCreated,
    /// Wire field: `expires`.
    #[serde(rename = "expires")]
    pub expires: IntegrationCommandAttemptStatusVariant2TimeExpires,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandAttemptStatusVariant2 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: IntegrationCommandAttemptStatusVariant2Status,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: IntegrationCommandAttemptStatusVariant2Time,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationCommandAttemptStatusVariant3Status {
    #[default]
    #[serde(rename = "failed")]
    Failed,
}

impl IntegrationCommandAttemptStatusVariant3Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationCommandAttemptStatusVariant3TimeCreatedVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationCommandAttemptStatusVariant3TimeCreatedVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationCommandAttemptStatusVariant3TimeCreated`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationCommandAttemptStatusVariant3TimeCreated {
    Number(f64),
    IntegrationCommandAttemptStatusVariant3TimeCreatedVariant2(
        IntegrationCommandAttemptStatusVariant3TimeCreatedVariant2,
    ),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationCommandAttemptStatusVariant3TimeExpiresVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationCommandAttemptStatusVariant3TimeExpiresVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationCommandAttemptStatusVariant3TimeExpires`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationCommandAttemptStatusVariant3TimeExpires {
    Number(f64),
    IntegrationCommandAttemptStatusVariant3TimeExpiresVariant2(
        IntegrationCommandAttemptStatusVariant3TimeExpiresVariant2,
    ),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandAttemptStatusVariant3Time {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: IntegrationCommandAttemptStatusVariant3TimeCreated,
    /// Wire field: `expires`.
    #[serde(rename = "expires")]
    pub expires: IntegrationCommandAttemptStatusVariant3TimeExpires,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandAttemptStatusVariant3 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: IntegrationCommandAttemptStatusVariant3Status,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: IntegrationCommandAttemptStatusVariant3Time,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationCommandAttemptStatusVariant4Status {
    #[default]
    #[serde(rename = "expired")]
    Expired,
}

impl IntegrationCommandAttemptStatusVariant4Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Expired => "expired",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationCommandAttemptStatusVariant4TimeCreatedVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationCommandAttemptStatusVariant4TimeCreatedVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationCommandAttemptStatusVariant4TimeCreated`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationCommandAttemptStatusVariant4TimeCreated {
    Number(f64),
    IntegrationCommandAttemptStatusVariant4TimeCreatedVariant2(
        IntegrationCommandAttemptStatusVariant4TimeCreatedVariant2,
    ),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IntegrationCommandAttemptStatusVariant4TimeExpiresVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl IntegrationCommandAttemptStatusVariant4TimeExpiresVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `IntegrationCommandAttemptStatusVariant4TimeExpires`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationCommandAttemptStatusVariant4TimeExpires {
    Number(f64),
    IntegrationCommandAttemptStatusVariant4TimeExpiresVariant2(
        IntegrationCommandAttemptStatusVariant4TimeExpiresVariant2,
    ),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandAttemptStatusVariant4Time {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: IntegrationCommandAttemptStatusVariant4TimeCreated,
    /// Wire field: `expires`.
    #[serde(rename = "expires")]
    pub expires: IntegrationCommandAttemptStatusVariant4TimeExpires,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandAttemptStatusVariant4 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: IntegrationCommandAttemptStatusVariant4Status,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: IntegrationCommandAttemptStatusVariant4Time,
}

/// Wire schema: `Integration.CommandAttemptStatus`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Integration.CommandAttemptStatus`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationCommandAttemptStatus {
    Pending(IntegrationCommandAttemptStatusVariant1),
    Complete(IntegrationCommandAttemptStatusVariant2),
    Failed(IntegrationCommandAttemptStatusVariant3),
    Expired(IntegrationCommandAttemptStatusVariant4),
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationCommandMethodType {
    #[default]
    #[serde(rename = "command")]
    Command,
}

impl IntegrationCommandMethodType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Command => "command",
        }
    }
}

/// Wire schema: `Integration.CommandMethod`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandMethod {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: IntegrationMethodId,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: IntegrationCommandMethodType,
    /// Wire field: `label`.
    #[serde(rename = "label")]
    pub label: String,
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: Vec<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationEnvMethodType {
    #[default]
    #[serde(rename = "env")]
    Env,
}

impl IntegrationEnvMethodType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Env => "env",
        }
    }
}

/// Wire schema: `Integration.EnvMethod`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationEnvMethod {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: IntegrationEnvMethodType,
    /// Wire field: `names`.
    #[serde(rename = "names")]
    pub names: Vec<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationExternalMethodType {
    #[default]
    #[serde(rename = "external")]
    External,
}

impl IntegrationExternalMethodType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::External => "external",
        }
    }
}

/// Wire schema: `Integration.ExternalMethod`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationExternalMethod {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: IntegrationMethodId,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: IntegrationExternalMethodType,
    /// Wire field: `label`.
    #[serde(rename = "label")]
    pub label: String,
    /// Wire field: `form`.
    #[serde(default, rename = "form", skip_serializing_if = "Option::is_none")]
    pub form: Option<FormFields>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationOAuthMethodType {
    #[default]
    #[serde(rename = "oauth")]
    Oauth,
}

impl IntegrationOAuthMethodType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Oauth => "oauth",
        }
    }
}

/// Wire schema: `Integration.OAuthMethod`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationOAuthMethod {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: IntegrationMethodId,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: IntegrationOAuthMethodType,
    /// Wire field: `label`.
    #[serde(rename = "label")]
    pub label: String,
    /// Wire field: `form`.
    #[serde(default, rename = "form", skip_serializing_if = "Option::is_none")]
    pub form: Option<FormFields>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationKeyMethodType {
    #[default]
    #[serde(rename = "key")]
    Key,
}

impl IntegrationKeyMethodType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Key => "key",
        }
    }
}

/// Wire schema: `Integration.KeyMethod`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationKeyMethod {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: IntegrationKeyMethodType,
    /// Wire field: `label`.
    #[serde(default, rename = "label", skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Wire field: `form`.
    #[serde(default, rename = "form", skip_serializing_if = "Option::is_none")]
    pub form: Option<FormFields>,
}

/// Wire schema: `Integration.Method`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Integration.Method`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntegrationMethod {
    OAuthMethod(IntegrationOAuthMethod),
    CommandMethod(IntegrationCommandMethod),
    KeyMethod(IntegrationKeyMethod),
    ExternalMethod(IntegrationExternalMethod),
    EnvMethod(IntegrationEnvMethod),
}

/// Wire schema: `Integration.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: IntegrationId,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `methods`.
    #[serde(rename = "methods")]
    pub methods: Vec<IntegrationMethod>,
    /// Wire field: `connections`.
    #[serde(rename = "connections")]
    pub connections: Vec<ConnectionInfo>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationAttemptNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "IntegrationAttemptNotFoundError")]
    IntegrationAttemptNotFoundError,
}

impl IntegrationAttemptNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::IntegrationAttemptNotFoundError => "IntegrationAttemptNotFoundError",
        }
    }
}

/// Wire schema: `IntegrationAttemptNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationAttemptNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: IntegrationAttemptNotFoundErrorEncodedTag,
    /// Wire field: `integrationID`.
    #[serde(rename = "integrationID")]
    pub integration_id: String,
    /// Wire field: `attemptID`.
    #[serde(rename = "attemptID")]
    pub attempt_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationMethodNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "IntegrationMethodNotFoundError")]
    IntegrationMethodNotFoundError,
}

impl IntegrationMethodNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::IntegrationMethodNotFoundError => "IntegrationMethodNotFoundError",
        }
    }
}

/// Wire schema: `IntegrationMethodNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationMethodNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: IntegrationMethodNotFoundErrorEncodedTag,
    /// Wire field: `integrationID`.
    #[serde(rename = "integrationID")]
    pub integration_id: String,
    /// Wire field: `methodID`.
    #[serde(rename = "methodID")]
    pub method_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "IntegrationNotFoundError")]
    IntegrationNotFoundError,
}

impl IntegrationNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::IntegrationNotFoundError => "IntegrationNotFoundError",
        }
    }
}

/// Wire schema: `IntegrationNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: IntegrationNotFoundErrorEncodedTag,
    /// Wire field: `integrationID`.
    #[serde(rename = "integrationID")]
    pub integration_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum InvalidCursorErrorEncodedTag {
    #[default]
    #[serde(rename = "InvalidCursorError")]
    InvalidCursorError,
}

impl InvalidCursorErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InvalidCursorError => "InvalidCursorError",
        }
    }
}

/// Wire schema: `InvalidCursorErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InvalidCursorErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: InvalidCursorErrorEncodedTag,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum InvalidRequestErrorEncodedTag {
    #[default]
    #[serde(rename = "InvalidRequestError")]
    InvalidRequestError,
}

impl InvalidRequestErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InvalidRequestError => "InvalidRequestError",
        }
    }
}

/// Wire schema: `InvalidRequestErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InvalidRequestErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: InvalidRequestErrorEncodedTag,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `kind`.
    #[serde(default, rename = "kind", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Wire field: `field`.
    #[serde(default, rename = "field", skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum JobCodeModeKind {
    #[default]
    #[serde(rename = "codemode")]
    Codemode,
}

impl JobCodeModeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Codemode => "codemode",
        }
    }
}

/// Wire schema: `Job.Status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum JobStatus {
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "cancelled")]
    Cancelled,
}

impl JobStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Error => "error",
            Self::Cancelled => "cancelled",
        }
    }
}

/// Wire schema: `Job.Time`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct JobTime {
    /// Start time in milliseconds since the Unix epoch
    #[serde(rename = "started")]
    pub started: f64,
    /// Wire field: `completed`.
    #[serde(default, rename = "completed", skip_serializing_if = "Option::is_none")]
    pub completed: Option<f64>,
}

/// Wire schema: `Job.CodeMode`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct JobCodeMode {
    /// Wire field: `kind`.
    #[serde(rename = "kind")]
    pub kind: JobCodeModeKind,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: JobStatus,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: JobTime,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum JobImageKind {
    #[default]
    #[serde(rename = "image")]
    Image,
}

impl JobImageKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Image => "image",
        }
    }
}

/// Wire schema: `Job.Image`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct JobImage {
    /// Wire field: `kind`.
    #[serde(rename = "kind")]
    pub kind: JobImageKind,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: JobStatus,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: JobTime,
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: String,
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum JobShellKind {
    #[default]
    #[serde(rename = "shell")]
    Shell,
}

impl JobShellKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Shell => "shell",
        }
    }
}

/// Wire schema: `Job.Shell`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct JobShell {
    /// Wire field: `kind`.
    #[serde(rename = "kind")]
    pub kind: JobShellKind,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: JobStatus,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: JobTime,
    /// Wire field: `shellID`.
    #[serde(rename = "shellID")]
    pub shell_id: String,
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum JobSubagentKind {
    #[default]
    #[serde(rename = "subagent")]
    Subagent,
}

impl JobSubagentKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Subagent => "subagent",
        }
    }
}

/// Wire schema: `Job.Subagent`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct JobSubagent {
    /// Wire field: `kind`.
    #[serde(rename = "kind")]
    pub kind: JobSubagentKind,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: JobStatus,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: JobTime,
    /// Wire field: `childSessionID`.
    #[serde(rename = "childSessionID")]
    pub child_session_id: SessionId,
    /// Wire field: `agent`.
    #[serde(rename = "agent")]
    pub agent: String,
    /// Wire field: `description`.
    #[serde(rename = "description")]
    pub description: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum JobVideoKind {
    #[default]
    #[serde(rename = "video")]
    Video,
}

impl JobVideoKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Video => "video",
        }
    }
}

/// Wire schema: `Job.Video`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct JobVideo {
    /// Wire field: `kind`.
    #[serde(rename = "kind")]
    pub kind: JobVideoKind,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: JobStatus,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: JobTime,
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: String,
}

/// Wire schema: `Job.Info`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Job.Info`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum JobInfo {
    Shell(JobShell),
    Subagent(JobSubagent),
    Image(JobImage),
    Video(JobVideo),
    CodeMode(JobCodeMode),
}

/// Wire schema: `Job.Kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum JobKind {
    #[serde(rename = "shell")]
    Shell,
    #[serde(rename = "subagent")]
    Subagent,
    #[serde(rename = "image")]
    Image,
    #[serde(rename = "video")]
    Video,
    #[serde(rename = "codemode")]
    Codemode,
}

impl JobKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Shell => "shell",
            Self::Subagent => "subagent",
            Self::Image => "image",
            Self::Video => "video",
            Self::Codemode => "codemode",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LocationPublicInfoProject {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: ProjectId,
    /// Wire field: `directory`.
    #[serde(rename = "directory")]
    pub directory: AbsolutePath,
    /// Wire field: `canonical`.
    #[serde(rename = "canonical")]
    pub canonical: AbsolutePath,
}

/// Wire schema: `Location.PublicInfo`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LocationPublicInfo {
    /// Wire field: `directory`.
    #[serde(rename = "directory")]
    pub directory: AbsolutePath,
    /// Wire field: `project`.
    #[serde(rename = "project")]
    pub project: LocationPublicInfoProject,
}

/// Wire schema: `Location.PublicRef`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LocationPublicRef {
    /// Wire field: `directory`.
    #[serde(rename = "directory")]
    pub directory: AbsolutePath,
}

/// Wire schema: `Workspace.ID`.
pub type WorkspaceId = String;

/// Wire schema: `Location.Ref`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LocationRef {
    /// Wire field: `directory`.
    #[serde(rename = "directory")]
    pub directory: AbsolutePath,
    /// Wire field: `workspaceID`.
    #[serde(default, rename = "workspaceID", skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<WorkspaceId>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum LocationNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "LocationNotFoundError")]
    LocationNotFoundError,
}

impl LocationNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::LocationNotFoundError => "LocationNotFoundError",
        }
    }
}

/// Wire schema: `LocationNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LocationNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: LocationNotFoundErrorEncodedTag,
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MachineReachType {
    #[default]
    #[serde(rename = "url")]
    Url,
}

impl MachineReachType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Url => "url",
        }
    }
}

/// Wire schema: `Machine.Reach`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineReach {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: MachineReachType,
    /// Wire field: `url`.
    #[serde(rename = "url")]
    pub url: String,
}

/// Wire schema: `Machine.AddPayload`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineAddPayload {
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `reach`.
    #[serde(rename = "reach")]
    pub reach: Vec<MachineReach>,
    /// Wire field: `replace`.
    #[serde(default, rename = "replace", skip_serializing_if = "Option::is_none")]
    pub replace: Option<bool>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MachineStatusVariant1Type {
    #[default]
    #[serde(rename = "unpaired")]
    Unpaired,
}

impl MachineStatusVariant1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Unpaired => "unpaired",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineStatusVariant1 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: MachineStatusVariant1Type,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MachineStatusVariant2Type {
    #[default]
    #[serde(rename = "offline")]
    Offline,
}

impl MachineStatusVariant2Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Offline => "offline",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineStatusVariant2 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: MachineStatusVariant2Type,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MachineStatusVariant3Type {
    #[default]
    #[serde(rename = "online")]
    Online,
}

impl MachineStatusVariant3Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Online => "online",
        }
    }
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MachineTransportVariant1Type {
    #[default]
    #[serde(rename = "websocket")]
    Websocket,
}

impl MachineTransportVariant1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Websocket => "websocket",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineTransportVariant1 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: MachineTransportVariant1Type,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MachineTransportVariant2Type {
    #[default]
    #[serde(rename = "iroh")]
    Iroh,
}

impl MachineTransportVariant2Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Iroh => "iroh",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum MachineTransportVariant2RoutePath {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "relayed")]
    Relayed,
}

impl MachineTransportVariant2RoutePath {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Relayed => "relayed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum MachineTransportVariant2RouteRttVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl MachineTransportVariant2RouteRttVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `MachineTransportVariant2RouteRtt`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum MachineTransportVariant2RouteRtt {
    Number(f64),
    MachineTransportVariant2RouteRttVariant2(MachineTransportVariant2RouteRttVariant2),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineTransportVariant2Route {
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: MachineTransportVariant2RoutePath,
    /// Wire field: `rtt`.
    #[serde(rename = "rtt")]
    pub rtt: MachineTransportVariant2RouteRtt,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineTransportVariant2 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: MachineTransportVariant2Type,
    /// Wire field: `route`.
    #[serde(default, rename = "route", skip_serializing_if = "Option::is_none")]
    pub route: Option<MachineTransportVariant2Route>,
}

/// Wire schema: `Machine.Transport`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Machine.Transport`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum MachineTransport {
    Websocket(MachineTransportVariant1),
    Iroh(MachineTransportVariant2),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineStatusVariant3 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: MachineStatusVariant3Type,
    /// Wire field: `os`.
    #[serde(rename = "os")]
    pub os: String,
    /// Wire field: `arch`.
    #[serde(rename = "arch")]
    pub arch: String,
    /// Wire field: `connection`.
    #[serde(default, rename = "connection", skip_serializing_if = "Option::is_none")]
    pub connection: Option<MachineTransport>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MachineStatusVariant4Type {
    #[default]
    #[serde(rename = "incompatible")]
    Incompatible,
}

impl MachineStatusVariant4Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Incompatible => "incompatible",
        }
    }
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MachineRefusalVariant1Type {
    #[default]
    #[serde(rename = "protocol-mismatch")]
    ProtocolMismatch,
}

impl MachineRefusalVariant1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ProtocolMismatch => "protocol-mismatch",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineRefusalVariant1 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: MachineRefusalVariant1Type,
    /// Wire field: `worker`.
    #[serde(rename = "worker")]
    pub worker: i64,
    /// Wire field: `server`.
    #[serde(rename = "server")]
    pub server: i64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MachineRefusalVariant2Type {
    #[default]
    #[serde(rename = "protocol-error")]
    ProtocolError,
}

impl MachineRefusalVariant2Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ProtocolError => "protocol-error",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineRefusalVariant2 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: MachineRefusalVariant2Type,
}

/// Wire schema: `Machine.Refusal`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Machine.Refusal`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum MachineRefusal {
    ProtocolMismatch(MachineRefusalVariant1),
    ProtocolError(MachineRefusalVariant2),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineStatusVariant4 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: MachineStatusVariant4Type,
    /// Wire field: `reason`.
    #[serde(rename = "reason")]
    pub reason: MachineRefusal,
}

/// Wire schema: `Machine.Status`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Machine.Status`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum MachineStatus {
    Unpaired(MachineStatusVariant1),
    Offline(MachineStatusVariant2),
    Online(MachineStatusVariant3),
    Incompatible(MachineStatusVariant4),
}

/// Wire schema: `Machine.Info`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: MachineStatus,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MachineInviteReachItemVariant2Type {
    #[default]
    #[serde(rename = "iroh")]
    Iroh,
}

impl MachineInviteReachItemVariant2Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Iroh => "iroh",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineInviteReachItemVariant2 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: MachineInviteReachItemVariant2Type,
}

/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `MachineInviteReachItem`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum MachineInviteReachItem {
    Reach(MachineReach),
    Iroh(MachineInviteReachItemVariant2),
}

/// Wire schema: `Machine.Invite`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineInvite {
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `join`.
    #[serde(rename = "join")]
    pub join: String,
    /// Wire field: `expires`.
    #[serde(rename = "expires")]
    pub expires: i64,
    /// Wire field: `reach`.
    #[serde(rename = "reach")]
    pub reach: Vec<MachineInviteReachItem>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MachineNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "MachineNotFoundError")]
    MachineNotFoundError,
}

impl MachineNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::MachineNotFoundError => "MachineNotFoundError",
        }
    }
}

/// Wire schema: `MachineNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MachineNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: MachineNotFoundErrorEncodedTag,
    /// Wire field: `machine`.
    #[serde(rename = "machine")]
    pub machine: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `Mcp.Resource`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpResource {
    /// Wire field: `server`.
    #[serde(rename = "server")]
    pub server: String,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `uri`.
    #[serde(rename = "uri")]
    pub uri: String,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `mimeType`.
    #[serde(default, rename = "mimeType", skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

/// Wire schema: `Mcp.ResourceTemplate`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpResourceTemplate {
    /// Wire field: `server`.
    #[serde(rename = "server")]
    pub server: String,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `uriTemplate`.
    #[serde(rename = "uriTemplate")]
    pub uri_template: String,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `mimeType`.
    #[serde(default, rename = "mimeType", skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

/// Wire schema: `Mcp.ResourceCatalog`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpResourceCatalog {
    /// Wire field: `resources`.
    #[serde(rename = "resources")]
    pub resources: Vec<McpResource>,
    /// Wire field: `templates`.
    #[serde(rename = "templates")]
    pub templates: Vec<McpResourceTemplate>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum McpStatusConnectedStatus {
    #[default]
    #[serde(rename = "connected")]
    Connected,
}

impl McpStatusConnectedStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Connected => "connected",
        }
    }
}

/// Wire schema: `Mcp.Status.Connected`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpStatusConnected {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: McpStatusConnectedStatus,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum McpStatusPendingStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
}

impl McpStatusPendingStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
        }
    }
}

/// Wire schema: `Mcp.Status.Pending`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpStatusPending {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: McpStatusPendingStatus,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum McpStatusDisabledStatus {
    #[default]
    #[serde(rename = "disabled")]
    Disabled,
}

impl McpStatusDisabledStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
        }
    }
}

/// Wire schema: `Mcp.Status.Disabled`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpStatusDisabled {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: McpStatusDisabledStatus,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum McpStatusFailedStatus {
    #[default]
    #[serde(rename = "failed")]
    Failed,
}

impl McpStatusFailedStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Failed => "failed",
        }
    }
}

/// Wire schema: `Mcp.Status.Failed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpStatusFailed {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: McpStatusFailedStatus,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum McpStatusNeedsAuthStatus {
    #[default]
    #[serde(rename = "needs_auth")]
    NeedsAuth,
}

impl McpStatusNeedsAuthStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NeedsAuth => "needs_auth",
        }
    }
}

/// Wire schema: `Mcp.Status.NeedsAuth`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpStatusNeedsAuth {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: McpStatusNeedsAuthStatus,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: String,
}

/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `McpServerStatus`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum McpServerStatus {
    Connected(McpStatusConnected),
    Pending(McpStatusPending),
    Disabled(McpStatusDisabled),
    Failed(McpStatusFailed),
    NeedsAuth(McpStatusNeedsAuth),
}

/// Wire schema: `Mcp.Server`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpServer {
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: McpServerStatus,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `integrationID`.
    #[serde(default, rename = "integrationID", skip_serializing_if = "Option::is_none")]
    pub integration_id: Option<IntegrationId>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum McpServerNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "McpServerNotFoundError")]
    McpServerNotFoundError,
}

impl McpServerNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::McpServerNotFoundError => "McpServerNotFoundError",
        }
    }
}

/// Wire schema: `McpServerNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpServerNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: McpServerNotFoundErrorEncodedTag,
    /// Wire field: `server`.
    #[serde(rename = "server")]
    pub server: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `MediaHash`.
pub type MediaHash = String;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MessageNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "MessageNotFoundError")]
    MessageNotFoundError,
}

impl MessageNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::MessageNotFoundError => "MessageNotFoundError",
        }
    }
}

/// Wire schema: `MessageNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MessageNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: MessageNotFoundErrorEncodedTag,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: String,
    /// Wire field: `messageID`.
    #[serde(rename = "messageID")]
    pub message_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `Model.Capabilities`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelCapabilities {
    /// Wire field: `tools`.
    #[serde(rename = "tools")]
    pub tools: bool,
    /// Wire field: `freeform`.
    #[serde(default, rename = "freeform", skip_serializing_if = "Option::is_none")]
    pub freeform: Option<Vec<ToolFreeformFormat>>,
    /// Wire field: `input`.
    #[serde(rename = "input")]
    pub input: Vec<String>,
    /// Wire field: `output`.
    #[serde(rename = "output")]
    pub output: Vec<String>,
    /// Wire field: `temperature`.
    #[serde(default, rename = "temperature", skip_serializing_if = "Option::is_none")]
    pub temperature: Option<bool>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ModelCostTierType {
    #[default]
    #[serde(rename = "context")]
    Context,
}

impl ModelCostTierType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Context => "context",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelCostTier {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ModelCostTierType,
    /// Wire field: `size`.
    #[serde(rename = "size")]
    pub size: i64,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelCostCache {
    /// Wire field: `read`.
    #[serde(rename = "read")]
    pub read: MoneyUsdPerMillionTokens,
    /// Wire field: `write`.
    #[serde(rename = "write")]
    pub write: MoneyUsdPerMillionTokens,
}

/// Wire schema: `Model.Cost`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelCost {
    /// Wire field: `tier`.
    #[serde(default, rename = "tier", skip_serializing_if = "Option::is_none")]
    pub tier: Option<ModelCostTier>,
    /// Wire field: `input`.
    #[serde(rename = "input")]
    pub input: MoneyUsdPerMillionTokens,
    /// Wire field: `output`.
    #[serde(rename = "output")]
    pub output: MoneyUsdPerMillionTokens,
    /// Wire field: `cache`.
    #[serde(rename = "cache")]
    pub cache: ModelCostCache,
}

/// Wire schema: `Model.Settings`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelSettings {
    /// Wire field: `compaction`.
    #[serde(default, rename = "compaction", skip_serializing_if = "Option::is_none")]
    pub compaction: Option<ProviderCompaction>,
    /// Wire field: `cache`.
    #[serde(default, rename = "cache", skip_serializing_if = "Option::is_none")]
    pub cache: Option<ProviderCache>,
    /// Wire field: `encoding`.
    #[serde(default, rename = "encoding", skip_serializing_if = "Option::is_none")]
    pub encoding: Option<ProviderEncoding>,
}

/// Wire schema: `Model.VariantSettings`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelVariantSettings {
    /// Wire field: `compaction`.
    #[serde(default, rename = "compaction", skip_serializing_if = "Option::is_none")]
    pub compaction: Option<ProviderCompaction>,
    /// Wire field: `encoding`.
    #[serde(default, rename = "encoding", skip_serializing_if = "Option::is_none")]
    pub encoding: Option<ProviderEncoding>,
}

/// Wire schema: `Model.Variant`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelVariant {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `settings`.
    #[serde(default, rename = "settings", skip_serializing_if = "Option::is_none")]
    pub settings: Option<ModelVariantSettings>,
    /// Wire field: `headers`.
    #[serde(default, rename = "headers", skip_serializing_if = "Option::is_none")]
    pub headers: Option<std::collections::BTreeMap<String, String>>,
    /// Wire field: `body`.
    #[serde(default, rename = "body", skip_serializing_if = "Option::is_none")]
    pub body: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

/// Wire schema: `Model.Speed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelSpeed {
    /// Wire field: `base`.
    #[serde(rename = "base")]
    pub base: String,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `faster`.
    #[serde(rename = "faster")]
    pub faster: bool,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelInfoExperimental {
    /// Wire field: `speed`.
    #[serde(default, rename = "speed", skip_serializing_if = "Option::is_none")]
    pub speed: Option<ModelSpeed>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelInfoTime {
    /// Wire field: `released`.
    #[serde(rename = "released")]
    pub released: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ModelInfoStatus {
    #[serde(rename = "alpha")]
    Alpha,
    #[serde(rename = "beta")]
    Beta,
    #[serde(rename = "deprecated")]
    Deprecated,
    #[serde(rename = "active")]
    Active,
}

impl ModelInfoStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Alpha => "alpha",
            Self::Beta => "beta",
            Self::Deprecated => "deprecated",
            Self::Active => "active",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelInfoLimit {
    /// Wire field: `context`.
    #[serde(rename = "context")]
    pub context: i64,
    /// Wire field: `input`.
    #[serde(default, rename = "input", skip_serializing_if = "Option::is_none")]
    pub input: Option<i64>,
    /// Wire field: `output`.
    #[serde(rename = "output")]
    pub output: i64,
}

/// Wire schema: `Model.Info`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `modelID`.
    #[serde(rename = "modelID")]
    pub model_id: String,
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: ProviderId,
    /// Wire field: `canonical`.
    #[serde(default, rename = "canonical", skip_serializing_if = "Option::is_none")]
    pub canonical: Option<ProviderId>,
    /// Wire field: `type`.
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_: Option<ModelType>,
    /// Wire field: `family`.
    #[serde(default, rename = "family", skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `compatibility`.
    #[serde(default, rename = "compatibility", skip_serializing_if = "Option::is_none")]
    pub compatibility: Option<ModelCompatibility>,
    /// Wire field: `package`.
    #[serde(default, rename = "package", skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    /// Wire field: `settings`.
    #[serde(default, rename = "settings", skip_serializing_if = "Option::is_none")]
    pub settings: Option<ModelSettings>,
    /// Wire field: `headers`.
    #[serde(default, rename = "headers", skip_serializing_if = "Option::is_none")]
    pub headers: Option<std::collections::BTreeMap<String, String>>,
    /// Wire field: `body`.
    #[serde(default, rename = "body", skip_serializing_if = "Option::is_none")]
    pub body: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `capabilities`.
    #[serde(rename = "capabilities")]
    pub capabilities: ModelCapabilities,
    /// Wire field: `variants`.
    #[serde(rename = "variants")]
    pub variants: Vec<ModelVariant>,
    /// Wire field: `experimental`.
    #[serde(default, rename = "experimental", skip_serializing_if = "Option::is_none")]
    pub experimental: Option<ModelInfoExperimental>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: ModelInfoTime,
    /// Wire field: `cost`.
    #[serde(rename = "cost")]
    pub cost: Vec<ModelCost>,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: ModelInfoStatus,
    /// Wire field: `enabled`.
    #[serde(rename = "enabled")]
    pub enabled: bool,
    /// Wire field: `limit`.
    #[serde(rename = "limit")]
    pub limit: ModelInfoLimit,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ModelNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "ModelNotFoundError")]
    ModelNotFoundError,
}

impl ModelNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ModelNotFoundError => "ModelNotFoundError",
        }
    }
}

/// Wire schema: `ModelNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: ModelNotFoundErrorEncodedTag,
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: String,
    /// Wire field: `modelID`.
    #[serde(rename = "modelID")]
    pub model_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `PairingCode`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PairingCode {
    /// Wire field: `code`.
    #[serde(rename = "code")]
    pub code: String,
    /// Wire field: `expires_in`.
    #[serde(rename = "expires_in")]
    pub expires_in: i64,
}

/// Wire schema: `PairingSession`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PairingSession {
    /// Wire field: `token`.
    #[serde(rename = "token")]
    pub token: String,
}

/// Wire schema: `Permission.ID`.
pub type PermissionId = String;

/// Wire schema: `Permission.Reply`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PermissionReply {
    #[serde(rename = "once")]
    Once,
    #[serde(rename = "always")]
    Always,
    #[serde(rename = "reject")]
    Reject,
}

impl PermissionReply {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Once => "once",
            Self::Always => "always",
            Self::Reject => "reject",
        }
    }
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PermissionSourceVariant1Type {
    #[default]
    #[serde(rename = "tool")]
    Tool,
}

impl PermissionSourceVariant1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Tool => "tool",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionSourceVariant1 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PermissionSourceVariant1Type,
    /// Wire field: `messageID`.
    #[serde(rename = "messageID")]
    pub message_id: String,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
}

/// Wire schema: `Permission.Source`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Permission.Source`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum PermissionSource {
    Tool(PermissionSourceVariant1),
}

/// Wire schema: `Permission.Request`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionRequest {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: PermissionId,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `action`.
    #[serde(rename = "action")]
    pub action: String,
    /// Wire field: `resources`.
    #[serde(rename = "resources")]
    pub resources: Vec<String>,
    /// Wire field: `save`.
    #[serde(default, rename = "save", skip_serializing_if = "Option::is_none")]
    pub save: Option<Vec<String>>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `source`.
    #[serde(default, rename = "source", skip_serializing_if = "Option::is_none")]
    pub source: Option<PermissionSource>,
    /// Wire field: `message`.
    #[serde(default, rename = "message", skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PermissionNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "PermissionNotFoundError")]
    PermissionNotFoundError,
}

impl PermissionNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PermissionNotFoundError => "PermissionNotFoundError",
        }
    }
}

/// Wire schema: `PermissionNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: PermissionNotFoundErrorEncodedTag,
    /// Wire field: `requestID`.
    #[serde(rename = "requestID")]
    pub request_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `PermissionSaved.ID`.
pub type PermissionSavedId = String;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionSavedInfoTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `updated`.
    #[serde(rename = "updated")]
    pub updated: f64,
}

/// Wire schema: `PermissionSaved.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionSavedInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: PermissionSavedId,
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: ProjectId,
    /// Wire field: `action`.
    #[serde(rename = "action")]
    pub action: String,
    /// Wire field: `resource`.
    #[serde(rename = "resource")]
    pub resource: String,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: PermissionSavedInfoTime,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PermissionSavedNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "PermissionSavedNotFoundError")]
    PermissionSavedNotFoundError,
}

impl PermissionSavedNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PermissionSavedNotFoundError => "PermissionSavedNotFoundError",
        }
    }
}

/// Wire schema: `PermissionSavedNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionSavedNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: PermissionSavedNotFoundErrorEncodedTag,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyCreateInputSize {
    /// Wire field: `cols`.
    #[serde(rename = "cols")]
    pub cols: i64,
    /// Wire field: `rows`.
    #[serde(rename = "rows")]
    pub rows: i64,
}

/// Wire schema: `PersistentPty.CreateInput`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyCreateInput {
    /// Wire field: `command`.
    #[serde(default, rename = "command", skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Wire field: `args`.
    #[serde(rename = "args")]
    pub args: Vec<String>,
    /// Wire field: `cwd`.
    #[serde(default, rename = "cwd", skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// Wire field: `title`.
    #[serde(rename = "title")]
    pub title: String,
    /// Wire field: `env`.
    #[serde(rename = "env")]
    pub env: std::collections::BTreeMap<String, String>,
    /// Wire field: `size`.
    #[serde(default, rename = "size", skip_serializing_if = "Option::is_none")]
    pub size: Option<PersistentPtyCreateInputSize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PersistentPtyHandoffExpiresAtVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl PersistentPtyHandoffExpiresAtVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `PersistentPtyHandoffExpiresAt`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum PersistentPtyHandoffExpiresAt {
    Number(f64),
    PersistentPtyHandoffExpiresAtVariant2(PersistentPtyHandoffExpiresAtVariant2),
}

/// Wire schema: `PersistentPty.Handoff`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyHandoff {
    /// Wire field: `directory`.
    #[serde(rename = "directory")]
    pub directory: String,
    /// Wire field: `instanceID`.
    #[serde(rename = "instanceID")]
    pub instance_id: String,
    /// Wire field: `ticket`.
    #[serde(rename = "ticket")]
    pub ticket: String,
    /// Wire field: `expiresAt`.
    #[serde(rename = "expiresAt")]
    pub expires_at: PersistentPtyHandoffExpiresAt,
}

/// Wire schema: `Pty.ID`.
pub type PtyId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PersistentPtyInfoStatus {
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "exited")]
    Exited,
}

impl PersistentPtyInfoStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Exited => "exited",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyInfoSize {
    /// Wire field: `cols`.
    #[serde(rename = "cols")]
    pub cols: i64,
    /// Wire field: `rows`.
    #[serde(rename = "rows")]
    pub rows: i64,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyInfoOutput {
    /// Wire field: `head`.
    #[serde(rename = "head")]
    pub head: i64,
    /// Wire field: `tail`.
    #[serde(rename = "tail")]
    pub tail: i64,
}

/// Wire schema: `PersistentPty.Info`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: PtyId,
    /// Wire field: `title`.
    #[serde(rename = "title")]
    pub title: String,
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: String,
    /// Wire field: `args`.
    #[serde(rename = "args")]
    pub args: Vec<String>,
    /// Wire field: `cwd`.
    #[serde(rename = "cwd")]
    pub cwd: String,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: PersistentPtyInfoStatus,
    /// Wire field: `pid`.
    #[serde(rename = "pid")]
    pub pid: i64,
    /// Wire field: `exitCode`.
    #[serde(default, rename = "exitCode", skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i64>,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `userTitle`.
    #[serde(rename = "userTitle")]
    pub user_title: Option<String>,
    /// Wire field: `foregroundProcess`.
    #[serde(rename = "foregroundProcess")]
    pub foreground_process: Option<String>,
    /// Wire field: `size`.
    #[serde(rename = "size")]
    pub size: PersistentPtyInfoSize,
    /// Wire field: `output`.
    #[serde(rename = "output")]
    pub output: PersistentPtyInfoOutput,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyReadResultScreenCursor {
    /// Wire field: `x`.
    #[serde(rename = "x")]
    pub x: i64,
    /// Wire field: `y`.
    #[serde(rename = "y")]
    pub y: i64,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyReadResultScreen {
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `cols`.
    #[serde(rename = "cols")]
    pub cols: i64,
    /// Wire field: `rows`.
    #[serde(rename = "rows")]
    pub rows: i64,
    /// Wire field: `cursor`.
    #[serde(rename = "cursor")]
    pub cursor: PersistentPtyReadResultScreenCursor,
}

/// Wire schema: `PersistentPty.ReadResult`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyReadResult {
    /// Wire field: `ptyID`.
    #[serde(rename = "ptyID")]
    pub pty_id: PtyId,
    /// Wire field: `title`.
    #[serde(rename = "title")]
    pub title: String,
    /// Wire field: `cwd`.
    #[serde(rename = "cwd")]
    pub cwd: String,
    /// Wire field: `foregroundProcess`.
    #[serde(rename = "foregroundProcess")]
    pub foreground_process: Option<String>,
    /// Wire field: `screen`.
    #[serde(rename = "screen")]
    pub screen: PersistentPtyReadResultScreen,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtySnapshotCursor {
    /// Wire field: `x`.
    #[serde(rename = "x")]
    pub x: i64,
    /// Wire field: `y`.
    #[serde(rename = "y")]
    pub y: i64,
}

/// Wire schema: `PersistentPty.Snapshot`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtySnapshot {
    /// Wire field: `info`.
    #[serde(rename = "info")]
    pub info: PersistentPtyInfo,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `checkpoint`.
    #[serde(rename = "checkpoint")]
    pub checkpoint: String,
    /// Wire field: `cursor`.
    #[serde(rename = "cursor")]
    pub cursor: PersistentPtySnapshotCursor,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyUpdateInputSize {
    /// Wire field: `cols`.
    #[serde(rename = "cols")]
    pub cols: i64,
    /// Wire field: `rows`.
    #[serde(rename = "rows")]
    pub rows: i64,
}

/// Wire schema: `PersistentPty.UpdateInput`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyUpdateInput {
    /// Wire field: `attachmentID`.
    #[serde(default, rename = "attachmentID", skip_serializing_if = "Option::is_none")]
    pub attachment_id: Option<String>,
    /// Wire field: `size`.
    #[serde(default, rename = "size", skip_serializing_if = "Option::is_none")]
    pub size: Option<PersistentPtyUpdateInputSize>,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Wire schema: `Plugin.Features`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginFeatures {
    /// Wire field: `server`.
    #[serde(default, rename = "server", skip_serializing_if = "Option::is_none")]
    pub server: Option<bool>,
    /// Wire field: `tui`.
    #[serde(default, rename = "tui", skip_serializing_if = "Option::is_none")]
    pub tui: Option<bool>,
    /// Wire field: `rpc`.
    #[serde(default, rename = "rpc", skip_serializing_if = "Option::is_none")]
    pub rpc: Option<bool>,
    /// Wire field: `gui`.
    #[serde(default, rename = "gui", skip_serializing_if = "Option::is_none")]
    pub gui: Option<bool>,
}

/// Wire schema: `Plugin.GuiBundle`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginGuiBundle {
    /// Wire field: `code`.
    #[serde(rename = "code")]
    pub code: String,
    /// Wire field: `revision`.
    #[serde(rename = "revision")]
    pub revision: String,
    /// Wire field: `options`.
    #[serde(rename = "options")]
    pub options: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Wire schema: `Plugin.ID`.
pub type PluginId = String;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PluginSourceVariant1Type {
    #[default]
    #[serde(rename = "builtin")]
    Builtin,
}

impl PluginSourceVariant1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Builtin => "builtin",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginSourceVariant1 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PluginSourceVariant1Type,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PluginSourceVariant2Type {
    #[default]
    #[serde(rename = "package")]
    Package,
}

impl PluginSourceVariant2Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Package => "package",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginSourceVariant2 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PluginSourceVariant2Type,
    /// Wire field: `target`.
    #[serde(rename = "target")]
    pub target: String,
    /// Wire field: `version`.
    #[serde(default, rename = "version", skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Wire field: `outdated`.
    #[serde(default, rename = "outdated", skip_serializing_if = "Option::is_none")]
    pub outdated: Option<bool>,
    /// Wire field: `updating`.
    #[serde(default, rename = "updating", skip_serializing_if = "Option::is_none")]
    pub updating: Option<bool>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PluginSourceVariant3Type {
    #[default]
    #[serde(rename = "local")]
    Local,
}

impl PluginSourceVariant3Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Local => "local",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginSourceVariant3 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PluginSourceVariant3Type,
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PluginSourceVariant4Type {
    #[default]
    #[serde(rename = "sdk")]
    Sdk,
}

impl PluginSourceVariant4Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sdk => "sdk",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginSourceVariant4 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PluginSourceVariant4Type,
}

/// Wire schema: `Plugin.Source`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Plugin.Source`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum PluginSource {
    Builtin(PluginSourceVariant1),
    Package(PluginSourceVariant2),
    Local(PluginSourceVariant3),
    Sdk(PluginSourceVariant4),
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PluginStateVariant1Status {
    #[default]
    #[serde(rename = "active")]
    Active,
}

impl PluginStateVariant1Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginStateVariant1 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: PluginStateVariant1Status,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PluginStateVariant2Status {
    #[default]
    #[serde(rename = "failed")]
    Failed,
}

impl PluginStateVariant2Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginStateVariant2 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: PluginStateVariant2Status,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: String,
    /// Wire field: `ref`.
    #[serde(default, rename = "ref", skip_serializing_if = "Option::is_none")]
    pub ref_: Option<String>,
}

/// Wire schema: `Plugin.State`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Plugin.State`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum PluginState {
    Active(PluginStateVariant1),
    Failed(PluginStateVariant2),
}

/// Wire schema: `Plugin.Info`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginInfo {
    /// Wire field: `id`.
    #[serde(default, rename = "id", skip_serializing_if = "Option::is_none")]
    pub id: Option<PluginId>,
    /// Wire field: `source`.
    #[serde(rename = "source")]
    pub source: PluginSource,
    /// Wire field: `features`.
    #[serde(rename = "features")]
    pub features: PluginFeatures,
    /// Wire field: `state`.
    #[serde(rename = "state")]
    pub state: PluginState,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PluginNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "PluginNotFoundError")]
    PluginNotFoundError,
}

impl PluginNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PluginNotFoundError => "PluginNotFoundError",
        }
    }
}

/// Wire schema: `PluginNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: PluginNotFoundErrorEncodedTag,
    /// Wire field: `pluginID`.
    #[serde(rename = "pluginID")]
    pub plugin_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `Project.Vcs`.
pub type ProjectVcs = String;

/// Wire schema: `Project.Icon`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProjectIcon {
    /// Wire field: `url`.
    #[serde(default, rename = "url", skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Wire field: `override`.
    #[serde(default, rename = "override", skip_serializing_if = "Option::is_none")]
    pub override_: Option<String>,
    /// Wire field: `color`.
    #[serde(default, rename = "color", skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// Wire schema: `Project.Commands`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProjectCommands {
    /// Startup script to run when creating a new workspace (worktree)
    #[serde(default, rename = "start", skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
}

/// Wire schema: `Project.Time`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProjectTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: i64,
    /// Wire field: `updated`.
    #[serde(rename = "updated")]
    pub updated: i64,
    /// Wire field: `active`.
    #[serde(rename = "active")]
    pub active: i64,
    /// Wire field: `archived`.
    #[serde(default, rename = "archived", skip_serializing_if = "Option::is_none")]
    pub archived: Option<i64>,
}

/// Wire schema: `Project`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Project {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: ProjectId,
    /// Wire field: `canonical`.
    #[serde(rename = "canonical")]
    pub canonical: AbsolutePath,
    /// Wire field: `vcs`.
    #[serde(default, rename = "vcs", skip_serializing_if = "Option::is_none")]
    pub vcs: Option<ProjectVcs>,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Wire field: `icon`.
    #[serde(default, rename = "icon", skip_serializing_if = "Option::is_none")]
    pub icon: Option<ProjectIcon>,
    /// Wire field: `commands`.
    #[serde(default, rename = "commands", skip_serializing_if = "Option::is_none")]
    pub commands: Option<ProjectCommands>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: ProjectTime,
    /// Wire field: `sandboxes`.
    #[serde(rename = "sandboxes")]
    pub sandboxes: Vec<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ProjectNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "ProjectNotFoundError")]
    ProjectNotFoundError,
}

impl ProjectNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ProjectNotFoundError => "ProjectNotFoundError",
        }
    }
}

/// Wire schema: `ProjectNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProjectNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: ProjectNotFoundErrorEncodedTag,
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `Prompt.Mention`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PromptMention {
    /// Wire field: `start`.
    #[serde(rename = "start")]
    pub start: f64,
    /// Wire field: `end`.
    #[serde(rename = "end")]
    pub end: f64,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
}

/// An agent @-mentioned in the prompt, such as @explore, to suggest the model use it. Only the @name in text reaches the model; this records which agent it names and doesn't change th...
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PromptAgentAttachment {
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `mention`.
    #[serde(default, rename = "mention", skip_serializing_if = "Option::is_none")]
    pub mention: Option<PromptMention>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PromptFileSourceVariant1Type {
    #[default]
    #[serde(rename = "inline")]
    Inline,
}

impl PromptFileSourceVariant1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Inline => "inline",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PromptFileSourceVariant1 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PromptFileSourceVariant1Type,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PromptFileSourceVariant2Type {
    #[default]
    #[serde(rename = "uri")]
    Uri,
}

impl PromptFileSourceVariant2Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Uri => "uri",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PromptFileSourceVariant2 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PromptFileSourceVariant2Type,
    /// Wire field: `uri`.
    #[serde(rename = "uri")]
    pub uri: String,
}

/// Wire schema: `Prompt.FileSource`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Prompt.FileSource`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum PromptFileSource {
    Inline(PromptFileSourceVariant1),
    Uri(PromptFileSourceVariant2),
}

/// Wire schema: `Prompt.FileAttachment`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PromptFileAttachment {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PromptBase64,
    /// Wire field: `mime`.
    #[serde(rename = "mime")]
    pub mime: String,
    /// Wire field: `source`.
    #[serde(rename = "source")]
    pub source: PromptFileSource,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `mention`.
    #[serde(default, rename = "mention", skip_serializing_if = "Option::is_none")]
    pub mention: Option<PromptMention>,
}

/// Wire schema: `Skill.ID`.
pub type SkillId = String;

/// Wire schema: `Skill.Name`.
pub type SkillName = String;

/// Wire schema: `Prompt.SkillAttachment`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PromptSkillAttachment {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SkillId,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: SkillName,
    /// Wire field: `text`.
    #[serde(default, rename = "text", skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Wire field: `mention`.
    #[serde(default, rename = "mention", skip_serializing_if = "Option::is_none")]
    pub mention: Option<PromptMention>,
}

/// Wire schema: `PromptInput.FileAttachment`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PromptInputFileAttachment {
    /// A file: URL on the server (a file, a directory, or ?start=N&end=M for lines of a text file), a data: URL, or a media: ref from a message. Up to 20 MB.
    #[serde(rename = "uri")]
    pub uri: String,
    /// Wire field: `source`.
    #[serde(default, rename = "source", skip_serializing_if = "Option::is_none")]
    pub source: Option<PromptFileSource>,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `mention`.
    #[serde(default, rename = "mention", skip_serializing_if = "Option::is_none")]
    pub mention: Option<PromptMention>,
}

/// Wire schema: `PromptInput.SkillAttachment`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PromptInputSkillAttachment {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SkillId,
    /// Wire field: `mention`.
    #[serde(default, rename = "mention", skip_serializing_if = "Option::is_none")]
    pub mention: Option<PromptMention>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ProviderInfoActivation {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
}

impl ProviderInfoActivation {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
        }
    }
}

/// Wire schema: `Provider.Info`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: ProviderId,
    /// Wire field: `canonical`.
    #[serde(default, rename = "canonical", skip_serializing_if = "Option::is_none")]
    pub canonical: Option<ProviderId>,
    /// Wire field: `integrationID`.
    #[serde(default, rename = "integrationID", skip_serializing_if = "Option::is_none")]
    pub integration_id: Option<IntegrationId>,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `activation`.
    #[serde(rename = "activation")]
    pub activation: ProviderInfoActivation,
    /// Wire field: `package`.
    #[serde(rename = "package")]
    pub package: String,
    /// Wire field: `compatibility`.
    #[serde(default, rename = "compatibility", skip_serializing_if = "Option::is_none")]
    pub compatibility: Option<ProviderCompatibility>,
    /// Wire field: `settings`.
    #[serde(default, rename = "settings", skip_serializing_if = "Option::is_none")]
    pub settings: Option<ProviderSettings>,
    /// Wire field: `headers`.
    #[serde(default, rename = "headers", skip_serializing_if = "Option::is_none")]
    pub headers: Option<std::collections::BTreeMap<String, String>>,
    /// Wire field: `body`.
    #[serde(default, rename = "body", skip_serializing_if = "Option::is_none")]
    pub body: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ProviderNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "ProviderNotFoundError")]
    ProviderNotFoundError,
}

impl ProviderNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ProviderNotFoundError => "ProviderNotFoundError",
        }
    }
}

/// Wire schema: `ProviderNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: ProviderNotFoundErrorEncodedTag,
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ProviderRequestErrorEncodedTag {
    #[default]
    #[serde(rename = "ProviderRequestError")]
    ProviderRequestError,
}

impl ProviderRequestErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ProviderRequestError => "ProviderRequestError",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ProviderRequestErrorEncodedReason {
    #[serde(rename = "authentication")]
    Authentication,
    #[serde(rename = "rate_limit")]
    RateLimit,
    #[serde(rename = "content_filter")]
    ContentFilter,
    #[serde(rename = "invalid_request")]
    InvalidRequest,
    #[serde(rename = "overloaded")]
    Overloaded,
    #[serde(rename = "provider")]
    Provider,
}

impl ProviderRequestErrorEncodedReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Authentication => "authentication",
            Self::RateLimit => "rate_limit",
            Self::ContentFilter => "content_filter",
            Self::InvalidRequest => "invalid_request",
            Self::Overloaded => "overloaded",
            Self::Provider => "provider",
        }
    }
}

/// Wire schema: `ProviderRequestErrorEncoded`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderRequestErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: ProviderRequestErrorEncodedTag,
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: String,
    /// Wire field: `reason`.
    #[serde(rename = "reason")]
    pub reason: ProviderRequestErrorEncodedReason,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `status`.
    #[serde(default, rename = "status", skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    /// Wire field: `retryAfterMs`.
    #[serde(default, rename = "retryAfterMs", skip_serializing_if = "Option::is_none")]
    pub retry_after_ms: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PtyStatus {
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "exited")]
    Exited,
}

impl PtyStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Exited => "exited",
        }
    }
}

/// Wire schema: `Pty`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Pty {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: PtyId,
    /// Wire field: `title`.
    #[serde(rename = "title")]
    pub title: String,
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: String,
    /// Wire field: `args`.
    #[serde(rename = "args")]
    pub args: Vec<String>,
    /// Wire field: `cwd`.
    #[serde(rename = "cwd")]
    pub cwd: String,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: PtyStatus,
    /// Wire field: `pid`.
    #[serde(rename = "pid")]
    pub pid: i64,
    /// Wire field: `exitCode`.
    #[serde(default, rename = "exitCode", skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i64>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PtyFeatureUnsupportedErrorEncodedTag {
    #[default]
    #[serde(rename = "PtyFeatureUnsupportedError")]
    PtyFeatureUnsupportedError,
}

impl PtyFeatureUnsupportedErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PtyFeatureUnsupportedError => "PtyFeatureUnsupportedError",
        }
    }
}

/// Wire schema: `PtyFeatureUnsupportedErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyFeatureUnsupportedErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: PtyFeatureUnsupportedErrorEncodedTag,
    /// Wire field: `feature`.
    #[serde(rename = "feature")]
    pub feature: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PtyNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "PtyNotFoundError")]
    PtyNotFoundError,
}

impl PtyNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PtyNotFoundError => "PtyNotFoundError",
        }
    }
}

/// Wire schema: `PtyNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: PtyNotFoundErrorEncodedTag,
    /// Wire field: `ptyID`.
    #[serde(rename = "ptyID")]
    pub pty_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `PtyTicket.ConnectToken`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyTicketConnectToken {
    /// Wire field: `ticket`.
    #[serde(rename = "ticket")]
    pub ticket: String,
    /// Wire field: `expires_in`.
    #[serde(rename = "expires_in")]
    pub expires_in: i64,
}

/// Wire schema: `Push.Level`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PushLevel {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "attention")]
    Attention,
    #[serde(rename = "none")]
    None,
}

impl PushLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Attention => "attention",
            Self::None => "none",
        }
    }
}

/// Wire schema: `Push.Bell`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushBell {
    /// Wire field: `level`.
    #[serde(rename = "level")]
    pub level: PushLevel,
    /// Milliseconds since the Unix epoch
    #[serde(default, rename = "until", skip_serializing_if = "Option::is_none")]
    pub until: Option<i64>,
}

/// A lowercase canonical UUID chosen by the phone
pub type PushDeviceId = String;

/// Wire schema: `Push.Platform`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PushPlatform {
    #[serde(rename = "android")]
    Android,
    #[serde(rename = "ios")]
    Ios,
}

impl PushPlatform {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Android => "android",
            Self::Ios => "ios",
        }
    }
}

/// Wire schema: `Push.DeviceSettings`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushDeviceSettings {
    /// Wire field: `default`.
    #[serde(rename = "default")]
    pub default: PushLevel,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushDeviceTime {
    /// Milliseconds since the Unix epoch
    #[serde(rename = "created")]
    pub created: i64,
    /// Milliseconds since the Unix epoch
    #[serde(rename = "updated")]
    pub updated: i64,
}

/// Wire schema: `Push.Device`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushDevice {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: PushDeviceId,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `platform`.
    #[serde(rename = "platform")]
    pub platform: PushPlatform,
    /// Milliseconds since the Unix epoch
    #[serde(rename = "expiresAt")]
    pub expires_at: i64,
    /// Wire field: `settings`.
    #[serde(rename = "settings")]
    pub settings: PushDeviceSettings,
    /// Wire field: `paused`.
    #[serde(rename = "paused")]
    pub paused: bool,
    /// Wire field: `sessions`.
    #[serde(rename = "sessions")]
    pub sessions: std::collections::BTreeMap<String, PushBell>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: PushDeviceTime,
}

/// Wire schema: `Push.DevicePatch`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushDevicePatch {
    /// Wire field: `paused`.
    #[serde(default, rename = "paused", skip_serializing_if = "Option::is_none")]
    pub paused: Option<bool>,
    /// Wire field: `settings`.
    #[serde(default, rename = "settings", skip_serializing_if = "Option::is_none")]
    pub settings: Option<PushDeviceSettings>,
}

/// Wire schema: `Push.Settings`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushSettings {
    /// Wire field: `paused`.
    #[serde(rename = "paused")]
    pub paused: bool,
    /// Milliseconds since the Unix epoch
    #[serde(default, rename = "until", skip_serializing_if = "Option::is_none")]
    pub until: Option<i64>,
}

/// Wire schema: `Push.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushInfo {
    /// Wire field: `settings`.
    #[serde(rename = "settings")]
    pub settings: PushSettings,
    /// Wire field: `devices`.
    #[serde(rename = "devices")]
    pub devices: Vec<PushDevice>,
    /// Wire field: `sessions`.
    #[serde(rename = "sessions")]
    pub sessions: std::collections::BTreeMap<String, PushBell>,
}

/// Wire schema: `Push.Register`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushRegister {
    /// Wire field: `callbackURL`.
    #[serde(rename = "callbackURL")]
    pub callback_url: String,
    /// Milliseconds since the Unix epoch
    #[serde(rename = "expiresAt")]
    pub expires_at: i64,
    /// Wire field: `publicKey`.
    #[serde(rename = "publicKey")]
    pub public_key: String,
    /// Wire field: `platform`.
    #[serde(rename = "platform")]
    pub platform: PushPlatform,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `settings`.
    #[serde(default, rename = "settings", skip_serializing_if = "Option::is_none")]
    pub settings: Option<PushDeviceSettings>,
}

/// Wire schema: `Push.Registered`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushRegistered {
    /// Wire field: `publicKey`.
    #[serde(rename = "publicKey")]
    pub public_key: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PushDeviceNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "PushDeviceNotFoundError")]
    PushDeviceNotFoundError,
}

impl PushDeviceNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PushDeviceNotFoundError => "PushDeviceNotFoundError",
        }
    }
}

/// Wire schema: `PushDeviceNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushDeviceNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: PushDeviceNotFoundErrorEncodedTag,
    /// Wire field: `deviceID`.
    #[serde(rename = "deviceID")]
    pub device_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ReferenceGitSourceType {
    #[default]
    #[serde(rename = "git")]
    Git,
}

impl ReferenceGitSourceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Git => "git",
        }
    }
}

/// Wire schema: `Reference.GitSource`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ReferenceGitSource {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ReferenceGitSourceType,
    /// Wire field: `repository`.
    #[serde(rename = "repository")]
    pub repository: String,
    /// Wire field: `branch`.
    #[serde(default, rename = "branch", skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ReferenceLocalSourceType {
    #[default]
    #[serde(rename = "local")]
    Local,
}

impl ReferenceLocalSourceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Local => "local",
        }
    }
}

/// Wire schema: `Reference.LocalSource`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ReferenceLocalSource {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ReferenceLocalSourceType,
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: AbsolutePath,
}

/// Wire schema: `Reference.Source`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Reference.Source`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ReferenceSource {
    LocalSource(ReferenceLocalSource),
    GitSource(ReferenceGitSource),
}

/// Wire schema: `Reference.Info`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ReferenceInfo {
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: AbsolutePath,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `hidden`.
    #[serde(default, rename = "hidden", skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Wire field: `source`.
    #[serde(rename = "source")]
    pub source: ReferenceSource,
}

/// Wire schema: `Rpc.Input`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RpcInput {
    /// Wire field: `input`.
    #[serde(default, rename = "input", skip_serializing_if = "Option::is_none")]
    pub input: Option<serde_json::Value>,
}

/// Wire schema: `Rpc.Output`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RpcOutput {
    /// Wire field: `output`.
    #[serde(default, rename = "output", skip_serializing_if = "Option::is_none")]
    pub output: Option<serde_json::Value>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum RpcErrorEncodedTag {
    #[default]
    #[serde(rename = "RpcError")]
    RpcError,
}

impl RpcErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::RpcError => "RpcError",
        }
    }
}

/// Wire schema: `RpcErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RpcErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: RpcErrorEncodedTag,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `data`.
    #[serde(default, rename = "data", skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum RpcInternalErrorEncodedTag {
    #[default]
    #[serde(rename = "RpcInternalError")]
    RpcInternalError,
}

impl RpcInternalErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::RpcInternalError => "RpcInternalError",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum RpcInternalErrorEncodedType {
    #[serde(rename = "rpc.internal")]
    RpcInternal,
    #[serde(rename = "rpc.invalid_output")]
    RpcInvalidOutput,
}

impl RpcInternalErrorEncodedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::RpcInternal => "rpc.internal",
            Self::RpcInvalidOutput => "rpc.invalid_output",
        }
    }
}

/// Wire schema: `RpcInternalErrorEncoded`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RpcInternalErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: RpcInternalErrorEncodedTag,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: RpcInternalErrorEncodedType,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `data`.
    #[serde(default, rename = "data", skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServerInfoPaths {
    /// Wire field: `tmp`.
    #[serde(rename = "tmp")]
    pub tmp: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServerInfoCapabilities {
    /// Wire field: `persistentPty`.
    #[serde(default, rename = "persistentPty", skip_serializing_if = "Option::is_none")]
    pub persistent_pty: Option<bool>,
}

/// Wire schema: `ServerInfo`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServerInfo {
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: String,
    /// Wire field: `pid`.
    #[serde(rename = "pid")]
    pub pid: i64,
    /// Wire field: `hostname`.
    #[serde(default, rename = "hostname", skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    /// Wire field: `urls`.
    #[serde(rename = "urls")]
    pub urls: Vec<String>,
    /// Wire field: `paths`.
    #[serde(rename = "paths")]
    pub paths: ServerInfoPaths,
    /// Wire field: `capabilities`.
    #[serde(default, rename = "capabilities", skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<ServerInfoCapabilities>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ServiceUnavailableErrorEncodedTag {
    #[default]
    #[serde(rename = "ServiceUnavailableError")]
    ServiceUnavailableError,
}

impl ServiceUnavailableErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ServiceUnavailableError => "ServiceUnavailableError",
        }
    }
}

/// Wire schema: `ServiceUnavailableErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceUnavailableErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: ServiceUnavailableErrorEncodedTag,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `service`.
    #[serde(default, rename = "service", skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionCreatedType {
    #[default]
    #[serde(rename = "session.created")]
    SessionCreated,
}

impl SessionCreatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionCreated => "session.created",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCreatedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

/// Wire schema: `Session.Metadata`.
pub type SessionMetadata = std::collections::BTreeMap<String, serde_json::Value>;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCreatedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: ProjectId,
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationRef,
    /// Wire field: `subpath`.
    #[serde(default, rename = "subpath", skip_serializing_if = "Option::is_none")]
    pub subpath: Option<RelativePath>,
    /// Wire field: `parentID`.
    #[serde(default, rename = "parentID", skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<SessionId>,
    /// Wire field: `slug`.
    #[serde(rename = "slug")]
    pub slug: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `agent`.
    #[serde(default, rename = "agent", skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentId>,
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRef>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<SessionMetadata>,
    /// Wire field: `permissions`.
    #[serde(default, rename = "permissions", skip_serializing_if = "Option::is_none")]
    pub permissions: Option<PermissionRuleset>,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: String,
}

/// Wire schema: `session.created`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCreated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionCreatedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionCreatedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionCreatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionAgentSelectedType {
    #[default]
    #[serde(rename = "session.agent.selected")]
    SessionAgentSelected,
}

impl SessionAgentSelectedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionAgentSelected => "session.agent.selected",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionAgentSelectedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionAgentSelectedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `agent`.
    #[serde(rename = "agent")]
    pub agent: AgentId,
    /// Wire field: `previous`.
    #[serde(default, rename = "previous", skip_serializing_if = "Option::is_none")]
    pub previous: Option<AgentId>,
}

/// Wire schema: `session.agent.selected`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionAgentSelected {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionAgentSelectedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionAgentSelectedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionAgentSelectedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionModelSelectedType {
    #[default]
    #[serde(rename = "session.model.selected")]
    SessionModelSelected,
}

impl SessionModelSelectedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionModelSelected => "session.model.selected",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionModelSelectedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionModelSelectedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: ModelRef,
    /// Wire field: `previous`.
    #[serde(default, rename = "previous", skip_serializing_if = "Option::is_none")]
    pub previous: Option<ModelRef>,
}

/// Wire schema: `session.model.selected`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionModelSelected {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionModelSelectedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionModelSelectedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionModelSelectedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMovedType {
    #[default]
    #[serde(rename = "session.moved")]
    SessionMoved,
}

impl SessionMovedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionMoved => "session.moved",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMovedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMovedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationRef,
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: ProjectId,
    /// Wire field: `subpath`.
    #[serde(default, rename = "subpath", skip_serializing_if = "Option::is_none")]
    pub subpath: Option<RelativePath>,
}

/// Wire schema: `session.moved`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMoved {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMovedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionMovedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionMovedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionRenamedType {
    #[default]
    #[serde(rename = "session.renamed")]
    SessionRenamed,
}

impl SessionRenamedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionRenamed => "session.renamed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRenamedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRenamedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `title`.
    #[serde(rename = "title")]
    pub title: String,
}

/// Wire schema: `session.renamed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRenamed {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionRenamedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionRenamedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionRenamedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMetadataUpdatedType {
    #[default]
    #[serde(rename = "session.metadata.updated")]
    SessionMetadataUpdated,
}

impl SessionMetadataUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionMetadataUpdated => "session.metadata.updated",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMetadataUpdatedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMetadataUpdatedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `metadata`.
    #[serde(rename = "metadata")]
    pub metadata: SessionMetadata,
}

/// Wire schema: `session.metadata.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMetadataUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMetadataUpdatedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionMetadataUpdatedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionMetadataUpdatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionPermissionsType {
    #[default]
    #[serde(rename = "session.permissions")]
    SessionPermissions,
}

impl SessionPermissionsType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionPermissions => "session.permissions",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionPermissionsDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionPermissionsData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `permissions`.
    #[serde(rename = "permissions")]
    pub permissions: PermissionRuleset,
}

/// Wire schema: `session.permissions`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionPermissions {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionPermissionsType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionPermissionsDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionPermissionsData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionViewedType {
    #[default]
    #[serde(rename = "session.viewed")]
    SessionViewed,
}

impl SessionViewedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionViewed => "session.viewed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionViewedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionViewedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `idle`.
    #[serde(rename = "idle")]
    pub idle: f64,
}

/// Wire schema: `session.viewed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionViewed {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionViewedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionViewedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionViewedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionArchivedType {
    #[default]
    #[serde(rename = "session.archived")]
    SessionArchived,
}

impl SessionArchivedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionArchived => "session.archived",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionArchivedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionArchivedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
}

/// Wire schema: `session.archived`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionArchived {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionArchivedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionArchivedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionArchivedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionUnarchivedType {
    #[default]
    #[serde(rename = "session.unarchived")]
    SessionUnarchived,
}

impl SessionUnarchivedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionUnarchived => "session.unarchived",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionUnarchivedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionUnarchivedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
}

/// Wire schema: `session.unarchived`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionUnarchived {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionUnarchivedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionUnarchivedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionUnarchivedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionDeletedType {
    #[default]
    #[serde(rename = "session.deleted")]
    SessionDeleted,
}

impl SessionDeletedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionDeleted => "session.deleted",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionDeletedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC3ea984aceae,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionDeletedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
}

/// Wire schema: `session.deleted`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionDeleted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionDeletedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionDeletedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionDeletedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionForkedType {
    #[default]
    #[serde(rename = "session.forked")]
    SessionForked,
}

impl SessionForkedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionForked => "session.forked",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionForkedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC3ea984aceae,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionForkBoundaryVariant1Type {
    #[default]
    #[serde(rename = "before")]
    Before,
}

impl SessionForkBoundaryVariant1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Before => "before",
        }
    }
}

/// Wire schema: `Session.Message.ID`.
pub type SessionMessageId = String;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionForkBoundaryVariant1 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionForkBoundaryVariant1Type,
    /// Wire field: `messageID`.
    #[serde(rename = "messageID")]
    pub message_id: SessionMessageId,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionForkBoundaryVariant2Type {
    #[default]
    #[serde(rename = "through")]
    Through,
}

impl SessionForkBoundaryVariant2Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Through => "through",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionForkBoundaryVariant2 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionForkBoundaryVariant2Type,
    /// Wire field: `messageID`.
    #[serde(rename = "messageID")]
    pub message_id: SessionMessageId,
}

/// Wire schema: `Session.ForkBoundary`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Session.ForkBoundary`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionForkBoundary {
    Before(SessionForkBoundaryVariant1),
    Through(SessionForkBoundaryVariant2),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionForkedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `parentID`.
    #[serde(rename = "parentID")]
    pub parent_id: SessionId,
    /// Wire field: `boundary`.
    #[serde(rename = "boundary")]
    pub boundary: SessionForkBoundary,
    /// Wire field: `instructions`.
    #[serde(default, rename = "instructions", skip_serializing_if = "Option::is_none")]
    pub instructions: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `instructionEntries`.
    #[serde(default, rename = "instructionEntries", skip_serializing_if = "Option::is_none")]
    pub instruction_entries: Option<InstructionEntrySnapshot>,
}

/// Wire schema: `session.forked`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionForked {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionForkedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionForkedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionForkedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInboxDeliveredType {
    #[default]
    #[serde(rename = "session.inbox.delivered")]
    SessionInboxDelivered,
}

impl SessionInboxDeliveredType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionInboxDelivered => "session.inbox.delivered",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxDeliveredDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxDeliveredData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `inboxID`.
    #[serde(rename = "inboxID")]
    pub inbox_id: SessionMessageId,
}

/// Wire schema: `session.inbox.delivered`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxDelivered {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInboxDeliveredType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionInboxDeliveredDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionInboxDeliveredData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInboxEnqueuedType {
    #[default]
    #[serde(rename = "session.inbox.enqueued")]
    SessionInboxEnqueued,
}

impl SessionInboxEnqueuedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionInboxEnqueued => "session.inbox.enqueued",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxEnqueuedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInboxItemVariant1Type {
    #[default]
    #[serde(rename = "user")]
    User,
}

impl SessionInboxItemVariant1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::User => "user",
        }
    }
}

/// Wire schema: `Session.Inbox.UserPayload`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxUserPayload {
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `files`.
    #[serde(default, rename = "files", skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<PromptFileAttachment>>,
    /// Wire field: `agents`.
    #[serde(default, rename = "agents", skip_serializing_if = "Option::is_none")]
    pub agents: Option<Vec<PromptAgentAttachment>>,
    /// Wire field: `skills`.
    #[serde(default, rename = "skills", skip_serializing_if = "Option::is_none")]
    pub skills: Option<Vec<PromptSkillAttachment>>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

/// steer delivers before the agent's next model call, even mid-work. queue waits until the agent finishes its current work, then delivers one queued item at a time. Sending defaults t...
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionInboxDelivery {
    #[serde(rename = "steer")]
    Steer,
    #[serde(rename = "queue")]
    Queue,
}

impl SessionInboxDelivery {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Steer => "steer",
            Self::Queue => "queue",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxItemVariant1 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInboxItemVariant1Type,
    /// Wire field: `payload`.
    #[serde(rename = "payload")]
    pub payload: SessionInboxUserPayload,
    /// Wire field: `delivery`.
    #[serde(rename = "delivery")]
    pub delivery: SessionInboxDelivery,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInboxItemVariant2Type {
    #[default]
    #[serde(rename = "synthetic")]
    Synthetic,
}

impl SessionInboxItemVariant2Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Synthetic => "synthetic",
        }
    }
}

/// Wire schema: `Session.Inbox.SyntheticPayload`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxSyntheticPayload {
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxItemVariant2 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInboxItemVariant2Type,
    /// Wire field: `payload`.
    #[serde(rename = "payload")]
    pub payload: SessionInboxSyntheticPayload,
    /// Wire field: `delivery`.
    #[serde(rename = "delivery")]
    pub delivery: SessionInboxDelivery,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInboxItemVariant3Type {
    #[default]
    #[serde(rename = "compaction")]
    Compaction,
}

impl SessionInboxItemVariant3Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Compaction => "compaction",
        }
    }
}

/// Wire schema: `Session.Inbox.CompactionPayload`.
pub type SessionInboxCompactionPayload = serde_json::Value;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxItemVariant3 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInboxItemVariant3Type,
    /// Wire field: `payload`.
    #[serde(rename = "payload")]
    pub payload: SessionInboxCompactionPayload,
    /// Wire field: `delivery`.
    #[serde(rename = "delivery")]
    pub delivery: SessionInboxDelivery,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInboxItemVariant4Type {
    #[default]
    #[serde(rename = "move")]
    Move,
}

impl SessionInboxItemVariant4Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Move => "move",
        }
    }
}

/// Wire schema: `Session.Inbox.MovePayload_1`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxMovePayload1 {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationRef,
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: ProjectId,
    /// Wire field: `subpath`.
    #[serde(default, rename = "subpath", skip_serializing_if = "Option::is_none")]
    pub subpath: Option<RelativePath>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxItemVariant4 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInboxItemVariant4Type,
    /// Wire field: `payload`.
    #[serde(rename = "payload")]
    pub payload: SessionInboxMovePayload1,
    /// Wire field: `delivery`.
    #[serde(rename = "delivery")]
    pub delivery: SessionInboxDelivery,
}

/// Wire schema: `Session.Inbox.Item`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Session.Inbox.Item`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionInboxItem {
    User(SessionInboxItemVariant1),
    Synthetic(SessionInboxItemVariant2),
    Compaction(SessionInboxItemVariant3),
    Move(SessionInboxItemVariant4),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxEnqueuedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `inboxID`.
    #[serde(rename = "inboxID")]
    pub inbox_id: SessionMessageId,
    /// Wire field: `item`.
    #[serde(rename = "item")]
    pub item: SessionInboxItem,
}

/// Wire schema: `session.inbox.enqueued`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxEnqueued {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInboxEnqueuedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionInboxEnqueuedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionInboxEnqueuedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInboxCancelledType {
    #[default]
    #[serde(rename = "session.inbox.cancelled")]
    SessionInboxCancelled,
}

impl SessionInboxCancelledType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionInboxCancelled => "session.inbox.cancelled",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxCancelledDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxCancelledData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `inboxID`.
    #[serde(rename = "inboxID")]
    pub inbox_id: SessionMessageId,
}

/// Wire schema: `session.inbox.cancelled`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxCancelled {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInboxCancelledType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionInboxCancelledDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionInboxCancelledData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInboxDeliveryChangedType {
    #[default]
    #[serde(rename = "session.inbox.delivery.changed")]
    SessionInboxDeliveryChanged,
}

impl SessionInboxDeliveryChangedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionInboxDeliveryChanged => "session.inbox.delivery.changed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxDeliveryChangedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxDeliveryChangedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `inboxID`.
    #[serde(rename = "inboxID")]
    pub inbox_id: SessionMessageId,
    /// Wire field: `delivery`.
    #[serde(rename = "delivery")]
    pub delivery: SessionInboxDelivery,
}

/// Wire schema: `session.inbox.delivery.changed`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxDeliveryChanged {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInboxDeliveryChangedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionInboxDeliveryChangedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionInboxDeliveryChangedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionExecutionStartedType {
    #[default]
    #[serde(rename = "session.execution.started")]
    SessionExecutionStarted,
}

impl SessionExecutionStartedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionExecutionStarted => "session.execution.started",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionExecutionStartedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionExecutionStartedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
}

/// Wire schema: `session.execution.started`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionExecutionStarted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionExecutionStartedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionExecutionStartedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionExecutionStartedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionExecutionSucceededType {
    #[default]
    #[serde(rename = "session.execution.succeeded")]
    SessionExecutionSucceeded,
}

impl SessionExecutionSucceededType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionExecutionSucceeded => "session.execution.succeeded",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionExecutionSucceededDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionExecutionSucceededData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
}

/// Wire schema: `session.execution.succeeded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionExecutionSucceeded {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionExecutionSucceededType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionExecutionSucceededDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionExecutionSucceededData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionExecutionFailedType {
    #[default]
    #[serde(rename = "session.execution.failed")]
    SessionExecutionFailed,
}

impl SessionExecutionFailedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionExecutionFailed => "session.execution.failed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionExecutionFailedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStructuredErrorResponse {
    /// Wire field: `body`.
    #[serde(rename = "body")]
    pub body: String,
}

/// Wire schema: `Session.StructuredError`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStructuredError {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `status`.
    #[serde(default, rename = "status", skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    /// Wire field: `response`.
    #[serde(default, rename = "response", skip_serializing_if = "Option::is_none")]
    pub response: Option<SessionStructuredErrorResponse>,
    /// Wire field: `retryAfterMs`.
    #[serde(default, rename = "retryAfterMs", skip_serializing_if = "Option::is_none")]
    pub retry_after_ms: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionExecutionFailedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: SessionStructuredError,
}

/// Wire schema: `session.execution.failed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionExecutionFailed {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionExecutionFailedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionExecutionFailedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionExecutionFailedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionExecutionInterruptedType {
    #[default]
    #[serde(rename = "session.execution.interrupted")]
    SessionExecutionInterrupted,
}

impl SessionExecutionInterruptedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionExecutionInterrupted => "session.execution.interrupted",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionExecutionInterruptedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionExecutionInterruptedDataReason {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "shutdown")]
    Shutdown,
    #[serde(rename = "superseded")]
    Superseded,
    #[serde(rename = "inactivity")]
    Inactivity,
}

impl SessionExecutionInterruptedDataReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Shutdown => "shutdown",
            Self::Superseded => "superseded",
            Self::Inactivity => "inactivity",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionExecutionInterruptedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `reason`.
    #[serde(rename = "reason")]
    pub reason: SessionExecutionInterruptedDataReason,
}

/// Wire schema: `session.execution.interrupted`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionExecutionInterrupted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionExecutionInterruptedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionExecutionInterruptedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionExecutionInterruptedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInstructionsUpdatedType {
    #[default]
    #[serde(rename = "session.instructions.updated")]
    SessionInstructionsUpdated,
}

impl SessionInstructionsUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionInstructionsUpdated => "session.instructions.updated",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInstructionsUpdatedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC3ea984aceae,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInstructionsUpdatedDataDeltaValueVariant2 {
    #[default]
    #[serde(rename = "removed")]
    Removed,
}

impl SessionInstructionsUpdatedDataDeltaValueVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Removed => "removed",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `SessionInstructionsUpdatedDataDeltaValue`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionInstructionsUpdatedDataDeltaValue {
    Hash(InstructionHash),
    SessionInstructionsUpdatedDataDeltaValueVariant2(
        SessionInstructionsUpdatedDataDeltaValueVariant2,
    ),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInstructionsUpdatedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `delta`.
    #[serde(rename = "delta")]
    pub delta: std::collections::BTreeMap<String, SessionInstructionsUpdatedDataDeltaValue>,
    /// Wire field: `text`.
    #[serde(default, rename = "text", skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Wire schema: `session.instructions.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInstructionsUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInstructionsUpdatedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionInstructionsUpdatedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionInstructionsUpdatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionSyntheticType {
    #[default]
    #[serde(rename = "session.synthetic")]
    SessionSynthetic,
}

impl SessionSyntheticType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionSynthetic => "session.synthetic",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionSyntheticDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionSyntheticData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

/// Wire schema: `session.synthetic`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionSynthetic {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionSyntheticType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionSyntheticDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionSyntheticData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionSkillActivatedType {
    #[default]
    #[serde(rename = "session.skill.activated")]
    SessionSkillActivated,
}

impl SessionSkillActivatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionSkillActivated => "session.skill.activated",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionSkillActivatedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionSkillActivatedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SkillId,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: SkillName,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
}

/// Wire schema: `session.skill.activated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionSkillActivated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionSkillActivatedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionSkillActivatedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionSkillActivatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionShellStartedType {
    #[default]
    #[serde(rename = "session.shell.started")]
    SessionShellStarted,
}

impl SessionShellStartedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionShellStarted => "session.shell.started",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionShellStartedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

/// Wire schema: `Shell.ID`.
pub type ShellId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ShellInfoStatus {
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "exited")]
    Exited,
    #[serde(rename = "timeout")]
    Timeout,
    #[serde(rename = "killed")]
    Killed,
}

impl ShellInfoStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Exited => "exited",
            Self::Timeout => "timeout",
            Self::Killed => "killed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellInfoTime {
    /// Start time in milliseconds since the Unix epoch
    #[serde(rename = "started")]
    pub started: f64,
    /// Wire field: `completed`.
    #[serde(default, rename = "completed", skip_serializing_if = "Option::is_none")]
    pub completed: Option<f64>,
}

/// Wire schema: `Shell.Info`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: ShellId,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: ShellInfoStatus,
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: String,
    /// Wire field: `cwd`.
    #[serde(rename = "cwd")]
    pub cwd: String,
    /// Wire field: `shell`.
    #[serde(rename = "shell")]
    pub shell: String,
    /// Wire field: `file`.
    #[serde(rename = "file")]
    pub file: String,
    /// Wire field: `pid`.
    #[serde(default, rename = "pid", skip_serializing_if = "Option::is_none")]
    pub pid: Option<i64>,
    /// Wire field: `exit`.
    #[serde(default, rename = "exit", skip_serializing_if = "Option::is_none")]
    pub exit: Option<f64>,
    /// Wire field: `signal`.
    #[serde(default, rename = "signal", skip_serializing_if = "Option::is_none")]
    pub signal: Option<String>,
    /// Wire field: `metadata`.
    #[serde(rename = "metadata")]
    pub metadata: std::collections::BTreeMap<String, serde_json::Value>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: ShellInfoTime,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionShellStartedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `shell`.
    #[serde(rename = "shell")]
    pub shell: ShellInfo,
}

/// Wire schema: `session.shell.started`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionShellStarted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionShellStartedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionShellStartedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionShellStartedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionShellEndedType {
    #[default]
    #[serde(rename = "session.shell.ended")]
    SessionShellEnded,
}

impl SessionShellEndedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionShellEnded => "session.shell.ended",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionShellEndedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionShellEndedDataOutput {
    /// Wire field: `output`.
    #[serde(rename = "output")]
    pub output: String,
    /// Wire field: `cursor`.
    #[serde(rename = "cursor")]
    pub cursor: i64,
    /// Wire field: `size`.
    #[serde(rename = "size")]
    pub size: i64,
    /// Wire field: `truncated`.
    #[serde(rename = "truncated")]
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionShellEndedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `shell`.
    #[serde(rename = "shell")]
    pub shell: ShellInfo,
    /// Wire field: `output`.
    #[serde(rename = "output")]
    pub output: SessionShellEndedDataOutput,
}

/// Wire schema: `session.shell.ended`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionShellEnded {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionShellEndedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionShellEndedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionShellEndedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStepStartedType {
    #[default]
    #[serde(rename = "session.step.started")]
    SessionStepStarted,
}

impl SessionStepStartedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionStepStarted => "session.step.started",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepStartedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

/// Wire schema: `Snapshot.ID`.
pub type SnapshotId = String;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepStartedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `agent`.
    #[serde(rename = "agent")]
    pub agent: AgentId,
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: ModelRef,
    /// Wire field: `snapshot`.
    #[serde(default, rename = "snapshot", skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<SnapshotId>,
    /// Wire field: `started`.
    #[serde(rename = "started")]
    pub started: i64,
}

/// Wire schema: `session.step.started`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepStarted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionStepStartedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionStepStartedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionStepStartedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStepFirstTokenType {
    #[default]
    #[serde(rename = "session.step.first-token")]
    SessionStepFirstToken,
}

impl SessionStepFirstTokenType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionStepFirstToken => "session.step.first-token",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepFirstTokenDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepFirstTokenData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
}

/// Wire schema: `session.step.first-token`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepFirstToken {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionStepFirstTokenType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionStepFirstTokenDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionStepFirstTokenData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStepStreamedType {
    #[default]
    #[serde(rename = "session.step.streamed")]
    SessionStepStreamed,
}

impl SessionStepStreamedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionStepStreamed => "session.step.streamed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepStreamedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepStreamedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
}

/// Wire schema: `session.step.streamed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepStreamed {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionStepStreamedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionStepStreamedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionStepStreamedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStepEndedType {
    #[default]
    #[serde(rename = "session.step.ended")]
    SessionStepEnded,
}

impl SessionStepEndedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionStepEnded => "session.step.ended",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepEndedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionStepEndedDataFinish {
    #[serde(rename = "stop")]
    Stop,
    #[serde(rename = "length")]
    Length,
    #[serde(rename = "tool-calls")]
    ToolCalls,
    #[serde(rename = "content-filter")]
    ContentFilter,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "unknown")]
    Unknown,
}

impl SessionStepEndedDataFinish {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Stop => "stop",
            Self::Length => "length",
            Self::ToolCalls => "tool-calls",
            Self::ContentFilter => "content-filter",
            Self::Error => "error",
            Self::Unknown => "unknown",
        }
    }
}

/// Wire schema: `Session.Message.Native`.
pub type SessionMessageNative = std::collections::BTreeMap<String, serde_json::Value>;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TokenUsageInfoCache {
    /// Wire field: `read`.
    #[serde(rename = "read")]
    pub read: f64,
    /// Wire field: `write`.
    #[serde(rename = "write")]
    pub write: f64,
}

/// Wire schema: `TokenUsage.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TokenUsageInfo {
    /// Wire field: `input`.
    #[serde(rename = "input")]
    pub input: f64,
    /// Wire field: `output`.
    #[serde(rename = "output")]
    pub output: f64,
    /// Wire field: `reasoning`.
    #[serde(rename = "reasoning")]
    pub reasoning: f64,
    /// Wire field: `cache`.
    #[serde(rename = "cache")]
    pub cache: TokenUsageInfoCache,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepEndedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `finish`.
    #[serde(rename = "finish")]
    pub finish: SessionStepEndedDataFinish,
    /// Wire field: `rawFinish`.
    #[serde(default, rename = "rawFinish", skip_serializing_if = "Option::is_none")]
    pub raw_finish: Option<String>,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
    /// Wire field: `cost`.
    #[serde(rename = "cost")]
    pub cost: MoneyUsd,
    /// Wire field: `tokens`.
    #[serde(rename = "tokens")]
    pub tokens: TokenUsageInfo,
    /// Wire field: `snapshot`.
    #[serde(default, rename = "snapshot", skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<SnapshotId>,
    /// Wire field: `files`.
    #[serde(default, rename = "files", skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<RelativePath>>,
}

/// Wire schema: `session.step.ended`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepEnded {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionStepEndedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionStepEndedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionStepEndedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStepFailedType {
    #[default]
    #[serde(rename = "session.step.failed")]
    SessionStepFailed,
}

impl SessionStepFailedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionStepFailed => "session.step.failed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepFailedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStepFailedDataFinish {
    #[default]
    #[serde(rename = "content-filter")]
    ContentFilter,
}

impl SessionStepFailedDataFinish {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ContentFilter => "content-filter",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepFailedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: SessionStructuredError,
    /// Wire field: `finish`.
    #[serde(default, rename = "finish", skip_serializing_if = "Option::is_none")]
    pub finish: Option<SessionStepFailedDataFinish>,
    /// Wire field: `rawFinish`.
    #[serde(default, rename = "rawFinish", skip_serializing_if = "Option::is_none")]
    pub raw_finish: Option<String>,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
    /// Wire field: `cost`.
    #[serde(default, rename = "cost", skip_serializing_if = "Option::is_none")]
    pub cost: Option<MoneyUsd>,
    /// Wire field: `tokens`.
    #[serde(default, rename = "tokens", skip_serializing_if = "Option::is_none")]
    pub tokens: Option<TokenUsageInfo>,
    /// Wire field: `snapshot`.
    #[serde(default, rename = "snapshot", skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<SnapshotId>,
    /// Wire field: `files`.
    #[serde(default, rename = "files", skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<RelativePath>>,
}

/// Wire schema: `session.step.failed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStepFailed {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionStepFailedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionStepFailedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionStepFailedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionTextStartedType {
    #[default]
    #[serde(rename = "session.text.started")]
    SessionTextStarted,
}

impl SessionTextStartedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionTextStarted => "session.text.started",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionTextStartedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionTextStartedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `ordinal`.
    #[serde(rename = "ordinal")]
    pub ordinal: i64,
}

/// Wire schema: `session.text.started`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionTextStarted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionTextStartedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionTextStartedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionTextStartedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionTextEndedType {
    #[default]
    #[serde(rename = "session.text.ended")]
    SessionTextEnded,
}

impl SessionTextEndedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionTextEnded => "session.text.ended",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionTextEndedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionTextEndedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `ordinal`.
    #[serde(rename = "ordinal")]
    pub ordinal: i64,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
}

/// Wire schema: `session.text.ended`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionTextEnded {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionTextEndedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionTextEndedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionTextEndedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionReasoningStartedType {
    #[default]
    #[serde(rename = "session.reasoning.started")]
    SessionReasoningStarted,
}

impl SessionReasoningStartedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionReasoningStarted => "session.reasoning.started",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionReasoningStartedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionReasoningStartedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `ordinal`.
    #[serde(rename = "ordinal")]
    pub ordinal: i64,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
}

/// Wire schema: `session.reasoning.started`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionReasoningStarted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionReasoningStartedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionReasoningStartedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionReasoningStartedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionReasoningEndedType {
    #[default]
    #[serde(rename = "session.reasoning.ended")]
    SessionReasoningEnded,
}

impl SessionReasoningEndedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionReasoningEnded => "session.reasoning.ended",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionReasoningEndedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionReasoningEndedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `ordinal`.
    #[serde(rename = "ordinal")]
    pub ordinal: i64,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
}

/// Wire schema: `session.reasoning.ended`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionReasoningEnded {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionReasoningEndedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionReasoningEndedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionReasoningEndedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionToolInputStartedType {
    #[default]
    #[serde(rename = "session.tool.input.started")]
    SessionToolInputStarted,
}

impl SessionToolInputStartedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionToolInputStarted => "session.tool.input.started",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolInputStartedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolInputStartedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
}

/// Wire schema: `session.tool.input.started`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolInputStarted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionToolInputStartedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionToolInputStartedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionToolInputStartedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionToolInputEndedType {
    #[default]
    #[serde(rename = "session.tool.input.ended")]
    SessionToolInputEnded,
}

impl SessionToolInputEndedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionToolInputEnded => "session.tool.input.ended",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolInputEndedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolInputEndedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
}

/// Wire schema: `session.tool.input.ended`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolInputEnded {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionToolInputEndedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionToolInputEndedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionToolInputEndedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionToolCalledType {
    #[default]
    #[serde(rename = "session.tool.called")]
    SessionToolCalled,
}

impl SessionToolCalledType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionToolCalled => "session.tool.called",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolCalledDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolCalledData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `input`.
    #[serde(rename = "input")]
    pub input: std::collections::BTreeMap<String, serde_json::Value>,
    /// Wire field: `executed`.
    #[serde(rename = "executed")]
    pub executed: bool,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
}

/// Wire schema: `session.tool.called`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolCalled {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionToolCalledType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionToolCalledDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionToolCalledData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionToolSuccessType {
    #[default]
    #[serde(rename = "session.tool.success")]
    SessionToolSuccess,
}

impl SessionToolSuccessType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionToolSuccess => "session.tool.success",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolSuccessDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC3ea984aceae,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ToolTextContentType {
    #[default]
    #[serde(rename = "text")]
    Text,
}

impl ToolTextContentType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Text => "text",
        }
    }
}

/// Wire schema: `Tool.TextContent`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ToolTextContent {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ToolTextContentType,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ToolFileContentType {
    #[default]
    #[serde(rename = "file")]
    File,
}

impl ToolFileContentType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::File => "file",
        }
    }
}

/// Wire schema: `Tool.FileContent`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ToolFileContent {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ToolFileContentType,
    /// Wire field: `uri`.
    #[serde(rename = "uri")]
    pub uri: String,
    /// Wire field: `mime`.
    #[serde(rename = "mime")]
    pub mime: String,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Wire schema: `Tool.Content`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Tool.Content`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ToolContent {
    TextContent(ToolTextContent),
    FileContent(ToolFileContent),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolSuccessData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `content`.
    #[serde(rename = "content")]
    pub content: Vec<ToolContent>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `executed`.
    #[serde(rename = "executed")]
    pub executed: bool,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
}

/// Wire schema: `session.tool.success`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolSuccess {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionToolSuccessType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionToolSuccessDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionToolSuccessData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionToolFailedType {
    #[default]
    #[serde(rename = "session.tool.failed")]
    SessionToolFailed,
}

impl SessionToolFailedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionToolFailed => "session.tool.failed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolFailedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC3ea984aceae,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolFailedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: SessionStructuredError,
    /// Wire field: `content`.
    #[serde(default, rename = "content", skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<ToolContent>>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `executed`.
    #[serde(rename = "executed")]
    pub executed: bool,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
}

/// Wire schema: `session.tool.failed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolFailed {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionToolFailedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionToolFailedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionToolFailedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionRetryScheduledType {
    #[default]
    #[serde(rename = "session.retry.scheduled")]
    SessionRetryScheduled,
}

impl SessionRetryScheduledType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionRetryScheduled => "session.retry.scheduled",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRetryScheduledDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRetryScheduledData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `attempt`.
    #[serde(rename = "attempt")]
    pub attempt: i64,
    /// Wire field: `at`.
    #[serde(rename = "at")]
    pub at: i64,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: SessionStructuredError,
}

/// Wire schema: `session.retry.scheduled`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRetryScheduled {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionRetryScheduledType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionRetryScheduledDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionRetryScheduledData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionCompactionStartedType {
    #[default]
    #[serde(rename = "session.compaction.started")]
    SessionCompactionStarted,
}

impl SessionCompactionStartedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionCompactionStarted => "session.compaction.started",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCompactionStartedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionCompactionStartedDataReason {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "manual")]
    Manual,
}

impl SessionCompactionStartedDataReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCompactionStartedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `reason`.
    #[serde(rename = "reason")]
    pub reason: SessionCompactionStartedDataReason,
    /// Wire field: `inputID`.
    #[serde(default, rename = "inputID", skip_serializing_if = "Option::is_none")]
    pub input_id: Option<SessionMessageId>,
}

/// Wire schema: `session.compaction.started`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCompactionStarted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionCompactionStartedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionCompactionStartedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionCompactionStartedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionCompactionEndedType {
    #[default]
    #[serde(rename = "session.compaction.ended")]
    SessionCompactionEnded,
}

impl SessionCompactionEndedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionCompactionEnded => "session.compaction.ended",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCompactionEndedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionCompactionEndedDataReason {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "manual")]
    Manual,
}

impl SessionCompactionEndedDataReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCompactionEndedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `reason`.
    #[serde(rename = "reason")]
    pub reason: SessionCompactionEndedDataReason,
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRef>,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `cost`.
    #[serde(default, rename = "cost", skip_serializing_if = "Option::is_none")]
    pub cost: Option<MoneyUsd>,
    /// Wire field: `tokens`.
    #[serde(default, rename = "tokens", skip_serializing_if = "Option::is_none")]
    pub tokens: Option<TokenUsageInfo>,
}

/// Wire schema: `session.compaction.ended`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCompactionEnded {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionCompactionEndedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionCompactionEndedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionCompactionEndedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionCompactionFailedType {
    #[default]
    #[serde(rename = "session.compaction.failed")]
    SessionCompactionFailed,
}

impl SessionCompactionFailedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionCompactionFailed => "session.compaction.failed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCompactionFailedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionCompactionFailedDataReason {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "manual")]
    Manual,
}

impl SessionCompactionFailedDataReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCompactionFailedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `reason`.
    #[serde(rename = "reason")]
    pub reason: SessionCompactionFailedDataReason,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: SessionStructuredError,
    /// Wire field: `inputID`.
    #[serde(default, rename = "inputID", skip_serializing_if = "Option::is_none")]
    pub input_id: Option<SessionMessageId>,
    /// Wire field: `cost`.
    #[serde(default, rename = "cost", skip_serializing_if = "Option::is_none")]
    pub cost: Option<MoneyUsd>,
    /// Wire field: `tokens`.
    #[serde(default, rename = "tokens", skip_serializing_if = "Option::is_none")]
    pub tokens: Option<TokenUsageInfo>,
}

/// Wire schema: `session.compaction.failed`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCompactionFailed {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionCompactionFailedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionCompactionFailedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionCompactionFailedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionRevertStagedType {
    #[default]
    #[serde(rename = "session.revert.staged")]
    SessionRevertStaged,
}

impl SessionRevertStagedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionRevertStaged => "session.revert.staged",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRevertStagedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

/// Wire schema: `Session.Revert`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRevert {
    /// Wire field: `messageID`.
    #[serde(rename = "messageID")]
    pub message_id: SessionMessageId,
    /// Wire field: `partID`.
    #[serde(default, rename = "partID", skip_serializing_if = "Option::is_none")]
    pub part_id: Option<String>,
    /// Wire field: `snapshot`.
    #[serde(default, rename = "snapshot", skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<SnapshotId>,
    /// Wire field: `files`.
    #[serde(default, rename = "files", skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<FileDiffInfo>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRevertStagedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `revert`.
    #[serde(rename = "revert")]
    pub revert: SessionRevert,
}

/// Wire schema: `session.revert.staged`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRevertStaged {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionRevertStagedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionRevertStagedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionRevertStagedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionRevertClearedType {
    #[default]
    #[serde(rename = "session.revert.cleared")]
    SessionRevertCleared,
}

impl SessionRevertClearedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionRevertCleared => "session.revert.cleared",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRevertClearedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRevertClearedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
}

/// Wire schema: `session.revert.cleared`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRevertCleared {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionRevertClearedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionRevertClearedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionRevertClearedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionRevertCommittedType {
    #[default]
    #[serde(rename = "session.revert.committed")]
    SessionRevertCommitted,
}

impl SessionRevertCommittedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionRevertCommitted => "session.revert.committed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRevertCommittedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRevertCommittedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `to`.
    #[serde(rename = "to")]
    pub to: SessionMessageId,
}

/// Wire schema: `session.revert.committed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRevertCommitted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionRevertCommittedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionRevertCommittedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionRevertCommittedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionUsageRecordedType {
    #[default]
    #[serde(rename = "session.usage.recorded")]
    SessionUsageRecorded,
}

impl SessionUsageRecordedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionUsageRecorded => "session.usage.recorded",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionUsageRecordedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionUsageRecordedDataSource {
    #[serde(rename = "title")]
    Title,
    #[serde(rename = "compaction")]
    Compaction,
    #[serde(rename = "generate")]
    Generate,
}

impl SessionUsageRecordedDataSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Compaction => "compaction",
            Self::Generate => "generate",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionUsageRecordedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `source`.
    #[serde(rename = "source")]
    pub source: SessionUsageRecordedDataSource,
    /// Wire field: `cost`.
    #[serde(rename = "cost")]
    pub cost: MoneyUsd,
    /// Wire field: `tokens`.
    #[serde(rename = "tokens")]
    pub tokens: TokenUsageInfo,
}

/// Wire schema: `session.usage.recorded`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionUsageRecorded {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionUsageRecordedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionUsageRecordedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionUsageRecordedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageContentUpdatedType {
    #[default]
    #[serde(rename = "session.message.content.updated")]
    SessionMessageContentUpdated,
}

impl SessionMessageContentUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionMessageContentUpdated => "session.message.content.updated",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageContentUpdatedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageAssistantTextType {
    #[default]
    #[serde(rename = "text")]
    Text,
}

impl SessionMessageAssistantTextType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Text => "text",
        }
    }
}

/// Wire schema: `Session.Message.Assistant.Text`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageAssistantText {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageAssistantTextType,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageAssistantReasoningType {
    #[default]
    #[serde(rename = "reasoning")]
    Reasoning,
}

impl SessionMessageAssistantReasoningType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Reasoning => "reasoning",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageAssistantReasoningTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `completed`.
    #[serde(default, rename = "completed", skip_serializing_if = "Option::is_none")]
    pub completed: Option<f64>,
}

/// Wire schema: `Session.Message.Assistant.Reasoning`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageAssistantReasoning {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageAssistantReasoningType,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
    /// Wire field: `time`.
    #[serde(default, rename = "time", skip_serializing_if = "Option::is_none")]
    pub time: Option<SessionMessageAssistantReasoningTime>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageAssistantToolType {
    #[default]
    #[serde(rename = "tool")]
    Tool,
}

impl SessionMessageAssistantToolType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Tool => "tool",
        }
    }
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageToolStateStreamingStatus {
    #[default]
    #[serde(rename = "streaming")]
    Streaming,
}

impl SessionMessageToolStateStreamingStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Streaming => "streaming",
        }
    }
}

/// Wire schema: `Session.Message.ToolState.Streaming`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageToolStateStreaming {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: SessionMessageToolStateStreamingStatus,
    /// Wire field: `input`.
    #[serde(rename = "input")]
    pub input: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageToolStateRunningStatus {
    #[default]
    #[serde(rename = "running")]
    Running,
}

impl SessionMessageToolStateRunningStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
        }
    }
}

/// Wire schema: `Session.Message.ToolState.Running`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageToolStateRunning {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: SessionMessageToolStateRunningStatus,
    /// Wire field: `input`.
    #[serde(rename = "input")]
    pub input: std::collections::BTreeMap<String, serde_json::Value>,
    /// Wire field: `metadata`.
    #[serde(rename = "metadata")]
    pub metadata: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageToolStateCompletedStatus {
    #[default]
    #[serde(rename = "completed")]
    Completed,
}

impl SessionMessageToolStateCompletedStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Completed => "completed",
        }
    }
}

/// Wire schema: `Session.Message.ToolState.Completed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageToolStateCompleted {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: SessionMessageToolStateCompletedStatus,
    /// Wire field: `input`.
    #[serde(rename = "input")]
    pub input: std::collections::BTreeMap<String, serde_json::Value>,
    /// Wire field: `content`.
    #[serde(rename = "content")]
    pub content: Vec<ToolContent>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageToolStateErrorStatus {
    #[default]
    #[serde(rename = "error")]
    Error,
}

impl SessionMessageToolStateErrorStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Error => "error",
        }
    }
}

/// Wire schema: `Session.Message.ToolState.Error`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageToolStateError {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: SessionMessageToolStateErrorStatus,
    /// Wire field: `input`.
    #[serde(rename = "input")]
    pub input: std::collections::BTreeMap<String, serde_json::Value>,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: SessionStructuredError,
    /// Wire field: `content`.
    #[serde(default, rename = "content", skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<ToolContent>>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `SessionMessageAssistantToolState`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionMessageAssistantToolState {
    Streaming(SessionMessageToolStateStreaming),
    Running(SessionMessageToolStateRunning),
    Completed(SessionMessageToolStateCompleted),
    Error(SessionMessageToolStateError),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageAssistantToolTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `ran`.
    #[serde(default, rename = "ran", skip_serializing_if = "Option::is_none")]
    pub ran: Option<f64>,
    /// Wire field: `completed`.
    #[serde(default, rename = "completed", skip_serializing_if = "Option::is_none")]
    pub completed: Option<f64>,
}

/// Wire schema: `Session.Message.Assistant.Tool`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageAssistantTool {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageAssistantToolType,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `executed`.
    #[serde(default, rename = "executed", skip_serializing_if = "Option::is_none")]
    pub executed: Option<bool>,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
    /// Wire field: `state`.
    #[serde(rename = "state")]
    pub state: SessionMessageAssistantToolState,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageAssistantToolTime,
}

/// Wire schema: `Session.Message.AssistantContent.Encoded`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Session.Message.AssistantContent.Encoded`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionMessageAssistantContentEncoded {
    Text(SessionMessageAssistantText),
    Reasoning(SessionMessageAssistantReasoning),
    Tool(SessionMessageAssistantTool),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageContentUpdatedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `messageID`.
    #[serde(rename = "messageID")]
    pub message_id: SessionMessageId,
    /// Wire field: `content`.
    #[serde(rename = "content")]
    pub content: Vec<SessionMessageAssistantContentEncoded>,
}

/// Wire schema: `session.message.content.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageContentUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageContentUpdatedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: SessionMessageContentUpdatedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionMessageContentUpdatedData,
}

/// Wire schema: `Session.Event.Durable`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Session.Event.Durable`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionEventDurable {
    Created(SessionCreated),
    Selected(SessionAgentSelected),
    Selected2(SessionModelSelected),
    Moved(SessionMoved),
    Renamed(SessionRenamed),
    Updated(SessionMetadataUpdated),
    Permissions(SessionPermissions),
    Viewed(SessionViewed),
    Archived(SessionArchived),
    Unarchived(SessionUnarchived),
    Deleted(SessionDeleted),
    Forked(SessionForked),
    Delivered(SessionInboxDelivered),
    Enqueued(SessionInboxEnqueued),
    Cancelled(SessionInboxCancelled),
    Changed(SessionInboxDeliveryChanged),
    Started(SessionExecutionStarted),
    Succeeded(SessionExecutionSucceeded),
    Failed(SessionExecutionFailed),
    Interrupted(SessionExecutionInterrupted),
    Updated2(SessionInstructionsUpdated),
    Synthetic(SessionSynthetic),
    Activated(SessionSkillActivated),
    Started2(SessionShellStarted),
    Ended(SessionShellEnded),
    Started3(SessionStepStarted),
    FirstToken(SessionStepFirstToken),
    Streamed(SessionStepStreamed),
    Ended2(SessionStepEnded),
    Failed2(SessionStepFailed),
    Started4(SessionTextStarted),
    Ended3(SessionTextEnded),
    Started5(SessionReasoningStarted),
    Ended4(SessionReasoningEnded),
    Started6(SessionToolInputStarted),
    Ended5(SessionToolInputEnded),
    Called(SessionToolCalled),
    Success(SessionToolSuccess),
    Failed3(SessionToolFailed),
    Scheduled(SessionRetryScheduled),
    Started7(SessionCompactionStarted),
    Ended6(SessionCompactionEnded),
    Failed4(SessionCompactionFailed),
    Staged(SessionRevertStaged),
    Cleared(SessionRevertCleared),
    Committed(SessionRevertCommitted),
    Recorded(SessionUsageRecorded),
    Updated3(SessionMessageContentUpdated),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxCompactionTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInboxCompactionType {
    #[default]
    #[serde(rename = "compaction")]
    Compaction,
}

impl SessionInboxCompactionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Compaction => "compaction",
        }
    }
}

/// Wire schema: `Session.Inbox.Compaction`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxCompaction {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionInboxCompactionTime,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInboxCompactionType,
    /// Wire field: `payload`.
    #[serde(rename = "payload")]
    pub payload: SessionInboxCompactionPayload,
    /// Wire field: `delivery`.
    #[serde(rename = "delivery")]
    pub delivery: SessionInboxDelivery,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxUserTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInboxUserType {
    #[default]
    #[serde(rename = "user")]
    User,
}

impl SessionInboxUserType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::User => "user",
        }
    }
}

/// Wire schema: `Session.Inbox.User`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxUser {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionInboxUserTime,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInboxUserType,
    /// Wire field: `payload`.
    #[serde(rename = "payload")]
    pub payload: SessionInboxUserPayload,
    /// Wire field: `delivery`.
    #[serde(rename = "delivery")]
    pub delivery: SessionInboxDelivery,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxSyntheticTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInboxSyntheticType {
    #[default]
    #[serde(rename = "synthetic")]
    Synthetic,
}

impl SessionInboxSyntheticType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Synthetic => "synthetic",
        }
    }
}

/// Wire schema: `Session.Inbox.Synthetic`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxSynthetic {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionInboxSyntheticTime,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInboxSyntheticType,
    /// Wire field: `payload`.
    #[serde(rename = "payload")]
    pub payload: SessionInboxSyntheticPayload,
    /// Wire field: `delivery`.
    #[serde(rename = "delivery")]
    pub delivery: SessionInboxDelivery,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxMoveTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionInboxMoveType {
    #[default]
    #[serde(rename = "move")]
    Move,
}

impl SessionInboxMoveType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Move => "move",
        }
    }
}

/// Wire schema: `Session.Inbox.MovePayload`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxMovePayload {
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: ProjectId,
    /// Wire field: `subpath`.
    #[serde(default, rename = "subpath", skip_serializing_if = "Option::is_none")]
    pub subpath: Option<RelativePath>,
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
}

/// Wire schema: `Session.Inbox.Move`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxMove {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionInboxMoveTime,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionInboxMoveType,
    /// Wire field: `delivery`.
    #[serde(rename = "delivery")]
    pub delivery: SessionInboxDelivery,
    /// Wire field: `payload`.
    #[serde(rename = "payload")]
    pub payload: SessionInboxMovePayload,
}

/// Wire schema: `Session.Inbox.Info`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Session.Inbox.Info`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionInboxInfo {
    User(SessionInboxUser),
    Synthetic(SessionInboxSynthetic),
    Compaction(SessionInboxCompaction),
    Move(SessionInboxMove),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInfoFork {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `boundary`.
    #[serde(rename = "boundary")]
    pub boundary: SessionForkBoundary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionInfoOutcome {
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "interrupted")]
    Interrupted,
}

impl SessionInfoOutcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Interrupted => "interrupted",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInfoTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `updated`.
    #[serde(rename = "updated")]
    pub updated: f64,
    /// Wire field: `busy`.
    #[serde(default, rename = "busy", skip_serializing_if = "Option::is_none")]
    pub busy: Option<f64>,
    /// Wire field: `idle`.
    #[serde(default, rename = "idle", skip_serializing_if = "Option::is_none")]
    pub idle: Option<f64>,
    /// Wire field: `viewed`.
    #[serde(default, rename = "viewed", skip_serializing_if = "Option::is_none")]
    pub viewed: Option<f64>,
    /// Wire field: `archived`.
    #[serde(default, rename = "archived", skip_serializing_if = "Option::is_none")]
    pub archived: Option<f64>,
}

/// Wire schema: `Session.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionId,
    /// Wire field: `parentID`.
    #[serde(default, rename = "parentID", skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<SessionId>,
    /// Wire field: `fork`.
    #[serde(default, rename = "fork", skip_serializing_if = "Option::is_none")]
    pub fork: Option<SessionInfoFork>,
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: ProjectId,
    /// Wire field: `agent`.
    #[serde(default, rename = "agent", skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentId>,
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRef>,
    /// Wire field: `cost`.
    #[serde(rename = "cost")]
    pub cost: MoneyUsd,
    /// Wire field: `tokens`.
    #[serde(rename = "tokens")]
    pub tokens: TokenUsageInfo,
    /// Wire field: `outcome`.
    #[serde(default, rename = "outcome", skip_serializing_if = "Option::is_none")]
    pub outcome: Option<SessionInfoOutcome>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionInfoTime,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `subpath`.
    #[serde(default, rename = "subpath", skip_serializing_if = "Option::is_none")]
    pub subpath: Option<RelativePath>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<SessionMetadata>,
    /// Wire field: `permissions`.
    #[serde(default, rename = "permissions", skip_serializing_if = "Option::is_none")]
    pub permissions: Option<PermissionRuleset>,
    /// Wire field: `revert`.
    #[serde(default, rename = "revert", skip_serializing_if = "Option::is_none")]
    pub revert: Option<SessionRevert>,
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageAgentSelectedTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageAgentSelectedType {
    #[default]
    #[serde(rename = "agent-switched")]
    AgentSwitched,
}

impl SessionMessageAgentSelectedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AgentSwitched => "agent-switched",
        }
    }
}

/// Wire schema: `Session.Message.AgentSelected`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageAgentSelected {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageAgentSelectedTime,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageAgentSelectedType,
    /// Wire field: `agent`.
    #[serde(rename = "agent")]
    pub agent: AgentId,
    /// Wire field: `previous`.
    #[serde(default, rename = "previous", skip_serializing_if = "Option::is_none")]
    pub previous: Option<AgentId>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageAssistantTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `firstToken`.
    #[serde(default, rename = "firstToken", skip_serializing_if = "Option::is_none")]
    pub first_token: Option<f64>,
    /// Wire field: `streamed`.
    #[serde(default, rename = "streamed", skip_serializing_if = "Option::is_none")]
    pub streamed: Option<f64>,
    /// Wire field: `completed`.
    #[serde(default, rename = "completed", skip_serializing_if = "Option::is_none")]
    pub completed: Option<f64>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageAssistantType {
    #[default]
    #[serde(rename = "assistant")]
    Assistant,
}

impl SessionMessageAssistantType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Assistant => "assistant",
        }
    }
}

/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `SessionMessageAssistantContentItem`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionMessageAssistantContentItem {
    Text(SessionMessageAssistantText),
    Reasoning(SessionMessageAssistantReasoning),
    Tool(SessionMessageAssistantTool),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageAssistantSnapshot {
    /// Wire field: `start`.
    #[serde(default, rename = "start", skip_serializing_if = "Option::is_none")]
    pub start: Option<SnapshotId>,
    /// Wire field: `end`.
    #[serde(default, rename = "end", skip_serializing_if = "Option::is_none")]
    pub end: Option<SnapshotId>,
    /// Wire field: `files`.
    #[serde(default, rename = "files", skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<RelativePath>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionMessageAssistantFinish {
    #[serde(rename = "stop")]
    Stop,
    #[serde(rename = "length")]
    Length,
    #[serde(rename = "tool-calls")]
    ToolCalls,
    #[serde(rename = "content-filter")]
    ContentFilter,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "unknown")]
    Unknown,
}

impl SessionMessageAssistantFinish {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Stop => "stop",
            Self::Length => "length",
            Self::ToolCalls => "tool-calls",
            Self::ContentFilter => "content-filter",
            Self::Error => "error",
            Self::Unknown => "unknown",
        }
    }
}

/// Wire schema: `Session.Message.Assistant.Retry`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageAssistantRetry {
    /// Wire field: `attempt`.
    #[serde(rename = "attempt")]
    pub attempt: i64,
    /// Wire field: `at`.
    #[serde(rename = "at")]
    pub at: f64,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: SessionStructuredError,
}

/// Wire schema: `Session.Message.Assistant`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageAssistant {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageAssistantTime,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageAssistantType,
    /// Wire field: `agent`.
    #[serde(rename = "agent")]
    pub agent: AgentId,
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: ModelRef,
    /// Wire field: `content`.
    #[serde(rename = "content")]
    pub content: Vec<SessionMessageAssistantContentItem>,
    /// Wire field: `snapshot`.
    #[serde(default, rename = "snapshot", skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<SessionMessageAssistantSnapshot>,
    /// Wire field: `finish`.
    #[serde(default, rename = "finish", skip_serializing_if = "Option::is_none")]
    pub finish: Option<SessionMessageAssistantFinish>,
    /// Wire field: `rawFinish`.
    #[serde(default, rename = "rawFinish", skip_serializing_if = "Option::is_none")]
    pub raw_finish: Option<String>,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
    /// Wire field: `cost`.
    #[serde(default, rename = "cost", skip_serializing_if = "Option::is_none")]
    pub cost: Option<MoneyUsd>,
    /// Wire field: `tokens`.
    #[serde(default, rename = "tokens", skip_serializing_if = "Option::is_none")]
    pub tokens: Option<TokenUsageInfo>,
    /// Wire field: `error`.
    #[serde(default, rename = "error", skip_serializing_if = "Option::is_none")]
    pub error: Option<SessionStructuredError>,
    /// Wire field: `retry`.
    #[serde(default, rename = "retry", skip_serializing_if = "Option::is_none")]
    pub retry: Option<SessionMessageAssistantRetry>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageCompactionRunningType {
    #[default]
    #[serde(rename = "compaction")]
    Compaction,
}

impl SessionMessageCompactionRunningType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Compaction => "compaction",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageCompactionRunningTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageCompactionRunningStatus {
    #[default]
    #[serde(rename = "running")]
    Running,
}

impl SessionMessageCompactionRunningStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionMessageCompactionRunningReason {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "manual")]
    Manual,
}

impl SessionMessageCompactionRunningReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
        }
    }
}

/// Wire schema: `Session.Message.Compaction.Running`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageCompactionRunning {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageCompactionRunningType,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageCompactionRunningTime,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: SessionMessageCompactionRunningStatus,
    /// Wire field: `reason`.
    #[serde(rename = "reason")]
    pub reason: SessionMessageCompactionRunningReason,
    /// Wire field: `summary`.
    #[serde(rename = "summary")]
    pub summary: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageCompactionCompletedType {
    #[default]
    #[serde(rename = "compaction")]
    Compaction,
}

impl SessionMessageCompactionCompletedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Compaction => "compaction",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageCompactionCompletedTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageCompactionCompletedStatus {
    #[default]
    #[serde(rename = "completed")]
    Completed,
}

impl SessionMessageCompactionCompletedStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Completed => "completed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionMessageCompactionCompletedReason {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "manual")]
    Manual,
}

impl SessionMessageCompactionCompletedReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
        }
    }
}

/// Wire schema: `Session.Message.Compaction.Completed`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageCompactionCompleted {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageCompactionCompletedType,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageCompactionCompletedTime,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: SessionMessageCompactionCompletedStatus,
    /// Wire field: `reason`.
    #[serde(rename = "reason")]
    pub reason: SessionMessageCompactionCompletedReason,
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRef>,
    /// Wire field: `native`.
    #[serde(default, rename = "native", skip_serializing_if = "Option::is_none")]
    pub native: Option<SessionMessageNative>,
    /// Wire field: `summary`.
    #[serde(rename = "summary")]
    pub summary: String,
    /// Wire field: `cost`.
    #[serde(default, rename = "cost", skip_serializing_if = "Option::is_none")]
    pub cost: Option<MoneyUsd>,
    /// Wire field: `tokens`.
    #[serde(default, rename = "tokens", skip_serializing_if = "Option::is_none")]
    pub tokens: Option<TokenUsageInfo>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageCompactionFailedType {
    #[default]
    #[serde(rename = "compaction")]
    Compaction,
}

impl SessionMessageCompactionFailedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Compaction => "compaction",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageCompactionFailedTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageCompactionFailedStatus {
    #[default]
    #[serde(rename = "failed")]
    Failed,
}

impl SessionMessageCompactionFailedStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionMessageCompactionFailedReason {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "manual")]
    Manual,
}

impl SessionMessageCompactionFailedReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
        }
    }
}

/// Wire schema: `Session.Message.Compaction.Failed`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageCompactionFailed {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageCompactionFailedType,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageCompactionFailedTime,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: SessionMessageCompactionFailedStatus,
    /// Wire field: `reason`.
    #[serde(rename = "reason")]
    pub reason: SessionMessageCompactionFailedReason,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: SessionStructuredError,
    /// Wire field: `cost`.
    #[serde(default, rename = "cost", skip_serializing_if = "Option::is_none")]
    pub cost: Option<MoneyUsd>,
    /// Wire field: `tokens`.
    #[serde(default, rename = "tokens", skip_serializing_if = "Option::is_none")]
    pub tokens: Option<TokenUsageInfo>,
}

/// Wire schema: `Session.Message.Compaction`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Session.Message.Compaction`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionMessageCompaction {
    Running(SessionMessageCompactionRunning),
    Completed(SessionMessageCompactionCompleted),
    Failed(SessionMessageCompactionFailed),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageIdleTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageIdleType {
    #[default]
    #[serde(rename = "idle")]
    Idle,
}

impl SessionMessageIdleType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Idle => "idle",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionMessageIdleOutcome {
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "interrupted")]
    Interrupted,
}

impl SessionMessageIdleOutcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Interrupted => "interrupted",
        }
    }
}

/// Wire schema: `Session.Message.Idle`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageIdle {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageIdleTime,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageIdleType,
    /// Wire field: `outcome`.
    #[serde(rename = "outcome")]
    pub outcome: SessionMessageIdleOutcome,
    /// Wire field: `error`.
    #[serde(default, rename = "error", skip_serializing_if = "Option::is_none")]
    pub error: Option<SessionStructuredError>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageModelSelectedTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageModelSelectedType {
    #[default]
    #[serde(rename = "model-switched")]
    ModelSwitched,
}

impl SessionMessageModelSelectedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ModelSwitched => "model-switched",
        }
    }
}

/// Wire schema: `Session.Message.ModelSelected`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageModelSelected {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageModelSelectedTime,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageModelSelectedType,
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: ModelRef,
    /// Wire field: `previous`.
    #[serde(default, rename = "previous", skip_serializing_if = "Option::is_none")]
    pub previous: Option<ModelRef>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageLocationSwitchedTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageLocationSwitchedType {
    #[default]
    #[serde(rename = "location-switched")]
    LocationSwitched,
}

impl SessionMessageLocationSwitchedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::LocationSwitched => "location-switched",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageLocationSwitchedPrevious {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `projectID`.
    #[serde(default, rename = "projectID", skip_serializing_if = "Option::is_none")]
    pub project_id: Option<ProjectId>,
    /// Wire field: `subpath`.
    #[serde(default, rename = "subpath", skip_serializing_if = "Option::is_none")]
    pub subpath: Option<RelativePath>,
}

/// Wire schema: `Session.Message.LocationSwitched`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageLocationSwitched {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageLocationSwitchedTime,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageLocationSwitchedType,
    /// Wire field: `projectID`.
    #[serde(default, rename = "projectID", skip_serializing_if = "Option::is_none")]
    pub project_id: Option<ProjectId>,
    /// Wire field: `subpath`.
    #[serde(default, rename = "subpath", skip_serializing_if = "Option::is_none")]
    pub subpath: Option<RelativePath>,
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `previous`.
    #[serde(default, rename = "previous", skip_serializing_if = "Option::is_none")]
    pub previous: Option<SessionMessageLocationSwitchedPrevious>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageUserTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageUserType {
    #[default]
    #[serde(rename = "user")]
    User,
}

impl SessionMessageUserType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::User => "user",
        }
    }
}

/// Wire schema: `Session.Message.User`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageUser {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageUserTime,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `files`.
    #[serde(default, rename = "files", skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<PromptFileAttachment>>,
    /// Wire field: `agents`.
    #[serde(default, rename = "agents", skip_serializing_if = "Option::is_none")]
    pub agents: Option<Vec<PromptAgentAttachment>>,
    /// Wire field: `skills`.
    #[serde(default, rename = "skills", skip_serializing_if = "Option::is_none")]
    pub skills: Option<Vec<PromptSkillAttachment>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageUserType,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageSyntheticTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageSyntheticType {
    #[default]
    #[serde(rename = "synthetic")]
    Synthetic,
}

impl SessionMessageSyntheticType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Synthetic => "synthetic",
        }
    }
}

/// Wire schema: `Session.Message.Synthetic`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageSynthetic {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageSyntheticTime,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageSyntheticType,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageSystemTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageSystemType {
    #[default]
    #[serde(rename = "system")]
    System,
}

impl SessionMessageSystemType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::System => "system",
        }
    }
}

/// Wire schema: `Session.Message.System`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageSystem {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageSystemTime,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageSystemType,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageSkillTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageSkillType {
    #[default]
    #[serde(rename = "skill")]
    Skill,
}

impl SessionMessageSkillType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Skill => "skill",
        }
    }
}

/// Wire schema: `Session.Message.Skill`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageSkill {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageSkillTime,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageSkillType,
    /// Wire field: `skill`.
    #[serde(rename = "skill")]
    pub skill: SkillId,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: SkillName,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageShellTime {
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `completed`.
    #[serde(default, rename = "completed", skip_serializing_if = "Option::is_none")]
    pub completed: Option<f64>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionMessageShellType {
    #[default]
    #[serde(rename = "shell")]
    Shell,
}

impl SessionMessageShellType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Shell => "shell",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionMessageShellStatus {
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "exited")]
    Exited,
    #[serde(rename = "timeout")]
    Timeout,
    #[serde(rename = "killed")]
    Killed,
}

impl SessionMessageShellStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Exited => "exited",
            Self::Timeout => "timeout",
            Self::Killed => "killed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionMessageShellExitVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl SessionMessageShellExitVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `SessionMessageShellExit`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionMessageShellExit {
    Number(f64),
    SessionMessageShellExitVariant2(SessionMessageShellExitVariant2),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageShellOutput {
    /// Wire field: `output`.
    #[serde(rename = "output")]
    pub output: String,
    /// Wire field: `cursor`.
    #[serde(rename = "cursor")]
    pub cursor: i64,
    /// Wire field: `size`.
    #[serde(rename = "size")]
    pub size: i64,
    /// Wire field: `truncated`.
    #[serde(rename = "truncated")]
    pub truncated: bool,
}

/// Wire schema: `Session.Message.Shell`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessageShell {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SessionMessageId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: SessionMessageShellTime,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionMessageShellType,
    /// Wire field: `shellID`.
    #[serde(rename = "shellID")]
    pub shell_id: ShellId,
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: String,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: SessionMessageShellStatus,
    /// Wire field: `exit`.
    #[serde(default, rename = "exit", skip_serializing_if = "Option::is_none")]
    pub exit: Option<SessionMessageShellExit>,
    /// Wire field: `output`.
    #[serde(default, rename = "output", skip_serializing_if = "Option::is_none")]
    pub output: Option<SessionMessageShellOutput>,
}

/// Wire schema: `Session.Message.Info`.
/// Untagged union; serde matches variants in declared order (wire schema `Session.Message.Info`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionMessageInfo {
    AgentSelected(SessionMessageAgentSelected),
    ModelSelected(SessionMessageModelSelected),
    LocationSwitched(SessionMessageLocationSwitched),
    User(SessionMessageUser),
    Synthetic(SessionMessageSynthetic),
    System(SessionMessageSystem),
    Skill(SessionMessageSkill),
    Shell(SessionMessageShell),
    Assistant(SessionMessageAssistant),
    Compaction(SessionMessageCompaction),
    Idle(SessionMessageIdle),
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionActiveType {
    #[default]
    #[serde(rename = "running")]
    Running,
}

impl SessionActiveType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
        }
    }
}

/// Wire schema: `SessionActive`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionActive {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionActiveType,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionBusyErrorEncodedTag {
    #[default]
    #[serde(rename = "SessionBusyError")]
    SessionBusyError,
}

impl SessionBusyErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionBusyError => "SessionBusyError",
        }
    }
}

/// Wire schema: `SessionBusyErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionBusyErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: SessionBusyErrorEncodedTag,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionGenerateResponseData {
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `tokens`.
    #[serde(rename = "tokens")]
    pub tokens: TokenUsageInfo,
    /// Wire field: `cost`.
    #[serde(rename = "cost")]
    pub cost: MoneyUsd,
}

/// Wire schema: `SessionGenerateResponse`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionGenerateResponse {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionGenerateResponseData,
}

/// Wire schema: `SessionInterruptResponse`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInterruptResponse {
    /// Whether an active execution owned by this OpenCode process was interrupted.
    #[serde(rename = "interrupted")]
    pub interrupted: bool,
}

/// Wire schema: `SessionLogItem`.
/// Untagged union; serde matches variants in declared order (wire schema `SessionLogItem`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionLogItem {
    Durable(SessionEventDurable),
    Synced(EventLogSynced),
}

/// Wire schema: `SessionLogItemEncoded`.
pub type SessionLogItemEncoded = String;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessagesResponseCursor {
    /// Wire field: `previous`.
    #[serde(default, rename = "previous", skip_serializing_if = "Option::is_none")]
    pub previous: Option<String>,
    /// Wire field: `next`.
    #[serde(default, rename = "next", skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// Wire schema: `SessionMessagesResponse`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMessagesResponse {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<SessionMessageInfo>,
    /// Wire field: `cursor`.
    #[serde(rename = "cursor")]
    pub cursor: SessionMessagesResponseCursor,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "SessionNotFoundError")]
    SessionNotFoundError,
}

impl SessionNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionNotFoundError => "SessionNotFoundError",
        }
    }
}

/// Wire schema: `SessionNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: SessionNotFoundErrorEncodedTag,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `SessionStats.Activity`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatsActivity {
    /// Wire field: `date`.
    #[serde(rename = "date")]
    pub date: String,
    /// Wire field: `steps`.
    #[serde(rename = "steps")]
    pub steps: i64,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatsInfoRange {
    /// Wire field: `from`.
    #[serde(rename = "from")]
    pub from: f64,
    /// Wire field: `to`.
    #[serde(rename = "to")]
    pub to: f64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStatsToolsVariant1Mode {
    #[default]
    #[serde(rename = "none")]
    None,
}

impl SessionStatsToolsVariant1Mode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::None => "none",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatsToolsVariant1 {
    /// Wire field: `mode`.
    #[serde(rename = "mode")]
    pub mode: SessionStatsToolsVariant1Mode,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStatsToolsVariant2Mode {
    #[default]
    #[serde(rename = "summary")]
    Summary,
}

impl SessionStatsToolsVariant2Mode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Summary => "summary",
        }
    }
}

/// Wire schema: `SessionStats.ToolTotals`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatsToolTotals {
    /// Wire field: `calls`.
    #[serde(rename = "calls")]
    pub calls: i64,
    /// Wire field: `succeeded`.
    #[serde(rename = "succeeded")]
    pub succeeded: i64,
    /// Wire field: `failed`.
    #[serde(rename = "failed")]
    pub failed: i64,
    /// Wire field: `unfinished`.
    #[serde(rename = "unfinished")]
    pub unfinished: i64,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatsToolsVariant2 {
    /// Wire field: `mode`.
    #[serde(rename = "mode")]
    pub mode: SessionStatsToolsVariant2Mode,
    /// Wire field: `totals`.
    #[serde(rename = "totals")]
    pub totals: SessionStatsToolTotals,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStatsToolsVariant3Mode {
    #[default]
    #[serde(rename = "detail")]
    Detail,
}

impl SessionStatsToolsVariant3Mode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Detail => "detail",
        }
    }
}

/// Wire schema: `SessionStats.ToolUsage`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatsToolUsage {
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `calls`.
    #[serde(rename = "calls")]
    pub calls: i64,
    /// Wire field: `succeeded`.
    #[serde(rename = "succeeded")]
    pub succeeded: i64,
    /// Wire field: `failed`.
    #[serde(rename = "failed")]
    pub failed: i64,
    /// Wire field: `unfinished`.
    #[serde(rename = "unfinished")]
    pub unfinished: i64,
    /// Wire field: `durationP50`.
    #[serde(default, rename = "durationP50", skip_serializing_if = "Option::is_none")]
    pub duration_p50: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatsToolsVariant3 {
    /// Wire field: `mode`.
    #[serde(rename = "mode")]
    pub mode: SessionStatsToolsVariant3Mode,
    /// Wire field: `totals`.
    #[serde(rename = "totals")]
    pub totals: SessionStatsToolTotals,
    /// Wire field: `usage`.
    #[serde(rename = "usage")]
    pub usage: Vec<SessionStatsToolUsage>,
}

/// Wire schema: `SessionStats.Tools`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `SessionStats.Tools`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionStatsTools {
    None(SessionStatsToolsVariant1),
    Summary(SessionStatsToolsVariant2),
    Detail(SessionStatsToolsVariant3),
}

/// Wire schema: `SessionStats.ModelUsage`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatsModelUsage {
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: ModelRef,
    /// Wire field: `steps`.
    #[serde(rename = "steps")]
    pub steps: i64,
    /// Wire field: `tokens`.
    #[serde(rename = "tokens")]
    pub tokens: TokenUsageInfo,
    /// Wire field: `cost`.
    #[serde(rename = "cost")]
    pub cost: MoneyUsd,
}

/// Wire schema: `SessionStats.Info`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatsInfo {
    /// Wire field: `range`.
    #[serde(rename = "range")]
    pub range: SessionStatsInfoRange,
    /// Wire field: `sessions`.
    #[serde(rename = "sessions")]
    pub sessions: i64,
    /// Wire field: `subagents`.
    #[serde(rename = "subagents")]
    pub subagents: i64,
    /// Wire field: `prompts`.
    #[serde(rename = "prompts")]
    pub prompts: i64,
    /// Wire field: `steps`.
    #[serde(rename = "steps")]
    pub steps: i64,
    /// Wire field: `tokens`.
    #[serde(rename = "tokens")]
    pub tokens: TokenUsageInfo,
    /// Wire field: `cost`.
    #[serde(rename = "cost")]
    pub cost: MoneyUsd,
    /// Wire field: `tools`.
    #[serde(rename = "tools")]
    pub tools: SessionStatsTools,
    /// Wire field: `activeDays`.
    #[serde(rename = "activeDays")]
    pub active_days: i64,
    /// Wire field: `streak`.
    #[serde(rename = "streak")]
    pub streak: i64,
    /// Wire field: `activity`.
    #[serde(rename = "activity")]
    pub activity: Vec<SessionStatsActivity>,
    /// Wire field: `models`.
    #[serde(rename = "models")]
    pub models: Vec<SessionStatsModelUsage>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStatusVariant1Type {
    #[default]
    #[serde(rename = "idle")]
    Idle,
}

impl SessionStatusVariant1Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Idle => "idle",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatusVariant1 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionStatusVariant1Type,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStatusVariant2Type {
    #[default]
    #[serde(rename = "retry")]
    Retry,
}

impl SessionStatusVariant2Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Retry => "retry",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatusVariant2Action {
    /// Wire field: `reason`.
    #[serde(rename = "reason")]
    pub reason: String,
    /// Wire field: `provider`.
    #[serde(rename = "provider")]
    pub provider: String,
    /// Wire field: `title`.
    #[serde(rename = "title")]
    pub title: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `label`.
    #[serde(rename = "label")]
    pub label: String,
    /// Wire field: `link`.
    #[serde(default, rename = "link", skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatusVariant2 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionStatusVariant2Type,
    /// Wire field: `attempt`.
    #[serde(rename = "attempt")]
    pub attempt: i64,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `action`.
    #[serde(default, rename = "action", skip_serializing_if = "Option::is_none")]
    pub action: Option<SessionStatusVariant2Action>,
    /// Wire field: `next`.
    #[serde(rename = "next")]
    pub next: i64,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStatusVariant3Type {
    #[default]
    #[serde(rename = "busy")]
    Busy,
}

impl SessionStatusVariant3Type {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Busy => "busy",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatusVariant3 {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionStatusVariant3Type,
}

/// Wire schema: `SessionStatus`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `SessionStatus`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionStatus {
    Idle(SessionStatusVariant1),
    Retry(SessionStatusVariant2),
    Busy(SessionStatusVariant3),
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionStatusUpdatedType {
    #[default]
    #[serde(rename = "session.status")]
    SessionStatus,
}

impl SessionStatusUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionStatus => "session.status",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatusUpdatedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: SessionStatus,
}

/// Wire schema: `SessionStatusUpdated`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionStatusUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionStatusUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionStatusUpdatedData,
}

/// Wire schema: `SessionTransfer.Data`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionTransferData {
    /// Wire field: `info`.
    #[serde(rename = "info")]
    pub info: SessionInfo,
    /// Wire field: `messages`.
    #[serde(rename = "messages")]
    pub messages: Vec<SessionMessageInfo>,
}

/// Opaque pagination cursor returned as cursor.previous or cursor.next in the previous response.
pub type SessionsCursor = String;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionsResponseCursor {
    /// Wire field: `previous`.
    #[serde(default, rename = "previous", skip_serializing_if = "Option::is_none")]
    pub previous: Option<SessionsCursor>,
    /// Wire field: `next`.
    #[serde(default, rename = "next", skip_serializing_if = "Option::is_none")]
    pub next: Option<SessionsCursor>,
}

/// Wire schema: `SessionsResponse`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionsResponse {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<SessionInfo>,
    /// Wire field: `cursor`.
    #[serde(rename = "cursor")]
    pub cursor: SessionsResponseCursor,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ShellNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "ShellNotFoundError")]
    ShellNotFoundError,
}

impl ShellNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ShellNotFoundError => "ShellNotFoundError",
        }
    }
}

/// Wire schema: `ShellNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: ShellNotFoundErrorEncodedTag,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `Skill.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SkillInfo {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SkillId,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: SkillName,
    /// Wire field: `description`.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Wire field: `autoinvoke`.
    #[serde(default, rename = "autoinvoke", skip_serializing_if = "Option::is_none")]
    pub autoinvoke: Option<bool>,
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: AbsolutePath,
    /// The SKILL.md body. Empty for a skill whose body loads on demand, such as an MCP skill.
    #[serde(rename = "content")]
    pub content: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SkillLoadErrorEncodedTag {
    #[default]
    #[serde(rename = "SkillLoadError")]
    SkillLoadError,
}

impl SkillLoadErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SkillLoadError => "SkillLoadError",
        }
    }
}

/// Wire schema: `SkillLoadErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SkillLoadErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: SkillLoadErrorEncodedTag,
    /// Wire field: `skill`.
    #[serde(rename = "skill")]
    pub skill: SkillId,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SkillNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "SkillNotFoundError")]
    SkillNotFoundError,
}

impl SkillNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SkillNotFoundError => "SkillNotFoundError",
        }
    }
}

/// Wire schema: `SkillNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SkillNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: SkillNotFoundErrorEncodedTag,
    /// Wire field: `skill`.
    #[serde(rename = "skill")]
    pub skill: SkillId,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Client-chosen namespace: 1-128 letters, digits, '.', '_' or '-'.
pub type SpaceName = String;

/// Wire schema: `Space.Key`.
pub type SpaceKey = String;

/// Wire schema: `Space.Value`.
pub type SpaceValue = String;

/// Wire schema: `Space.Change`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SpaceChange {
    /// Wire field: `space`.
    #[serde(rename = "space")]
    pub space: SpaceName,
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: SpaceKey,
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: Option<SpaceValue>,
}

/// Covers this write and every change of the space before it.
pub type SpaceCursor = String;

/// Wire schema: `Space.Cursor_1`.
pub type SpaceCursor1 = String;

/// Covers every change up to this page; save it to subscribe or sync from.
pub type SpaceCursor2 = String;

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SpaceDeltaType {
    #[default]
    #[serde(rename = "delta")]
    Delta,
}

impl SpaceDeltaType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Delta => "delta",
        }
    }
}

/// Wire schema: `Space.Epoch`.
pub type SpaceEpoch = String;

/// Wire schema: `Space.Revision`.
pub type SpaceRevision = i64;

/// Wire schema: `Space.Entry`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SpaceEntry {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: SpaceKey,
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: SpaceValue,
}

/// Wire schema: `Space.Delta`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SpaceDelta {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SpaceDeltaType,
    /// Wire field: `space`.
    #[serde(rename = "space")]
    pub space: SpaceName,
    /// Wire field: `epoch`.
    #[serde(rename = "epoch")]
    pub epoch: SpaceEpoch,
    /// Wire field: `revision`.
    #[serde(rename = "revision")]
    pub revision: SpaceRevision,
    /// Wire field: `entries`.
    #[serde(rename = "entries")]
    pub entries: Vec<SpaceEntry>,
    /// Wire field: `cursor`.
    #[serde(rename = "cursor")]
    pub cursor: SpaceCursor2,
    /// Wire field: `next`.
    #[serde(default, rename = "next", skip_serializing_if = "Option::is_none")]
    pub next: Option<SpaceCursor1>,
    /// Wire field: `deleted`.
    #[serde(rename = "deleted")]
    pub deleted: Vec<SpaceKey>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SpaceSnapshotType {
    #[default]
    #[serde(rename = "snapshot")]
    Snapshot,
}

impl SpaceSnapshotType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Snapshot => "snapshot",
        }
    }
}

/// Wire schema: `Space.Snapshot`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SpaceSnapshot {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SpaceSnapshotType,
    /// Wire field: `space`.
    #[serde(rename = "space")]
    pub space: SpaceName,
    /// Wire field: `epoch`.
    #[serde(rename = "epoch")]
    pub epoch: SpaceEpoch,
    /// Wire field: `revision`.
    #[serde(rename = "revision")]
    pub revision: SpaceRevision,
    /// Wire field: `entries`.
    #[serde(rename = "entries")]
    pub entries: Vec<SpaceEntry>,
    /// Wire field: `cursor`.
    #[serde(rename = "cursor")]
    pub cursor: SpaceCursor2,
    /// Wire field: `next`.
    #[serde(default, rename = "next", skip_serializing_if = "Option::is_none")]
    pub next: Option<SpaceCursor1>,
}

/// Wire schema: `Space.Page`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `Space.Page`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SpacePage {
    Snapshot(SpaceSnapshot),
    Delta(SpaceDelta),
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum UnauthorizedErrorEncodedTag {
    #[default]
    #[serde(rename = "UnauthorizedError")]
    UnauthorizedError,
}

impl UnauthorizedErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::UnauthorizedError => "UnauthorizedError",
        }
    }
}

/// Wire schema: `UnauthorizedErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UnauthorizedErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: UnauthorizedErrorEncodedTag,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum UnknownErrorEncodedTag {
    #[default]
    #[serde(rename = "UnknownError")]
    UnknownError,
}

impl UnknownErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::UnknownError => "UnknownError",
        }
    }
}

/// Wire schema: `UnknownErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UnknownErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: UnknownErrorEncodedTag,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `ref`.
    #[serde(default, rename = "ref", skip_serializing_if = "Option::is_none")]
    pub ref_: Option<String>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum UnsupportedModelErrorEncodedTag {
    #[default]
    #[serde(rename = "UnsupportedModelError")]
    UnsupportedModelError,
}

impl UnsupportedModelErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::UnsupportedModelError => "UnsupportedModelError",
        }
    }
}

/// Wire schema: `UnsupportedModelErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UnsupportedModelErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: UnsupportedModelErrorEncodedTag,
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: String,
    /// Wire field: `modelID`.
    #[serde(rename = "modelID")]
    pub model_id: String,
    /// Wire field: `capability`.
    #[serde(rename = "capability")]
    pub capability: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum UsageLimitsBudgetScope {
    #[serde(rename = "each")]
    Each,
    #[serde(rename = "combined")]
    Combined,
}

impl UsageLimitsBudgetScope {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Each => "each",
            Self::Combined => "combined",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum UsageLimitsBudgetPer {
    #[serde(rename = "set")]
    Set,
    #[serde(rename = "model")]
    Model,
}

impl UsageLimitsBudgetPer {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Set => "set",
            Self::Model => "model",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum UsageLimitsBudgetCoverage {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "models")]
    Models,
}

impl UsageLimitsBudgetCoverage {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Models => "models",
        }
    }
}

/// Wire schema: `UsageLimits.BudgetModel`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UsageLimitsBudgetModel {
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: ProviderId,
    /// Wire field: `modelID`.
    #[serde(rename = "modelID")]
    pub model_id: String,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `spent`.
    #[serde(default, rename = "spent", skip_serializing_if = "Option::is_none")]
    pub spent: Option<MoneyUsd>,
}

/// Wire schema: `UsageLimits.Budget`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UsageLimitsBudget {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `limit`.
    #[serde(rename = "limit")]
    pub limit: MoneyUsd,
    /// Wire field: `spent`.
    #[serde(rename = "spent")]
    pub spent: MoneyUsd,
    /// Wire field: `scope`.
    #[serde(rename = "scope")]
    pub scope: UsageLimitsBudgetScope,
    /// Wire field: `per`.
    #[serde(rename = "per")]
    pub per: UsageLimitsBudgetPer,
    /// Wire field: `coverage`.
    #[serde(rename = "coverage")]
    pub coverage: UsageLimitsBudgetCoverage,
    /// Wire field: `models`.
    #[serde(rename = "models")]
    pub models: Vec<UsageLimitsBudgetModel>,
    /// Wire field: `vendors`.
    #[serde(rename = "vendors")]
    pub vendors: Vec<String>,
    /// Wire field: `inputPriceAtLeast`.
    #[serde(default, rename = "inputPriceAtLeast", skip_serializing_if = "Option::is_none")]
    pub input_price_at_least: Option<MoneyUsdPerMillionTokens>,
    /// Wire field: `picked`.
    #[serde(rename = "picked")]
    pub picked: bool,
    /// Wire field: `shared`.
    #[serde(rename = "shared")]
    pub shared: bool,
    /// Milliseconds since the Unix epoch
    #[serde(rename = "resetsAt")]
    pub resets_at: f64,
}

/// Wire schema: `UsageLimits.Meter`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UsageLimitsMeter {
    /// Wire field: `percent`.
    #[serde(rename = "percent")]
    pub percent: f64,
    /// Wire field: `limited`.
    #[serde(rename = "limited")]
    pub limited: bool,
    /// Milliseconds since the Unix epoch
    #[serde(rename = "resetsAt")]
    pub resets_at: f64,
}

/// Wire schema: `UsageLimits.Go`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UsageLimitsGo {
    /// Wire field: `rolling`.
    #[serde(rename = "rolling")]
    pub rolling: UsageLimitsMeter,
    /// Wire field: `weekly`.
    #[serde(rename = "weekly")]
    pub weekly: UsageLimitsMeter,
    /// Wire field: `monthly`.
    #[serde(rename = "monthly")]
    pub monthly: UsageLimitsMeter,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UsageLimitsInfoWorkspace {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Wire field: `usageURL`.
    #[serde(rename = "usageURL")]
    pub usage_url: String,
}

/// Wire schema: `UsageLimits.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UsageLimitsInfo {
    /// Wire field: `workspace`.
    #[serde(rename = "workspace")]
    pub workspace: UsageLimitsInfoWorkspace,
    /// Wire field: `go`.
    #[serde(default, rename = "go", skip_serializing_if = "Option::is_none")]
    pub go: Option<UsageLimitsGo>,
    /// Wire field: `budgets`.
    #[serde(rename = "budgets")]
    pub budgets: Vec<UsageLimitsBudget>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum LocationShutdownType {
    #[default]
    #[serde(rename = "location.shutdown")]
    LocationShutdown,
}

impl LocationShutdownType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::LocationShutdown => "location.shutdown",
        }
    }
}

/// Wire schema: `location.shutdown`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LocationShutdown {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: LocationShutdownType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ModelsDevRefreshedType {
    #[default]
    #[serde(rename = "models-dev.refreshed")]
    ModelsDevRefreshed,
}

impl ModelsDevRefreshedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ModelsDevRefreshed => "models-dev.refreshed",
        }
    }
}

/// Wire schema: `models-dev.refreshed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelsDevRefreshed {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ModelsDevRefreshedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum CredentialUpdatedType {
    #[default]
    #[serde(rename = "credential.updated")]
    CredentialUpdated,
}

impl CredentialUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CredentialUpdated => "credential.updated",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialUpdatedData {
    /// Wire field: `integrationID`.
    #[serde(rename = "integrationID")]
    pub integration_id: IntegrationId,
    /// Wire field: `credentialID`.
    #[serde(rename = "credentialID")]
    pub credential_id: CredentialId,
}

/// Wire schema: `credential.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: CredentialUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: CredentialUpdatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum CredentialSwitchedType {
    #[default]
    #[serde(rename = "credential.switched")]
    CredentialSwitched,
}

impl CredentialSwitchedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CredentialSwitched => "credential.switched",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialSwitchedData {
    /// Wire field: `integrationID`.
    #[serde(rename = "integrationID")]
    pub integration_id: IntegrationId,
    /// Wire field: `credentialID`.
    #[serde(rename = "credentialID")]
    pub credential_id: Option<CredentialId>,
}

/// Wire schema: `credential.switched`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialSwitched {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: CredentialSwitchedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: CredentialSwitchedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum IntegrationUpdatedType {
    #[default]
    #[serde(rename = "integration.updated")]
    IntegrationUpdated,
}

impl IntegrationUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::IntegrationUpdated => "integration.updated",
        }
    }
}

/// Wire schema: `integration.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: IntegrationUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ProviderUpdatedType {
    #[default]
    #[serde(rename = "provider.updated")]
    ProviderUpdated,
}

impl ProviderUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ProviderUpdated => "provider.updated",
        }
    }
}

/// Wire schema: `provider.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ProviderUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ModelUpdatedType {
    #[default]
    #[serde(rename = "model.updated")]
    ModelUpdated,
}

impl ModelUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ModelUpdated => "model.updated",
        }
    }
}

/// Wire schema: `model.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ModelUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum AgentUpdatedType {
    #[default]
    #[serde(rename = "agent.updated")]
    AgentUpdated,
}

impl AgentUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AgentUpdated => "agent.updated",
        }
    }
}

/// Wire schema: `agent.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AgentUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: AgentUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionUsageUpdatedType {
    #[default]
    #[serde(rename = "session.usage.updated")]
    SessionUsageUpdated,
}

impl SessionUsageUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionUsageUpdated => "session.usage.updated",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionUsageUpdatedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `cost`.
    #[serde(rename = "cost")]
    pub cost: MoneyUsd,
    /// Wire field: `tokens`.
    #[serde(rename = "tokens")]
    pub tokens: TokenUsageInfo,
}

/// Wire schema: `session.usage.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionUsageUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionUsageUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionUsageUpdatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionTextDeltaType {
    #[default]
    #[serde(rename = "session.text.delta")]
    SessionTextDelta,
}

impl SessionTextDeltaType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionTextDelta => "session.text.delta",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionTextDeltaData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `ordinal`.
    #[serde(rename = "ordinal")]
    pub ordinal: i64,
    /// Wire field: `delta`.
    #[serde(rename = "delta")]
    pub delta: String,
}

/// Wire schema: `session.text.delta`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionTextDelta {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionTextDeltaType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionTextDeltaData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionReasoningDeltaType {
    #[default]
    #[serde(rename = "session.reasoning.delta")]
    SessionReasoningDelta,
}

impl SessionReasoningDeltaType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionReasoningDelta => "session.reasoning.delta",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionReasoningDeltaData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `ordinal`.
    #[serde(rename = "ordinal")]
    pub ordinal: i64,
    /// Wire field: `delta`.
    #[serde(rename = "delta")]
    pub delta: String,
}

/// Wire schema: `session.reasoning.delta`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionReasoningDelta {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionReasoningDeltaType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionReasoningDeltaData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionToolInputDeltaType {
    #[default]
    #[serde(rename = "session.tool.input.delta")]
    SessionToolInputDelta,
}

impl SessionToolInputDeltaType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionToolInputDelta => "session.tool.input.delta",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolInputDeltaData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `delta`.
    #[serde(rename = "delta")]
    pub delta: String,
}

/// Wire schema: `session.tool.input.delta`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolInputDelta {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionToolInputDeltaType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionToolInputDeltaData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionToolProgressType {
    #[default]
    #[serde(rename = "session.tool.progress")]
    SessionToolProgress,
}

impl SessionToolProgressType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionToolProgress => "session.tool.progress",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolProgressData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `assistantMessageID`.
    #[serde(rename = "assistantMessageID")]
    pub assistant_message_id: SessionMessageId,
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `metadata`.
    #[serde(rename = "metadata")]
    pub metadata: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Wire schema: `session.tool.progress`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionToolProgress {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionToolProgressType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionToolProgressData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionCompactionDeltaType {
    #[default]
    #[serde(rename = "session.compaction.delta")]
    SessionCompactionDelta,
}

impl SessionCompactionDeltaType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionCompactionDelta => "session.compaction.delta",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCompactionDeltaData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
}

/// Wire schema: `session.compaction.delta`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCompactionDelta {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionCompactionDeltaType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionCompactionDeltaData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FilesystemChangedType {
    #[default]
    #[serde(rename = "filesystem.changed")]
    FilesystemChanged,
}

impl FilesystemChangedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FilesystemChanged => "filesystem.changed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FilesystemChangedDataEvent {
    #[serde(rename = "add")]
    Add,
    #[serde(rename = "change")]
    Change,
    #[serde(rename = "unlink")]
    Unlink,
}

impl FilesystemChangedDataEvent {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Change => "change",
            Self::Unlink => "unlink",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FilesystemChangedData {
    /// Wire field: `file`.
    #[serde(rename = "file")]
    pub file: String,
    /// Wire field: `event`.
    #[serde(rename = "event")]
    pub event: FilesystemChangedDataEvent,
}

/// Wire schema: `filesystem.changed`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FilesystemChanged {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FilesystemChangedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: FilesystemChangedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ReferenceUpdatedType {
    #[default]
    #[serde(rename = "reference.updated")]
    ReferenceUpdated,
}

impl ReferenceUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ReferenceUpdated => "reference.updated",
        }
    }
}

/// Wire schema: `reference.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ReferenceUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ReferenceUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PermissionAskedType {
    #[default]
    #[serde(rename = "permission.asked")]
    PermissionAsked,
}

impl PermissionAskedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PermissionAsked => "permission.asked",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionAskedData {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: PermissionId,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `action`.
    #[serde(rename = "action")]
    pub action: String,
    /// Wire field: `resources`.
    #[serde(rename = "resources")]
    pub resources: Vec<String>,
    /// Wire field: `save`.
    #[serde(default, rename = "save", skip_serializing_if = "Option::is_none")]
    pub save: Option<Vec<String>>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `source`.
    #[serde(default, rename = "source", skip_serializing_if = "Option::is_none")]
    pub source: Option<PermissionSource>,
    /// Wire field: `message`.
    #[serde(default, rename = "message", skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Wire schema: `permission.asked`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionAsked {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PermissionAskedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PermissionAskedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PermissionRepliedType {
    #[default]
    #[serde(rename = "permission.replied")]
    PermissionReplied,
}

impl PermissionRepliedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PermissionReplied => "permission.replied",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionRepliedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `requestID`.
    #[serde(rename = "requestID")]
    pub request_id: PermissionId,
    /// Wire field: `reply`.
    #[serde(rename = "reply")]
    pub reply: PermissionReply,
}

/// Wire schema: `permission.replied`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionReplied {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PermissionRepliedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PermissionRepliedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PluginUpdatedType {
    #[default]
    #[serde(rename = "plugin.updated")]
    PluginUpdated,
}

impl PluginUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PluginUpdated => "plugin.updated",
        }
    }
}

/// Wire schema: `plugin.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PluginUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ProjectUpdatedType {
    #[default]
    #[serde(rename = "project.updated")]
    ProjectUpdated,
}

impl ProjectUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ProjectUpdated => "project.updated",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProjectUpdatedData {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: ProjectId,
    /// Wire field: `canonical`.
    #[serde(rename = "canonical")]
    pub canonical: AbsolutePath,
    /// Wire field: `vcs`.
    #[serde(default, rename = "vcs", skip_serializing_if = "Option::is_none")]
    pub vcs: Option<ProjectVcs>,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Wire field: `icon`.
    #[serde(default, rename = "icon", skip_serializing_if = "Option::is_none")]
    pub icon: Option<ProjectIcon>,
    /// Wire field: `commands`.
    #[serde(default, rename = "commands", skip_serializing_if = "Option::is_none")]
    pub commands: Option<ProjectCommands>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: ProjectTime,
    /// Wire field: `sandboxes`.
    #[serde(rename = "sandboxes")]
    pub sandboxes: Vec<String>,
}

/// Wire schema: `project.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProjectUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ProjectUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ProjectUpdatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum WorktreeUpdatedType {
    #[default]
    #[serde(rename = "worktree.updated")]
    WorktreeUpdated,
}

impl WorktreeUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::WorktreeUpdated => "worktree.updated",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeUpdatedData {
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: ProjectId,
}

/// Wire schema: `worktree.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: WorktreeUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: WorktreeUpdatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum WorktreeResolvedType {
    #[default]
    #[serde(rename = "worktree.resolved")]
    WorktreeResolved,
}

impl WorktreeResolvedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::WorktreeResolved => "worktree.resolved",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeResolvedDurable {
    /// Wire field: `aggregateID`.
    #[serde(rename = "aggregateID")]
    pub aggregate_id: String,
    /// Wire field: `seq`.
    #[serde(rename = "seq")]
    pub seq: EventSeq,
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: EventVersionEncodedC77c5abcb68d,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeResolvedData {
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: ProjectId,
    /// Wire field: `directory`.
    #[serde(rename = "directory")]
    pub directory: AbsolutePath,
    /// Wire field: `previous`.
    #[serde(rename = "previous")]
    pub previous: ProjectId,
    /// Wire field: `adopted`.
    #[serde(default, rename = "adopted", skip_serializing_if = "Option::is_none")]
    pub adopted: Option<Vec<ProjectId>>,
}

/// Wire schema: `worktree.resolved`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeResolved {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: WorktreeResolvedType,
    /// Wire field: `durable`.
    #[serde(rename = "durable")]
    pub durable: WorktreeResolvedDurable,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: WorktreeResolvedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum CommandUpdatedType {
    #[default]
    #[serde(rename = "command.updated")]
    CommandUpdated,
}

impl CommandUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CommandUpdated => "command.updated",
        }
    }
}

/// Wire schema: `command.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CommandUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: CommandUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ConfigUpdatedType {
    #[default]
    #[serde(rename = "config.updated")]
    ConfigUpdated,
}

impl ConfigUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ConfigUpdated => "config.updated",
        }
    }
}

/// Wire schema: `config.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ConfigUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SkillUpdatedType {
    #[default]
    #[serde(rename = "skill.updated")]
    SkillUpdated,
}

impl SkillUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SkillUpdated => "skill.updated",
        }
    }
}

/// Wire schema: `skill.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SkillUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SkillUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PtyCreatedType {
    #[default]
    #[serde(rename = "pty.created")]
    PtyCreated,
}

impl PtyCreatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PtyCreated => "pty.created",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyCreatedData {
    /// Wire field: `info`.
    #[serde(rename = "info")]
    pub info: Pty,
}

/// Wire schema: `pty.created`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyCreated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PtyCreatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PtyCreatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PtyUpdatedType {
    #[default]
    #[serde(rename = "pty.updated")]
    PtyUpdated,
}

impl PtyUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PtyUpdated => "pty.updated",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyUpdatedData {
    /// Wire field: `info`.
    #[serde(rename = "info")]
    pub info: Pty,
}

/// Wire schema: `pty.updated`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PtyUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PtyUpdatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PtyExitedType {
    #[default]
    #[serde(rename = "pty.exited")]
    PtyExited,
}

impl PtyExitedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PtyExited => "pty.exited",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyExitedData {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: PtyId,
    /// Wire field: `exitCode`.
    #[serde(rename = "exitCode")]
    pub exit_code: i64,
}

/// Wire schema: `pty.exited`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyExited {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PtyExitedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PtyExitedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PtyDeletedType {
    #[default]
    #[serde(rename = "pty.deleted")]
    PtyDeleted,
}

impl PtyDeletedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PtyDeleted => "pty.deleted",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyDeletedData {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: PtyId,
}

/// Wire schema: `pty.deleted`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyDeleted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PtyDeletedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PtyDeletedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PersistentPtyAddedType {
    #[default]
    #[serde(rename = "persistent-pty.added")]
    PersistentPtyAdded,
}

impl PersistentPtyAddedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PersistentPtyAdded => "persistent-pty.added",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyAddedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `terminal`.
    #[serde(rename = "terminal")]
    pub terminal: PersistentPtyInfo,
}

/// Wire schema: `persistent-pty.added`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyAdded {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PersistentPtyAddedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PersistentPtyAddedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PersistentPtyRemovedType {
    #[default]
    #[serde(rename = "persistent-pty.removed")]
    PersistentPtyRemoved,
}

impl PersistentPtyRemovedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PersistentPtyRemoved => "persistent-pty.removed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyRemovedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `ptyID`.
    #[serde(rename = "ptyID")]
    pub pty_id: PtyId,
}

/// Wire schema: `persistent-pty.removed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyRemoved {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PersistentPtyRemovedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PersistentPtyRemovedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PersistentPtyUpdatedType {
    #[default]
    #[serde(rename = "persistent-pty.updated")]
    PersistentPtyUpdated,
}

impl PersistentPtyUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PersistentPtyUpdated => "persistent-pty.updated",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyUpdatedData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
    /// Wire field: `terminal`.
    #[serde(rename = "terminal")]
    pub terminal: PersistentPtyInfo,
}

/// Wire schema: `persistent-pty.updated`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PersistentPtyUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: PersistentPtyUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PersistentPtyUpdatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ShellCreatedType {
    #[default]
    #[serde(rename = "shell.created")]
    ShellCreated,
}

impl ShellCreatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ShellCreated => "shell.created",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellCreatedData {
    /// Wire field: `info`.
    #[serde(rename = "info")]
    pub info: ShellInfo,
}

/// Wire schema: `shell.created`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellCreated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ShellCreatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ShellCreatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ShellExitedType {
    #[default]
    #[serde(rename = "shell.exited")]
    ShellExited,
}

impl ShellExitedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ShellExited => "shell.exited",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ShellExitedDataStatus {
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "exited")]
    Exited,
    #[serde(rename = "timeout")]
    Timeout,
    #[serde(rename = "killed")]
    Killed,
}

impl ShellExitedDataStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Exited => "exited",
            Self::Timeout => "timeout",
            Self::Killed => "killed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellExitedData {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: ShellId,
    /// Wire field: `exit`.
    #[serde(default, rename = "exit", skip_serializing_if = "Option::is_none")]
    pub exit: Option<f64>,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: ShellExitedDataStatus,
}

/// Wire schema: `shell.exited`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellExited {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ShellExitedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ShellExitedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ShellDeletedType {
    #[default]
    #[serde(rename = "shell.deleted")]
    ShellDeleted,
}

impl ShellDeletedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ShellDeleted => "shell.deleted",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellDeletedData {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: ShellId,
}

/// Wire schema: `shell.deleted`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellDeleted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ShellDeletedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ShellDeletedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ExperimentalJobUpdatedType {
    #[default]
    #[serde(rename = "experimental.job.updated")]
    ExperimentalJobUpdated,
}

impl ExperimentalJobUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ExperimentalJobUpdated => "experimental.job.updated",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalJobUpdatedData {
    /// Wire field: `info`.
    #[serde(rename = "info")]
    pub info: JobInfo,
}

/// Wire schema: `experimental.job.updated`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalJobUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ExperimentalJobUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ExperimentalJobUpdatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormCreatedType {
    #[default]
    #[serde(rename = "form.created")]
    FormCreated,
}

impl FormCreatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FormCreated => "form.created",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormCreatedData {
    /// Wire field: `form`.
    #[serde(rename = "form")]
    pub form: FormInfo1,
}

/// Wire schema: `form.created`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormCreated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormCreatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: FormCreatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormRepliedType {
    #[default]
    #[serde(rename = "form.replied")]
    FormReplied,
}

impl FormRepliedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FormReplied => "form.replied",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormRepliedData {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: FormId,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: String,
    /// Wire field: `answer`.
    #[serde(rename = "answer")]
    pub answer: FormAnswer1,
}

/// Wire schema: `form.replied`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormReplied {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormRepliedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: FormRepliedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum FormCancelledType {
    #[default]
    #[serde(rename = "form.cancelled")]
    FormCancelled,
}

impl FormCancelledType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FormCancelled => "form.cancelled",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormCancelledData {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: FormId,
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

/// Wire schema: `form.cancelled`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormCancelled {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: FormCancelledType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: FormCancelledData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum WebsearchUpdatedType {
    #[default]
    #[serde(rename = "websearch.updated")]
    WebsearchUpdated,
}

impl WebsearchUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::WebsearchUpdated => "websearch.updated",
        }
    }
}

/// Wire schema: `websearch.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WebsearchUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: WebsearchUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ExperimentalPushUpdatedType {
    #[default]
    #[serde(rename = "experimental.push.updated")]
    ExperimentalPushUpdated,
}

impl ExperimentalPushUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ExperimentalPushUpdated => "experimental.push.updated",
        }
    }
}

/// Wire schema: `experimental.push.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalPushUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ExperimentalPushUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ArtifactUpdatedType {
    #[default]
    #[serde(rename = "artifact.updated")]
    ArtifactUpdated,
}

impl ArtifactUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ArtifactUpdated => "artifact.updated",
        }
    }
}

/// Wire schema: `artifact.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ArtifactUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ArtifactUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionIdleType {
    #[default]
    #[serde(rename = "session.idle")]
    SessionIdle,
}

impl SessionIdleType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SessionIdle => "session.idle",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionIdleData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: SessionId,
}

/// Wire schema: `session.idle`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionIdle {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: SessionIdleType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: SessionIdleData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum TuiPromptAppendType {
    #[default]
    #[serde(rename = "tui.prompt.append")]
    TuiPromptAppend,
}

impl TuiPromptAppendType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::TuiPromptAppend => "tui.prompt.append",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TuiPromptAppendData {
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
}

/// Wire schema: `tui.prompt.append`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TuiPromptAppend {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: TuiPromptAppendType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: TuiPromptAppendData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum TuiCommandExecuteType {
    #[default]
    #[serde(rename = "tui.command.execute")]
    TuiCommandExecute,
}

impl TuiCommandExecuteType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::TuiCommandExecute => "tui.command.execute",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TuiCommandExecuteData {
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: String,
}

/// Wire schema: `tui.command.execute`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TuiCommandExecute {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: TuiCommandExecuteType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: TuiCommandExecuteData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum TuiToastShowType {
    #[default]
    #[serde(rename = "tui.toast.show")]
    TuiToastShow,
}

impl TuiToastShowType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::TuiToastShow => "tui.toast.show",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TuiToastShowDataVariant {
    #[serde(rename = "info")]
    Info,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "error")]
    Error,
}

impl TuiToastShowDataVariant {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TuiToastShowData {
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `variant`.
    #[serde(rename = "variant")]
    pub variant: TuiToastShowDataVariant,
    /// Wire field: `duration`.
    #[serde(default, rename = "duration", skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
}

/// Wire schema: `tui.toast.show`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TuiToastShow {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: TuiToastShowType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: TuiToastShowData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum TuiSessionSelectType {
    #[default]
    #[serde(rename = "tui.session.select")]
    TuiSessionSelect,
}

impl TuiSessionSelectType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::TuiSessionSelect => "tui.session.select",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TuiSessionSelectData {
    /// Wire field: `sessionID`.
    #[serde(rename = "sessionID")]
    pub session_id: serde_json::Value,
}

/// Wire schema: `tui.session.select`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TuiSessionSelect {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: TuiSessionSelectType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: TuiSessionSelectData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum InstallationUpdatedType {
    #[default]
    #[serde(rename = "installation.updated")]
    InstallationUpdated,
}

impl InstallationUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InstallationUpdated => "installation.updated",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InstallationUpdatedData {
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: String,
}

/// Wire schema: `installation.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InstallationUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: InstallationUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: InstallationUpdatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum InstallationUpdateAvailableType {
    #[default]
    #[serde(rename = "installation.update-available")]
    InstallationUpdateAvailable,
}

impl InstallationUpdateAvailableType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InstallationUpdateAvailable => "installation.update-available",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InstallationUpdateAvailableData {
    /// Wire field: `version`.
    #[serde(rename = "version")]
    pub version: String,
}

/// Wire schema: `installation.update-available`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InstallationUpdateAvailable {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: InstallationUpdateAvailableType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: InstallationUpdateAvailableData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum VcsBranchUpdatedType {
    #[default]
    #[serde(rename = "vcs.branch.updated")]
    VcsBranchUpdated,
}

impl VcsBranchUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::VcsBranchUpdated => "vcs.branch.updated",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsBranchUpdatedData {
    /// Wire field: `branch`.
    #[serde(default, rename = "branch", skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
}

/// Wire schema: `vcs.branch.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsBranchUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: VcsBranchUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: VcsBranchUpdatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum McpStatusChangedType {
    #[default]
    #[serde(rename = "mcp.status.changed")]
    McpStatusChanged,
}

impl McpStatusChangedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::McpStatusChanged => "mcp.status.changed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpStatusChangedData {
    /// Wire field: `server`.
    #[serde(rename = "server")]
    pub server: String,
}

/// Wire schema: `mcp.status.changed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpStatusChanged {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: McpStatusChangedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: McpStatusChangedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum McpResourcesChangedType {
    #[default]
    #[serde(rename = "mcp.resources.changed")]
    McpResourcesChanged,
}

impl McpResourcesChangedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::McpResourcesChanged => "mcp.resources.changed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpResourcesChangedData {
    /// Wire field: `server`.
    #[serde(rename = "server")]
    pub server: String,
}

/// Wire schema: `mcp.resources.changed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpResourcesChanged {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: McpResourcesChangedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: McpResourcesChangedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ExperimentalMcpEventType {
    #[default]
    #[serde(rename = "experimental.mcp.event")]
    ExperimentalMcpEvent,
}

impl ExperimentalMcpEventType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ExperimentalMcpEvent => "experimental.mcp.event",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMcpEventData {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: String,
    /// Wire field: `server`.
    #[serde(rename = "server")]
    pub server: String,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `eventId`.
    #[serde(rename = "eventId")]
    pub event_id: String,
    /// Wire field: `timestamp`.
    #[serde(rename = "timestamp")]
    pub timestamp: String,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: serde_json::Value,
    /// Wire field: `cursor`.
    #[serde(rename = "cursor")]
    pub cursor: Option<String>,
    /// Wire field: `truncated`.
    #[serde(default, rename = "truncated", skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
}

/// Wire schema: `experimental.mcp.event`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMcpEvent {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ExperimentalMcpEventType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ExperimentalMcpEventData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ExperimentalSpaceResyncType {
    #[default]
    #[serde(rename = "experimental.space.resync")]
    ExperimentalSpaceResync,
}

impl ExperimentalSpaceResyncType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ExperimentalSpaceResync => "experimental.space.resync",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceResyncData {
    /// Wire field: `space`.
    #[serde(rename = "space")]
    pub space: SpaceName,
}

/// Wire schema: `experimental.space.resync`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceResync {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ExperimentalSpaceResyncType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ExperimentalSpaceResyncData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ExperimentalSpaceUpdatedType {
    #[default]
    #[serde(rename = "experimental.space.updated")]
    ExperimentalSpaceUpdated,
}

impl ExperimentalSpaceUpdatedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ExperimentalSpaceUpdated => "experimental.space.updated",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceUpdatedData {
    /// Wire field: `space`.
    #[serde(rename = "space")]
    pub space: SpaceName,
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: SpaceKey,
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: SpaceValue,
    /// Wire field: `revision`.
    #[serde(rename = "revision")]
    pub revision: SpaceRevision,
}

/// Wire schema: `experimental.space.updated`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceUpdated {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ExperimentalSpaceUpdatedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ExperimentalSpaceUpdatedData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ExperimentalSpaceDeletedType {
    #[default]
    #[serde(rename = "experimental.space.deleted")]
    ExperimentalSpaceDeleted,
}

impl ExperimentalSpaceDeletedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ExperimentalSpaceDeleted => "experimental.space.deleted",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceDeletedData {
    /// Wire field: `space`.
    #[serde(rename = "space")]
    pub space: SpaceName,
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: SpaceKey,
    /// Wire field: `revision`.
    #[serde(rename = "revision")]
    pub revision: SpaceRevision,
}

/// Wire schema: `experimental.space.deleted`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceDeleted {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: ExperimentalSpaceDeletedType,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationRef>,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ExperimentalSpaceDeletedData,
}

/// Wire schema: `V2Event.rpc`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct V2EventRpc {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `created`.
    #[serde(rename = "created")]
    pub created: f64,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: String,
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum V2EventServerConnectedType {
    #[default]
    #[serde(rename = "server.connected")]
    ServerConnected,
}

impl V2EventServerConnectedType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ServerConnected => "server.connected",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct V2EventServerConnectedData {
    /// This stream's random ID, which addresses it, e.g. in experimental.space.subscribe.
    #[serde(default, rename = "stream", skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
}

/// Wire schema: `V2Event.server.connected`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct V2EventServerConnected {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: EventId,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationPublicRef>,
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: V2EventServerConnectedType,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: V2EventServerConnectedData,
}

/// Wire schema: `V2Event`.
/// Untagged union; serde matches variants in declared order (wire schema `V2Event`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum V2Event {
    Shutdown(LocationShutdown),
    Refreshed(ModelsDevRefreshed),
    Updated(CredentialUpdated),
    Switched(CredentialSwitched),
    Updated2(IntegrationUpdated),
    Updated3(ProviderUpdated),
    Updated4(ModelUpdated),
    Updated5(AgentUpdated),
    Created(SessionCreated),
    Selected(SessionAgentSelected),
    Selected2(SessionModelSelected),
    Moved(SessionMoved),
    Renamed(SessionRenamed),
    Updated6(SessionMetadataUpdated),
    Permissions(SessionPermissions),
    Viewed(SessionViewed),
    Archived(SessionArchived),
    Unarchived(SessionUnarchived),
    Updated7(SessionUsageUpdated),
    Deleted(SessionDeleted),
    Forked(SessionForked),
    Delivered(SessionInboxDelivered),
    Enqueued(SessionInboxEnqueued),
    Cancelled(SessionInboxCancelled),
    Changed(SessionInboxDeliveryChanged),
    Started(SessionExecutionStarted),
    Succeeded(SessionExecutionSucceeded),
    Failed(SessionExecutionFailed),
    Interrupted(SessionExecutionInterrupted),
    Updated8(SessionInstructionsUpdated),
    Synthetic(SessionSynthetic),
    Activated(SessionSkillActivated),
    Started2(SessionShellStarted),
    Ended(SessionShellEnded),
    Started3(SessionStepStarted),
    FirstToken(SessionStepFirstToken),
    Streamed(SessionStepStreamed),
    Ended2(SessionStepEnded),
    Failed2(SessionStepFailed),
    Started4(SessionTextStarted),
    Delta(SessionTextDelta),
    Ended3(SessionTextEnded),
    Started5(SessionReasoningStarted),
    Delta2(SessionReasoningDelta),
    Ended4(SessionReasoningEnded),
    Started6(SessionToolInputStarted),
    Delta3(SessionToolInputDelta),
    Ended5(SessionToolInputEnded),
    Called(SessionToolCalled),
    Progress(SessionToolProgress),
    Success(SessionToolSuccess),
    Failed3(SessionToolFailed),
    Scheduled(SessionRetryScheduled),
    Started7(SessionCompactionStarted),
    Delta4(SessionCompactionDelta),
    Ended6(SessionCompactionEnded),
    Failed4(SessionCompactionFailed),
    Staged(SessionRevertStaged),
    Cleared(SessionRevertCleared),
    Committed(SessionRevertCommitted),
    Changed2(FilesystemChanged),
    Updated9(ReferenceUpdated),
    Asked(PermissionAsked),
    Replied(PermissionReplied),
    Updated10(PluginUpdated),
    Updated11(ProjectUpdated),
    Updated12(WorktreeUpdated),
    Resolved(WorktreeResolved),
    Updated13(CommandUpdated),
    Updated14(ConfigUpdated),
    Updated15(SkillUpdated),
    Created2(PtyCreated),
    Updated16(PtyUpdated),
    Exited(PtyExited),
    Deleted2(PtyDeleted),
    Added(PersistentPtyAdded),
    Removed(PersistentPtyRemoved),
    Updated17(PersistentPtyUpdated),
    Created3(ShellCreated),
    Exited2(ShellExited),
    Deleted3(ShellDeleted),
    Updated18(ExperimentalJobUpdated),
    Created4(FormCreated),
    Replied2(FormReplied),
    Cancelled2(FormCancelled),
    Updated19(WebsearchUpdated),
    Updated20(ExperimentalPushUpdated),
    Updated21(ArtifactUpdated),
    SessionStatusUpdated(SessionStatusUpdated),
    Idle(SessionIdle),
    Append(TuiPromptAppend),
    Execute(TuiCommandExecute),
    Show(TuiToastShow),
    Select(TuiSessionSelect),
    Updated22(InstallationUpdated),
    UpdateAvailable(InstallationUpdateAvailable),
    Updated23(VcsBranchUpdated),
    Changed3(McpStatusChanged),
    Changed4(McpResourcesChanged),
    Event(ExperimentalMcpEvent),
    Resync(ExperimentalSpaceResync),
    Updated24(ExperimentalSpaceUpdated),
    Deleted4(ExperimentalSpaceDeleted),
    Rpc(V2EventRpc),
    Connected(V2EventServerConnected),
}

/// Wire schema: `V2EventEncoded`.
pub type V2EventEncoded = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum VcsBaseSource {
    #[serde(rename = "reflog")]
    Reflog,
    #[serde(rename = "default")]
    Default,
}

impl VcsBaseSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Reflog => "reflog",
            Self::Default => "default",
        }
    }
}

/// Wire schema: `Vcs.Base`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsBase {
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `ref`.
    #[serde(rename = "ref")]
    pub ref_: String,
    /// Wire field: `source`.
    #[serde(rename = "source")]
    pub source: VcsBaseSource,
}

/// Wire schema: `Vcs.Branch`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsBranch {
    /// Wire field: `current`.
    #[serde(default, rename = "current", skip_serializing_if = "Option::is_none")]
    pub current: Option<String>,
    /// Wire field: `default`.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
}

/// Wire schema: `Vcs.BranchList`.
pub type VcsBranchList = Vec<String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum VcsFileStatusStatus {
    #[serde(rename = "added")]
    Added,
    #[serde(rename = "deleted")]
    Deleted,
    #[serde(rename = "modified")]
    Modified,
}

impl VcsFileStatusStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Deleted => "deleted",
            Self::Modified => "modified",
        }
    }
}

/// Wire schema: `Vcs.FileStatus`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsFileStatus {
    /// Wire field: `file`.
    #[serde(rename = "file")]
    pub file: String,
    /// Wire field: `additions`.
    #[serde(rename = "additions")]
    pub additions: i64,
    /// Wire field: `deletions`.
    #[serde(rename = "deletions")]
    pub deletions: i64,
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: VcsFileStatusStatus,
}

/// Wire schema: `Vcs.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsInfo {
    /// Wire field: `provider`.
    #[serde(default, rename = "provider", skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Wire field: `branch`.
    #[serde(rename = "branch")]
    pub branch: VcsBranch,
}

/// Wire schema: `Vcs.Mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum VcsMode {
    #[serde(rename = "working")]
    Working,
    #[serde(rename = "branch")]
    Branch,
    #[serde(rename = "committed")]
    Committed,
}

impl VcsMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::Branch => "branch",
            Self::Committed => "committed",
        }
    }
}

/// Wire schema: `Vcs.Untracked`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum VcsUntracked {
    #[serde(rename = "files")]
    Files,
    #[serde(rename = "folders")]
    Folders,
}

impl VcsUntracked {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Files => "files",
            Self::Folders => "folders",
        }
    }
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum VcsInitNotSupportedErrorEncodedTag {
    #[default]
    #[serde(rename = "VcsInitNotSupportedError")]
    VcsInitNotSupportedError,
}

impl VcsInitNotSupportedErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::VcsInitNotSupportedError => "VcsInitNotSupportedError",
        }
    }
}

/// Wire schema: `VcsInitNotSupportedErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsInitNotSupportedErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: VcsInitNotSupportedErrorEncodedTag,
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum VideoNotFoundErrorEncodedTag {
    #[default]
    #[serde(rename = "VideoNotFoundError")]
    VideoNotFoundError,
}

impl VideoNotFoundErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::VideoNotFoundError => "VideoNotFoundError",
        }
    }
}

/// Wire schema: `VideoNotFoundErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VideoNotFoundErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: VideoNotFoundErrorEncodedTag,
    /// Wire field: `videoID`.
    #[serde(rename = "videoID")]
    pub video_id: String,
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
}

/// Wire schema: `VoiceTransportType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum VoiceTransportType {
    #[serde(rename = "webrtc")]
    Webrtc,
    #[serde(rename = "websocket")]
    Websocket,
}

impl VoiceTransportType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Webrtc => "webrtc",
            Self::Websocket => "websocket",
        }
    }
}

/// Wire schema: `VoiceModel`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VoiceModel {
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: String,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// Wire field: `engine`.
    #[serde(rename = "engine")]
    pub engine: String,
    /// Wire field: `provider`.
    #[serde(rename = "provider")]
    pub provider: String,
    /// Wire field: `transports`.
    #[serde(rename = "transports")]
    pub transports: Vec<VoiceTransportType>,
    /// Wire field: `available`.
    #[serde(rename = "available")]
    pub available: bool,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VoiceModelsResponseData {
    /// Wire field: `models`.
    #[serde(rename = "models")]
    pub models: Vec<VoiceModel>,
    /// Wire field: `default`.
    #[serde(default, rename = "default", skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
}

/// Wire schema: `VoiceModelsResponse`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VoiceModelsResponse {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: VoiceModelsResponseData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum VoiceWebRtcTransportType {
    #[default]
    #[serde(rename = "webrtc")]
    Webrtc,
}

impl VoiceWebRtcTransportType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Webrtc => "webrtc",
        }
    }
}

/// Wire schema: `VoiceWebRTCTransport`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VoiceWebRtcTransport {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: VoiceWebRtcTransportType,
    /// Wire field: `sdp`.
    #[serde(rename = "sdp")]
    pub sdp: String,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum VoiceWebSocketTransportType {
    #[default]
    #[serde(rename = "websocket")]
    Websocket,
}

impl VoiceWebSocketTransportType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Websocket => "websocket",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum VoiceWebSocketTransportExpiresAtVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl VoiceWebSocketTransportExpiresAtVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `VoiceWebSocketTransportExpiresAt`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum VoiceWebSocketTransportExpiresAt {
    Number(f64),
    VoiceWebSocketTransportExpiresAtVariant2(VoiceWebSocketTransportExpiresAtVariant2),
}

/// Wire schema: `VoiceWebSocketTransport`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VoiceWebSocketTransport {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: VoiceWebSocketTransportType,
    /// Wire field: `url`.
    #[serde(rename = "url")]
    pub url: String,
    /// Wire field: `token`.
    #[serde(rename = "token")]
    pub token: String,
    /// Wire field: `expiresAt`.
    #[serde(rename = "expiresAt")]
    pub expires_at: VoiceWebSocketTransportExpiresAt,
}

/// Wire schema: `VoiceTransport`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `VoiceTransport`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum VoiceTransport {
    VoiceWebRtcTransport(VoiceWebRtcTransport),
    VoiceWebSocketTransport(VoiceWebSocketTransport),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VoiceSessionResponseData {
    /// Wire field: `transport`.
    #[serde(rename = "transport")]
    pub transport: VoiceTransport,
}

/// Wire schema: `VoiceSessionResponse`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VoiceSessionResponse {
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: VoiceSessionResponseData,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum VoiceWebRtcTransportInputType {
    #[default]
    #[serde(rename = "webrtc")]
    Webrtc,
}

impl VoiceWebRtcTransportInputType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Webrtc => "webrtc",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum VoiceWebRtcTransportInputDcidVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl VoiceWebRtcTransportInputDcidVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `VoiceWebRtcTransportInputDcid`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum VoiceWebRtcTransportInputDcid {
    Number(f64),
    VoiceWebRtcTransportInputDcidVariant2(VoiceWebRtcTransportInputDcidVariant2),
}

/// Wire schema: `VoiceWebRTCTransportInput`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VoiceWebRtcTransportInput {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: VoiceWebRtcTransportInputType,
    /// Wire field: `sdp`.
    #[serde(rename = "sdp")]
    pub sdp: String,
    /// Wire field: `dcid`.
    #[serde(default, rename = "dcid", skip_serializing_if = "Option::is_none")]
    pub dcid: Option<VoiceWebRtcTransportInputDcid>,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum VoiceWebSocketTransportInputType {
    #[default]
    #[serde(rename = "websocket")]
    Websocket,
}

impl VoiceWebSocketTransportInputType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Websocket => "websocket",
        }
    }
}

/// Wire schema: `VoiceWebSocketTransportInput`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VoiceWebSocketTransportInput {
    /// Wire field: `type`.
    #[serde(rename = "type")]
    pub type_: VoiceWebSocketTransportInputType,
}

/// Wire schema: `VoiceTransportInput`.
/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `VoiceTransportInput`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum VoiceTransportInput {
    VoiceWebRtcTransportInput(VoiceWebRtcTransportInput),
    VoiceWebSocketTransportInput(VoiceWebSocketTransportInput),
}

/// Wire schema: `WebSearch.Provider`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WebSearchProvider {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: WebSearchId,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WebSearchResultTime {
    /// Wire field: `published`.
    #[serde(default, rename = "published", skip_serializing_if = "Option::is_none")]
    pub published: Option<f64>,
}

/// Wire schema: `WebSearch.Result`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WebSearchResult {
    /// Wire field: `url`.
    #[serde(rename = "url")]
    pub url: String,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `content`.
    #[serde(default, rename = "content", skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Wire field: `time`.
    #[serde(rename = "time")]
    pub time: WebSearchResultTime,
}

/// Wire schema: `WebSearch.ResponseEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WebSearchResponseEncoded {
    /// Wire field: `providerID`.
    #[serde(rename = "providerID")]
    pub provider_id: WebSearchId,
    /// Wire field: `results`.
    #[serde(rename = "results")]
    pub results: Vec<WebSearchResult>,
}

/// Wire schema: `Worktree.CreateInput`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeCreateInput {
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: ProjectId,
    /// Wire field: `from`.
    #[serde(default, rename = "from", skip_serializing_if = "Option::is_none")]
    pub from: Option<AbsolutePath>,
    /// Wire field: `branch`.
    #[serde(default, rename = "branch", skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// Wire field: `directory`.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<AbsolutePath>,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Wire schema: `Worktree.Directory`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeDirectory {
    /// Wire field: `directory`.
    #[serde(rename = "directory")]
    pub directory: AbsolutePath,
    /// Wire field: `strategy`.
    #[serde(default, rename = "strategy", skip_serializing_if = "Option::is_none")]
    pub strategy: Option<String>,
}

/// Wire schema: `Worktree.Info`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeInfo {
    /// Wire field: `directory`.
    #[serde(rename = "directory")]
    pub directory: AbsolutePath,
}

/// Wire schema: `Worktree.List`.
pub type WorktreeList = Vec<WorktreeDirectory>;

/// Wire schema: `Worktree.RemoveInput`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeRemoveInput {
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: ProjectId,
    /// Wire field: `directory`.
    #[serde(rename = "directory")]
    pub directory: AbsolutePath,
    /// Wire field: `force`.
    #[serde(rename = "force")]
    pub force: bool,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum WorktreeErrorEncodedTag {
    #[default]
    #[serde(rename = "WorktreeError")]
    WorktreeError,
}

impl WorktreeErrorEncodedTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::WorktreeError => "WorktreeError",
        }
    }
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum WorktreeErrorEncodedName {
    #[default]
    #[serde(rename = "WorktreeError")]
    WorktreeError,
}

impl WorktreeErrorEncodedName {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::WorktreeError => "WorktreeError",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeErrorEncodedData {
    /// Wire field: `message`.
    #[serde(rename = "message")]
    pub message: String,
    /// Wire field: `forceRequired`.
    #[serde(default, rename = "forceRequired", skip_serializing_if = "Option::is_none")]
    pub force_required: Option<bool>,
}

/// Wire schema: `WorktreeErrorEncoded`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeErrorEncoded {
    /// Wire field: `_tag`.
    #[serde(rename = "_tag")]
    pub tag: WorktreeErrorEncodedTag,
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: WorktreeErrorEncodedName,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: WorktreeErrorEncodedData,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AgentListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AgentListQuery {
    /// Wire param: `location` (query).
    pub location: Option<AgentListQueryLocation>,
}

/// Response envelope for `agent.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AgentListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<AgentInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AgentGetQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AgentGetQuery {
    /// Wire param: `location` (query).
    pub location: Option<AgentGetQueryLocation>,
}

/// Response envelope for `agent.get`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AgentGetResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: AgentInfo,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CommandListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommandListQuery {
    /// Wire param: `location` (query).
    pub location: Option<CommandListQueryLocation>,
}

/// Response envelope for `command.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CommandListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<CommandInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigGetQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConfigGetQuery {
    /// Wire param: `location` (query).
    pub location: Option<ConfigGetQueryLocation>,
}

/// Request body for `credential.update`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialUpdateBody {
    /// Wire field: `label`.
    #[serde(rename = "label")]
    pub label: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DebugHeapDumpQuery {
    /// Wire param: `directory` (query).
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum DebugHeapDumpResponseMemoryRssVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl DebugHeapDumpResponseMemoryRssVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `DebugHeapDumpResponseMemoryRss`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum DebugHeapDumpResponseMemoryRss {
    Number(f64),
    DebugHeapDumpResponseMemoryRssVariant2(DebugHeapDumpResponseMemoryRssVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum DebugHeapDumpResponseMemoryHeapTotalVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl DebugHeapDumpResponseMemoryHeapTotalVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `DebugHeapDumpResponseMemoryHeapTotal`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum DebugHeapDumpResponseMemoryHeapTotal {
    Number(f64),
    DebugHeapDumpResponseMemoryHeapTotalVariant2(DebugHeapDumpResponseMemoryHeapTotalVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum DebugHeapDumpResponseMemoryHeapUsedVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl DebugHeapDumpResponseMemoryHeapUsedVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `DebugHeapDumpResponseMemoryHeapUsed`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum DebugHeapDumpResponseMemoryHeapUsed {
    Number(f64),
    DebugHeapDumpResponseMemoryHeapUsedVariant2(DebugHeapDumpResponseMemoryHeapUsedVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum DebugHeapDumpResponseMemoryExternalVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl DebugHeapDumpResponseMemoryExternalVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `DebugHeapDumpResponseMemoryExternal`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum DebugHeapDumpResponseMemoryExternal {
    Number(f64),
    DebugHeapDumpResponseMemoryExternalVariant2(DebugHeapDumpResponseMemoryExternalVariant2),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum DebugHeapDumpResponseMemoryArrayBuffersVariant2 {
    #[serde(rename = "Infinity")]
    Infinity,
    #[serde(rename = "-Infinity")]
    Infinity2,
    #[serde(rename = "NaN")]
    NaN,
}

impl DebugHeapDumpResponseMemoryArrayBuffersVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Infinity => "Infinity",
            Self::Infinity2 => "-Infinity",
            Self::NaN => "NaN",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `DebugHeapDumpResponseMemoryArrayBuffers`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum DebugHeapDumpResponseMemoryArrayBuffers {
    Number(f64),
    DebugHeapDumpResponseMemoryArrayBuffersVariant2(
        DebugHeapDumpResponseMemoryArrayBuffersVariant2,
    ),
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DebugHeapDumpResponseMemory {
    /// Wire field: `rss`.
    #[serde(rename = "rss")]
    pub rss: DebugHeapDumpResponseMemoryRss,
    /// Wire field: `heapTotal`.
    #[serde(rename = "heapTotal")]
    pub heap_total: DebugHeapDumpResponseMemoryHeapTotal,
    /// Wire field: `heapUsed`.
    #[serde(rename = "heapUsed")]
    pub heap_used: DebugHeapDumpResponseMemoryHeapUsed,
    /// Wire field: `external`.
    #[serde(rename = "external")]
    pub external: DebugHeapDumpResponseMemoryExternal,
    /// Wire field: `arrayBuffers`.
    #[serde(rename = "arrayBuffers")]
    pub array_buffers: DebugHeapDumpResponseMemoryArrayBuffers,
}

/// Response envelope for `debug.heapDump`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DebugHeapDumpResponse {
    /// Wire field: `path`.
    #[serde(rename = "path")]
    pub path: String,
    /// Wire field: `pid`.
    #[serde(rename = "pid")]
    pub pid: i64,
    /// The server process's memory in bytes, read just before the snapshot (Node's process.memoryUsage()). rss covers native memory the snapshot cannot show.
    #[serde(rename = "memory")]
    pub memory: DebugHeapDumpResponseMemory,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DebugLocationEvictQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DebugLocationEvictQuery {
    /// Wire param: `location` (query).
    pub location: Option<DebugLocationEvictQueryLocation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum EventSubscribeQueryTypesVariant1 {
    #[serde(rename = "location.shutdown")]
    LocationShutdown,
    #[serde(rename = "models-dev.refreshed")]
    ModelsDevRefreshed,
    #[serde(rename = "credential.updated")]
    CredentialUpdated,
    #[serde(rename = "credential.switched")]
    CredentialSwitched,
    #[serde(rename = "integration.updated")]
    IntegrationUpdated,
    #[serde(rename = "provider.updated")]
    ProviderUpdated,
    #[serde(rename = "model.updated")]
    ModelUpdated,
    #[serde(rename = "agent.updated")]
    AgentUpdated,
    #[serde(rename = "session.created")]
    SessionCreated,
    #[serde(rename = "session.agent.selected")]
    SessionAgentSelected,
    #[serde(rename = "session.model.selected")]
    SessionModelSelected,
    #[serde(rename = "session.moved")]
    SessionMoved,
    #[serde(rename = "session.renamed")]
    SessionRenamed,
    #[serde(rename = "session.metadata.updated")]
    SessionMetadataUpdated,
    #[serde(rename = "session.permissions")]
    SessionPermissions,
    #[serde(rename = "session.viewed")]
    SessionViewed,
    #[serde(rename = "session.archived")]
    SessionArchived,
    #[serde(rename = "session.unarchived")]
    SessionUnarchived,
    #[serde(rename = "session.usage.updated")]
    SessionUsageUpdated,
    #[serde(rename = "session.deleted")]
    SessionDeleted,
    #[serde(rename = "session.forked")]
    SessionForked,
    #[serde(rename = "session.inbox.delivered")]
    SessionInboxDelivered,
    #[serde(rename = "session.inbox.enqueued")]
    SessionInboxEnqueued,
    #[serde(rename = "session.inbox.cancelled")]
    SessionInboxCancelled,
    #[serde(rename = "session.inbox.delivery.changed")]
    SessionInboxDeliveryChanged,
    #[serde(rename = "session.execution.started")]
    SessionExecutionStarted,
    #[serde(rename = "session.execution.succeeded")]
    SessionExecutionSucceeded,
    #[serde(rename = "session.execution.failed")]
    SessionExecutionFailed,
    #[serde(rename = "session.execution.interrupted")]
    SessionExecutionInterrupted,
    #[serde(rename = "session.instructions.updated")]
    SessionInstructionsUpdated,
    #[serde(rename = "session.synthetic")]
    SessionSynthetic,
    #[serde(rename = "session.skill.activated")]
    SessionSkillActivated,
    #[serde(rename = "session.shell.started")]
    SessionShellStarted,
    #[serde(rename = "session.shell.ended")]
    SessionShellEnded,
    #[serde(rename = "session.step.started")]
    SessionStepStarted,
    #[serde(rename = "session.step.first-token")]
    SessionStepFirstToken,
    #[serde(rename = "session.step.streamed")]
    SessionStepStreamed,
    #[serde(rename = "session.step.ended")]
    SessionStepEnded,
    #[serde(rename = "session.step.failed")]
    SessionStepFailed,
    #[serde(rename = "session.text.started")]
    SessionTextStarted,
    #[serde(rename = "session.text.delta")]
    SessionTextDelta,
    #[serde(rename = "session.text.ended")]
    SessionTextEnded,
    #[serde(rename = "session.reasoning.started")]
    SessionReasoningStarted,
    #[serde(rename = "session.reasoning.delta")]
    SessionReasoningDelta,
    #[serde(rename = "session.reasoning.ended")]
    SessionReasoningEnded,
    #[serde(rename = "session.tool.input.started")]
    SessionToolInputStarted,
    #[serde(rename = "session.tool.input.delta")]
    SessionToolInputDelta,
    #[serde(rename = "session.tool.input.ended")]
    SessionToolInputEnded,
    #[serde(rename = "session.tool.called")]
    SessionToolCalled,
    #[serde(rename = "session.tool.progress")]
    SessionToolProgress,
    #[serde(rename = "session.tool.success")]
    SessionToolSuccess,
    #[serde(rename = "session.tool.failed")]
    SessionToolFailed,
    #[serde(rename = "session.retry.scheduled")]
    SessionRetryScheduled,
    #[serde(rename = "session.compaction.started")]
    SessionCompactionStarted,
    #[serde(rename = "session.compaction.delta")]
    SessionCompactionDelta,
    #[serde(rename = "session.compaction.ended")]
    SessionCompactionEnded,
    #[serde(rename = "session.compaction.failed")]
    SessionCompactionFailed,
    #[serde(rename = "session.revert.staged")]
    SessionRevertStaged,
    #[serde(rename = "session.revert.cleared")]
    SessionRevertCleared,
    #[serde(rename = "session.revert.committed")]
    SessionRevertCommitted,
    #[serde(rename = "filesystem.changed")]
    FilesystemChanged,
    #[serde(rename = "reference.updated")]
    ReferenceUpdated,
    #[serde(rename = "permission.asked")]
    PermissionAsked,
    #[serde(rename = "permission.replied")]
    PermissionReplied,
    #[serde(rename = "plugin.updated")]
    PluginUpdated,
    #[serde(rename = "project.updated")]
    ProjectUpdated,
    #[serde(rename = "worktree.updated")]
    WorktreeUpdated,
    #[serde(rename = "worktree.resolved")]
    WorktreeResolved,
    #[serde(rename = "command.updated")]
    CommandUpdated,
    #[serde(rename = "config.updated")]
    ConfigUpdated,
    #[serde(rename = "skill.updated")]
    SkillUpdated,
    #[serde(rename = "pty.created")]
    PtyCreated,
    #[serde(rename = "pty.updated")]
    PtyUpdated,
    #[serde(rename = "pty.exited")]
    PtyExited,
    #[serde(rename = "pty.deleted")]
    PtyDeleted,
    #[serde(rename = "persistent-pty.added")]
    PersistentPtyAdded,
    #[serde(rename = "persistent-pty.removed")]
    PersistentPtyRemoved,
    #[serde(rename = "persistent-pty.updated")]
    PersistentPtyUpdated,
    #[serde(rename = "shell.created")]
    ShellCreated,
    #[serde(rename = "shell.exited")]
    ShellExited,
    #[serde(rename = "shell.deleted")]
    ShellDeleted,
    #[serde(rename = "experimental.job.updated")]
    ExperimentalJobUpdated,
    #[serde(rename = "form.created")]
    FormCreated,
    #[serde(rename = "form.replied")]
    FormReplied,
    #[serde(rename = "form.cancelled")]
    FormCancelled,
    #[serde(rename = "websearch.updated")]
    WebsearchUpdated,
    #[serde(rename = "experimental.push.updated")]
    ExperimentalPushUpdated,
    #[serde(rename = "artifact.updated")]
    ArtifactUpdated,
    #[serde(rename = "session.status")]
    SessionStatus,
    #[serde(rename = "session.idle")]
    SessionIdle,
    #[serde(rename = "tui.prompt.append")]
    TuiPromptAppend,
    #[serde(rename = "tui.command.execute")]
    TuiCommandExecute,
    #[serde(rename = "tui.toast.show")]
    TuiToastShow,
    #[serde(rename = "tui.session.select")]
    TuiSessionSelect,
    #[serde(rename = "installation.updated")]
    InstallationUpdated,
    #[serde(rename = "installation.update-available")]
    InstallationUpdateAvailable,
    #[serde(rename = "vcs.branch.updated")]
    VcsBranchUpdated,
    #[serde(rename = "mcp.status.changed")]
    McpStatusChanged,
    #[serde(rename = "mcp.resources.changed")]
    McpResourcesChanged,
    #[serde(rename = "experimental.mcp.event")]
    ExperimentalMcpEvent,
}

impl EventSubscribeQueryTypesVariant1 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::LocationShutdown => "location.shutdown",
            Self::ModelsDevRefreshed => "models-dev.refreshed",
            Self::CredentialUpdated => "credential.updated",
            Self::CredentialSwitched => "credential.switched",
            Self::IntegrationUpdated => "integration.updated",
            Self::ProviderUpdated => "provider.updated",
            Self::ModelUpdated => "model.updated",
            Self::AgentUpdated => "agent.updated",
            Self::SessionCreated => "session.created",
            Self::SessionAgentSelected => "session.agent.selected",
            Self::SessionModelSelected => "session.model.selected",
            Self::SessionMoved => "session.moved",
            Self::SessionRenamed => "session.renamed",
            Self::SessionMetadataUpdated => "session.metadata.updated",
            Self::SessionPermissions => "session.permissions",
            Self::SessionViewed => "session.viewed",
            Self::SessionArchived => "session.archived",
            Self::SessionUnarchived => "session.unarchived",
            Self::SessionUsageUpdated => "session.usage.updated",
            Self::SessionDeleted => "session.deleted",
            Self::SessionForked => "session.forked",
            Self::SessionInboxDelivered => "session.inbox.delivered",
            Self::SessionInboxEnqueued => "session.inbox.enqueued",
            Self::SessionInboxCancelled => "session.inbox.cancelled",
            Self::SessionInboxDeliveryChanged => "session.inbox.delivery.changed",
            Self::SessionExecutionStarted => "session.execution.started",
            Self::SessionExecutionSucceeded => "session.execution.succeeded",
            Self::SessionExecutionFailed => "session.execution.failed",
            Self::SessionExecutionInterrupted => "session.execution.interrupted",
            Self::SessionInstructionsUpdated => "session.instructions.updated",
            Self::SessionSynthetic => "session.synthetic",
            Self::SessionSkillActivated => "session.skill.activated",
            Self::SessionShellStarted => "session.shell.started",
            Self::SessionShellEnded => "session.shell.ended",
            Self::SessionStepStarted => "session.step.started",
            Self::SessionStepFirstToken => "session.step.first-token",
            Self::SessionStepStreamed => "session.step.streamed",
            Self::SessionStepEnded => "session.step.ended",
            Self::SessionStepFailed => "session.step.failed",
            Self::SessionTextStarted => "session.text.started",
            Self::SessionTextDelta => "session.text.delta",
            Self::SessionTextEnded => "session.text.ended",
            Self::SessionReasoningStarted => "session.reasoning.started",
            Self::SessionReasoningDelta => "session.reasoning.delta",
            Self::SessionReasoningEnded => "session.reasoning.ended",
            Self::SessionToolInputStarted => "session.tool.input.started",
            Self::SessionToolInputDelta => "session.tool.input.delta",
            Self::SessionToolInputEnded => "session.tool.input.ended",
            Self::SessionToolCalled => "session.tool.called",
            Self::SessionToolProgress => "session.tool.progress",
            Self::SessionToolSuccess => "session.tool.success",
            Self::SessionToolFailed => "session.tool.failed",
            Self::SessionRetryScheduled => "session.retry.scheduled",
            Self::SessionCompactionStarted => "session.compaction.started",
            Self::SessionCompactionDelta => "session.compaction.delta",
            Self::SessionCompactionEnded => "session.compaction.ended",
            Self::SessionCompactionFailed => "session.compaction.failed",
            Self::SessionRevertStaged => "session.revert.staged",
            Self::SessionRevertCleared => "session.revert.cleared",
            Self::SessionRevertCommitted => "session.revert.committed",
            Self::FilesystemChanged => "filesystem.changed",
            Self::ReferenceUpdated => "reference.updated",
            Self::PermissionAsked => "permission.asked",
            Self::PermissionReplied => "permission.replied",
            Self::PluginUpdated => "plugin.updated",
            Self::ProjectUpdated => "project.updated",
            Self::WorktreeUpdated => "worktree.updated",
            Self::WorktreeResolved => "worktree.resolved",
            Self::CommandUpdated => "command.updated",
            Self::ConfigUpdated => "config.updated",
            Self::SkillUpdated => "skill.updated",
            Self::PtyCreated => "pty.created",
            Self::PtyUpdated => "pty.updated",
            Self::PtyExited => "pty.exited",
            Self::PtyDeleted => "pty.deleted",
            Self::PersistentPtyAdded => "persistent-pty.added",
            Self::PersistentPtyRemoved => "persistent-pty.removed",
            Self::PersistentPtyUpdated => "persistent-pty.updated",
            Self::ShellCreated => "shell.created",
            Self::ShellExited => "shell.exited",
            Self::ShellDeleted => "shell.deleted",
            Self::ExperimentalJobUpdated => "experimental.job.updated",
            Self::FormCreated => "form.created",
            Self::FormReplied => "form.replied",
            Self::FormCancelled => "form.cancelled",
            Self::WebsearchUpdated => "websearch.updated",
            Self::ExperimentalPushUpdated => "experimental.push.updated",
            Self::ArtifactUpdated => "artifact.updated",
            Self::SessionStatus => "session.status",
            Self::SessionIdle => "session.idle",
            Self::TuiPromptAppend => "tui.prompt.append",
            Self::TuiCommandExecute => "tui.command.execute",
            Self::TuiToastShow => "tui.toast.show",
            Self::TuiSessionSelect => "tui.session.select",
            Self::InstallationUpdated => "installation.updated",
            Self::InstallationUpdateAvailable => "installation.update-available",
            Self::VcsBranchUpdated => "vcs.branch.updated",
            Self::McpStatusChanged => "mcp.status.changed",
            Self::McpResourcesChanged => "mcp.resources.changed",
            Self::ExperimentalMcpEvent => "experimental.mcp.event",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `EventSubscribeQueryTypes`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum EventSubscribeQueryTypes {
    EventSubscribeQueryTypesVariant1(EventSubscribeQueryTypesVariant1),
    String(String),
    Array(Vec<String>),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EventSubscribeQuery {
    /// Wire param: `types` (query).
    pub types: Option<EventSubscribeQueryTypes>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalArtifactsListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalArtifactsListQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalArtifactsListQueryLocation>,
    /// Wire param: `provider` (query).
    pub provider: Option<String>,
    /// Wire param: `sessionID` (query).
    pub session_id: Option<SessionId>,
}

/// Response envelope for `experimental.artifacts.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalArtifactsListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<ArtifactInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalArtifactsCreateQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalArtifactsCreateQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalArtifactsCreateQueryLocation>,
}

/// Response envelope for `experimental.artifacts.create`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalArtifactsCreateResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ArtifactInfo,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalArtifactsProvidersQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalArtifactsProvidersQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalArtifactsProvidersQueryLocation>,
}

/// Response envelope for `experimental.artifacts.providers`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalArtifactsProvidersResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<ArtifactProvider>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalArtifactsDeleteQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalArtifactsDeleteQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalArtifactsDeleteQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalArtifactsGetQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalArtifactsGetQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalArtifactsGetQueryLocation>,
}

/// Response envelope for `experimental.artifacts.get`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalArtifactsGetResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ArtifactContent,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalArtifactsUpdateQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalArtifactsUpdateQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalArtifactsUpdateQueryLocation>,
}

/// Response envelope for `experimental.artifacts.update`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalArtifactsUpdateResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ArtifactInfo,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalArtifactsViewQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalArtifactsViewQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalArtifactsViewQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalAutomationListQuery {
    /// Wire param: `directory` (query).
    pub directory: Option<String>,
    /// Wire param: `sessionID` (query).
    pub session_id: Option<SessionId>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMcpClientQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalMcpClientQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalMcpClientQueryLocation>,
    /// Wire param: `name` (query).
    pub name: String,
    /// Wire param: `ticket` (query).
    pub ticket: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMcpClientTokenQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalMcpClientTokenQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalMcpClientTokenQueryLocation>,
    /// Wire param: `name` (query).
    pub name: String,
    /// Wire param: `x-opencode-ticket` (header).
    pub x_opencode_ticket: Option<String>,
}

/// Response envelope for `experimental.mcp.client.token`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMcpClientTokenResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PtyTicketConnectToken,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalFlagGetQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalFlagGetQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalFlagGetQueryLocation>,
}

/// Response envelope for `experimental.flag.get`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalFlagGetResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: std::collections::BTreeMap<String, bool>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalFsUnwatchQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalFsUnwatchQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalFsUnwatchQueryLocation>,
}

/// Request body for `experimental.fs.unwatch`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalFsUnwatchBody {
    /// A file path relative to the requested location.
    #[serde(rename = "path")]
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalFsWatchQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalFsWatchQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalFsWatchQueryLocation>,
}

/// Request body for `experimental.fs.watch`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalFsWatchBody {
    /// A file path relative to the requested location.
    #[serde(rename = "path")]
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalFsWriteQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalFsWriteQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalFsWriteQueryLocation>,
    /// Wire param: `path` (query).
    pub path: String,
}

/// Response envelope for `experimental.fs.write`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalFsWriteResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: FileSystemWrite,
}

/// Request body for `experimental.generate.textLegacy`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalGenerateTextLegacyBody {
    /// Wire field: `prompt`.
    #[serde(rename = "prompt")]
    pub prompt: String,
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRef>,
}

/// Request body for `experimental.generate.text`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalGenerateTextBody {
    /// Wire field: `prompt`.
    #[serde(rename = "prompt")]
    pub prompt: String,
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRef>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalIntegrationWellknownAddQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalIntegrationWellknownAddQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalIntegrationWellknownAddQueryLocation>,
}

/// Request body for `experimental.integration.wellknown.add`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalIntegrationWellknownAddBody {
    /// Wire field: `url`.
    #[serde(rename = "url")]
    pub url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ExperimentalJobListQueryDescendants {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

impl ExperimentalJobListQueryDescendants {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::True => "true",
            Self::False => "false",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalJobListQuery {
    /// Wire param: `descendants` (query).
    pub descendants: Option<ExperimentalJobListQueryDescendants>,
    /// Wire param: `kind` (query).
    pub kind: Option<JobKind>,
    /// Wire param: `sessionID` (query).
    pub session_id: Option<SessionId>,
    /// Wire param: `status` (query).
    pub status: Option<JobStatus>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMcpRemoveQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalMcpRemoveQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalMcpRemoveQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMcpAddQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalMcpAddQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalMcpAddQueryLocation>,
}

/// Discriminated union (each variant carries its tag field);
/// serde matches variants in declared order (wire schema `ExperimentalMcpAddBodyConfig`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ExperimentalMcpAddBodyConfig {
    LocalConfigEncoded(McpLocalConfigEncoded),
    RemoteConfigEncoded(McpRemoteConfigEncoded),
}

/// Request body for `experimental.mcp.add`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMcpAddBody {
    /// Wire field: `config`.
    #[serde(rename = "config")]
    pub config: ExperimentalMcpAddBodyConfig,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMcpConnectQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalMcpConnectQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalMcpConnectQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMcpDisconnectQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalMcpDisconnectQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalMcpDisconnectQueryLocation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ExperimentalMigrationV1StatusResponseVariant1Status {
    #[serde(rename = "required")]
    Required,
    #[serde(rename = "completed")]
    Completed,
}

impl ExperimentalMigrationV1StatusResponseVariant1Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::Completed => "completed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMigrationV1StatusResponseVariant1 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: ExperimentalMigrationV1StatusResponseVariant1Status,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ExperimentalMigrationV1StatusResponseVariant2Status {
    #[default]
    #[serde(rename = "running")]
    Running,
}

impl ExperimentalMigrationV1StatusResponseVariant2Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMigrationV1StatusResponseVariant2Progress {
    /// Wire field: `label`.
    #[serde(rename = "label")]
    pub label: String,
    /// Wire field: `numerator`.
    #[serde(default, rename = "numerator", skip_serializing_if = "Option::is_none")]
    pub numerator: Option<i64>,
    /// Wire field: `denominator`.
    #[serde(default, rename = "denominator", skip_serializing_if = "Option::is_none")]
    pub denominator: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMigrationV1StatusResponseVariant2 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: ExperimentalMigrationV1StatusResponseVariant2Status,
    /// Wire field: `progress`.
    #[serde(rename = "progress")]
    pub progress: ExperimentalMigrationV1StatusResponseVariant2Progress,
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum ExperimentalMigrationV1StatusResponseVariant3Status {
    #[default]
    #[serde(rename = "error")]
    Error,
}

impl ExperimentalMigrationV1StatusResponseVariant3Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalMigrationV1StatusResponseVariant3 {
    /// Wire field: `status`.
    #[serde(rename = "status")]
    pub status: ExperimentalMigrationV1StatusResponseVariant3Status,
    /// Wire field: `error`.
    #[serde(rename = "error")]
    pub error: String,
}

/// Untagged union; serde matches variants in declared order (wire schema `ExperimentalMigrationV1StatusResponse`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ExperimentalMigrationV1StatusResponse {
    ExperimentalMigrationV1StatusResponseVariant1(ExperimentalMigrationV1StatusResponseVariant1),
    ExperimentalMigrationV1StatusResponseVariant2(ExperimentalMigrationV1StatusResponseVariant2),
    ExperimentalMigrationV1StatusResponseVariant3(ExperimentalMigrationV1StatusResponseVariant3),
}

/// Response envelope for `experimental.persistentPty.handoff`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalPersistentPtyHandoffResponse {
    /// Wire field: `handoff`.
    #[serde(rename = "handoff")]
    pub handoff: Option<PersistentPtyHandoff>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalPersistentPtyConnectQuery {
    /// Wire param: `attachment_id` (query).
    pub attachment_id: Option<String>,
    /// Wire param: `cursor` (query).
    pub cursor: Option<String>,
    /// Wire param: `input_protocol` (query).
    pub input_protocol: Option<String>,
    /// Wire param: `role` (query).
    pub role: Option<String>,
    /// Wire param: `takeover` (query).
    pub takeover: Option<String>,
    /// Wire param: `ticket` (query).
    pub ticket: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalPersistentPtyConnectTokenQuery {
    /// Wire param: `x-opencode-ticket` (header).
    pub x_opencode_ticket: Option<String>,
}

/// Request body for `experimental.session.import`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSessionImportBody {
    /// Wire field: `info`.
    #[serde(rename = "info")]
    pub info: SessionInfo,
    /// Wire field: `messages`.
    #[serde(rename = "messages")]
    pub messages: Vec<serde_json::Value>,
    /// Wire field: `location`.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationPublicRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ExperimentalSessionStatsQueryTools {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "summary")]
    Summary,
    #[serde(rename = "detail")]
    Detail,
}

impl ExperimentalSessionStatsQueryTools {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Summary => "summary",
            Self::Detail => "detail",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalSessionStatsQuery {
    /// Wire param: `from` (query).
    pub from: Option<String>,
    /// Wire param: `project` (query).
    pub project: Option<ProjectId>,
    /// Wire param: `timezone` (query).
    pub timezone: Option<String>,
    /// Wire param: `to` (query).
    pub to: Option<String>,
    /// Wire param: `tools` (query).
    pub tools: Option<ExperimentalSessionStatsQueryTools>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ExperimentalSessionExportQuerySanitize {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

impl ExperimentalSessionExportQuerySanitize {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::True => "true",
            Self::False => "false",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalSessionExportQuery {
    /// Wire param: `sanitize` (query).
    pub sanitize: Option<ExperimentalSessionExportQuerySanitize>,
}

/// Request body for `experimental.session.instructions.entry.put`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSessionInstructionsEntryPutBody {
    /// Wire field: `value`.
    #[serde(rename = "value")]
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ExperimentalSessionLogQueryFollow {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

impl ExperimentalSessionLogQueryFollow {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::True => "true",
            Self::False => "false",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalSessionLogQuery {
    /// Wire param: `after` (query).
    pub after: Option<String>,
    /// Wire param: `follow` (query).
    pub follow: Option<ExperimentalSessionLogQueryFollow>,
}

/// Request body for `experimental.session.skill`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSessionSkillBody {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: SkillId,
    /// Wire field: `resume`.
    #[serde(default, rename = "resume", skip_serializing_if = "Option::is_none")]
    pub resume: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalPersistentPtyReadQuery {
    /// Wire param: `lines` (query).
    pub lines: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSkillFileQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalSkillFileQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalSkillFileQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceSubscribeBodySpacesItem {
    /// Wire field: `space`.
    #[serde(rename = "space")]
    pub space: SpaceName,
    /// Wire field: `cursor`.
    #[serde(rename = "cursor")]
    pub cursor: SpaceCursor1,
}

/// Request body for `experimental.space.subscribe`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceSubscribeBody {
    /// The stream ID from the stream's server.connected event.
    #[serde(rename = "stream")]
    pub stream: String,
    /// Wire field: `spaces`.
    #[serde(rename = "spaces")]
    pub spaces: Vec<ExperimentalSpaceSubscribeBodySpacesItem>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceSyncBodySpacesItem {
    /// Wire field: `space`.
    #[serde(rename = "space")]
    pub space: SpaceName,
    /// Wire field: `cursor`.
    #[serde(default, rename = "cursor", skip_serializing_if = "Option::is_none")]
    pub cursor: Option<SpaceCursor1>,
}

/// Request body for `experimental.space.sync`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceSyncBody {
    /// Wire field: `spaces`.
    #[serde(rename = "spaces")]
    pub spaces: Vec<ExperimentalSpaceSyncBodySpacesItem>,
}

/// Response envelope for `experimental.space.sync`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceSyncResponse {
    /// Wire field: `pages`.
    #[serde(rename = "pages")]
    pub pages: Vec<SpacePage>,
}

/// Request body for `experimental.space.unsubscribe`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceUnsubscribeBody {
    /// The stream ID from the stream's server.connected event.
    #[serde(rename = "stream")]
    pub stream: String,
    /// Wire field: `spaces`.
    #[serde(rename = "spaces")]
    pub spaces: Vec<SpaceName>,
}

/// Request body for `experimental.space.write`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceWriteBody {
    /// Wire field: `changes`.
    #[serde(rename = "changes")]
    pub changes: Vec<SpaceChange>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceWriteResponseSpacesItem {
    /// Wire field: `space`.
    #[serde(rename = "space")]
    pub space: SpaceName,
    /// Wire field: `revision`.
    #[serde(rename = "revision")]
    pub revision: SpaceRevision,
    /// Wire field: `cursor`.
    #[serde(rename = "cursor")]
    pub cursor: SpaceCursor,
}

/// Response envelope for `experimental.space.write`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalSpaceWriteResponse {
    /// Wire field: `spaces`.
    #[serde(rename = "spaces")]
    pub spaces: Vec<ExperimentalSpaceWriteResponseSpacesItem>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalUsageLimitsQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentalUsageLimitsQuery {
    /// Wire param: `location` (query).
    pub location: Option<ExperimentalUsageLimitsQueryLocation>,
}

/// Response envelope for `experimental.usage.limits`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalUsageLimitsResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Option<UsageLimitsInfo>,
}

/// Request body for `experimental.voice.session`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ExperimentalVoiceSessionBody {
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: String,
    /// Wire field: `session`.
    #[serde(default, rename = "session", skip_serializing_if = "Option::is_none")]
    pub session: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `transport`.
    #[serde(rename = "transport")]
    pub transport: VoiceTransportInput,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FormListQuery {
    /// Wire param: `location` (query).
    pub location: Option<FormListQueryLocation>,
}

/// Response envelope for `form.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<FormInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FsFindQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum FsFindQueryType {
    #[serde(rename = "file")]
    File,
    #[serde(rename = "directory")]
    Directory,
}

impl FsFindQueryType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Directory => "directory",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FsFindQuery {
    /// Wire param: `limit` (query).
    pub limit: Option<String>,
    /// Wire param: `location` (query).
    pub location: Option<FsFindQueryLocation>,
    /// Wire param: `query` (query).
    pub query: String,
    /// Wire param: `type` (query).
    pub type_: Option<FsFindQueryType>,
}

/// Response envelope for `fs.find`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FsFindResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<FileSystemEntry>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FsListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FsListQuery {
    /// Wire param: `location` (query).
    pub location: Option<FsListQueryLocation>,
    /// Wire param: `path` (query).
    pub path: Option<String>,
}

/// Response envelope for `fs.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FsListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<FileSystemEntry>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FsReadQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FsReadQuery {
    /// Wire param: `location` (query).
    pub location: Option<FsReadQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntegrationListQuery {
    /// Wire param: `location` (query).
    pub location: Option<IntegrationListQueryLocation>,
}

/// Response envelope for `integration.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<IntegrationInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationGetQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntegrationGetQuery {
    /// Wire param: `location` (query).
    pub location: Option<IntegrationGetQueryLocation>,
}

/// Response envelope for `integration.get`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationGetResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: IntegrationInfo,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandConnectQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntegrationCommandConnectQuery {
    /// Wire param: `location` (query).
    pub location: Option<IntegrationCommandConnectQueryLocation>,
}

/// Request body for `integration.command.connect`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandConnectBody {
    /// Wire field: `methodID`.
    #[serde(rename = "methodID")]
    pub method_id: IntegrationMethodId,
    /// Wire field: `label`.
    #[serde(default, rename = "label", skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// Response envelope for `integration.command.connect`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandConnectResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: IntegrationCommandAttempt,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandCancelQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntegrationCommandCancelQuery {
    /// Wire param: `location` (query).
    pub location: Option<IntegrationCommandCancelQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandStatusQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntegrationCommandStatusQuery {
    /// Wire param: `location` (query).
    pub location: Option<IntegrationCommandStatusQueryLocation>,
}

/// Response envelope for `integration.command.status`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationCommandStatusResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: IntegrationCommandAttemptStatus,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationConnectExternalQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntegrationConnectExternalQuery {
    /// Wire param: `location` (query).
    pub location: Option<IntegrationConnectExternalQueryLocation>,
}

/// Request body for `integration.connect.external`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationConnectExternalBody {
    /// Wire field: `methodID`.
    #[serde(rename = "methodID")]
    pub method_id: IntegrationMethodId,
    /// Wire field: `answer`.
    #[serde(default, rename = "answer", skip_serializing_if = "Option::is_none")]
    pub answer: Option<FormAnswer>,
    /// Wire field: `label`.
    #[serde(default, rename = "label", skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationConnectKeyQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntegrationConnectKeyQuery {
    /// Wire param: `location` (query).
    pub location: Option<IntegrationConnectKeyQueryLocation>,
}

/// Request body for `integration.connect.key`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationConnectKeyBody {
    /// Wire field: `key`.
    #[serde(rename = "key")]
    pub key: String,
    /// Wire field: `answer`.
    #[serde(default, rename = "answer", skip_serializing_if = "Option::is_none")]
    pub answer: Option<FormAnswer>,
    /// Wire field: `label`.
    #[serde(default, rename = "label", skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationOauthConnectQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntegrationOauthConnectQuery {
    /// Wire param: `location` (query).
    pub location: Option<IntegrationOauthConnectQueryLocation>,
}

/// Request body for `integration.oauth.connect`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationOauthConnectBody {
    /// Wire field: `methodID`.
    #[serde(rename = "methodID")]
    pub method_id: IntegrationMethodId,
    /// Wire field: `answer`.
    #[serde(default, rename = "answer", skip_serializing_if = "Option::is_none")]
    pub answer: Option<FormAnswer>,
    /// Wire field: `label`.
    #[serde(default, rename = "label", skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// Response envelope for `integration.oauth.connect`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationOauthConnectResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: IntegrationAttemptEncoded,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationOauthCancelQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntegrationOauthCancelQuery {
    /// Wire param: `location` (query).
    pub location: Option<IntegrationOauthCancelQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationOauthStatusQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntegrationOauthStatusQuery {
    /// Wire param: `location` (query).
    pub location: Option<IntegrationOauthStatusQueryLocation>,
}

/// Response envelope for `integration.oauth.status`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationOauthStatusResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: IntegrationAttemptStatus,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationOauthCompleteQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntegrationOauthCompleteQuery {
    /// Wire param: `location` (query).
    pub location: Option<IntegrationOauthCompleteQueryLocation>,
}

/// Request body for `integration.oauth.complete`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IntegrationOauthCompleteBody {
    /// Wire field: `code`.
    #[serde(default, rename = "code", skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LocationGetQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocationGetQuery {
    /// Wire param: `location` (query).
    pub location: Option<LocationGetQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct McpListQuery {
    /// Wire param: `location` (query).
    pub location: Option<McpListQueryLocation>,
}

/// Response envelope for `mcp.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<McpServer>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpResourceCatalogQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct McpResourceCatalogQuery {
    /// Wire param: `location` (query).
    pub location: Option<McpResourceCatalogQueryLocation>,
}

/// Response envelope for `mcp.resource.catalog`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct McpResourceCatalogResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: McpResourceCatalog,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

/// Untagged union; serde matches variants in declared order (wire schema `ModelListQueryTypes`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum ModelListQueryTypes {
    Type(ModelType),
    Array(Vec<ModelType>),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelListQuery {
    /// Wire param: `location` (query).
    pub location: Option<ModelListQueryLocation>,
    /// Wire param: `types` (query).
    pub types: Option<ModelListQueryTypes>,
}

/// Response envelope for `model.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<ModelInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelDefaultQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelDefaultQuery {
    /// Wire param: `location` (query).
    pub location: Option<ModelDefaultQueryLocation>,
}

/// Response envelope for `model.default`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModelDefaultResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Option<ModelInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionRequestListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PermissionRequestListQuery {
    /// Wire param: `location` (query).
    pub location: Option<PermissionRequestListQueryLocation>,
}

/// Response envelope for `permission.request.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionRequestListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<PermissionRequest>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PermissionSavedListQuery {
    /// Wire param: `projectID` (query).
    pub project_id: Option<ProjectId>,
}

/// Request body for `permission.saved.update`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PermissionSavedUpdateBody {
    /// Wire field: `action`.
    #[serde(default, rename = "action", skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Wire field: `resource`.
    #[serde(default, rename = "resource", skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PluginListQuery {
    /// Wire param: `location` (query).
    pub location: Option<PluginListQueryLocation>,
}

/// Response envelope for `plugin.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<PluginInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginCheckQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PluginCheckQuery {
    /// Wire param: `location` (query).
    pub location: Option<PluginCheckQueryLocation>,
}

/// Request body for `plugin.check`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginCheckBody {
    /// Wire field: `target`.
    #[serde(default, rename = "target", skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

/// Response envelope for `plugin.check`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginCheckResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<PluginInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginGuiQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PluginGuiQuery {
    /// Wire param: `id` (query).
    pub id: PluginId,
    /// Wire param: `location` (query).
    pub location: Option<PluginGuiQueryLocation>,
}

/// Response envelope for `plugin.gui`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginGuiResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PluginGuiBundle,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginUpdateQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PluginUpdateQuery {
    /// Wire param: `location` (query).
    pub location: Option<PluginUpdateQueryLocation>,
}

/// Request body for `plugin.update`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginUpdateBody {
    /// Wire field: `targets`.
    #[serde(rename = "targets")]
    pub targets: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ProjectListQueryArchived {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

impl ProjectListQueryArchived {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::True => "true",
            Self::False => "false",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProjectListQuery {
    /// Wire param: `archived` (query).
    pub archived: Option<ProjectListQueryArchived>,
}

/// Request body for `project.update`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProjectUpdateBody {
    /// Wire field: `canonical`.
    #[serde(default, rename = "canonical", skip_serializing_if = "Option::is_none")]
    pub canonical: Option<AbsolutePath>,
    /// Wire field: `name`.
    #[serde(default, rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Wire field: `icon`.
    #[serde(default, rename = "icon", skip_serializing_if = "Option::is_none")]
    pub icon: Option<ProjectIcon>,
    /// Wire field: `commands`.
    #[serde(default, rename = "commands", skip_serializing_if = "Option::is_none")]
    pub commands: Option<ProjectCommands>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderListQuery {
    /// Wire param: `location` (query).
    pub location: Option<ProviderListQueryLocation>,
}

/// Response envelope for `provider.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<ProviderInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderGetQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderGetQuery {
    /// Wire param: `location` (query).
    pub location: Option<ProviderGetQueryLocation>,
}

/// Response envelope for `provider.get`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProviderGetResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ProviderInfo,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PtyListQuery {
    /// Wire param: `location` (query).
    pub location: Option<PtyListQueryLocation>,
}

/// Response envelope for `pty.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<Pty>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyCreateQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PtyCreateQuery {
    /// Wire param: `location` (query).
    pub location: Option<PtyCreateQueryLocation>,
}

/// Request body for `pty.create`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyCreateBody {
    /// Wire field: `command`.
    #[serde(default, rename = "command", skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Wire field: `args`.
    #[serde(default, rename = "args", skip_serializing_if = "Option::is_none")]
    pub args: Option<Vec<String>>,
    /// Wire field: `cwd`.
    #[serde(default, rename = "cwd", skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `env`.
    #[serde(default, rename = "env", skip_serializing_if = "Option::is_none")]
    pub env: Option<std::collections::BTreeMap<String, String>>,
}

/// Response envelope for `pty.create`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyCreateResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Pty,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyRemoveQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PtyRemoveQuery {
    /// Wire param: `location` (query).
    pub location: Option<PtyRemoveQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyGetQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PtyGetQuery {
    /// Wire param: `location` (query).
    pub location: Option<PtyGetQueryLocation>,
}

/// Response envelope for `pty.get`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyGetResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Pty,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyUpdateQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PtyUpdateQuery {
    /// Wire param: `location` (query).
    pub location: Option<PtyUpdateQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyUpdateBodySize {
    /// Wire field: `rows`.
    #[serde(rename = "rows")]
    pub rows: i64,
    /// Wire field: `cols`.
    #[serde(rename = "cols")]
    pub cols: i64,
}

/// Request body for `pty.update`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyUpdateBody {
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `size`.
    #[serde(default, rename = "size", skip_serializing_if = "Option::is_none")]
    pub size: Option<PtyUpdateBodySize>,
}

/// Response envelope for `pty.update`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyUpdateResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Pty,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PtyConnectQuery {
    /// Wire param: `cursor` (query).
    pub cursor: Option<String>,
    /// Wire param: `location[directory]` (query).
    pub location_directory: Option<String>,
    /// Wire param: `ticket` (query).
    pub ticket: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyConnectTokenQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PtyConnectTokenQuery {
    /// Wire param: `location` (query).
    pub location: Option<PtyConnectTokenQueryLocation>,
    /// Wire param: `x-opencode-ticket` (header).
    pub x_opencode_ticket: Option<String>,
}

/// Response envelope for `pty.connect.token`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PtyConnectTokenResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: PtyTicketConnectToken,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ReferenceListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReferenceListQuery {
    /// Wire param: `location` (query).
    pub location: Option<ReferenceListQueryLocation>,
}

/// Response envelope for `reference.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ReferenceListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<ReferenceInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RpcCallQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RpcCallQuery {
    /// Wire param: `location` (query).
    pub location: Option<RpcCallQueryLocation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionListQueryArchived {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

impl SessionListQueryArchived {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::True => "true",
            Self::False => "false",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionListQueryOrder {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

impl SessionListQueryOrder {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum SessionListQueryParentIdVariant2 {
    #[default]
    #[serde(rename = "null")]
    Null,
}

impl SessionListQueryParentIdVariant2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Null => "null",
        }
    }
}

/// Untagged union; serde matches variants in declared order (wire schema `SessionListQueryParentId`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SessionListQueryParentId {
    Id(SessionId),
    SessionListQueryParentIdVariant2(SessionListQueryParentIdVariant2),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionListQuery {
    /// Wire param: `archived` (query).
    pub archived: Option<SessionListQueryArchived>,
    /// Wire param: `cursor` (query).
    pub cursor: Option<SessionsCursor>,
    /// Wire param: `directory` (query).
    pub directory: Option<AbsolutePath>,
    /// Wire param: `limit` (query).
    pub limit: Option<String>,
    /// Wire param: `order` (query).
    pub order: Option<SessionListQueryOrder>,
    /// Wire param: `parentID` (query).
    pub parent_id: Option<SessionListQueryParentId>,
    /// Wire param: `project` (query).
    pub project: Option<ProjectId>,
    /// Wire param: `search` (query).
    pub search: Option<String>,
    /// Wire param: `subpath` (query).
    pub subpath: Option<RelativePath>,
}

/// Request body for `session.create`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCreateBody {
    /// If a session with this ID already exists, it is returned unchanged, so retries are safe.
    #[serde(default, rename = "id", skip_serializing_if = "Option::is_none")]
    pub id: Option<SessionId>,
    /// Creates a child session at the parent's location. Each time the child finishes running, it sends its last reply to the parent as a `<background-result kind="subagent">` message and...
    #[serde(default, rename = "parentID", skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<SessionId>,
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `agent`.
    #[serde(default, rename = "agent", skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentId>,
    /// Wire field: `model`.
    #[serde(default, rename = "model", skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRef>,
    /// Defaults to the server's working directory. Ignored when parentID is set.
    #[serde(default, rename = "location", skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationPublicRef>,
    /// Opaque to OpenCode. Child sessions inherit the parent's metadata unless you pass your own.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<SessionMetadata>,
    /// Applied on top of the agent's rules. Child sessions inherit the parent's rules unless you pass your own.
    #[serde(default, rename = "permissions", skip_serializing_if = "Option::is_none")]
    pub permissions: Option<PermissionRuleset>,
}

/// Request body for `session.update`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionUpdateBody {
    /// Wire field: `title`.
    #[serde(default, rename = "title", skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<SessionMetadata>,
    /// Wire field: `permissions`.
    #[serde(default, rename = "permissions", skip_serializing_if = "Option::is_none")]
    pub permissions: Option<PermissionRuleset>,
    /// Archive the session with true or restore it with false. Repeating the current state is a no-op.
    #[serde(default, rename = "archived", skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

/// Request body for `session.switchAgent`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionSwitchAgentBody {
    /// Wire field: `agent`.
    #[serde(rename = "agent")]
    pub agent: AgentId,
}

/// Request body for `session.command`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCommandBody {
    /// Wire field: `name`.
    #[serde(rename = "name")]
    pub name: String,
    /// The command's arguments.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `files`.
    #[serde(default, rename = "files", skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<PromptInputFileAttachment>>,
    /// Wire field: `agents`.
    #[serde(default, rename = "agents", skip_serializing_if = "Option::is_none")]
    pub agents: Option<Vec<PromptAgentAttachment>>,
    /// Wire field: `skills`.
    #[serde(default, rename = "skills", skip_serializing_if = "Option::is_none")]
    pub skills: Option<Vec<PromptInputSkillAttachment>>,
    /// Wire field: `delivery`.
    #[serde(default, rename = "delivery", skip_serializing_if = "Option::is_none")]
    pub delivery: Option<SessionInboxDelivery>,
}

/// Request body for `session.compact`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCompactBody {
    /// Wire field: `id`.
    #[serde(default, rename = "id", skip_serializing_if = "Option::is_none")]
    pub id: Option<SessionMessageId>,
    /// Wire field: `delivery`.
    #[serde(default, rename = "delivery", skip_serializing_if = "Option::is_none")]
    pub delivery: Option<SessionInboxDelivery>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionDiffQuery {
    /// Wire param: `context` (query).
    pub context: Option<String>,
    /// Wire param: `from` (query).
    pub from: Option<SessionMessageId>,
    /// Wire param: `to` (query).
    pub to: Option<SessionMessageId>,
}

/// Request body for `session.environment`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionEnvironmentBody {
    /// Wire field: `variables`.
    #[serde(rename = "variables")]
    pub variables: std::collections::BTreeMap<String, String>,
}

/// Request body for `session.fork`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionForkBody {
    /// Wire field: `before`.
    #[serde(default, rename = "before", skip_serializing_if = "Option::is_none")]
    pub before: Option<SessionMessageId>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionFormCancelQuery {
    /// Wire param: `message` (query).
    pub message: Option<String>,
}

/// Request body for `session.generate`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionGenerateBody {
    /// Wire field: `prompt`.
    #[serde(rename = "prompt")]
    pub prompt: String,
}

/// Request body for `session.inbox.update`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionInboxUpdateBody {
    /// Wire field: `delivery`.
    #[serde(rename = "delivery")]
    pub delivery: SessionInboxDelivery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionInterruptQueryResume {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

impl SessionInterruptQueryResume {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::True => "true",
            Self::False => "false",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionInterruptQuery {
    /// Wire param: `resume` (query).
    pub resume: Option<SessionInterruptQueryResume>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionMessageListQueryOrder {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

impl SessionMessageListQueryOrder {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SessionMessageListQueryType {
    #[serde(rename = "agent-switched")]
    AgentSwitched,
    #[serde(rename = "model-switched")]
    ModelSwitched,
    #[serde(rename = "location-switched")]
    LocationSwitched,
    #[serde(rename = "user")]
    User,
    #[serde(rename = "synthetic")]
    Synthetic,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "skill")]
    Skill,
    #[serde(rename = "shell")]
    Shell,
    #[serde(rename = "assistant")]
    Assistant,
    #[serde(rename = "compaction")]
    Compaction,
    #[serde(rename = "idle")]
    Idle,
}

impl SessionMessageListQueryType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AgentSwitched => "agent-switched",
            Self::ModelSwitched => "model-switched",
            Self::LocationSwitched => "location-switched",
            Self::User => "user",
            Self::Synthetic => "synthetic",
            Self::System => "system",
            Self::Skill => "skill",
            Self::Shell => "shell",
            Self::Assistant => "assistant",
            Self::Compaction => "compaction",
            Self::Idle => "idle",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionMessageListQuery {
    /// Wire param: `cursor` (query).
    pub cursor: Option<String>,
    /// Wire param: `limit` (query).
    pub limit: Option<String>,
    /// Wire param: `order` (query).
    pub order: Option<SessionMessageListQueryOrder>,
    /// Wire param: `type` (query).
    pub type_: Option<SessionMessageListQueryType>,
}

/// Request body for `session.switchModel`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionSwitchModelBody {
    /// Wire field: `model`.
    #[serde(rename = "model")]
    pub model: ModelRef,
}

/// Request body for `session.move`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionMoveBody {
    /// Wire field: `directory`.
    #[serde(rename = "directory")]
    pub directory: AbsolutePath,
    /// Wire field: `delivery`.
    #[serde(default, rename = "delivery", skip_serializing_if = "Option::is_none")]
    pub delivery: Option<SessionInboxDelivery>,
}

/// Request body for `session.permission.create`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionPermissionCreateBody {
    /// Wire field: `id`.
    #[serde(default, rename = "id", skip_serializing_if = "Option::is_none")]
    pub id: Option<PermissionId>,
    /// Wire field: `action`.
    #[serde(rename = "action")]
    pub action: String,
    /// Wire field: `resources`.
    #[serde(rename = "resources")]
    pub resources: Vec<String>,
    /// Wire field: `save`.
    #[serde(default, rename = "save", skip_serializing_if = "Option::is_none")]
    pub save: Option<Vec<String>>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `source`.
    #[serde(default, rename = "source", skip_serializing_if = "Option::is_none")]
    pub source: Option<PermissionSource>,
    /// Wire field: `agent`.
    #[serde(default, rename = "agent", skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentId>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionPermissionCreateResponseData {
    /// Wire field: `id`.
    #[serde(rename = "id")]
    pub id: PermissionId,
    /// Wire field: `effect`.
    #[serde(rename = "effect")]
    pub effect: PermissionEffect,
}

/// Request body for `session.permission.reply`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionPermissionReplyBody {
    /// Wire field: `decision`.
    #[serde(rename = "decision")]
    pub decision: PermissionReply,
    /// Wire field: `message`.
    #[serde(default, rename = "message", skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Request body for `session.prompt`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionPromptBody {
    /// Sending the same ID again returns the original item instead of adding a second one, so retries are safe. Reusing it in another session or for another kind of item fails with 409.
    #[serde(default, rename = "id", skip_serializing_if = "Option::is_none")]
    pub id: Option<SessionMessageId>,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Wire field: `files`.
    #[serde(default, rename = "files", skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<PromptInputFileAttachment>>,
    /// Wire field: `agents`.
    #[serde(default, rename = "agents", skip_serializing_if = "Option::is_none")]
    pub agents: Option<Vec<PromptAgentAttachment>>,
    /// Wire field: `skills`.
    #[serde(default, rename = "skills", skip_serializing_if = "Option::is_none")]
    pub skills: Option<Vec<PromptInputSkillAttachment>>,
    /// Stored on the message. The model doesn't see it.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `delivery`.
    #[serde(default, rename = "delivery", skip_serializing_if = "Option::is_none")]
    pub delivery: Option<SessionInboxDelivery>,
    /// false adds the message to the inbox without starting the agent; it is delivered the next time the session runs.
    #[serde(default, rename = "resume", skip_serializing_if = "Option::is_none")]
    pub resume: Option<bool>,
}

/// Request body for `session.revert.stage`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionRevertStageBody {
    /// Wire field: `messageID`.
    #[serde(rename = "messageID")]
    pub message_id: SessionMessageId,
    /// Wire field: `files`.
    #[serde(default, rename = "files", skip_serializing_if = "Option::is_none")]
    pub files: Option<bool>,
}

/// Request body for `session.shell`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionShellBody {
    /// Wire field: `id`.
    #[serde(default, rename = "id", skip_serializing_if = "Option::is_none")]
    pub id: Option<SessionMessageId>,
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: String,
}

/// Request body for `session.synthetic`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionSyntheticBody {
    /// Sending the same ID again returns the original item instead of adding a second one, so retries are safe. Reusing it in another session or for another kind of item fails with 409.
    #[serde(default, rename = "id", skip_serializing_if = "Option::is_none")]
    pub id: Option<SessionMessageId>,
    /// Wire field: `text`.
    #[serde(rename = "text")]
    pub text: String,
    /// Short label shown in the transcript instead of the full text.
    #[serde(default, rename = "description", skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Stored on the message. The model doesn't see it.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Wire field: `delivery`.
    #[serde(default, rename = "delivery", skip_serializing_if = "Option::is_none")]
    pub delivery: Option<SessionInboxDelivery>,
    /// false adds the message to the inbox without starting the agent; it is delivered the next time the session runs.
    #[serde(default, rename = "resume", skip_serializing_if = "Option::is_none")]
    pub resume: Option<bool>,
}

/// Request body for `session.view`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionViewBody {
    /// Wire field: `idle`.
    #[serde(rename = "idle")]
    pub idle: f64,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellListQuery {
    /// Wire param: `location` (query).
    pub location: Option<ShellListQueryLocation>,
}

/// Response envelope for `shell.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<ShellInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellCreateQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellCreateQuery {
    /// Wire param: `location` (query).
    pub location: Option<ShellCreateQueryLocation>,
}

/// Request body for `shell.create`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellCreateBody {
    /// Wire field: `command`.
    #[serde(rename = "command")]
    pub command: String,
    /// Wire field: `cwd`.
    #[serde(default, rename = "cwd", skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// Wire field: `timeout`.
    #[serde(default, rename = "timeout", skip_serializing_if = "Option::is_none")]
    pub timeout: Option<i64>,
    /// Wire field: `metadata`.
    #[serde(default, rename = "metadata", skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
}

/// Response envelope for `shell.create`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellCreateResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ShellInfo,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellRemoveQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellRemoveQuery {
    /// Wire param: `location` (query).
    pub location: Option<ShellRemoveQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellGetQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellGetQuery {
    /// Wire param: `location` (query).
    pub location: Option<ShellGetQueryLocation>,
}

/// Response envelope for `shell.get`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellGetResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ShellInfo,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellOutputQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellOutputQuery {
    /// Wire param: `cursor` (query).
    pub cursor: Option<String>,
    /// Wire param: `limit` (query).
    pub limit: Option<String>,
    /// Wire param: `location` (query).
    pub location: Option<ShellOutputQueryLocation>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellOutputResponseData {
    /// Wire field: `output`.
    #[serde(rename = "output")]
    pub output: String,
    /// Wire field: `cursor`.
    #[serde(rename = "cursor")]
    pub cursor: i64,
    /// Wire field: `size`.
    #[serde(rename = "size")]
    pub size: i64,
    /// Wire field: `truncated`.
    #[serde(rename = "truncated")]
    pub truncated: bool,
}

/// Response envelope for `shell.output`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShellOutputResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: ShellOutputResponseData,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SkillListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SkillListQuery {
    /// Wire param: `location` (query).
    pub location: Option<SkillListQueryLocation>,
}

/// Response envelope for `skill.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SkillListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<SkillInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsGetQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VcsGetQuery {
    /// Wire param: `location` (query).
    pub location: Option<VcsGetQueryLocation>,
}

/// Response envelope for `vcs.get`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsGetResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: VcsInfo,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsBaseQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VcsBaseQuery {
    /// Wire param: `location` (query).
    pub location: Option<VcsBaseQueryLocation>,
}

/// Response envelope for `vcs.base`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsBaseResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Option<VcsBase>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsBranchListQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VcsBranchListQuery {
    /// Wire param: `limit` (query).
    pub limit: Option<String>,
    /// Wire param: `location` (query).
    pub location: Option<VcsBranchListQueryLocation>,
    /// Wire param: `search` (query).
    pub search: Option<String>,
}

/// Response envelope for `vcs.branch.list`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsBranchListResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: VcsBranchList,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsDiffQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VcsDiffQuery {
    /// Wire param: `base` (query).
    pub base: Option<String>,
    /// Wire param: `context` (query).
    pub context: Option<String>,
    /// Wire param: `location` (query).
    pub location: Option<VcsDiffQueryLocation>,
    /// Wire param: `mode` (query).
    pub mode: VcsMode,
    /// Wire param: `untracked` (query).
    pub untracked: Option<VcsUntracked>,
}

/// Response envelope for `vcs.diff`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsDiffResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<FileDiffInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsInitQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VcsInitQuery {
    /// Wire param: `location` (query).
    pub location: Option<VcsInitQueryLocation>,
    /// Wire param: `provider` (query).
    pub provider: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsStatusQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VcsStatusQuery {
    /// Wire param: `location` (query).
    pub location: Option<VcsStatusQueryLocation>,
}

/// Response envelope for `vcs.status`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VcsStatusResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<VcsFileStatus>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WebsearchQueryQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebsearchQueryQuery {
    /// Wire param: `location` (query).
    pub location: Option<WebsearchQueryQueryLocation>,
}

/// Request body for `websearch.query`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WebsearchQueryBody {
    /// Wire field: `query`.
    #[serde(rename = "query")]
    pub query: String,
    /// Wire field: `providerID`.
    #[serde(default, rename = "providerID", skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<WebSearchId>,
}

/// Response envelope for `websearch.query`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WebsearchQueryResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: WebSearchResponseEncoded,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WebsearchProvidersQueryLocation {
    /// Absolute path of the directory.
    #[serde(default, rename = "directory", skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WebsearchProvidersQuery {
    /// Wire param: `location` (query).
    pub location: Option<WebsearchProvidersQueryLocation>,
}

/// Response envelope for `websearch.providers`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WebsearchProvidersResponse {
    /// Wire field: `location`.
    #[serde(rename = "location")]
    pub location: LocationPublicRef,
    /// Wire field: `data`.
    #[serde(rename = "data")]
    pub data: Vec<WebSearchProvider>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorktreeListQuery {
    /// Wire param: `projectID` (query).
    pub project_id: ProjectId,
}

/// Request body for `worktree.refresh`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorktreeRefreshBody {
    /// Wire field: `projectID`.
    #[serde(rename = "projectID")]
    pub project_id: ProjectId,
}

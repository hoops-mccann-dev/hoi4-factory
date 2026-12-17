//! Tool profiles: the only tools a model ever sees (SPEC-006 excludes "enable every discovered
//! MCP command").
//!
//! A profile names a server identity, a mode and a closed list of tools. Each tool carries the
//! model-facing name, a short description of our own, a closed host schema (a narrow subset of the
//! server's real arguments), a timeout, an output bound and a retry policy. Discovery can only
//! confirm or withhold what the profile lists; it never adds tools.
//!
//! # Classification of the nine Agent Tools reads (classified at 4.4.0, commit 731e64f; schemas unchanged at the 4.6.1 pin)
//!
//! I read what each handler does in the pinned source rather than trusting `readOnlyHint`:
//!
//! - `source_lookup`, `mod_index`, `script_validate`, `reference_search`, `reference_read` and
//!   `reference_context` only read the mod, the game folder and bundled docs. They may refresh
//!   the server's own index cache under its XDG state directory, which is deterministic and
//!   idempotent, so they are `PureRead`.
//! - `focus_inspect` is annotated `readOnlyHint: false` upstream because it stores its full report
//!   with `engine.artifacts.putChunked` (an artifact under the state directory). It never writes
//!   mod source: that path is only reached from the `*_rewrite` tools (`transaction-execution`).
//!   It is a `DerivedJob`.
//! - `event_inspect` and `decision_inspect` are annotated `readOnlyHint: true` upstream, but both
//!   also store report artifacts with `putChunked` in the state directory. The annotation is
//!   inconsistent with the code, so they are `DerivedJob` too. Neither writes mod source.
//!
//! The host schemas drop every argument that could widen a call beyond a read: `workspaceId`
//! (the session injects `"current"`), `refresh`, `render`, `proposedSources` overlays,
//! `previous`, cached revision URIs and the compare/impact/helper modes that need them.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The server a profile is written for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerIdentity {
    pub name: String,
    /// An exact version: any other version withholds every tool.
    pub version_req: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileMode {
    ReadOnly,
    /// Read tools for the model, plus `Write` tools that only host code may call (S04: the focus
    /// editor's `hoi4.focus_rewrite`). Write tools are never offered to the model, and the host
    /// guards every write with expected file hashes before and after.
    HostGuardedWrite,
}

/// What a tool does to the world, which decides whether it may be retried.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectClass {
    /// No effect beyond reading; safe to repeat.
    PureRead,
    /// Writes only derived artifacts (reports, caches) outside the mod source; never repeated
    /// automatically.
    DerivedJob,
    /// Changes mod source or other durable state. A read-only profile never sends these; the
    /// variant exists so the session can refuse a mis-classified tool locally.
    Write,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetryPolicy {
    /// Total attempts including the first. Only used for `PureRead`.
    pub max_attempts: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfileTool {
    pub mcp_name: String,
    /// Model-facing name: namespaced, no dots.
    pub exposed_name: String,
    pub description: String,
    pub effect_class: EffectClass,
    /// A closed JSON schema: every object sets `additionalProperties`.
    pub host_schema: Value,
    #[serde(with = "duration_ms")]
    pub timeout: Duration,
    pub max_output_bytes: usize,
    pub retry: RetryPolicy,
    /// Whether the real tool takes `workspaceId`, which the session sets to `"current"`.
    pub inject_workspace: bool,
    /// The SHA-256 of the real input schema this host schema was written against. A different
    /// hash withholds the tool.
    pub expected_schema_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolProfile {
    pub id: String,
    pub server: ServerIdentity,
    pub mode: ProfileMode,
    pub tools: Vec<ProfileTool>,
}

impl ToolProfile {
    pub fn tool_by_exposed(&self, name: &str) -> Option<&ProfileTool> {
        self.tools.iter().find(|t| t.exposed_name == name)
    }
}

mod duration_ms {
    use std::time::Duration;

    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(d: &Duration, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u64(u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Duration, D::Error> {
        Ok(Duration::from_millis(u64::deserialize(d)?))
    }
}

/// A path relative to the mod root: no absolute paths, drive letters, backslashes or `..`.
fn rel_path(max: u32) -> Value {
    json!({
        "type": "string", "minLength": 1, "maxLength": max,
        "not": {"pattern": "(^/|^[A-Za-z]:|\\\\|(^|/)\\.\\.(/|$))"}
    })
}

fn int(min: u32, max: u32) -> Value {
    json!({"type": "integer", "minimum": min, "maximum": max})
}

fn text(max: u32) -> Value {
    json!({"type": "string", "minLength": 1, "maxLength": max})
}

const SCOPES: [&str; 12] = [
    "country",
    "state",
    "character",
    "combatant",
    "ace",
    "strategic_region",
    "operation",
    "industrial_org",
    "purchase_contract",
    "raid_instance",
    "special_project",
    "faction",
];

fn source_lookup_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "symbol": text(256),
            "path": rel_path(4096),
            "line": {"type": "integer", "minimum": 1},
            "column": {"type": "integer", "minimum": 1},
            "kind": {"type": "string", "pattern": "^[a-z][a-z0-9_]{0,63}$"},
            "includeReferences": {"type": "boolean"},
            "maxDefinitions": int(1, 3),
            "maxReferences": int(0, 20),
            "maxLines": int(1, 80),
            "view": {"type": "string", "enum": ["source", "structure"]},
            "maxChildren": int(1, 40),
            "childOffset": int(0, 100000),
            "keyPath": {
                "type": "array", "maxItems": 24,
                "items": {"oneOf": [
                    {"type": "object", "properties": {"key": text(1024), "occurrence": int(0, 100000)},
                     "required": ["key"], "additionalProperties": false},
                    {"type": "object", "properties": {"index": int(0, 100000)},
                     "required": ["index"], "additionalProperties": false}
                ]}
            }
        },
        "anyOf": [{"required": ["symbol"]}, {"required": ["path"]}],
        "additionalProperties": false
    })
}

fn mod_index_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "mode": {"type": "string", "enum": ["overview", "next_id"]},
            "layer": {"type": "string", "enum": ["mod", "all"]},
            "kind": {"type": "string", "enum": ["event", "focus", "decision", "idea", "leader", "technology"]},
            "prefix": text(256),
            "namespace": text(256)
        },
        "additionalProperties": false
    })
}

fn script_validate_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "source": text(64000),
            "path": rel_path(4096),
            "kind": {"type": "string", "enum": ["effect", "trigger"]},
            "scope": {"type": "string", "enum": SCOPES},
            "documentation": {"type": "string", "enum": ["game_doc", "script_doc"]},
            "bindings": {
                "type": "array", "maxItems": 16,
                "items": {"type": "object",
                    "properties": {"name": text(256), "scope": {"type": "string", "enum": SCOPES}},
                    "required": ["name", "scope"], "additionalProperties": false}
            },
            "limit": int(1, 32)
        },
        "anyOf": [{"required": ["source"]}, {"required": ["path"]}],
        "additionalProperties": false
    })
}

fn reference_search_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "query": {"type": "string", "minLength": 2, "maxLength": 160},
            "sources": {"type": "array", "minItems": 1, "maxItems": 3,
                "items": {"type": "string", "enum": ["game_doc", "wiki", "script_doc"]}},
            "limit": int(1, 12)
        },
        "required": ["query"],
        "additionalProperties": false
    })
}

fn reference_read_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "string", "pattern": "^[a-f0-9]{16,64}$"},
            "revision": {"type": "string", "pattern": "^[a-f0-9]{12,64}$"},
            "source": {"type": "string", "enum": ["game_doc", "wiki", "script_doc"]},
            "startLine": {"type": "integer", "minimum": 1},
            "startColumn": {"type": "integer", "minimum": 1},
            "maxLines": int(1, 80)
        },
        "required": ["id", "revision"],
        "additionalProperties": false
    })
}

fn reference_context_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "surface": {"type": "string", "enum": ["general", "event", "decision", "idea", "focus", "technology", "gui", "map", "localisation", "ai"]},
            "question": {"type": "string", "minLength": 2, "maxLength": 160},
            "limit": int(1, 24)
        },
        "required": ["surface"],
        "additionalProperties": false
    })
}

fn focus_inspect_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "mode": {"type": "string", "enum": ["national", "continuous"]},
            "relativePath": rel_path(1024),
            "treeId": text(256),
            "paletteId": text(256),
            "laneSpacing": int(1, 100),
            "nodeSpacing": int(1, 100),
            "scenario": {
                "type": "object",
                "properties": {"completedFocusIds": {"type": "array", "maxItems": 10000, "items": text(256)}},
                "required": ["completedFocusIds"],
                "additionalProperties": false
            }
        },
        "additionalProperties": false
    })
}

fn event_selector_schema() -> Value {
    json!({"oneOf": [
        {"type": "object", "properties": {"kind": {"const": "event"}, "eventId": text(256)},
         "required": ["kind", "eventId"], "additionalProperties": false},
        {"type": "object", "properties": {"kind": {"const": "namespace"}, "namespace": text(256)},
         "required": ["kind", "namespace"], "additionalProperties": false},
        {"type": "object", "properties": {"kind": {"const": "file"}, "sourcePath": rel_path(1024)},
         "required": ["kind", "sourcePath"], "additionalProperties": false},
        {"type": "object",
         "properties": {"kind": {"const": "source"}, "sourcePath": rel_path(1024),
                        "line": {"type": "integer", "minimum": 1}, "column": {"type": "integer", "minimum": 1}},
         "required": ["kind", "sourcePath", "line"], "additionalProperties": false}
    ]})
}

fn event_inspect_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "mode": {"type": "string", "enum": ["scan", "roots", "trace", "explain_path", "lint"]},
            "selector": event_selector_schema(),
            "from": text(256),
            "to": text(256),
            "direction": {"type": "string", "enum": ["upstream", "downstream", "both"]},
            "maxDepth": int(1, 64),
            "maxNodes": int(1, 5000),
            "maxEdges": int(1, 20000),
            "expandHelpers": {"type": "boolean"},
            "maxChainNodes": int(1, 5000)
        },
        "required": ["mode"],
        "additionalProperties": false
    })
}

/// Scenario inputs are left out: they are keyed maps (`state`, `eventTargets`), which the
/// host's closed-schema rule does not accept, and inventory or inspection without them is the
/// read-only use S03 needs.
fn decision_inspect_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "mode": {"type": "string", "enum": ["inventory", "inspect"]},
            "id": text(512)
        },
        "additionalProperties": false
    })
}

/// True when every object schema in `schema` states its `additionalProperties` and none is open.
pub fn is_closed_schema(schema: &Value) -> bool {
    match schema {
        Value::Object(map) => {
            let is_object = map.get("type").and_then(Value::as_str) == Some("object")
                || map.contains_key("properties");
            if is_object
                && matches!(
                    map.get("additionalProperties"),
                    None | Some(Value::Bool(true))
                )
            {
                return false;
            }
            map.values().all(is_closed_schema)
        }
        Value::Array(items) => items.iter().all(is_closed_schema),
        _ => true,
    }
}

#[allow(clippy::too_many_arguments)]
fn tool(
    mcp_name: &str,
    exposed_name: &str,
    description: &str,
    effect_class: EffectClass,
    host_schema: Value,
    timeout_secs: u64,
    max_output_bytes: usize,
    expected_schema_sha256: Option<&str>,
) -> ProfileTool {
    ProfileTool {
        mcp_name: mcp_name.into(),
        exposed_name: exposed_name.into(),
        description: description.into(),
        effect_class,
        host_schema,
        timeout: Duration::from_secs(timeout_secs),
        max_output_bytes,
        retry: RetryPolicy { max_attempts: 2 },
        inject_workspace: true,
        expected_schema_sha256: expected_schema_sha256.map(str::to_owned),
    }
}

/// The pinned HOI4 Agent Tools: its commit (also `AGENT_TOOLS_REV` in `docker/server.Dockerfile`)
/// and package version. Move both together, then refresh [`SCHEMA_HASHES`] from the real server
/// (the `real_agent_tools` test prints them) and rerun that test.
pub const AGENT_TOOLS_REV: &str = "aae6b777e4babf1863ef4e7abc2d30ff0cd27629";
pub const AGENT_TOOLS_VERSION: &str = "4.22.3";

/// The S03 profile: nine read tools of the pinned HOI4 Agent Tools, nothing that writes mod source.
pub fn agent_tools_read_only() -> ToolProfile {
    use EffectClass::{DerivedJob, PureRead};
    ToolProfile {
        id: "hoi4-agent-tools.read-only.v1".into(),
        server: ServerIdentity {
            name: "hoi4-agent-tools".into(),
            version_req: AGENT_TOOLS_VERSION.into(),
        },
        mode: ProfileMode::ReadOnly,
        tools: vec![
            tool(
                "hoi4.source_lookup",
                "agent_tools_source_lookup",
                "Find where a script symbol is defined and used in the game, DLC and this mod.",
                PureRead,
                source_lookup_schema(),
                // A cold lookup still scans through the TypeScript core until M-8 moves it onto
                // the engine: 54 s on a quiet machine on 2026-11-06, over 60 s under load.
                120,
                64 * 1024,
                SCHEMA_HASHES[0],
            ),
            tool(
                "hoi4.mod_index",
                "agent_tools_mod_index",
                "Summarize this mod's content, or find a free event, focus or decision ID.",
                PureRead,
                mod_index_schema(),
                120,
                64 * 1024,
                SCHEMA_HASHES[1],
            ),
            tool(
                "hoi4.script_validate",
                "agent_tools_script_validate",
                "Check an effect or trigger snippet, or a mod file, for syntax, command and scope errors.",
                PureRead,
                script_validate_schema(),
                60,
                64 * 1024,
                SCHEMA_HASHES[2],
            ),
            tool(
                "hoi4.reference_search",
                "agent_tools_reference_search",
                "Search the offline modding wiki and installed game docs.",
                PureRead,
                reference_search_schema(),
                30,
                48 * 1024,
                SCHEMA_HASHES[3],
            ),
            tool(
                "hoi4.reference_read",
                "agent_tools_reference_read",
                "Read a documentation section found by reference search or context.",
                PureRead,
                reference_read_schema(),
                30,
                32 * 1024,
                SCHEMA_HASHES[4],
            ),
            tool(
                "hoi4.reference_context",
                "agent_tools_reference_context",
                "Find documentation for the kind of content being built (events, focuses, decisions and so on).",
                PureRead,
                reference_context_schema(),
                30,
                48 * 1024,
                SCHEMA_HASHES[5],
            ),
            tool(
                "hoi4.focus_inspect",
                "agent_tools_focus_inspect",
                "Inspect focus trees and continuous-focus palettes for branches, prerequisites and layout problems.",
                DerivedJob,
                focus_inspect_schema(),
                120,
                64 * 1024,
                SCHEMA_HASHES[6],
            ),
            tool(
                "hoi4.event_inspect",
                "agent_tools_event_inspect",
                "Follow event chains and find broken event calls.",
                DerivedJob,
                event_inspect_schema(),
                120,
                64 * 1024,
                SCHEMA_HASHES[7],
            ),
            tool(
                "hoi4.decision_inspect",
                "agent_tools_decision_inspect",
                "Explain why a decision is hidden, unavailable or unaffordable for given scenarios.",
                DerivedJob,
                decision_inspect_schema(),
                120,
                64 * 1024,
                SCHEMA_HASHES[8],
            ),
        ],
    }
}

/// The S04 focus editor profile: the read-only tools for the model, and `hoi4.focus_rewrite` for
/// the host's focus operation translator only. People and the agent send the same focus
/// operations; the host turns both into the same rewrite request (FR-5, T-EDIT-01).
pub fn agent_tools_focus_editor() -> ToolProfile {
    let mut profile = agent_tools_read_only();
    profile.id = "hoi4-agent-tools.focus-editor.v1".into();
    profile.mode = ProfileMode::HostGuardedWrite;
    profile.tools.push(tool(
        "hoi4.focus_render",
        FOCUS_RENDER,
        "Draw one focus tree as the game draws it (game view). Host only: the editor's live preview (D-50).",
        EffectClass::DerivedJob,
        focus_render_host_schema(),
        240,
        64 * 1024,
        FOCUS_RENDER_SCHEMA_HASH,
    ));
    profile.tools.push(tool(
        "hoi4.focus_rewrite",
        FOCUS_REWRITE,
        "Rewrite one focus tree from a complete plan. Host only: never offered to the model.",
        EffectClass::Write,
        focus_rewrite_host_schema(),
        180,
        64 * 1024,
        FOCUS_REWRITE_SCHEMA_HASH,
    ));
    profile
}

/// Every tool of the pinned Agent Tools ([`AGENT_TOOLS_VERSION`]) that no profile exposes, with
/// the reason (issue #6). Together with [`agent_tools_focus_editor`] it covers the whole tool
/// list the pinned server reports, so a re-pin that adds a tool fails
/// `every_pinned_tool_is_exposed_or_withheld` until the new tool is classified here or given a
/// reviewed profile entry (effect class, closed host schema, output bound and schema hash).
pub const AGENT_TOOLS_WITHHELD: &[(&str, &str)] = &[
    ("hoi4.gui_rewrite", WITHHELD_REWRITE),
    ("hoi4.localisation_write", WITHHELD_REWRITE),
    ("hoi4.map_rewrite", WITHHELD_REWRITE),
    ("hoi4.common_write", WITHHELD_REWRITE),
    ("hoi4.country_write", WITHHELD_REWRITE),
    ("hoi4.character_write", WITHHELD_REWRITE),
    ("hoi4.decision_write", WITHHELD_REWRITE),
    ("hoi4.doctrine_write", WITHHELD_REWRITE),
    ("hoi4.event_write", WITHHELD_REWRITE),
    ("hoi4.idea_write", WITHHELD_REWRITE),
    ("hoi4.tech_write", WITHHELD_REWRITE),
    ("hoi4.gui_render", WITHHELD_RENDER),
    ("hoi4.event_render", WITHHELD_RENDER),
    ("hoi4.tech_render", WITHHELD_RENDER),
    ("hoi4.gui_inspect", WITHHELD_READ),
    ("hoi4.explain_error", WITHHELD_READ),
    ("hoi4.mod_health", WITHHELD_READ),
    ("hoi4.script_guard", WITHHELD_READ),
    ("hoi4.compat_check", WITHHELD_READ),
    ("hoi4.map_inspect", WITHHELD_READ),
    ("hoi4.localisation_inspect", WITHHELD_READ),
    ("hoi4.idea_inspect", WITHHELD_READ),
    ("hoi4.system_inspect", WITHHELD_READ),
    ("hoi4.unit_inspect", WITHHELD_READ),
    ("hoi4.asset_inspect", WITHHELD_READ),
    ("hoi4.impact_inspect", WITHHELD_READ),
    ("hoi4.tech_inspect", WITHHELD_READ),
    ("hoi4.probability_inspect", WITHHELD_READ),
    ("hoi4.probability_analyze", WITHHELD_READ),
    ("hoi4.mechanic_test", WITHHELD_READ),
    ("hoi4.scenario_test", WITHHELD_READ),
    ("hoi4.package_check", WITHHELD_READ),
    (
        "hoi4.error_log",
        "Reads the game's own logs, which exist only on the player's PC. The server never runs the game, so the local companion (C4) brings logs instead.",
    ),
    (
        "hoi4.skill",
        "Serves the kit's skill text. The agent loads kit knowledge as versioned, labelled data (A4), not through a tool call.",
    ),
    (
        "hoi4.job_inspect",
        "The host runs every call to completion or its own timeout and cancels through MCP cancellation, so it never polls background jobs.",
    ),
    (
        "hoi4.job_cancel",
        "Destructive job control stays with the host. The host cancels its own calls through MCP cancellation.",
    ),
];

const WITHHELD_REWRITE: &str = "Rewrites mod source. It needs its own editor's guarded proposal path (host hash guards, a supported-subset check and review), which comes with the editor for that content in later stages. Only focus_rewrite has that path in S04.";
const WITHHELD_RENDER: &str = "Draws a preview for an editor that does not exist yet. It is added with that editor and its preview isolation. Only focus_render is used in S04.";
const WITHHELD_READ: &str = "Read-only, so it can be exposed safely, but it has no reviewed closed host schema, output bound or pinned schema hash yet. The S04 focus slice does not need it. It is added when a task type needs it.";

/// The host's name for `hoi4.focus_render` in [`agent_tools_focus_editor`].
pub const FOCUS_RENDER: &str = "agent_tools_focus_render";

/// A game-view render of one tree: the editor's live preview.
fn focus_render_host_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "relativePath": {"type": "string", "pattern": "^common/national_focus/[A-Za-z0-9_. -]+[.]txt$"},
            "treeId": {"type": "string", "minLength": 1, "maxLength": 256},
            "view": {"type": "string", "enum": ["game"]}
        },
        "required": ["relativePath", "treeId", "view"],
        "additionalProperties": false
    })
}

/// The host's name for `hoi4.focus_rewrite` in [`agent_tools_focus_editor`].
pub const FOCUS_REWRITE: &str = "agent_tools_focus_rewrite";

/// The arguments the host builds for a rewrite. The plan is the tool's own focus-tree plan, read
/// from `hoi4.focus_inspect` and changed by one focus operation, so its shape is the tool's
/// contract (checked by the tool's own strict schema), not a model-facing input.
fn focus_rewrite_host_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "relativePath": {"type": "string", "pattern": "^common/national_focus/[A-Za-z0-9_. -]+[.]txt$"},
            "treeId": {"type": "string", "minLength": 1, "maxLength": 256},
            "layoutMode": {"type": "string", "enum": ["authored", "engine"]},
            "plan": {"type": "object"}
        },
        "required": ["relativePath", "treeId"],
        "additionalProperties": false
    })
}

/// Input-schema hash of `hoi4.focus_render` in the pinned server.
const FOCUS_RENDER_SCHEMA_HASH: Option<&str> =
    Some("9f30a3e06751d633eb5a9a0b9ab86e895db4c84d907e9f1c5fc63827b0431c84");

/// Input-schema hash of `hoi4.focus_rewrite` in the pinned server.
const FOCUS_REWRITE_SCHEMA_HASH: Option<&str> =
    Some("4c4d5cfb83241de82aea14747f33172c678564e8add094c3e8fcffca313b4e91");

/// Input-schema hashes of the pinned server ([`AGENT_TOOLS_VERSION`]), in profile order.
const SCHEMA_HASHES: [Option<&str>; 9] = [
    Some("939462b1642f19d2753b6b192e5458be0745a41ffc38056047e613a58afb0a7c"),
    Some("ae6435313935a25847456a6fd057bbabe373150fbd8433012d22210affd20287"),
    Some("faeeca344f40bf185952ecd45e1d888fd50c1b191331b8058ff19dbd115fb9ee"),
    Some("ccd879806b8490c15f21fc4cd1d39526b51b63091d90df0cf261df4299b29e25"),
    Some("38b573180961cb6288d3a674f090d59da47d4b10c1e9c31c508d4561ab21b207"),
    Some("5159991d7d1b98d3f274530ebe8ca4bcb5b77122d9580f5dcff7fd99ff97a7d8"),
    Some("b0abf49e379a42e76060b17190330e3483320f3f2cddf054de681b5b3b7200d9"),
    Some("3f93693404b4e038cb91472437e7d6865c4b51c74001606f7815121088527b81"),
    Some("b2135ab776f8fb9de86dd9d96d01799dba999f88c5010d5a89ce53f62f59ea04"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The tool list `hoi4-agent-tools` 4.22.3 reported over stdio on 2026-12-10 with every profile
    /// on (`HOI4_AGENT_TOOLS_PROFILES=all`, the release tarball, `tools/list`). Replace it from the
    /// real server at every re-pin.
    const PINNED_TOOL_LIST: [&str; 47] = [
        "hoi4.focus_inspect",
        "hoi4.focus_render",
        "hoi4.focus_rewrite",
        "hoi4.gui_inspect",
        "hoi4.gui_render",
        "hoi4.gui_rewrite",
        "hoi4.map_inspect",
        "hoi4.map_rewrite",
        "hoi4.localisation_write",
        "hoi4.idea_write",
        "hoi4.character_write",
        "hoi4.country_write",
        "hoi4.event_write",
        "hoi4.decision_write",
        "hoi4.tech_write",
        "hoi4.doctrine_write",
        "hoi4.common_write",
        "hoi4.reference_search",
        "hoi4.reference_read",
        "hoi4.reference_context",
        "hoi4.source_lookup",
        "hoi4.script_validate",
        "hoi4.error_log",
        "hoi4.explain_error",
        "hoi4.mod_health",
        "hoi4.script_guard",
        "hoi4.mod_index",
        "hoi4.localisation_inspect",
        "hoi4.idea_inspect",
        "hoi4.system_inspect",
        "hoi4.unit_inspect",
        "hoi4.asset_inspect",
        "hoi4.skill",
        "hoi4.compat_check",
        "hoi4.event_inspect",
        "hoi4.event_render",
        "hoi4.impact_inspect",
        "hoi4.decision_inspect",
        "hoi4.mechanic_test",
        "hoi4.package_check",
        "hoi4.scenario_test",
        "hoi4.tech_inspect",
        "hoi4.tech_render",
        "hoi4.probability_inspect",
        "hoi4.probability_analyze",
        "hoi4.job_inspect",
        "hoi4.job_cancel",
    ];

    /// Issue #6: every tool of the pinned server is either in a reviewed profile or withheld
    /// with a reason, never both and never neither.
    #[test]
    fn every_pinned_tool_is_exposed_or_withheld() {
        use std::collections::BTreeSet;
        let profile = agent_tools_focus_editor();
        let exposed: BTreeSet<String> = profile.tools.iter().map(|t| t.mcp_name.clone()).collect();
        let withheld: BTreeSet<String> = AGENT_TOOLS_WITHHELD
            .iter()
            .map(|(n, _)| (*n).to_owned())
            .collect();
        assert_eq!(
            withheld.len(),
            AGENT_TOOLS_WITHHELD.len(),
            "a tool is withheld twice"
        );
        assert!(
            exposed.is_disjoint(&withheld),
            "{:?}",
            exposed.intersection(&withheld).collect::<Vec<_>>()
        );
        let pinned: BTreeSet<String> = PINNED_TOOL_LIST.iter().map(|n| (*n).to_owned()).collect();
        let covered: BTreeSet<String> = exposed.union(&withheld).cloned().collect();
        assert_eq!(covered, pinned);
        for (name, reason) in AGENT_TOOLS_WITHHELD {
            assert!(reason.len() > 40, "{name} needs a real reason");
        }
    }

    #[test]
    fn profile_is_closed_and_namespaced() {
        let profile = agent_tools_read_only();
        assert_eq!(profile.tools.len(), 9);
        for t in &profile.tools {
            assert!(is_closed_schema(&t.host_schema), "{} is open", t.mcp_name);
            assert!(!t.exposed_name.contains('.'));
            assert!(t.exposed_name.starts_with("agent_tools_"));
            assert!(
                t.host_schema["properties"].get("workspaceId").is_none(),
                "{} exposes workspaceId",
                t.mcp_name
            );
            jsonschema::validator_for(&t.host_schema)
                .unwrap_or_else(|e| panic!("{} schema invalid: {e}", t.mcp_name));
        }
    }

    #[test]
    fn open_schema_is_detected() {
        assert!(!is_closed_schema(&json!({"type":"object","properties":{}})));
        assert!(!is_closed_schema(
            &json!({"type":"object","properties":{"a":{"type":"object","additionalProperties":false}},"additionalProperties":true})
        ));
        assert!(is_closed_schema(
            &json!({"type":"object","properties":{},"additionalProperties":false})
        ));
    }

    #[test]
    fn paths_must_stay_inside_the_mod() {
        let schema = source_lookup_schema();
        let v = jsonschema::validator_for(&schema).expect("schema");
        for good in ["events/a.txt", "common/national_focus/x.txt"] {
            assert!(v.is_valid(&json!({"path": good})), "{good}");
        }
        for bad in ["/etc/passwd", "../x", "a/../../x", "C:/x", "a\\b"] {
            assert!(!v.is_valid(&json!({"path": bad})), "{bad}");
        }
        assert!(!v.is_valid(&json!({"workspaceId":"other","symbol":"a"})));
        assert!(!v.is_valid(&json!({})));
    }
}

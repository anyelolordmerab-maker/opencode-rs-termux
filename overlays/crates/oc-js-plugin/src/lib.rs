//! Pure-Rust plugin ABI: runs JS/TS plugin sources inside the same ELF.
//!
//! The guest engine is Boa, a pure-Rust ECMAScript implementation, so there
//! is no Bun subprocess, no Node runtime and no loose `.so` file. Plugins
//! register hooks with `opencode.hook(name, fn)`; values cross the boundary
//! as `serde_json::Value` through `JsValue::from_json` / `to_json`.

use boa_engine::{Context, JsValue, Source};
use serde_json::Value as Json;
use std::sync::Mutex;

#[derive(Debug, Clone)]
pub struct Plugin {
    pub name: String,
    pub source: String,
}

#[derive(Debug)]
pub struct JsPluginHost {
    plugins: Mutex<Vec<Plugin>>,
}

// Pure-Rust equivalent of the `host.js` context surface (no subprocess,
// no NDJSON IPC): plugins register hooks/commands/tools directly in Boa and
// the host reads them back as native JSON structures.
const PRELUDE: &str = r#"
globalThis.__oc_hooks = {};
globalThis.__oc_commands = [];
globalThis.__oc_tools = [];
globalThis.__oc_events = [];
globalThis.opencode = {
  hook: function (name, fn) { globalThis.__oc_hooks[name] = fn; },
  command: { add: function (c) { globalThis.__oc_commands.push(c); } },
  tool: {
    register: function (t) { globalThis.__oc_tools.push(t); },
    execute: { before: function (n, fn) { globalThis.__oc_hooks['tool.execute.before:' + n] = fn; },
               after:  function (n, fn) { globalThis.__oc_hooks['tool.execute.after:'  + n] = fn; } }
  },
  event: { subscribe: function (e) { globalThis.__oc_events.push(e); } },
  app: { get: function () { return { version: '2.4.3' }; } },
  storage: { get: function () { return { read: function () { return undefined; }, write: function () {} }; } },
  $: function () { return { session: {}, project: {} }; },
};
"#;

impl Default for JsPluginHost {
    fn default() -> Self {
        Self::new()
    }
}

impl JsPluginHost {
    #[must_use]
    pub fn new() -> Self {
        Self { plugins: Mutex::new(Vec::new()) }
    }

    /// Load a plugin source. Replaces a plugin with the same name.
    pub fn load(&self, name: &str, source: &str) -> Result<(), String> {
        let mut plugins = self.plugins.lock().map_err(|e| e.to_string())?;
        plugins.retain(|p| p.name != name);
        plugins.push(Plugin { name: name.to_owned(), source: source.to_owned() });
        Ok(())
    }

    /// Remove a loaded plugin by name (idempotent).
    pub fn remove(&self, name: &str) {
        if let Ok(mut plugins) = self.plugins.lock() {
            plugins.retain(|plugin| plugin.name != name);
        }
    }

    #[must_use]
    pub fn loaded(&self) -> Vec<String> {
        self.plugins
            .lock()
            .map(|plugins| plugins.iter().map(|p| p.name.clone()).collect())
            .unwrap_or_default()
    }

    /// Evaluate all loaded plugins in a fresh context and dispatch one hook.
    /// A fresh context per call gives deterministic, isolated execution.
    pub fn dispatch(&self, hook: &str, args: &Json) -> Result<Json, String> {
        let plugins = self.plugins.lock().map_err(|e| e.to_string())?.clone();
        let mut context = Context::default();
        context.eval(Source::from_bytes(PRELUDE)).map_err(|e| e.to_string())?;
        for plugin in &plugins {
            context
                .eval(Source::from_bytes(plugin.source.as_str()))
                .map_err(|e| format!("{}: {e}", plugin.name))?;
        }
        let hook_json = serde_json::to_string(hook).map_err(|e| e.to_string())?;
        let args_json = serde_json::to_string(args).map_err(|e| e.to_string())?;
        let expression = format!(
            "(function () {{ var h = globalThis.__oc_hooks[{hook_json}]; \
             if (!h) return null; return h(JSON.parse({args_json})); }})()"
        );
        let value: JsValue =
            context.eval(Source::from_bytes(expression.as_bytes())).map_err(|e| e.to_string())?;
        value.to_json(&mut context).map(|out| out.unwrap_or(Json::Null)).map_err(|e| e.to_string())
    }

    /// Registration snapshot: commands, tools, event subscriptions and hook
    /// names contributed by the loaded plugins. This is the pure-Rust
    /// replacement for the `load` JSON-RPC reply in `host.js`.
    #[must_use]
    pub fn registrations(&self) -> Result<Json, String> {
        let plugins = self.plugins.lock().map_err(|e| e.to_string())?.clone();
        let mut context = Context::default();
        context.eval(Source::from_bytes(PRELUDE)).map_err(|e| e.to_string())?;
        for plugin in &plugins {
            context
                .eval(Source::from_bytes(plugin.source.as_str()))
                .map_err(|e| format!("{}: {e}", plugin.name))?;
        }
        let expression = r#"(function () {
            var hooks = globalThis.__oc_hooks;
            return {
              hooks: Object.keys(hooks),
              commands: globalThis.__oc_commands,
              tools: globalThis.__oc_tools,
              events: globalThis.__oc_events,
            };
        })()"#;
        let value: JsValue =
            context.eval(Source::from_bytes(expression.as_bytes())).map_err(|e| e.to_string())?;
        value.to_json(&mut context).map(|out| out.unwrap_or(Json::Null)).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatches_a_registered_hook() {
        let host = JsPluginHost::new();
        host.load(
            "demo",
            "opencode.hook('echo', function (x) { return { value: x.value * 2 }; });",
        )
        .unwrap();
        let out = host.dispatch("echo", &serde_json::json!({ "value": 21 })).unwrap();
        assert_eq!(out["value"], 42);
    }

    #[test]
    fn registrations_capture_commands_tools_events_and_domain_hooks() {
        let host = JsPluginHost::new();
        host.load(
            "demo",
            r#"
            opencode.command.add({ name: 'hw.hello', description: 'say hi' });
            opencode.tool.register({ id: 'hw.tool', description: 'a tool' });
            opencode.tool.execute.before('bash', function (i) { return i; });
            opencode.event.subscribe({ type: 'session.created' });
            opencode.hook('chat.message', function (i) { return i; });
            "#,
        )
        .unwrap();
        let out = host.registrations().unwrap();
        assert_eq!(out["commands"][0]["name"], "hw.hello");
        assert_eq!(out["tools"][0]["id"], "hw.tool");
        assert_eq!(out["events"][0]["type"], "session.created");
        assert!(out["hooks"].as_array().unwrap().iter().any(|h| h == "tool.execute.before:bash"));
        assert!(out["hooks"].as_array().unwrap().iter().any(|h| h == "chat.message"));
    }
}

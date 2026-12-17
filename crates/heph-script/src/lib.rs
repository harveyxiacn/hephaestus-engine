#![forbid(unsafe_code)]
//! Synchronous behaviour modules for heph-verify. Construct with
//! [BehaviourScriptHost::new] and pass to heph_verify::run_spec. Check
//! [BehaviourScriptHost::error] afterwards: ScriptHost has no error channel.
//! Entity writes are local to the host, not mutations of the read-only World.
//! Boa limits loops and recursion but is not a process or memory isolation boundary.

mod typescript;

use boa_engine::{
    Context, JsObject, JsString, JsValue, Source, module::IdleModuleLoader,
    object::builtins::JsArray,
};
use heph_schema::SceneDoc;
use heph_verify::{HostTick, LoadedProject, NamedEvent, ScriptHost, Val};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    rc::Rc,
};

type Events = Vec<(String, Value)>;

#[derive(Default, Deserialize)]
struct Output {
    watches: BTreeMap<String, Value>,
    provides: BTreeSet<String>,
    events: Events,
}

/// JSON state, including watch values, local entity changes and queued events.
/// Restore against the same bindings. Only ctx.state is persistent script data,
/// so register listeners in setup and keep mutable gameplay data in ctx.state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Snapshot(Value);

struct Runtime {
    context: Context,
    dispatch: JsObject,
}

impl Runtime {
    fn new() -> Result<Self, String> {
        let mut context = Context::builder()
            .module_loader(Rc::new(IdleModuleLoader))
            .build()
            .map_err(|e| e.to_string())?;
        context
            .runtime_limits_mut()
            .set_loop_iteration_limit(100_000);
        context.runtime_limits_mut().set_recursion_limit(64);
        let dispatch = context
            .eval(Source::from_bytes(include_str!("runtime.js")))
            .map_err(|e| e.to_string())?
            .as_callable()
            .ok_or("invalid runtime")?;
        Ok(Self { context, dispatch })
    }

    fn call<T: DeserializeOwned>(
        &mut self,
        op: &str,
        data: Value,
        definitions: JsValue,
    ) -> Result<T, String> {
        let args = [
            JsString::from(op).into(),
            JsString::from(data.to_string()).into(),
            definitions,
        ];
        let output = self
            .dispatch
            .call(&JsValue::undefined(), &args, &mut self.context)
            .map_err(|e| format!("{op}: {e}"))?;
        let text = output
            .as_string()
            .ok_or("missing runtime output")?
            .to_std_string()
            .map_err(|e| e.to_string())?;
        serde_json::from_str(&text).map_err(|e| e.to_string())
    }
}

pub struct BehaviourScriptHost {
    sources: BTreeMap<String, Vec<u8>>,
    hz: u32,
    runtime: Option<Runtime>,
    output: Output,
    error: Option<String>,
    shared: BTreeSet<String>,
}

impl BehaviourScriptHost {
    pub fn load(dir: impl AsRef<Path>) -> Result<Self, String> {
        Ok(Self::new(
            &LoadedProject::load(dir).map_err(|e| e.to_string())?,
        ))
    }

    pub fn new(project: &LoadedProject) -> Self {
        Self {
            sources: project
                .files
                .iter()
                .filter(|(path, _)| path.starts_with("behaviours/") && path.ends_with(".ts"))
                .map(|(path, bytes)| (path.clone(), bytes.clone()))
                .collect(),
            hz: project.manifest.sim.fixed_hz,
            runtime: None,
            output: Output::default(),
            error: None,
            // The example's two gates implement a single stopwatch. All other
            // behaviours (including individual coins and cubes) own their state.
            shared: BTreeSet::from(["behaviour/course_timer".into()]),
        }
    }

    /// Replace the set of script IDs sharing one state per script across entities.
    pub fn set_shared_scripts(&mut self, scripts: impl IntoIterator<Item = String>) {
        self.shared = scripts.into_iter().collect();
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn try_setup(&mut self, scene: &SceneDoc) -> Result<(), String> {
        self.runtime = None;
        self.output = Output::default();
        self.error = None;
        let result = self.initialize(scene);
        if let Err(err) = &result {
            self.error = Some(err.clone());
        }
        result
    }

    fn initialize(&mut self, scene: &SceneDoc) -> Result<(), String> {
        let mut runtime = Runtime::new()?;
        let mut entities = vec![];
        let mut bindings = vec![];
        let mut definitions = vec![];
        let mut modules = BTreeMap::new();
        for e in &scene.entities {
            entities.push(json!({"id":e.uid,"name":e.name,"tags":e.tags.as_deref().unwrap_or_default(),"pos":e.transform.pos}));
            let Some(binding) = &e.components.behaviour else {
                continue;
            };
            let Some(script) = &binding.script else {
                continue;
            };
            let name = script
                .strip_prefix("behaviour/")
                .or_else(|| script.strip_prefix("behaviours/"))
                .unwrap_or(script)
                .trim_end_matches(".ts");
            let path = format!("behaviours/{name}.ts");
            if !modules.contains_key(&path) {
                let bytes = self
                    .sources
                    .get(&path)
                    .ok_or_else(|| format!("{}: missing {path}", e.uid))?;
                let source = std::str::from_utf8(bytes).map_err(|e| format!("{path}: {e}"))?;
                modules.insert(
                    path.clone(),
                    typescript::compile(source).map_err(|e| format!("{path}: {e}"))?,
                );
            }
            let definition = runtime
                .context
                .eval(Source::from_bytes(&modules[&path]))
                .map_err(|e| format!("{path}: {e}"))?;
            definitions.push(definition);
            let scope = if self.shared.contains(&format!("behaviour/{name}")) {
                &path
            } else {
                &e.uid
            };
            bindings.push(
                json!({"id":e.uid,"params":binding.params,"state":binding.state,"scope":scope}),
            );
        }
        let definitions = JsArray::from_iter(definitions, &mut runtime.context);
        self.output = runtime.call(
            "setup",
            json!({"entities":entities,"bindings":bindings,"hz":self.hz}),
            definitions.into(),
        )?;
        self.runtime = Some(runtime);
        Ok(())
    }

    fn runtime(&mut self) -> Result<&mut Runtime, String> {
        self.runtime.as_mut().ok_or_else(|| {
            self.error
                .clone()
                .unwrap_or_else(|| "host has not been initialized".into())
        })
    }

    pub fn snapshot(&mut self) -> Result<Snapshot, String> {
        self.runtime()?
            .call("snapshot", Value::Null, JsValue::undefined())
    }

    pub fn restore(&mut self, snapshot: &Snapshot) -> Result<(), String> {
        self.output = self
            .runtime()?
            .call("restore", snapshot.0.clone(), JsValue::undefined())?;
        Ok(())
    }

    fn observe(&mut self, op: &str, data: Value) -> Events {
        let Some(runtime) = &mut self.runtime else {
            return vec![];
        };
        match runtime.call(op, data, JsValue::undefined()) {
            Ok(output) => {
                self.output = output;
                std::mem::take(&mut self.output.events)
            }
            Err(err) => {
                self.error = Some(err);
                self.runtime = None;
                self.output = Output::default();
                vec![]
            }
        }
    }
}

impl ScriptHost for BehaviourScriptHost {
    fn setup(&mut self, scene: &SceneDoc) {
        let _ = self.try_setup(scene);
    }

    fn after_tick(&mut self, ctx: &HostTick<'_>) -> Events {
        let positions: Vec<_> = ctx
            .scene
            .entities
            .iter()
            .filter_map(|e| Some((&e.uid, ctx.world.body(&e.uid)?.pose.position.to_array())))
            .collect();
        self.observe(
            "tick",
            json!({"tick":ctx.tick,"hz":ctx.fixed_hz,"positions":positions,"events":ctx.events}),
        )
    }

    fn watch(&self, name: &str) -> Option<Val> {
        self.output.watches.get(name).map(Val::from_json)
    }

    fn provides_event(&self, name: &str) -> bool {
        self.output.provides.contains(name)
    }

    fn on_emit(&mut self, event: &NamedEvent) {
        self.observe("emit", json!(event));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocks_clock_and_randomness() {
        let mut vm = Runtime::new().unwrap();
        for js in [
            "Math.random()",
            "Date.now()",
            "new Date()",
            "globalThis['Date'].now()",
        ] {
            assert!(vm.context.eval(Source::from_bytes(js)).is_err(), "{js}");
        }
    }
}

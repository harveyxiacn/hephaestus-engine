(() => {
    "use strict";
    const blocked = () => { throw new Error("non-deterministic API disabled"); };
    Object.defineProperty(Math, "random", { value: blocked, configurable: false, writable: false });
    for (const key of ["Date", "Temporal", "performance", "Atomics", "SharedArrayBuffer",
                       "WeakRef", "FinalizationRegistry"]) {
        Object.defineProperty(globalThis, key, { get: blocked, configurable: false });
    }

    const entities = new Map(), instances = new Map(), states = new Map();
    const listeners = new Map(), provides = new Set();
    const watches = Object.create(null);
    const time = { tick: 0, elapsed: 0, dt: 0 };
    const clone = value => JSON.parse(JSON.stringify(value));
    const world = {
        findByName(name) {
            for (const e of entities.values()) if (e.name === name && !e.dead) return e;
        }
    };
    let pending = [];
    function emit(name, payload = null) {
        if (pending.length >= 1024) throw new Error("event budget exceeded");
        provides.add(name);
        pending.push([name, clone(payload)]);
    }
    function notify(name, payload) {
        for (const [entity, callback] of (listeners.get(name) || []).slice()) {
            if (!entity.dead) callback(clone(payload));
        }
    }
    function bind(data, definitions) {
        time.dt = 1 / data.hz;
        for (const e of data.entities) {
            e.dead = false;
            e.components = Object.create(null);
            e.set = (key, value) => { e.components[key] = clone(value); };
            e.despawn = () => { e.dead = true; };
            entities.set(e.id, e);
        }
        for (const [index, binding] of data.bindings.entries()) {
            const def = definitions[index], entity = entities.get(binding.id);
            if (!def || typeof def.name !== "string") throw new Error("invalid behaviour");
            for (const name of def.events || []) provides.add(name);
            const params = Object.create(null);
            for (const [key, spec] of Object.entries(def.params || {})) params[key] = spec.default;
            Object.assign(params, binding.params);
            if (!states.has(binding.scope)) states.set(binding.scope, clone(def.state || {}));
            const state = states.get(binding.scope);
            Object.assign(state, binding.state);
            const ctx = {
                entity, params, state, time, world,
                debug: { watch(key, value) { watches[key] = clone(value); } },
                events: {
                    emit,
                    on(name, callback) {
                        if (!listeners.has(name)) listeners.set(name, []);
                        listeners.get(name).push([entity, callback]);
                    }
                }
            };
            instances.set(entity.id, {def, ctx});
        }
        for (const {def, ctx} of instances.values()) def.setup?.(ctx);
    }
    function handle(id, method, payload) {
        const instance = instances.get(id);
        if (instance && !instance.ctx.entity.dead) {
            instance.def.handlers?.[method]?.(instance.ctx, payload);
        }
    }
    function dispatch({name, payload}) {
        if (name === "trigger.enter" || name === "trigger.exit") {
            const method = name === "trigger.enter" ? "trigger" : "triggerExit";
            const {a, b} = payload;
            handle(a, method, {...payload, other: entities.get(b)});
            handle(b, method, {...payload, other: entities.get(a)});
        } else if (name === "xr.grab.start" || name === "xr.grab.end" || name === "xr.select") {
            const method = name === "xr.select" ? "select" :
                name === "xr.grab.start" ? "grabStart" : "grabEnd";
            handle(payload.uid, method, payload);
        }
        notify(name, payload);
    }
    function advance(data) {
        Object.assign(time, {tick: data.tick, dt: 1 / data.hz, elapsed: data.tick / data.hz});
        for (const [id, pos] of data.positions) entities.get(id).pos = pos;
        for (const event of data.events) dispatch(event);
        // Drain breadth-first, including nested emissions, without re-routing
        // script echoes of kernel XR events back to grab handlers.
        let cursor = 0;
        while (cursor < pending.length) notify(...pending[cursor++]);
        for (const {def, ctx} of instances.values()) {
            if (!ctx.entity.dead) {
                def.tick?.(ctx);
                def.handlers?.onTick?.(ctx);
            }
        }
        while (cursor < pending.length) notify(...pending[cursor++]);
        const result = pending;
        pending = [];
        return result;
    }
    function snapshot() {
        return {
            states: [...states], watches, time, pending, provides: [...provides],
            entities: [...entities.values()].map(e => [e.id, e.dead, e.components, e.pos])
        };
    }
    function replace(target, source) {
        for (const key of Object.keys(target)) delete target[key];
        Object.assign(target, source);
    }
    function restore(data) {
        if (JSON.stringify(data.states.map(s => s[0])) !== JSON.stringify([...states.keys()]) ||
            JSON.stringify(data.entities.map(e => e[0])) !== JSON.stringify([...entities.keys()])) {
            throw new Error("snapshot belongs to a different scene");
        }
        for (const [key, state] of data.states) replace(states.get(key), state);
        for (const [id, dead, components, pos] of data.entities) {
            Object.assign(entities.get(id), {dead, components, pos});
        }
        replace(watches, data.watches);
        replace(time, data.time);
        pending = data.pending;
        provides.clear();
        for (const name of data.provides) provides.add(name);
    }
    return (operation, input, definitions) => {
        const data = JSON.parse(input);
        let events = [];
        switch (operation) {
            case "setup": bind(data, definitions); break;
            case "tick": events = advance(data); break;
            case "emit": notify(data.name, data.payload); break;
            case "snapshot": return JSON.stringify(snapshot());
            case "restore": restore(data); break;
        }
        return JSON.stringify({watches, provides: [...provides], events});
    };
})()

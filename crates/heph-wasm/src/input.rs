//! Parsing of the JSON input payload accepted by [`crate::WasmWorld::step_json`].
//!
//! The facade stays language-neutral: the browser / bridge passes JSON, the
//! same way the Query API does. Supported shapes:
//!
//! ```json
//! {
//!   "tick": "12",
//!   "actions": ["jump"],
//!   "axes": [1.0, 0.0, 0.0],
//!   "xr": { "...": "XRInputFrame (heph-schema JSON)" }
//! }
//! ```
//!
//! * `tick` is optional; when present it must equal the world tick the frame is
//!   applied to (number or decimal string, matching the bridge's `Frame.tick`).
//! * `actions` is a raw `u64` bitmask, an array of action names, or an object
//!   `{ "jump": true }`.
//! * `axes` is an array (at most 8 values) or an object keyed by axis name.
//!   Values in the normalized range are game-space floats in `[-1, 1]` (stored
//!   as Q32.32 `Fix32`); integer values with `|v| > 1024` are treated as raw
//!   Q32.32 values so that a serialized `InputFrame` round-trips unchanged.
//! * `xr` is an `XRInputFrame` object (or a JSON string holding one).
//! * Shorthand: top-level keys and keys inside `"hold"` may name actions/axes
//!   directly, e.g. `{ "hold": { "accelerate": 1.0, "drift": false } }` as used
//!   by the example `*.inputs.json` files.

use heph_core::InputFrame;
use heph_math::Fix32;
use heph_schema::XRInputFrame;
use serde::Deserialize;
use serde_json::Value;

pub(crate) const AXIS_COUNT: usize = 8;

/// Named aliases for the eight kernel axes (documented in the crate README).
fn axis_index(name: &str) -> Option<usize> {
    Some(match name {
        "axis0" | "throttle" | "accelerate" | "move_x" => 0,
        "axis1" | "brake" | "move_y" => 1,
        "axis2" | "steer" | "turn" => 2,
        "axis3" | "drift" | "jump" => 3,
        "axis4" | "reset" | "interact" => 4,
        "axis5" | "pause" => 5,
        "axis6" | "select" => 6,
        "axis7" | "squeeze" => 7,
        _ => return None,
    })
}

/// Maps an action name to a bit in `InputFrame.actions`.
///
/// The well-known project actions have fixed bits; unknown names fall back to
/// a deterministic Blake3-derived bit in `32..64` so custom actions stay stable
/// across runs and platforms.
pub(crate) fn action_bit(name: &str) -> u64 {
    match name {
        "accelerate" => 1 << 0,
        "brake" => 1 << 1,
        "steer" => 1 << 2,
        "drift" => 1 << 3,
        "reset" => 1 << 4,
        "pause" => 1 << 5,
        "move_x" => 1 << 6,
        "move_y" => 1 << 7,
        "jump" => 1 << 8,
        "interact" => 1 << 9,
        "select" => 1 << 10,
        "squeeze" => 1 << 11,
        "teleport" => 1 << 12,
        "turn" => 1 << 13,
        "menu" => 1 << 14,
        _ => {
            let hash = blake3::hash(name.as_bytes());
            1u64 << (32 + (hash.as_bytes()[0] & 31))
        }
    }
}

/// Parsed, tick-less input template. `step_n` reuses one template across ticks.
#[derive(Clone, Debug, Default)]
pub(crate) struct InputTemplate {
    pub tick: Option<u64>,
    pub actions: u64,
    pub axes: [Fix32; AXIS_COUNT],
    pub xr: Option<XRInputFrame>,
}

impl InputTemplate {
    pub fn parse(json: &str) -> Result<Self, String> {
        let text = json.trim();
        if text.is_empty() || text == "null" {
            return Ok(Self::default());
        }
        let value: Value =
            serde_json::from_str(text).map_err(|e| format!("invalid input JSON: {e}"))?;
        if value.is_null() {
            return Ok(Self::default());
        }
        let object = value
            .as_object()
            .ok_or_else(|| "input JSON must be an object".to_string())?;
        let mut template = Self::default();
        for (key, value) in object {
            match key.as_str() {
                "tick" => template.tick = Some(parse_tick(value)?),
                "actions" => template.apply_actions(value)?,
                "axes" => template.apply_axes(value)?,
                "xr" => template.xr = parse_xr(value)?,
                "hold" => {
                    let hold = value
                        .as_object()
                        .ok_or_else(|| "`hold` must be an object".to_string())?;
                    for (name, item) in hold {
                        template.apply_named(name, item)?;
                    }
                }
                other => template.apply_named(other, value)?,
            }
        }
        Ok(template)
    }

    /// Builds the concrete [`InputFrame`] for the world tick `current`.
    ///
    /// `index` is the 0-based step offset inside `step_n`; an explicit
    /// template tick must equal `current` at offset 0 and increment from
    /// there, mirroring the kernel's strict tick check.
    pub fn frame_at(&self, current: u64, index: u64) -> Result<InputFrame, String> {
        if let Some(first) = self.tick {
            let expected = first
                .checked_add(index)
                .ok_or_else(|| "input tick overflow".to_string())?;
            if expected != current {
                return Err(format!(
                    "input tick mismatch: expected {current}, received {expected}"
                ));
            }
        }
        Ok(InputFrame {
            tick: current,
            actions: self.actions,
            axes: self.axes,
            xr: self.xr.clone(),
        })
    }

    fn apply_named(&mut self, name: &str, value: &Value) -> Result<(), String> {
        if let Some(axis) = axis_index(name)
            && let Some(number) = value.as_f64()
        {
            return self.set_axis(axis, number);
        }
        match value {
            Value::Bool(enabled) => {
                if *enabled {
                    self.actions |= action_bit(name);
                }
                Ok(())
            }
            Value::Number(number) => {
                let v = number
                    .as_f64()
                    .ok_or_else(|| format!("input field `{name}` is not a supported number"))?;
                if v != 0.0 {
                    self.actions |= action_bit(name);
                }
                Ok(())
            }
            Value::Null => Ok(()),
            _ => Err(format!("input field `{name}` must be a number or boolean")),
        }
    }

    fn apply_actions(&mut self, value: &Value) -> Result<(), String> {
        match value {
            Value::Null => Ok(()),
            Value::Number(number) => {
                let raw = number.as_u64().ok_or_else(|| {
                    "`actions` number must be a non-negative integer bitmask".to_string()
                })?;
                self.actions |= raw;
                Ok(())
            }
            Value::Array(items) => {
                for item in items {
                    let name = item
                        .as_str()
                        .ok_or_else(|| "`actions` array entries must be strings".to_string())?;
                    self.actions |= action_bit(name);
                }
                Ok(())
            }
            Value::Object(map) => {
                for (name, item) in map {
                    let enabled = match item {
                        Value::Bool(b) => *b,
                        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
                        Value::Null => false,
                        _ => {
                            return Err(format!("`actions.{name}` must be a boolean or number"));
                        }
                    };
                    if enabled {
                        self.actions |= action_bit(name);
                    }
                }
                Ok(())
            }
            _ => Err(
                "`actions` must be a bitmask number, an array of names, or an object".to_string(),
            ),
        }
    }

    fn apply_axes(&mut self, value: &Value) -> Result<(), String> {
        match value {
            Value::Null => Ok(()),
            Value::Array(items) => {
                if items.len() > AXIS_COUNT {
                    return Err(format!("`axes` accepts at most {AXIS_COUNT} values"));
                }
                for (index, item) in items.iter().enumerate() {
                    let v = item
                        .as_f64()
                        .ok_or_else(|| format!("`axes[{index}]` must be a finite number"))?;
                    self.set_axis(index, v)?;
                }
                Ok(())
            }
            Value::Object(map) => {
                for (name, item) in map {
                    let axis =
                        axis_index(name).ok_or_else(|| format!("unknown axis name `{name}`"))?;
                    let v = item
                        .as_f64()
                        .ok_or_else(|| format!("axis `{name}` must be a finite number"))?;
                    self.set_axis(axis, v)?;
                }
                Ok(())
            }
            _ => Err("`axes` must be an array or object of numbers".to_string()),
        }
    }

    fn set_axis(&mut self, index: usize, value: f64) -> Result<(), String> {
        if !value.is_finite() {
            return Err(format!("axis {index} is not finite"));
        }
        // Raw Q32.32 values (e.g. a serialized InputFrame) are integers far
        // outside the normalized game-space range.
        if value.abs() > 1024.0 {
            if value.abs() > 9_007_199_254_740_992.0 || value.fract() != 0.0 {
                return Err(format!("axis {index} is outside the supported range"));
            }
            self.axes[index] = Fix32(value as i64);
        } else {
            let scaled = (value * 65536.0).round();
            self.axes[index] = Fix32::from_ratio(scaled as i32, 65536);
        }
        Ok(())
    }
}

fn parse_tick(value: &Value) -> Result<u64, String> {
    match value {
        Value::String(text) => text
            .parse::<u64>()
            .map_err(|_| "`tick` must be a non-negative decimal integer string".to_string()),
        Value::Number(number) => number
            .as_u64()
            .ok_or_else(|| "`tick` must be a non-negative integer".to_string()),
        _ => Err("`tick` must be a number or decimal string".to_string()),
    }
}

fn parse_xr(value: &Value) -> Result<Option<XRInputFrame>, String> {
    match value {
        Value::Null => Ok(None),
        Value::String(text) => {
            let parsed: Value =
                serde_json::from_str(text).map_err(|e| format!("invalid `xr` JSON: {e}"))?;
            if parsed.is_null() {
                Ok(None)
            } else {
                XRInputFrame::deserialize(&parsed)
                    .map(Some)
                    .map_err(|e| format!("invalid `xr` frame: {e}"))
            }
        }
        _ => XRInputFrame::deserialize(value)
            .map(Some)
            .map_err(|e| format!("invalid `xr` frame: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_null_inputs_are_default() {
        for text in ["", "  ", "null", "{}"] {
            let template = InputTemplate::parse(text).unwrap();
            let frame = template.frame_at(7, 0).unwrap();
            assert_eq!(frame.tick, 7);
            assert_eq!(frame.actions, 0);
            assert_eq!(frame.axes, [Fix32::ZERO; AXIS_COUNT]);
            assert!(frame.xr.is_none());
        }
    }

    #[test]
    fn named_axes_and_actions_parse() {
        let template = InputTemplate::parse(
            r#"{"accelerate": 1.0, "brake": 0.5, "drift": true, "custom": true}"#,
        )
        .unwrap();
        let frame = template.frame_at(0, 0).unwrap();
        assert_eq!(frame.axes[0], Fix32::ONE);
        assert_eq!(frame.axes[1], Fix32::from_ratio(1, 2));
        assert_eq!(frame.axes[2], Fix32::ZERO);
        assert_eq!(frame.actions, action_bit("drift") | action_bit("custom"));
        assert_ne!(action_bit("custom"), action_bit("other"));
        assert_eq!(action_bit("custom"), action_bit("custom"));
        assert!(action_bit("custom") >= 1 << 32);
    }

    #[test]
    fn array_and_hold_forms_match() {
        let a = InputTemplate::parse(r#"{"axes": [1.0, 0.0, -0.25]}"#).unwrap();
        let b = InputTemplate::parse(r#"{"hold": {"accelerate": 1.0, "steer": -0.25}}"#).unwrap();
        assert_eq!(a.axes, b.axes);
        assert_eq!(a.actions, b.actions);
        let c = InputTemplate::parse(r#"{"actions": ["jump", "interact"]}"#).unwrap();
        assert_eq!(c.actions, action_bit("jump") | action_bit("interact"));
        let d = InputTemplate::parse(r#"{"actions": {"jump": true, "select": 0}}"#).unwrap();
        assert_eq!(d.actions, action_bit("jump"));
        let e = InputTemplate::parse(r#"{"actions": 5}"#).unwrap();
        assert_eq!(e.actions, 5);
    }

    #[test]
    fn raw_fix32_axes_round_trip() {
        let template = InputTemplate::parse(r#"{"axes": [4294967296, -2147483648, 0]}"#).unwrap();
        assert_eq!(template.axes[0], Fix32::ONE);
        assert_eq!(template.axes[1], Fix32::from_ratio(-1, 2));
        assert_eq!(template.axes[2], Fix32::ZERO);
    }

    #[test]
    fn tick_must_match_and_increments() {
        let template = InputTemplate::parse(r#"{"tick": "10", "axes": [0]}"#).unwrap();
        assert!(template.frame_at(10, 0).is_ok());
        assert!(template.frame_at(11, 1).is_ok());
        assert!(template.frame_at(10, 1).is_err());
        assert!(template.frame_at(9, 0).is_err());
    }

    #[test]
    fn malformed_inputs_are_rejected() {
        assert!(InputTemplate::parse("[1,2,3]").is_err());
        assert!(InputTemplate::parse("{").is_err());
        assert!(InputTemplate::parse(r#"{"tick": -1}"#).is_err());
        assert!(InputTemplate::parse(r#"{"axes": [1,2,3,4,5,6,7,8,9]}"#).is_err());
        assert!(InputTemplate::parse(r#"{"axes": {"nope": 1}}"#).is_err());
        assert!(InputTemplate::parse(r#"{"axes": "fast"}"#).is_err());
        assert!(InputTemplate::parse(r#"{"unknown_field": "x"}"#).is_err());
        assert!(InputTemplate::parse(r#"{"xr": {"seq": 0}}"#).is_err());
    }
}

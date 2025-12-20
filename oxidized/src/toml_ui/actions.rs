//! Action Registry - Maps TOML action types to component spawners

use std::collections::HashMap;
use bevy::prelude::*;

use crate::action_handlers::Action;
use super::schema::TomlAction;

#[derive(Resource, Default)]
pub struct ActionRegistry {
    spawners: HashMap<String, ActionSpawner>,
}

type ActionSpawner = Box<dyn Fn(&mut Commands, Entity, &TomlAction) + Send + Sync>;

impl ActionRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<A: Clone + Send + Sync + 'static>(
        &mut self,
        type_name: &str,
        from_toml: fn(&TomlAction) -> Option<A>,
    ) {
        self.spawners.insert(
            type_name.to_string(),
            Box::new(move |commands, entity, toml_action| {
                if let Some(action) = from_toml(toml_action) {
                    commands.entity(entity).insert(Action(action));
                }
            }),
        );
    }

    pub fn spawn_action(&self, commands: &mut Commands, entity: Entity, action: &TomlAction) {
        if let Some(spawner) = self.spawners.get(&action.action_type) {
            spawner(commands, entity, action);
        } else {
            warn!("Unknown action type: {}", action.action_type);
        }
    }
}

fn toml_to_f64(value: &Option<toml::Value>) -> Option<f64> {
    value.as_ref().and_then(|v| match v {
        toml::Value::Float(f) => Some(*f),
        toml::Value::Integer(i) => Some(*i as f64),
        _ => None,
    })
}

fn toml_to_f32(value: &Option<toml::Value>) -> Option<f32> {
    toml_to_f64(value).map(|v| v as f32)
}

pub fn register_builtin_actions(registry: &mut ActionRegistry) {
    use oxidized_core::*;

    // Size actions
    registry.register("SetSize", |a| toml_to_f32(&a.value).map(SetSize));
    registry.register("ScaleBy", |a| toml_to_f32(&a.value).map(ScaleBy));
    registry.register("SetDimensions", |a| {
        let width = a.fields.get("width").and_then(|v| v.as_float()).map(|f| f as f32)?;
        let height = a.fields.get("height").and_then(|v| v.as_float()).map(|f| f as f32)?;
        Some(SetDimensions { width, height })
    });

    // Opacity actions
    registry.register("SetOpacity", |a| toml_to_f64(&a.value).map(SetOpacity));
    registry.register("AdjustOpacity", |a| toml_to_f64(&a.value).map(AdjustOpacity));
    registry.register("FadeBy", |a| toml_to_f64(&a.value).map(FadeBy));

    // Hardness actions
    registry.register("SetHardness", |a| toml_to_f64(&a.value).map(SetHardness));
    registry.register("AdjustHardness", |a| toml_to_f64(&a.value).map(AdjustHardness));

    // Rotation actions
    registry.register("RotateBy", |a| toml_to_f64(&a.value).map(RotateBy));
    registry.register("SetRotation", |a| toml_to_f64(&a.value).map(SetRotation));
    registry.register("ResetRotation", |_| Some(ResetRotation));
    registry.register("Flip180", |_| Some(Flip180));

    // Offset actions
    registry.register("TranslateBy", |a| {
        let dx = a.fields.get("dx").and_then(|v| v.as_float())?;
        let dy = a.fields.get("dy").and_then(|v| v.as_float())?;
        Some(TranslateBy { dx, dy })
    });
    registry.register("SetOffset", |a| {
        let x = a.fields.get("x").and_then(|v| v.as_float())?;
        let y = a.fields.get("y").and_then(|v| v.as_float())?;
        Some(SetOffset { x, y })
    });
    registry.register("ResetOffset", |_| Some(ResetOffset));

    // Color actions
    registry.register("SetColorRGBA", |a| {
        let r = a.fields.get("r").and_then(|v| v.as_integer()).map(|i| i as u8)?;
        let g = a.fields.get("g").and_then(|v| v.as_integer()).map(|i| i as u8)?;
        let b = a.fields.get("b").and_then(|v| v.as_integer()).map(|i| i as u8)?;
        let a_val = a.fields.get("a").and_then(|v| v.as_integer()).map(|i| i as u8).unwrap_or(255);
        Some(SetColorRGBA { r, g, b, a: a_val })
    });

    // Shape actions
    registry.register("CycleShape", |_| Some(CycleShape));

    // Cycle actions
    registry.register("CycleSize", |_| Some(CycleSize::default()));
    registry.register("CycleOpacity", |_| Some(CycleOpacity::default()));
    registry.register("CycleHardness", |_| Some(CycleHardness::default()));

    // Visibility actions
    registry.register("ToggleVisibility", |_| Some(ToggleVisibility));
    registry.register("Show", |_| Some(Show));
    registry.register("Hide", |_| Some(Hide));

    // Locked actions
    registry.register("ToggleLocked", |_| Some(ToggleLocked));
    registry.register("Lock", |_| Some(Lock));
    registry.register("Unlock", |_| Some(Unlock));
}

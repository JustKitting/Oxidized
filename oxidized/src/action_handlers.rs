//! Meta Action Handlers - Generic systems for declarative UI wiring
//!
//! Enables declarative wiring: `app.register_action::<ScaleBy, CanvasLens>()`

use bevy::prelude::*;
use bevy::ecs::query::QueryData;
use oxidized_core::{UIAction, InteractionState};
use crate::toml_ui::UiInteractionState;

/// Wrapper to make any UIAction a Bevy Component
#[derive(Component, Clone, Debug)]
pub struct Action<A: Clone + Send + Sync + 'static>(pub A);

impl<A: Clone + Send + Sync + 'static> std::ops::Deref for Action<A> {
    type Target = A;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Generic action handler that applies actions to matching lenses.
pub fn action_handler<A, L>(
    action_query: Query<(&UiInteractionState, &Action<A>), Changed<UiInteractionState>>,
    mut target_query: Query<L>,
)
where
    A: for<'w, 's> UIAction<L::Item<'w, 's>> + Clone + Send + Sync + 'static,
    L: QueryData + 'static,
{
    for (state, action) in action_query.iter() {
        if state.0 == InteractionState::Pressed {
            for mut lens_item in target_query.iter_mut() {
                action.0.apply(&mut lens_item);
            }
        }
    }
}

/// Extension trait for declarative action-to-lens registration.
pub trait ActionAppExt {
    fn register_action<A, L>(&mut self) -> &mut Self
    where
        A: for<'w, 's> UIAction<L::Item<'w, 's>> + Clone + Send + Sync + 'static,
        L: QueryData + 'static;
}

impl ActionAppExt for App {
    fn register_action<A, L>(&mut self) -> &mut Self
    where
        A: for<'w, 's> UIAction<L::Item<'w, 's>> + Clone + Send + Sync + 'static,
        L: QueryData + 'static,
    {
        self.add_systems(Update, action_handler::<A, L>)
    }
}

//! Toast notification systems for Oxidized
//! Handles spawning, updating, and despawning toast notifications

use bevy::prelude::*;
use bevy::ecs::message::MessageReader;
use crate::components::{ToastContainer, ToastUI};
use crate::ui_components::{ToastQueue, ToastEvent, Toast};

/// System to spawn the toast container on startup
pub fn spawn_toast_container(mut commands: Commands) {
    commands.spawn((
        ToastContainer,
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(20.0),
            bottom: Val::Px(20.0),
            flex_direction: FlexDirection::ColumnReverse, // Stack upward from bottom
            align_items: AlignItems::FlexEnd,
            row_gap: Val::Px(8.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
        Visibility::Inherited,
        ZIndex(500), // High z-index to appear above most UI
    ));
}

/// System to receive toast events and add them to the queue
pub fn receive_toast_events(
    mut events: MessageReader<ToastEvent>,
    mut toast_queue: ResMut<ToastQueue>,
    time: Res<Time>,
) {
    for event in events.read() {
        let mut toast = Toast::new(event.message.clone(), event.level);
        if let Some(duration) = event.duration_secs {
            toast = toast.with_duration(duration);
        }
        toast.created_at = time.elapsed_secs();
        toast_queue.push(toast);
    }
}

/// System to spawn toast UI elements from the queue
pub fn spawn_toasts(
    mut commands: Commands,
    mut toast_queue: ResMut<ToastQueue>,
    container_query: Query<Entity, With<ToastContainer>>,
    existing_toasts: Query<&ToastUI>,
    time: Res<Time>,
) {
    let container = match container_query.single() {
        Ok(c) => c,
        Err(_) => {
            // Container not ready yet
            return;
        }
    };

    // Count existing visible toasts
    let visible_count = existing_toasts.iter().count();
    let available_slots = toast_queue.max_visible.saturating_sub(visible_count);

    if available_slots == 0 || toast_queue.pending.is_empty() {
        return;
    }

    // Calculate how many toasts to spawn
    let count_to_spawn = available_slots.min(toast_queue.pending.len());

    // Spawn new toasts up to max_visible
    let toasts_to_spawn: Vec<Toast> = toast_queue
        .pending
        .drain(..count_to_spawn)
        .collect();

    let current_time = time.elapsed_secs();

    for mut toast in toasts_to_spawn {
        // Set created_at if not already set (for toasts added via resource directly)
        if toast.created_at == 0.0 {
            toast.created_at = current_time;
        }
        let bg_color = toast.level.background_color();
        let icon = toast.level.icon();
        let text_color = toast.level.text_color();

        commands.entity(container).with_children(|parent| {
            parent.spawn((
                ToastUI {
                    created_at: current_time,
                    duration_secs: toast.duration_secs,
                },
                Node {
                    min_width: Val::Px(250.0),
                    max_width: Val::Px(400.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(bg_color),
                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.2)),
                BorderRadius::all(Val::Px(6.0)),
            ))
            .with_children(|toast_node| {
                // Icon/Level indicator
                toast_node.spawn((
                    Text::new(icon),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(text_color),
                    Node {
                        min_width: Val::Px(24.0),
                        ..default()
                    },
                ));

                // Message text
                toast_node.spawn((
                    Text::new(&toast.message),
                    TextFont {
                        font_size: 13.0,
                        ..default()
                    },
                    TextColor(text_color),
                ));
            });
        });
    }
}

/// System to update and despawn expired toasts
pub fn update_toasts(
    mut commands: Commands,
    mut toast_query: Query<(Entity, &ToastUI, &mut BackgroundColor)>,
    time: Res<Time>,
) {
    let current_time = time.elapsed_secs();

    for (entity, toast_ui, mut bg_color) in toast_query.iter_mut() {
        let elapsed = current_time - toast_ui.created_at;
        let remaining = toast_ui.duration_secs - elapsed;

        if remaining <= 0.0 {
            // Toast has expired, despawn it and its children
            commands.entity(entity).despawn();
        } else if remaining < 0.5 {
            // Fade out in the last 0.5 seconds
            let alpha = remaining / 0.5;
            let mut color = bg_color.0.to_srgba();
            color.alpha = alpha * 0.95;
            bg_color.0 = color.into();
        }
    }
}

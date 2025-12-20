//! Button and MenuItem rendering test
//! Run with: cargo run --package oxidized --example button_test

use bevy::prelude::*;
use oxidized_core::ui::components::{Button, MenuItem};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Button & MenuItem Test".to_string(),
                resolution: bevy::window::WindowResolution::new(900, 600),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    // Root UI node
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                padding: UiRect::all(Val::Px(40.0)),
                column_gap: Val::Px(60.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
        ))
        .with_children(|parent| {
            // Left column: Buttons
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|col| {
                    col.spawn((
                        Text::new("Buttons (auto-sized)"),
                        TextFont { font_size: 16.0, ..default() },
                        TextColor(Color::WHITE),
                    ));

                    for label in ["OK", "Save", "Cancel", "Apply", "Export Image"] {
                        let btn = Button::new(label);
                        spawn_button(col, &btn);
                    }
                });

            // Right column: Menu Items
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|col| {
                    col.spawn((
                        Text::new("Menu Items (dropdown style)"),
                        TextFont { font_size: 16.0, ..default() },
                        TextColor(Color::WHITE),
                    ));

                    col.spawn(Node { height: Val::Px(10.0), ..default() });

                    // Simulate a dropdown menu
                    col.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.18, 0.18, 0.18)),
                    ))
                    .with_children(|menu| {
                        let items = [
                            ("New Project", Some("Ctrl+N")),
                            ("Open...", Some("Ctrl+O")),
                            ("---", None), // separator
                            ("Save", Some("Ctrl+S")),
                            ("Save As...", Some("Ctrl+Shift+S")),
                            ("---", None),
                            ("Export", Some("Ctrl+E")),
                            ("Export As...", None),
                            ("---", None),
                            ("Quit", Some("Ctrl+Q")),
                        ];

                        for (label, shortcut) in items {
                            if label == "---" {
                                spawn_separator(menu);
                            } else {
                                let item = if let Some(sc) = shortcut {
                                    MenuItem::with_shortcut(label, sc)
                                } else {
                                    MenuItem::new(label)
                                };
                                spawn_menu_item(menu, &item);
                            }
                        }
                    });
                });
        });
}

/// Spawn a button
fn spawn_button(parent: &mut ChildSpawnerCommands, btn: &Button) {
    let width = btn.background.size.width;
    let height = btn.background.size.height;
    let label = &btn.label.content;
    let font_size = btn.label.font_size;

    let bg_color = Color::srgb(
        btn.background.color.r() as f32,
        btn.background.color.g() as f32,
        btn.background.color.b() as f32,
    );

    parent
        .spawn((
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(bg_color),
            BorderColor::all(Color::srgb(0.4, 0.4, 0.4)),
        ))
        .with_children(|btn_parent| {
            btn_parent.spawn((
                Text::new(label.clone()),
                TextFont { font_size, ..default() },
                TextColor(Color::WHITE),
            ));
        });
}

/// Spawn a menu item
fn spawn_menu_item(parent: &mut ChildSpawnerCommands, item: &MenuItem) {
    let width = item.width;
    let height = item.height();
    let label = &item.label.content;

    let bg_color = Color::srgb(
        item.color.r() as f32,
        item.color.g() as f32,
        item.color.b() as f32,
    );

    parent
        .spawn((
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                padding: UiRect::axes(Val::Px(MenuItem::PADDING_H), Val::Px(0.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BackgroundColor(bg_color),
        ))
        .with_children(|item_parent| {
            // Label (left-aligned)
            item_parent.spawn((
                Text::new(label.clone()),
                TextFont { font_size: MenuItem::FONT_SIZE, ..default() },
                TextColor(Color::WHITE),
            ));

            // Shortcut (right-aligned, dimmer)
            if let Some(shortcut) = &item.shortcut {
                item_parent.spawn((
                    Text::new(shortcut.clone()),
                    TextFont { font_size: MenuItem::FONT_SIZE, ..default() },
                    TextColor(Color::srgb(0.5, 0.5, 0.5)),
                ));
            }
        });
}

/// Spawn a menu separator
fn spawn_separator(parent: &mut ChildSpawnerCommands) {
    let sep = MenuItem::separator();

    parent.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(sep.height),
            margin: UiRect::axes(Val::Px(4.0), Val::Px(sep.margin_v)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.35, 0.35, 0.35)),
    ));
}

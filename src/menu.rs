//! Menu bar system for Oxidized
//!
//! Provides a standard menu bar with File, Edit, View, Help menus
//! and dropdown functionality.

use bevy::prelude::*;
use bevy::ecs::message::MessageWriter;
use bevy::ecs::hierarchy::ChildSpawnerCommands;

/// Marker for the main menu bar container
#[derive(Component)]
pub struct MenuBar;

/// A menu item in the menu bar (File, Edit, etc.)
#[derive(Component)]
pub struct MenuItem {
    pub label: String,
    pub is_open: bool,
}

/// A dropdown menu container
#[derive(Component)]
pub struct MenuDropdown {
    pub parent_menu: String,
}

/// An action item within a dropdown
#[derive(Component, Clone)]
pub struct MenuAction {
    pub action: MenuActionType,
    pub label: String,
    pub shortcut: Option<String>,
    pub enabled: bool,
}

/// Types of menu actions
#[derive(Clone, Debug, PartialEq)]
pub enum MenuActionType {
    // File menu
    NewProject,
    OpenProject,
    OpenImage,
    Save,
    SaveAs,
    Export,
    ExportAs,
    Quit,
    // Edit menu
    Undo,
    Redo,
    NewLayerFromSelection,
    ResizeCanvas,
    // View menu
    ZoomIn,
    ZoomOut,
    ZoomFit,
    ZoomActual,
    ToggleGrid,
    ResetView,
    // Help menu
    About,
}

/// Resource to track which menu is currently open
#[derive(Resource, Default)]
pub struct MenuState {
    pub open_menu: Option<String>,
}

/// Plugin for menu system
pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuState>()
            .add_systems(Update, (
                handle_menu_item_click,
                handle_menu_action_click,
                close_menus_on_click_outside,
                update_menu_visuals,
            ));
    }
}

/// Handle clicking on menu items (File, Edit, etc.)
fn handle_menu_item_click(
    mut menu_state: ResMut<MenuState>,
    mut menu_items: Query<(&Interaction, &MenuItem, &mut BackgroundColor), Changed<Interaction>>,
) {
    for (interaction, menu_item, mut bg) in menu_items.iter_mut() {
        match interaction {
            Interaction::Pressed => {
                if menu_state.open_menu.as_ref() == Some(&menu_item.label) {
                    menu_state.open_menu = None;
                } else {
                    menu_state.open_menu = Some(menu_item.label.clone());
                }
            }
            Interaction::Hovered => {
                *bg = BackgroundColor(Color::srgba(0.4, 0.4, 0.4, 1.0));
                // If a menu is already open, hovering opens this one instead
                if menu_state.open_menu.is_some() && menu_state.open_menu.as_ref() != Some(&menu_item.label) {
                    menu_state.open_menu = Some(menu_item.label.clone());
                }
            }
            Interaction::None => {
                *bg = BackgroundColor(Color::srgba(0.25, 0.25, 0.25, 1.0));
            }
        }
    }
}

/// Handle clicking on menu action items
fn handle_menu_action_click(
    mut menu_state: ResMut<MenuState>,
    mut action_query: Query<(&Interaction, &MenuAction, &mut BackgroundColor), Changed<Interaction>>,
    mut action_events: MessageWriter<MenuActionEvent>,
) {
    for (interaction, action, mut bg) in action_query.iter_mut() {
        if !action.enabled {
            *bg = BackgroundColor(Color::srgba(0.2, 0.2, 0.2, 0.5));
            continue;
        }

        match interaction {
            Interaction::Pressed => {
                action_events.write(MenuActionEvent(action.action.clone()));
                menu_state.open_menu = None;
            }
            Interaction::Hovered => {
                *bg = BackgroundColor(Color::srgba(0.3, 0.5, 0.7, 1.0));
            }
            Interaction::None => {
                *bg = BackgroundColor(Color::srgba(0.25, 0.25, 0.25, 1.0));
            }
        }
    }
}

/// Close menus when clicking outside
fn close_menus_on_click_outside(
    mouse: Res<ButtonInput<MouseButton>>,
    menu_state: ResMut<MenuState>,
    menu_items: Query<&Interaction, With<MenuItem>>,
    action_items: Query<&Interaction, With<MenuAction>>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    // Check if any menu-related item is being interacted with
    let any_menu_hovered = menu_items.iter().any(|i| *i != Interaction::None);
    let any_action_hovered = action_items.iter().any(|i| *i != Interaction::None);

    if !any_menu_hovered && !any_action_hovered && menu_state.open_menu.is_some() {
        // Don't close here - let the press handler do it
        // This prevents race conditions
    }
}

/// Update dropdown visibility based on menu state
fn update_menu_visuals(
    menu_state: Res<MenuState>,
    mut dropdowns: Query<(&MenuDropdown, &mut Visibility)>,
) {
    for (dropdown, mut visibility) in dropdowns.iter_mut() {
        if menu_state.open_menu.as_ref() == Some(&dropdown.parent_menu) {
            *visibility = Visibility::Visible;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

/// Event sent when a menu action is triggered
#[derive(Clone, bevy::ecs::message::Message)]
pub struct MenuActionEvent(pub MenuActionType);

/// Spawn the menu bar as a child of an existing UI node
pub fn spawn_menu_bar_ui(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            MenuBar,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(40.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
            ZIndex(100), // High z-index to ensure menu bar receives clicks
            Interaction::default(), // Block painting when hovering menu bar
        ))
        .with_children(|menu_parent| {
            // File menu
            spawn_menu_item(menu_parent, "File", vec![
                ("New Project", MenuActionType::NewProject, Some("Ctrl+N")),
                ("Open Project...", MenuActionType::OpenProject, Some("Ctrl+O")),
                ("Open Image...", MenuActionType::OpenImage, Some("Ctrl+Shift+O")),
                ("---", MenuActionType::Save, None), // Separator
                ("Save", MenuActionType::Save, Some("Ctrl+S")),
                ("Save As...", MenuActionType::SaveAs, Some("Ctrl+Shift+S")),
                ("---", MenuActionType::Export, None),
                ("Export...", MenuActionType::Export, Some("Ctrl+E")),
                ("Export As...", MenuActionType::ExportAs, Some("Ctrl+Shift+E")),
                ("---", MenuActionType::Quit, None),
                ("Quit", MenuActionType::Quit, Some("Ctrl+Q")),
            ]);

            // Edit menu
            spawn_menu_item(menu_parent, "Edit", vec![
                ("Undo", MenuActionType::Undo, Some("Ctrl+Z")),
                ("Redo", MenuActionType::Redo, Some("Ctrl+Shift+Z")),
                ("---", MenuActionType::NewLayerFromSelection, None),
                ("New Layer from Selection", MenuActionType::NewLayerFromSelection, Some("Ctrl+J")),
                ("---", MenuActionType::ResizeCanvas, None),
                ("Resize Canvas...", MenuActionType::ResizeCanvas, None),
            ]);

            // View menu
            spawn_menu_item(menu_parent, "View", vec![
                ("Zoom In", MenuActionType::ZoomIn, Some("Ctrl++")),
                ("Zoom Out", MenuActionType::ZoomOut, Some("Ctrl+-")),
                ("Zoom to Fit", MenuActionType::ZoomFit, Some("Ctrl+0")),
                ("Actual Size", MenuActionType::ZoomActual, Some("Ctrl+1")),
                ("---", MenuActionType::ToggleGrid, None),
                ("Toggle Grid", MenuActionType::ToggleGrid, Some("Ctrl+'")),
                ("Reset View", MenuActionType::ResetView, Some("Home")),
            ]);

            // Help menu
            spawn_menu_item(menu_parent, "Help", vec![
                ("About Oxidized", MenuActionType::About, None),
            ]);

            // Vertical separator
            spawn_vertical_separator(menu_parent);

            // Quick action buttons
            spawn_toolbar_button(menu_parent, "Undo", crate::components::UndoButton);
            spawn_toolbar_button(menu_parent, "Redo", crate::components::RedoButton);
            spawn_toolbar_button(menu_parent, "Save", crate::components::SaveButton);
            spawn_toolbar_button(menu_parent, "Load", crate::components::LoadButton);
            spawn_toolbar_button(menu_parent, "Open", crate::components::OpenImageButton);
            spawn_toolbar_button(menu_parent, "Export", crate::components::ExportButton);
            spawn_toolbar_button(menu_parent, "Grid", crate::components::GridToggleButton);

            // Vertical separator
            spawn_vertical_separator(menu_parent);

            // Reflect buttons with pixel-art icons
            spawn_reflect_horizontal_button(menu_parent);
            spawn_reflect_vertical_button(menu_parent);

            // Vertical separator
            spawn_vertical_separator(menu_parent);

            // Color swatch dropdown
            spawn_color_swatch_dropdown(menu_parent);

            // Vertical separator
            spawn_vertical_separator(menu_parent);

            // Color history label and container
            menu_parent.spawn((
                Text::new("History"),
                TextFont {
                    font_size: 11.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::right(Val::Px(5.0)),
                    align_self: AlignSelf::Center,
                    ..default()
                }
            ));

            // Color history swatches container
            menu_parent.spawn((
                crate::components::ColorHistoryContainer,
                Node {
                    height: Val::Px(21.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ));

            // Spacer to push remaining items to the right
            menu_parent.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
        });
}

/// Spawn the color swatch dropdown with border, chevron, and palette
fn spawn_color_swatch_dropdown(parent: &mut ChildSpawnerCommands) {
    // Standard color palette
    let colors = [
        Color::BLACK,
        Color::WHITE,
        Color::srgb(0.5, 0.5, 0.5),   // Grey
        Color::srgb(1.0, 0.0, 0.0),   // Red
        Color::srgb(1.0, 0.5, 0.0),   // Orange
        Color::srgb(1.0, 1.0, 0.0),   // Yellow
        Color::srgb(0.0, 1.0, 0.0),   // Green
        Color::srgb(0.0, 1.0, 1.0),   // Cyan
        Color::srgb(0.0, 0.0, 1.0),   // Blue
        Color::srgb(0.5, 0.0, 1.0),   // Purple
        Color::srgb(1.0, 0.0, 1.0),   // Magenta
        Color::srgb(1.0, 0.75, 0.8),  // Pink
    ];

    parent.spawn((
        crate::components::ColorSwatchDropdown,
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            margin: UiRect::right(Val::Px(10.0)),
            ..default()
        },
    ))
    .with_children(|dropdown| {
        // Grey border container
        dropdown.spawn((
            Node {
                padding: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.4, 0.4, 0.4)),
        ))
        .with_children(|border| {
            // Current color swatch display
            border.spawn((
                crate::components::ColorSwatchDisplay,
                Node {
                    width: Val::Px(21.0),
                    height: Val::Px(21.0),
                    ..default()
                },
                BackgroundColor(Color::BLACK), // Default black
            ));
        });

        // Chevron button
        dropdown.spawn((
            Button,
            crate::components::ColorSwatchChevron,
            Node {
                width: Val::Px(16.0),
                height: Val::Px(25.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                margin: UiRect::left(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.35, 0.35, 0.35)),
        ))
        .with_children(|chevron_btn| {
            // Down triangle using stacked rectangles
            chevron_btn.spawn(Node {
                width: Val::Px(8.0),
                height: Val::Px(6.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|arrow| {
                arrow.spawn((
                    Node { width: Val::Px(6.0), height: Val::Px(2.0), ..default() },
                    BackgroundColor(Color::WHITE),
                ));
                arrow.spawn((
                    Node { width: Val::Px(4.0), height: Val::Px(2.0), ..default() },
                    BackgroundColor(Color::WHITE),
                ));
                arrow.spawn((
                    Node { width: Val::Px(2.0), height: Val::Px(2.0), ..default() },
                    BackgroundColor(Color::WHITE),
                ));
            });

            // Dropdown palette (positioned absolutely below)
            chevron_btn.spawn((
                crate::components::ColorSwatchPalette,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(25.0),
                    right: Val::Px(0.0),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    width: Val::Px(130.0), // 4 colors per row * 30px + padding
                    padding: UiRect::all(Val::Px(5.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.25, 0.25, 0.25)),
                Visibility::Hidden,
                ZIndex(200),
            ))
            .with_children(|palette| {
                for color in colors {
                    // Grey border for each swatch
                    palette.spawn((
                        Button,
                        crate::components::ColorSwatchOption(color),
                        Node {
                            padding: UiRect::all(Val::Px(2.0)),
                            margin: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.4, 0.4, 0.4)),
                    ))
                    .with_children(|swatch_border| {
                        swatch_border.spawn((
                            Node {
                                width: Val::Px(22.0),
                                height: Val::Px(22.0),
                                ..default()
                            },
                            BackgroundColor(color),
                        ));
                    });
                }
            });
        });
    });
}

/// Spawn a vertical separator line
fn spawn_vertical_separator(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Node {
            width: Val::Px(1.0),
            height: Val::Px(25.0),
            margin: UiRect::horizontal(Val::Px(8.0)),
            align_self: AlignSelf::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.4, 0.4, 0.4)),
    ));
}

/// Spawn a reflect horizontal button with pixel-art icon (dot | dot)
fn spawn_reflect_horizontal_button(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Button,
        crate::components::ReflectHorizontalButton,
        Node {
            width: Val::Px(28.0),
            height: Val::Px(24.0),
            margin: UiRect::right(Val::Px(2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.3, 0.3, 0.3)),
    ))
    .with_children(|btn| {
        // Container for the icon: ● | ●
        btn.spawn(Node {
            width: Val::Px(18.0),
            height: Val::Px(12.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|icon| {
            // Left dot
            icon.spawn((
                Node {
                    width: Val::Px(4.0),
                    height: Val::Px(4.0),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));
            // Vertical line (the mirror axis)
            icon.spawn((
                Node {
                    width: Val::Px(2.0),
                    height: Val::Px(12.0),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));
            // Right dot
            icon.spawn((
                Node {
                    width: Val::Px(4.0),
                    height: Val::Px(4.0),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));
        });
    });
}

/// Spawn a reflect vertical button with pixel-art icon (division symbol style: dot over line over dot)
fn spawn_reflect_vertical_button(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Button,
        crate::components::ReflectVerticalButton,
        Node {
            width: Val::Px(28.0),
            height: Val::Px(24.0),
            margin: UiRect::right(Val::Px(2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.3, 0.3, 0.3)),
    ))
    .with_children(|btn| {
        // Container for the icon: stacked vertically
        btn.spawn(Node {
            width: Val::Px(12.0),
            height: Val::Px(16.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|icon| {
            // Top dot
            icon.spawn((
                Node {
                    width: Val::Px(4.0),
                    height: Val::Px(4.0),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));
            // Horizontal line (the mirror axis)
            icon.spawn((
                Node {
                    width: Val::Px(12.0),
                    height: Val::Px(2.0),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));
            // Bottom dot
            icon.spawn((
                Node {
                    width: Val::Px(4.0),
                    height: Val::Px(4.0),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));
        });
    });
}

/// Spawn a toolbar button in the menu bar
fn spawn_toolbar_button<T: Component>(parent: &mut ChildSpawnerCommands, label: &str, marker: T) {
    parent.spawn((
        Button,
        marker,
        Node {
            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
            margin: UiRect::right(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.3, 0.3, 0.3)),
    ))
    .with_children(|btn| {
        btn.spawn((
            Text::new(label),
            TextFont {
                font_size: 11.0,
                ..default()
            },
            TextColor(Color::WHITE),
        ));
    });
}

/// Spawn the menu bar (standalone version using Commands)
pub fn spawn_menu_bar(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            MenuBar,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(25.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
            ZIndex(100), // High z-index to ensure menu bar receives clicks
        ))
        .with_children(|parent| {
            // File menu
            spawn_menu_item(parent, "File", vec![
                ("New Project", MenuActionType::NewProject, Some("Ctrl+N")),
                ("Open Project...", MenuActionType::OpenProject, Some("Ctrl+O")),
                ("Open Image...", MenuActionType::OpenImage, Some("Ctrl+Shift+O")),
                ("---", MenuActionType::Save, None), // Separator
                ("Save", MenuActionType::Save, Some("Ctrl+S")),
                ("Save As...", MenuActionType::SaveAs, Some("Ctrl+Shift+S")),
                ("---", MenuActionType::Export, None),
                ("Export...", MenuActionType::Export, Some("Ctrl+E")),
                ("Export As...", MenuActionType::ExportAs, Some("Ctrl+Shift+E")),
                ("---", MenuActionType::Quit, None),
                ("Quit", MenuActionType::Quit, Some("Ctrl+Q")),
            ]);

            // Edit menu
            spawn_menu_item(parent, "Edit", vec![
                ("Undo", MenuActionType::Undo, Some("Ctrl+Z")),
                ("Redo", MenuActionType::Redo, Some("Ctrl+Shift+Z")),
                ("---", MenuActionType::NewLayerFromSelection, None),
                ("New Layer from Selection", MenuActionType::NewLayerFromSelection, Some("Ctrl+J")),
                ("---", MenuActionType::ResizeCanvas, None),
                ("Resize Canvas...", MenuActionType::ResizeCanvas, None),
            ]);

            // View menu
            spawn_menu_item(parent, "View", vec![
                ("Zoom In", MenuActionType::ZoomIn, Some("Ctrl++")),
                ("Zoom Out", MenuActionType::ZoomOut, Some("Ctrl+-")),
                ("Zoom to Fit", MenuActionType::ZoomFit, Some("Ctrl+0")),
                ("Actual Size", MenuActionType::ZoomActual, Some("Ctrl+1")),
                ("---", MenuActionType::ToggleGrid, None),
                ("Toggle Grid", MenuActionType::ToggleGrid, Some("Ctrl+'")),
                ("Reset View", MenuActionType::ResetView, Some("Home")),
            ]);

            // Help menu
            spawn_menu_item(parent, "Help", vec![
                ("About Oxidized", MenuActionType::About, None),
            ]);
        })
        .id()
}

fn spawn_menu_item(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    actions: Vec<(&str, MenuActionType, Option<&str>)>,
) {
    parent
        .spawn((
            Button,
            MenuItem {
                label: label.to_string(),
                is_open: false,
            },
            Node {
                padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.25, 0.25, 0.25, 1.0)),
        ))
        .with_children(|btn| {
            btn.spawn((
                Text::new(label),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            // Dropdown container (positioned absolutely below)
            btn.spawn((
                MenuDropdown {
                    parent_menu: label.to_string(),
                },
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(25.0),
                    left: Val::Px(0.0),
                    flex_direction: FlexDirection::Column,
                    width: Val::Px(200.0),
                    align_items: AlignItems::Stretch,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.22, 0.22, 0.22)),
                Visibility::Hidden,
                GlobalTransform::default(),
                Transform::default(),
                ZIndex(200), // Even higher z-index for dropdowns to appear above everything
            ))
            .with_children(|dropdown| {
                for (action_label, action_type, shortcut) in actions {
                    if action_label == "---" {
                        // Separator
                        dropdown.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(1.0),
                                margin: UiRect::axes(Val::Px(5.0), Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.4, 0.4, 0.4)),
                        ));
                    } else {
                        // Menu action
                        dropdown
                            .spawn((
                                Button,
                                MenuAction {
                                    action: action_type,
                                    label: action_label.to_string(),
                                    shortcut: shortcut.map(|s| s.to_string()),
                                    enabled: true,
                                },
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.25, 0.25, 0.25, 1.0)),
                            ))
                            .with_children(|action_btn| {
                                action_btn.spawn((
                                    Text::new(action_label),
                                    TextFont {
                                        font_size: 12.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));

                                if let Some(sc) = shortcut {
                                    action_btn.spawn((
                                        Text::new(sc),
                                        TextFont {
                                            font_size: 11.0,
                                            ..default()
                                        },
                                        TextColor(Color::srgb(0.6, 0.6, 0.6)),
                                    ));
                                }
                            });
                    }
                }
            });
        });
}

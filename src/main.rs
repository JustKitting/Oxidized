use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin};
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::render::RenderPlugin;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::ui::RelativeCursorPosition;
use bevy::picking::prelude::Pickable;
use oxidized::OxidizedPlugin;
use oxidized::components::{ToolType, ToolButton};

/// Spawn a tool button
fn spawn_tool_button(parent: &mut ChildSpawnerCommands, label: &str, tool_type: ToolType) {
    parent.spawn((
        Button,
        Interaction::default(),
        Node {
            width: Val::Px(80.0),
            height: Val::Px(40.0),
            margin: UiRect::all(Val::Px(5.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.3, 0.3, 0.3)),
        ToolButton { tool_type },
    ))
    .with_children(|btn| {
        btn.spawn((
            Text::new(label),
            TextFont { font_size: 12.0, ..default() },
            TextColor(Color::WHITE),
        ));
    });
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    resolution: (1920, 1080).into(),
                    focused: true,
                    ..default()
                }),
                ..default()
            })
            .set(RenderPlugin {
                render_creation: RenderCreation::Automatic(WgpuSettings {
                    // Force software rendering fallback for headless environments
                    power_preference: bevy::render::settings::PowerPreference::LowPower,
                    ..default()
                }),
                ..default()
            })
        )
        .add_plugins(OxidizedPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // Single camera for everything - UI will have transparent canvas area
    commands.spawn((
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb(0.5, 0.5, 0.5)),
            ..default()
        },
    ));

    // Create brush shape textures
    let texture_size: u32 = 64; // Resolution for shape textures

    // Round brush texture (filled circle)
    let round_texture = create_round_texture(texture_size);
    let round_handle = images.add(round_texture);

    // Square brush texture (filled square)
    let square_texture = create_square_texture(texture_size);
    let square_handle = images.add(square_texture);

    // Triangle brush texture (filled triangle pointing up)
    let triangle_texture = create_triangle_texture(texture_size);
    let triangle_handle = images.add(triangle_texture);

    // Insert brush shape textures resource
    commands.insert_resource(oxidized::components::BrushShapeTextures {
        round: round_handle.clone(),
        square: square_handle,
        triangle: triangle_handle,
    });

    let brush_size = 30.0;

    commands.spawn((
        oxidized::components::BrushCursor,
        Sprite {
            image: round_handle, // Start with round
            color: Color::srgba(0.3, 0.6, 1.0, 0.5), // Semi-transparent blue tint
            custom_size: Some(Vec2::splat(brush_size)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 999.0), // Z=max to always render on top
        GlobalTransform::default(),
        Visibility::Hidden, // Start hidden
        Pickable::IGNORE, // Don't intercept picking events - let them pass through to canvas
    ));

    // Create UI
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .insert(BackgroundColor(Color::NONE))  // Transparent - canvas sprite shows through CanvasDisplay area
        .insert(oxidized::components::UiRoot)
        .with_children(|parent| {
            // Menu bar at top (spawned using our menu module)
            oxidized::menu::spawn_menu_bar_ui(parent);

            // File selector is now spawned as independent UI root via plugin system
            // (see file_selector::spawn_file_selector_system)

            // Main content area (toolbar and canvas)
            parent.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0, // Fill remaining space after menu bar
                flex_direction: FlexDirection::Row,
                ..default()
            })
            .with_children(|parent| {
                 // Left panel with toolbar and layer panel
                 // Interaction component blocks painting when cursor is over this panel
                  parent.spawn((
                      Node {
                          width: Val::Px(400.0),
                          height: Val::Percent(100.0),
                          flex_direction: FlexDirection::Column,
                          overflow: Overflow::scroll_y(),
                          ..default()
                      },
                      Interaction::default(),
                  ))
                .with_children(|parent| {
                     // Toolbar
                     parent.spawn(Node {
                         width: Val::Percent(100.0),
                         height: Val::Auto,
                         flex_direction: FlexDirection::Row,
                         flex_wrap: FlexWrap::Wrap,
                         align_items: AlignItems::Center,
                         padding: UiRect::all(Val::Px(10.0)),
                         ..default()
                     })
                     .insert(BackgroundColor(Color::srgb(0.4, 0.4, 0.4)))
                    .with_children(|parent| {
                        // Tool buttons
                        spawn_tool_button(parent, "Brush", ToolType::Brush);
                        spawn_tool_button(parent, "Eraser", ToolType::Eraser);
                        spawn_tool_button(parent, "Move", ToolType::Move);
                        spawn_tool_button(parent, "Zoom", ToolType::Zoom);
                        spawn_tool_button(parent, "Pick", ToolType::ColorPicker);
                        spawn_tool_button(parent, "Rotate", ToolType::Rotate);
                        spawn_tool_button(parent, "Flip", ToolType::Reflect);
                        spawn_tool_button(parent, "Lasso", ToolType::LassoSelection);
                     });

                    // Layer panel
                    parent.spawn(Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(10.0)),
                        ..default()
                    })
                     .insert(BackgroundColor(Color::srgb(0.35, 0.35, 0.35)))
                    .with_children(|parent| {
                        // Layer panel header
                        parent.spawn(Node {
                            width: Val::Percent(100.0),
                            height: Val::Auto,
                            margin: UiRect::bottom(Val::Px(10.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("Layers"),
                                TextFont {
                                    font_size: 18.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                             ));

                             // Merge Layer button
                             parent.spawn((
                                 Button,
                                 oxidized::components::MergeButton,
                                 Node {
                                     width: Val::Px(60.0),
                                     height: Val::Px(25.0),
                                     margin: UiRect::left(Val::Px(5.0)),
                                     ..default()
                                 },
                                 BackgroundColor(Color::srgb(0.5, 0.3, 0.5)),
                             ))
                             .with_children(|parent| {
                                 parent.spawn((
                                     Text::new("Merge"),
                                     TextFont {
                                         font_size: 12.0,
                                         ..default()
                                     },
                                     TextColor(Color::WHITE),
                                  ));
                              });

                              // Duplicate Layer button
                              parent.spawn((
                                  Button,
                                  oxidized::components::DuplicateButton,
                                  Node {
                                      width: Val::Px(60.0),
                                      height: Val::Px(25.0),
                                      margin: UiRect::left(Val::Px(5.0)),
                                      ..default()
                                  },
                                  BackgroundColor(Color::srgb(0.3, 0.3, 0.5)),
                              ))
                              .with_children(|parent| {
                                  parent.spawn((
                                      Text::new("Dup"),
                                      TextFont {
                                          font_size: 12.0,
                                          ..default()
                                      },
                                      TextColor(Color::WHITE),
                                  ));
                              });

                              // Add Layer button
                            parent.spawn((
                                Button,
                                oxidized::components::AddLayerButton,
                                Node {
                                    width: Val::Px(60.0),
                                    height: Val::Px(25.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.3, 0.5, 0.3)),
                            ))
                            .with_children(|parent| {
                                parent.spawn((
                                    Text::new("+"),
                                    TextFont {
                                        font_size: 16.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                        });

                         // Layer list container
                         parent.spawn(Node {
                             width: Val::Percent(100.0),
                             height: Val::Percent(30.0),
                             flex_direction: FlexDirection::Column,
                             ..default()
                         })
                         .insert(oxidized::components::LayerListContainer);

                         // Brush settings panel - fills remaining space
                         parent.spawn(Node {
                             width: Val::Percent(100.0),
                             flex_grow: 1.0,
                             flex_direction: FlexDirection::Column,
                             margin: UiRect::new(Val::Px(0.0), Val::Px(0.0), Val::Px(10.0), Val::Px(5.0)),
                             padding: UiRect::all(Val::Px(10.0)),
                             ..default()
                         })
                          .insert(BackgroundColor(Color::srgb(0.45, 0.45, 0.45)))
                        .with_children(|parent| {
                            // Brush settings header
                            parent.spawn(Node {
                                width: Val::Percent(100.0),
                                height: Val::Auto,
                                margin: UiRect::bottom(Val::Px(10.0)),
                                ..default()
                            })
                            .with_children(|parent| {
                                parent.spawn((
                                    Text::new("Brush Settings"),
                                    TextFont {
                                        font_size: 16.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });

                            // Size slider
                            parent.spawn(Node {
                                width: Val::Percent(100.0),
                                height: Val::Auto,
                                margin: UiRect::bottom(Val::Px(5.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|parent| {
                                parent.spawn((
                                    Text::new("Size"),
                                    TextFont {
                                        font_size: 12.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                    Node {
                                        width: Val::Px(40.0),
                                        ..default()
                                    }
                                ));

                                // Slider container with fill bar
                                parent.spawn((
                                    Button,
                                    Interaction::default(),
                                    RelativeCursorPosition::default(),
                                    oxidized::components::BrushSizeSlider,
                                    Node {
                                        flex_grow: 1.0,
                                        height: Val::Px(20.0),
                                        justify_content: JustifyContent::Start,
                                        align_items: AlignItems::Center,
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
                                ))
                                .with_children(|slider| {
                                    // Fill bar (white progress indicator) - ignore picking so parent gets clicks
                                    slider.spawn((
                                        oxidized::components::BrushSizeSliderFill,
                                        Node {
                                            width: Val::Percent(15.0), // 30/200 = 15% default
                                            height: Val::Percent(100.0),
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.4)),
                                        Pickable::IGNORE,
                                    ));
                                    // Value text - ignore picking so parent gets clicks
                                    slider.spawn((
                                        oxidized::components::BrushSizeSliderText,
                                        Text::new("30"),
                                        TextFont { font_size: 11.0, ..default() },
                                        TextColor(Color::WHITE),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(5.0),
                                            top: Val::Px(2.0),
                                            ..default()
                                        },
                                        Pickable::IGNORE,
                                    ));
                                });
                            });

                            // Hardness slider
                            parent.spawn(Node {
                                width: Val::Percent(100.0),
                                height: Val::Auto,
                                margin: UiRect::bottom(Val::Px(5.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|parent| {
                                parent.spawn((
                                    Text::new("Hard"),
                                    TextFont {
                                        font_size: 12.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                    Node {
                                        width: Val::Px(40.0),
                                        ..default()
                                    }
                                ));

                                // Slider container with fill bar
                                parent.spawn((
                                    Button,
                                    Interaction::default(),
                                    RelativeCursorPosition::default(),
                                    oxidized::components::BrushHardnessSlider,
                                    Node {
                                        flex_grow: 1.0,
                                        height: Val::Px(20.0),
                                        justify_content: JustifyContent::Start,
                                        align_items: AlignItems::Center,
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
                                ))
                                .with_children(|slider| {
                                    // Fill bar (white progress indicator)
                                    slider.spawn((
                                        oxidized::components::BrushHardnessSliderFill,
                                        Node {
                                            width: Val::Percent(80.0), // 0.8 = 80% default
                                            height: Val::Percent(100.0),
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.4)),
                                    ));
                                    // Value text
                                    slider.spawn((
                                        oxidized::components::BrushHardnessSliderText,
                                        Text::new("80%"),
                                        TextFont { font_size: 11.0, ..default() },
                                        TextColor(Color::WHITE),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(5.0),
                                            top: Val::Px(2.0),
                                            ..default()
                                        },
                                    ));
                                });
                            });

                            // Opacity slider
                            parent.spawn(Node {
                                width: Val::Percent(100.0),
                                height: Val::Auto,
                                margin: UiRect::bottom(Val::Px(5.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|parent| {
                                parent.spawn((
                                    Text::new("Opac"),
                                    TextFont {
                                        font_size: 12.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                    Node {
                                        width: Val::Px(40.0),
                                        ..default()
                                    }
                                ));

                                // Slider container with fill bar
                                parent.spawn((
                                    Button,
                                    Interaction::default(),
                                    RelativeCursorPosition::default(),
                                    oxidized::components::BrushOpacitySlider,
                                    Node {
                                        flex_grow: 1.0,
                                        height: Val::Px(20.0),
                                        justify_content: JustifyContent::Start,
                                        align_items: AlignItems::Center,
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
                                ))
                                .with_children(|slider| {
                                    // Fill bar (white progress indicator)
                                    slider.spawn((
                                        oxidized::components::BrushOpacitySliderFill,
                                        Node {
                                            width: Val::Percent(100.0), // 1.0 = 100% default
                                            height: Val::Percent(100.0),
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.4)),
                                    ));
                                    // Value text
                                    slider.spawn((
                                        oxidized::components::BrushOpacitySliderText,
                                        Text::new("100%"),
                                        TextFont { font_size: 11.0, ..default() },
                                        TextColor(Color::WHITE),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(5.0),
                                            top: Val::Px(2.0),
                                            ..default()
                                        },
                                    ));
                                });
                            });

                            // Sigma slider (gaussian width for soft brushes)
                            parent.spawn(Node {
                                width: Val::Percent(100.0),
                                height: Val::Auto,
                                margin: UiRect::bottom(Val::Px(5.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|parent| {
                                parent.spawn((
                                    Text::new("Sigma"),
                                    TextFont {
                                        font_size: 12.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                    Node {
                                        width: Val::Px(40.0),
                                        ..default()
                                    }
                                ));

                                parent.spawn((
                                    Button,
                                    Interaction::default(),
                                    RelativeCursorPosition::default(),
                                    oxidized::components::BrushSigmaSlider,
                                    Node {
                                        flex_grow: 1.0,
                                        height: Val::Px(20.0),
                                        justify_content: JustifyContent::Start,
                                        align_items: AlignItems::Center,
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
                                ))
                                .with_children(|slider| {
                                    slider.spawn((
                                        oxidized::components::BrushSigmaSliderFill,
                                        Node {
                                            width: Val::Percent(27.8),
                                            height: Val::Percent(100.0),
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.4)),
                                        Pickable::IGNORE,
                                    ));
                                    slider.spawn((
                                        oxidized::components::BrushSigmaSliderText,
                                        Text::new("0.35"),
                                        TextFont { font_size: 11.0, ..default() },
                                        TextColor(Color::WHITE),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(5.0),
                                            top: Val::Px(2.0),
                                            ..default()
                                        },
                                        Pickable::IGNORE,
                                    ));
                                });
                            });

                            // Blend slider (falloff strength for soft brushes)
                            parent.spawn(Node {
                                width: Val::Percent(100.0),
                                height: Val::Auto,
                                margin: UiRect::bottom(Val::Px(5.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|parent| {
                                parent.spawn((
                                    Text::new("Blend"),
                                    TextFont {
                                        font_size: 12.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                    Node {
                                        width: Val::Px(40.0),
                                        ..default()
                                    }
                                ));

                                parent.spawn((
                                    Button,
                                    Interaction::default(),
                                    RelativeCursorPosition::default(),
                                    oxidized::components::BrushBlendSlider,
                                    Node {
                                        flex_grow: 1.0,
                                        height: Val::Px(20.0),
                                        justify_content: JustifyContent::Start,
                                        align_items: AlignItems::Center,
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
                                ))
                                .with_children(|slider| {
                                    slider.spawn((
                                        oxidized::components::BrushBlendSliderFill,
                                        Node {
                                            width: Val::Percent(50.0),
                                            height: Val::Percent(100.0),
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.4)),
                                        Pickable::IGNORE,
                                    ));
                                    slider.spawn((
                                        oxidized::components::BrushBlendSliderText,
                                        Text::new("50%"),
                                        TextFont { font_size: 11.0, ..default() },
                                        TextColor(Color::WHITE),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(5.0),
                                            top: Val::Px(2.0),
                                            ..default()
                                        },
                                        Pickable::IGNORE,
                                    ));
                                });
                            });

                             // Horizontal separator line
                             parent.spawn((
                                 Node {
                                     width: Val::Percent(100.0),
                                     height: Val::Px(1.0),
                                     margin: UiRect::vertical(Val::Px(10.0)),
                                     ..default()
                                 },
                                 BackgroundColor(Color::srgb(0.3, 0.3, 0.3)),
                             ));

                             // Color picker
                             parent.spawn(Node {
                                 width: Val::Percent(100.0),
                                 height: Val::Auto,
                                 margin: UiRect::bottom(Val::Px(10.0)),
                                 flex_direction: FlexDirection::Row,
                                 align_items: AlignItems::Center,
                                 ..default()
                             })
                             .with_children(|parent| {
                                 parent.spawn((
                                     Text::new("Color"),
                                     TextFont {
                                         font_size: 12.0,
                                         ..default()
                                     },
                                     TextColor(Color::WHITE),
                                     Node {
                                         width: Val::Px(40.0),
                                         ..default()
                                     }
                                 ));

                                 parent.spawn((
                                     Button,
                                     oxidized::components::ColorPickerButton,
                                     Node {
                                         width: Val::Px(30.0),
                                         height: Val::Px(30.0),
                                         ..default()
                                     },
                                     BackgroundColor(Color::srgb(0.0, 0.0, 0.0)), // Default black
                                 ));
                             });

                             // Brush shape selector with dropdown
                             parent.spawn(Node {
                                 width: Val::Percent(100.0),
                                 height: Val::Auto,
                                 margin: UiRect::bottom(Val::Px(10.0)),
                                 flex_direction: FlexDirection::Row,
                                 align_items: AlignItems::Center,
                                 ..default()
                             })
                             .with_children(|parent| {
                                 parent.spawn((
                                     Text::new("Shape"),
                                     TextFont {
                                         font_size: 12.0,
                                         ..default()
                                     },
                                     TextColor(Color::WHITE),
                                     Node {
                                         width: Val::Px(40.0),
                                         ..default()
                                     }
                                 ));

                                 // Shape dropdown container (entire area is clickable)
                                 parent.spawn((
                                     Button,
                                     oxidized::components::BrushShapeDropdown,
                                     oxidized::components::BrushShapeChevron,
                                     Node {
                                         flex_direction: FlexDirection::Row,
                                         align_items: AlignItems::Center,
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
                                         // Current shape display with round icon (default)
                                         border.spawn((
                                             oxidized::components::BrushShapeDisplay,
                                             Node {
                                                 width: Val::Px(21.0),
                                                 height: Val::Px(21.0),
                                                 justify_content: JustifyContent::Center,
                                                 align_items: AlignItems::Center,
                                                 ..default()
                                             },
                                             BackgroundColor(Color::srgb(0.25, 0.25, 0.25)),
                                         ))
                                         .with_children(|display| {
                                             // Round shape icon (default)
                                             spawn_round_shape_icon(display, 15.0);
                                         });
                                     });

                                     // Chevron visual (not a button anymore - parent dropdown is clickable)
                                     dropdown.spawn((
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
                                     .with_children(|chevron_visual| {
                                         // Down triangle using stacked rectangles
                                         chevron_visual.spawn(Node {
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
                                     });

                                     // Dropdown palette (positioned absolutely below)
                                     dropdown.spawn((
                                         oxidized::components::BrushShapePalette,
                                         Node {
                                             position_type: PositionType::Absolute,
                                             top: Val::Px(30.0),
                                             left: Val::Px(0.0),
                                             flex_direction: FlexDirection::Row,
                                             padding: UiRect::all(Val::Px(8.0)),
                                             min_width: Val::Px(130.0),
                                             min_height: Val::Px(50.0),
                                             ..default()
                                         },
                                         BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
                                         Visibility::Hidden,
                                         GlobalZIndex(500),
                                     ))
                                     .with_children(|palette| {
                                         // Round shape option
                                         palette.spawn((
                                             Button,
                                             oxidized::components::BrushShapeOption(oxidized::components::BrushTip::Round),
                                             Node {
                                                 width: Val::Px(35.0),
                                                 height: Val::Px(35.0),
                                                 margin: UiRect::all(Val::Px(3.0)),
                                                 justify_content: JustifyContent::Center,
                                                 align_items: AlignItems::Center,
                                                 ..default()
                                             },
                                             BackgroundColor(Color::srgb(0.35, 0.35, 0.35)),
                                         ))
                                         .with_children(|opt| {
                                             spawn_round_shape_icon(opt, 24.0);
                                         });

                                         // Square shape option
                                         palette.spawn((
                                             Button,
                                             oxidized::components::BrushShapeOption(oxidized::components::BrushTip::Square),
                                             Node {
                                                 width: Val::Px(35.0),
                                                 height: Val::Px(35.0),
                                                 margin: UiRect::all(Val::Px(3.0)),
                                                 justify_content: JustifyContent::Center,
                                                 align_items: AlignItems::Center,
                                                 ..default()
                                             },
                                             BackgroundColor(Color::srgb(0.35, 0.35, 0.35)),
                                         ))
                                         .with_children(|opt| {
                                             spawn_square_shape_icon(opt, 22.0);
                                         });

                                         // Triangle shape option
                                         palette.spawn((
                                             Button,
                                             oxidized::components::BrushShapeOption(oxidized::components::BrushTip::Triangle),
                                             Node {
                                                 width: Val::Px(35.0),
                                                 height: Val::Px(35.0),
                                                 margin: UiRect::all(Val::Px(3.0)),
                                                 justify_content: JustifyContent::Center,
                                                 align_items: AlignItems::Center,
                                                 ..default()
                                             },
                                             BackgroundColor(Color::srgb(0.35, 0.35, 0.35)),
                                         ))
                                         .with_children(|opt| {
                                             spawn_triangle_shape_icon(opt, 22.0);
                                         });
                                     });
                                 });
                             });

                             // Stroke Mode toggle button
                             parent.spawn(Node {
                                 width: Val::Percent(100.0),
                                 height: Val::Auto,
                                 margin: UiRect::bottom(Val::Px(10.0)),
                                 flex_direction: FlexDirection::Row,
                                 align_items: AlignItems::Center,
                                 ..default()
                             })
                             .with_children(|parent| {
                                 parent.spawn((
                                     Text::new("Mode"),
                                     TextFont {
                                         font_size: 12.0,
                                         ..default()
                                     },
                                     TextColor(Color::WHITE),
                                     Node {
                                         width: Val::Px(40.0),
                                         ..default()
                                     }
                                 ));

                                 parent.spawn((
                                     Button,
                                     oxidized::components::StrokeModeButton,
                                     Node {
                                         width: Val::Px(70.0),
                                         height: Val::Px(25.0),
                                         justify_content: JustifyContent::Center,
                                         align_items: AlignItems::Center,
                                         ..default()
                                     },
                                     BackgroundColor(Color::srgb(0.3, 0.3, 0.3)),
                                 ))
                                 .with_children(|parent| {
                                     parent.spawn((
                                         oxidized::components::StrokeModeButtonText,
                                         Text::new("Sampled"),
                                         TextFont {
                                             font_size: 10.0,
                                             ..default()
                                         },
                                         TextColor(Color::WHITE),
                                     ));
                                 });
                             });

                             // Wet-on-wet checkbox
                             parent.spawn(Node {
                                 width: Val::Percent(100.0),
                                 height: Val::Auto,
                                 margin: UiRect::top(Val::Px(5.0)),
                                 flex_direction: FlexDirection::Row,
                                 align_items: AlignItems::Center,
                                 ..default()
                             })
                             .with_children(|parent| {
                                 parent.spawn((
                                     Button,
                                     oxidized::components::WetOnWetCheckbox,
                                     Node {
                                         width: Val::Px(18.0),
                                         height: Val::Px(18.0),
                                         justify_content: JustifyContent::Center,
                                         align_items: AlignItems::Center,
                                         margin: UiRect::right(Val::Px(8.0)),
                                         border: UiRect::all(Val::Px(1.0)),
                                         ..default()
                                     },
                                     BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
                                 ))
                                 .with_children(|parent| {
                                     // Checkmark (hidden by default)
                                     parent.spawn((
                                         oxidized::components::WetOnWetCheckboxMark,
                                         Text::new(""),
                                         TextFont {
                                             font_size: 14.0,
                                             ..default()
                                         },
                                         TextColor(Color::WHITE),
                                     ));
                                 });

                                 parent.spawn((
                                     Text::new("Wet-on-wet"),
                                     TextFont {
                                         font_size: 12.0,
                                         ..default()
                                     },
                                     TextColor(Color::WHITE),
                                 ));
                             });
                        });
                     });
                 });

                 // Canvas area - displays the image being edited
                // RelativeCursorPosition + Interaction enables collision detection
                 parent.spawn((
                     Node {
                         width: Val::Percent(100.0),
                         height: Val::Percent(100.0),
                         ..default()
                     },
                     oxidized::components::TransparentViewportArea,
                     BackgroundColor(Color::NONE),
                     Interaction::default(),
                     RelativeCursorPosition::default(),
                 ));
            });
        });

    // File selector is now spawned as a child of the main UI root
    // (see spawn_file_selector_ui_child call inside the UI hierarchy)
}

/// Create a round (circle) brush texture
fn create_round_texture(size: u32) -> Image {
    let mut data = vec![0u8; (size * size * 4) as usize];
    let center = size as f32 / 2.0;
    let radius = center - 1.0;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center + 0.5;
            let dy = y as f32 - center + 0.5;
            let dist = (dx * dx + dy * dy).sqrt();

            let idx = ((y * size + x) * 4) as usize;
            if dist <= radius {
                // White, fully opaque inside circle
                data[idx] = 255;     // R
                data[idx + 1] = 255; // G
                data[idx + 2] = 255; // B
                data[idx + 3] = 255; // A
            }
            // Outside is transparent (already 0)
        }
    }

    Image::new(
        bevy::render::render_resource::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::all(),
    )
}

/// Create a square brush texture (filled)
fn create_square_texture(size: u32) -> Image {
    let mut data = vec![0u8; (size * size * 4) as usize];
    let margin = 1; // Small margin so it's not edge-to-edge

    for y in margin..(size - margin) {
        for x in margin..(size - margin) {
            let idx = ((y * size + x) * 4) as usize;
            data[idx] = 255;     // R
            data[idx + 1] = 255; // G
            data[idx + 2] = 255; // B
            data[idx + 3] = 255; // A
        }
    }

    Image::new(
        bevy::render::render_resource::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::all(),
    )
}

/// Create a triangle brush texture (pointing up)
fn create_triangle_texture(size: u32) -> Image {
    let mut data = vec![0u8; (size * size * 4) as usize];
    let margin = 1;
    let top_y = margin as f32;
    let bottom_y = (size - margin - 1) as f32;
    let left_x = margin as f32;
    let right_x = (size - margin - 1) as f32;
    let center_x = size as f32 / 2.0;

    // Triangle vertices: top center, bottom left, bottom right
    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;

            // Check if point is inside triangle using barycentric coordinates
            // Vertices: A = top center, B = bottom left, C = bottom right
            let ax = center_x;
            let ay = top_y;
            let bx = left_x;
            let by = bottom_y;
            let cx = right_x;
            let cy = bottom_y;

            let v0x = cx - ax;
            let v0y = cy - ay;
            let v1x = bx - ax;
            let v1y = by - ay;
            let v2x = px - ax;
            let v2y = py - ay;

            let dot00 = v0x * v0x + v0y * v0y;
            let dot01 = v0x * v1x + v0y * v1y;
            let dot02 = v0x * v2x + v0y * v2y;
            let dot11 = v1x * v1x + v1y * v1y;
            let dot12 = v1x * v2x + v1y * v2y;

            let inv_denom = 1.0 / (dot00 * dot11 - dot01 * dot01);
            let u = (dot11 * dot02 - dot01 * dot12) * inv_denom;
            let v = (dot00 * dot12 - dot01 * dot02) * inv_denom;

            if u >= 0.0 && v >= 0.0 && (u + v) <= 1.0 {
                let idx = ((y * size + x) * 4) as usize;
                data[idx] = 255;     // R
                data[idx + 1] = 255; // G
                data[idx + 2] = 255; // B
                data[idx + 3] = 255; // A
            }
        }
    }

    Image::new(
        bevy::render::render_resource::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::all(),
    )
}

/// Spawn a round shape icon (filled circle) for UI
fn spawn_round_shape_icon(parent: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, size: f32) {
    // Circle using border-radius
    parent.spawn((
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            ..default()
        },
        BackgroundColor(Color::WHITE),
        BorderRadius::all(Val::Percent(50.0)),
    ));
}

/// Spawn a square shape icon for UI
fn spawn_square_shape_icon(parent: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, size: f32) {
    parent.spawn((
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            ..default()
        },
        BackgroundColor(Color::WHITE),
    ));
}

/// Spawn a triangle shape icon (pointing up) for UI using stacked rows
fn spawn_triangle_shape_icon(parent: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, size: f32) {
    // Build triangle from stacked horizontal bars (wider at bottom)
    let rows = 7;
    let row_height = size / rows as f32;

    parent.spawn(Node {
        width: Val::Px(size),
        height: Val::Px(size),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::FlexEnd,
        ..default()
    })
    .with_children(|triangle| {
        for i in 0..rows {
            let width_fraction = (i + 1) as f32 / rows as f32;
            triangle.spawn((
                Node {
                    width: Val::Px(size * width_fraction),
                    height: Val::Px(row_height),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));
        }
    });
}
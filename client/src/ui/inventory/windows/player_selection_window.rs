
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;





#[derive(Component, Inspectable)]
pub struct PlayerSelectionWindow;

#[derive(Component)]
pub struct PlayerButtons( pub ButtonType );

#[derive(PartialEq, Copy, Clone)]
pub enum ButtonType {
    Player1,
    Player2,
    Player3,
}




// --------------------------------
// Function build Player Selection Window Buttons 

pub fn build_player_selection_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(EQUIPMENT_PANEL_WIDTH), Val::Px(65.0 + 45.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + INVENTORY_PANEL_WIDTH_NEW - 1.0),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT + STATISTICS_PANEL_HEIGHT - 5.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("PlayerSelectionWindow"))
        .insert(PlayerSelectionWindow)


        .with_children(|parent| {
            parent // top window: BG fill 
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                        ..Default::default()
                    },
                    color: Color::rgb(0.2, 0.2, 0.2).into(),
                    ..Default::default()
                })
                .with_children(|parent| {

                    let mut left = PLAYER_SELECTION_WINDOW_LEFT;
                    let mut bottom = PLAYER_SELECTION_WINDOW_BOTTOM;
                    let width = PLAYER_SELECTION_WINDOW_WIDTH;
                    let height = PLAYER_SELECTION_WINDOW_HEIGHT;
                    let image_file_path = "sprites/button.png";
                    let font_size = PLAYER_SELECTION_WINDOW_FONT_SIZE;

                    parent
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("Player 1", &asset_server, font_size));
                        })
                        .insert(PlayerButtons(ButtonType::Player1))
                    ;

                    left += PLAYER_SELECTION_WINDOW_HORIZONTAL_SPACER;

                    parent
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("Player 2", &asset_server, font_size));
                        })
                        .insert(PlayerButtons(ButtonType::Player2))
                    ;

                    bottom += PLAYER_SELECTION_WINDOW_VERTICAL_SPACER;
                    left -= PLAYER_SELECTION_WINDOW_HORIZONTAL_SPACER;

                    parent
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("Player 3", &asset_server, font_size));
                        })
                        .insert(PlayerButtons(ButtonType::Player3))
                    ;

                    left += PLAYER_SELECTION_WINDOW_HORIZONTAL_SPACER;

                    parent
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("Player 4", &asset_server, font_size));
                        })
                        // .insert(PlayerButtons(ButtonType::Player2))
                    ;
                });
        });
}

                    // parent
                    //     .spawn_bundle(
                    //         ButtonBundle {
                    //             style: Style {
                    //                 size: Size::new(Val::Px(135.0), Val::Px(45.0)),
                    //                 margin: UiRect::all(Val::Auto),
                    //                 justify_content: JustifyContent::Center,
                    //                 align_items: AlignItems::Center,
                    //                 position_type: PositionType::Absolute,
                    //                     position: UiRect {
                    //                         left: Val::Px(5.0),
                    //                         bottom: Val::Px(5.0),
                    //                         ..default()
                    //                     },
                    //                 ..Default::default()
                    //             },
                    //             color: NORMAL_BUTTON.into(),
                    //             image: UiImage(asset_server.load("sprites/button.png")),
                    //             ..Default::default()
                    //         }
                    //     )
                    //     .with_children(|parent| {
                    //         parent
                    //             .spawn_bundle(
                    //                 TextBundle::from_section(
                    //                     "Player 1",
                    //                     TextStyle {
                    //                         font: asset_server.load("fonts/Symtext.ttf"),
                    //                         font_size: 30.0,
                    //                         color: Color::rgb(0.9, 0.9, 0.9),
                    //                     },
                    //                 )
                    //             );
                    //     })
                    //     .insert(PlayerButtons(ButtonType::Player1))
                    //     .insert(ComputedVisibility::default())
                    //     .insert(Visibility::visible())
                    //     ;
                    // });

                    // parent
                    //     .spawn_bundle(
                    //         ButtonBundle {
                    //             style: Style {
                    //                 size: Size::new(Val::Px(135.0), Val::Px(45.0)),
                    //                 margin: UiRect::all(Val::Auto),
                    //                 justify_content: JustifyContent::Center,
                    //                 align_items: AlignItems::Center,
                    //                 position_type: PositionType::Absolute,
                    //                     position: UiRect {
                    //                         left: Val::Px(5.0 + 135.0 + 5.0),
                    //                         bottom: Val::Px(5.0),
                    //                         ..default()
                    //                     },
                    //                 ..Default::default()
                    //             },
                    //             color: NORMAL_BUTTON.into(),
                    //             image: UiImage(asset_server.load("sprites/button.png")),
                    //             ..Default::default()
                    //         }
                    //     )
                    //     .with_children(|parent| {
                    //         parent
                    //             .spawn_bundle(
                    //                 TextBundle::from_section(
                    //                     "Player 2",
                    //                     TextStyle {
                    //                         font: asset_server.load("fonts/Symtext.ttf"),
                    //                         font_size: 30.0,
                    //                         color: Color::rgb(0.9, 0.9, 0.9),
                    //                     },
                    //                 )
                    //             );
                    //     })
                    //     .insert(PlayerButtons(ButtonType::Player2))
                    //     .insert(ComputedVisibility::default())
                    //     .insert(Visibility::visible())
                    //     ;
//                     });
// }


pub fn despawn_player_selection_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<PlayerSelectionWindow>>
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
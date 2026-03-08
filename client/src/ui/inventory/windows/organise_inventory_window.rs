
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;




#[derive(Component, Inspectable)]
pub struct OrganiseWindow;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Component)]
pub struct OrganiseButton(pub OrganiseState );

#[derive(Debug, Clone, Eq, PartialEq, Hash, Component)]
pub enum OrganiseState {
    On,
    Off,
    None,
}







// --------------------------------
// Function builds Organise Inventory window

pub fn build_organise_inventory_on_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(ITEM_DETAILS_WINDOW_WIDTH), Val::Px(65.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + INVENTORY_PANEL_WIDTH_NEW + EQUIPMENT_PANEL_WIDTH - 1.0),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT + STATISTICS_PANEL_HEIGHT - 5.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("OrganiseWindow"))
        .insert(OrganiseWindow)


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

                    parent
                        .spawn_bundle(
                            ButtonBundle {
                                style: Style {
                                    size: Size::new(Val::Px(260.0), Val::Px(45.0)),
                                    margin: UiRect::all(Val::Auto),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    position_type: PositionType::Absolute,
                                        position: UiRect {
                                            left: Val::Px(5.0),
                                            bottom: Val::Px(5.0),
                                            ..default()
                                        },
                                    ..Default::default()
                                },
                                color: NORMAL_BUTTON.into(),
                                image: UiImage(asset_server.load("sprites/button.png")),
                                ..Default::default()
                            }
                        )
                        .with_children(|parent| {
                            parent
                                .spawn_bundle(
                                    TextBundle::from_section(
                                        "Organise Inventory",
                                        TextStyle {
                                            font: asset_server.load("fonts/Symtext.ttf"),
                                            font_size: 27.0,
                                            color: Color::rgb(0.9, 0.9, 0.9),
                                        },
                                    )
                                );
                        })
                        .insert(OrganiseButton(OrganiseState::On))
                        .insert(ComputedVisibility::default())
                        .insert(Visibility::visible())
                        ;
                    });
                });
}


pub fn build_organise_inventory_off_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(ITEM_DETAILS_WINDOW_WIDTH), Val::Px(65.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + INVENTORY_PANEL_WIDTH_NEW + EQUIPMENT_PANEL_WIDTH - 1.0),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT + STATISTICS_PANEL_HEIGHT - 5.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("OrganiseWindow"))
        .insert(OrganiseWindow)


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

                    parent
                        .spawn_bundle(
                            ButtonBundle {
                                style: Style {
                                    size: Size::new(Val::Px(260.0), Val::Px(45.0)),
                                    margin: UiRect::all(Val::Auto),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    position_type: PositionType::Absolute,
                                        position: UiRect {
                                            left: Val::Px(5.0),
                                            bottom: Val::Px(5.0),
                                            ..default()
                                        },
                                    ..Default::default()
                                },
                                color: NORMAL_BUTTON.into(),
                                image: UiImage(asset_server.load("sprites/button.png")),
                                ..Default::default()
                            }
                        )
                        .with_children(|parent| {
                            parent
                                .spawn_bundle(
                                    TextBundle::from_section(
                                        "Finish Organising",
                                        TextStyle {
                                            font: asset_server.load("fonts/Symtext.ttf"),
                                            font_size: 27.0,
                                            color: Color::rgb(0.9, 0.9, 0.9),
                                        },
                                    )
                                );
                        })
                        .insert(OrganiseButton(OrganiseState::Off))
                        .insert(ComputedVisibility::default())
                        .insert(Visibility::visible())
                        ;
                    });
                });
}

pub fn despawn_organise_inventory_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<OrganiseWindow>>
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
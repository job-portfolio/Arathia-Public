
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::inventory::windows::equip_button_window::EquipButtonWindow;




#[derive(Component, Inspectable)]
pub struct UnequipButton;





// ------------------------------------------
// Function builds Unequip Button window

pub fn build_unequip_button_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(280.0), Val::Px(75.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + INVENTORY_PANEL_WIDTH_NEW + 300.0),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("EquipButtonWindow"))
        .insert(EquipButtonWindow)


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
                                    size: Size::new(Val::Px(200.0), Val::Px(50.0)),
                                    margin: UiRect::all(Val::Auto),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    position_type: PositionType::Absolute,
                                        position: UiRect {
                                            left: Val::Px(33.0),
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
                                        "UNEQUIP",
                                        TextStyle {
                                            font: asset_server.load("fonts/Symtext.ttf"),
                                            font_size: 30.0,
                                            color: Color::rgb(0.9, 0.9, 0.9),
                                        },
                                    )
                                );
                        })
                        .insert(Name::new("UnequipButton"))
                        .insert(UnequipButton)
                        .insert(ComputedVisibility::default())
                        .insert(Visibility::visible())
                        ;
                    });
                });
}

pub fn despawn_unequip_button_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<UnequipButton>>
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
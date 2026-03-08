
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;


#[derive(Component, Inspectable)]
pub struct SideWindow;

#[derive(Component)]
pub struct SideButtons( pub SideButtonType );

#[derive(PartialEq, Copy, Clone)]
pub enum SideButtonType {
    Avatars,
    Resources
}



// ----------------------------------------------
// Function build the left side panel window

pub fn build_side_panel_toggle(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(SIDE_PANEL_WIDTH), Val::Px(100.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(0.0),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT + INVENTORY_PANEL_HEIGHT_NEW - 50.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("SideWindow"))
        .insert(SideWindow)


        .with_children(|parent| {
            parent // top window: BG fill 
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(10.0), Val::Percent(100.0)),
                        ..Default::default()
                    },
                    color: Color::rgb(0.2, 0.2, 0.2).into(),
                    ..Default::default()
                })
                .with_children(|parent| {

                    let left = 5.0;
                    let mut bottom = 45.0;
                    let width: f32 = OVERLAY_SIDE_PANEL_TOGGLE_BUTTON_WIDTH;
                    let height: f32 = OVERLAY_SIDE_PANEL_TOGGLE_BUTTON_HEIGHT;
                    let image_file_path = "sprites/button.png";
                    let font_size = 20.0;

                    
                    parent // AVATARS BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("AVATARS", &asset_server, font_size));
                        })
                        .insert(SideButtons(SideButtonType::Avatars))
                        ;
                    
                        bottom -= 40.0;
                    
                    
                    parent // RESOURCES BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("RESOURCES", &asset_server, font_size));
                        })
                        .insert(SideButtons(SideButtonType::Resources))
                        ;
                    
                })
                ;
        });    
}

pub fn despawn_side_panel_toggle(
    mut commands: Commands,
    mut crafting_window_query: Query<Entity, With<SideWindow>>
){
    for entity in crafting_window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
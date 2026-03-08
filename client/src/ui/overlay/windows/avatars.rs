

use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;
use crate::ui::components::labels;

use crate::constants::images;

use crate::ui::overlay::overlay_ui::OverlayMenuButtons;
use crate::ui::overlay::overlay_ui::ButtonType;

use crate::skills;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;


#[derive(Component)]
pub struct AvatarWindow;



pub fn build_avatar_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {

    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(180.0), Val::Px(710.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(0.0),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("AvatarWindow"))
        .insert(AvatarWindow)


        .with_children(|parent| {

            // Equipment Panel: Fill background
            parent  
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                        ..Default::default()
                    },
                    color: Color::rgb(0.2, 0.2, 0.2).into(),
                    ..Default::default()
                })
                .with_children(|parent| {

                    let left = 9.0;
                    let mut bottom = 70.0;
                    let width: f32 = AVATAR_PORTRAIT_WIDTH;
                    let height: f32 = AVATAR_PORTRAIT_HEIGHT;
                    let font_size = 20.0;

                    let character_1_portrait_image_file_path = images::get_portrait_from_level("warrior");
                    let character_2_portrait_image_file_path = images::get_portrait_from_level("wizard");
                    let character_3_portrait_image_file_path = images::get_portrait_from_level("healer");

                    
                    parent // PLAYER BUTTON
                        .spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, character_3_portrait_image_file_path))
                        ;
                    
                    unsafe {
                        let character_name = PLAYER_THREE.name.clone();
                        let level = format!("LEVEL: {}", PLAYER_THREE.level.to_string()) ;
                        let experience = format!("EXP: {} / {}", PLAYER_THREE.experience.to_string(), skills::get_experience_required_for_next_level(PLAYER_THREE.level as u32));

                        parent.spawn_bundle(labels::construct_label(character_name.as_str(), &asset_server, left, bottom - 25.0, font_size));
                        parent.spawn_bundle(labels::construct_label(level.as_str(), &asset_server, left, bottom - 45.0, font_size));
                        parent.spawn_bundle(labels::construct_label(experience.as_str(), &asset_server, left, bottom - 65.0, font_size));
                    }

                    bottom += 230.0;

                    parent // PLAYER BUTTON
                        .spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, character_2_portrait_image_file_path))
                        .insert(OverlayMenuButtons(ButtonType::Player2))
                        ;
                    
                    unsafe {
                        let character_name = PLAYER_TWO.name.clone();
                        let level = format!("LEVEL: {}", PLAYER_TWO.level.to_string()) ;
                        let experience = format!("EXP: {} / {}", PLAYER_TWO.experience.to_string(), skills::get_experience_required_for_next_level(PLAYER_TWO.level as u32));

                        parent.spawn_bundle(labels::construct_label(character_name.as_str(), &asset_server, left, bottom - 25.0, font_size));
                        parent.spawn_bundle(labels::construct_label(level.as_str(), &asset_server, left, bottom - 45.0, font_size));
                        parent.spawn_bundle(labels::construct_label(experience.as_str(), &asset_server, left, bottom - 65.0, font_size));
                    }

                    bottom += 230.0;

                    parent // PLAYER BUTTON
                        .spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, character_1_portrait_image_file_path))
                        .insert(OverlayMenuButtons(ButtonType::Player1))
                        ;

                    unsafe {
                        let character_name = PLAYER_ONE.name.clone();
                        let level = format!("LEVEL: {}", PLAYER_ONE.level.to_string()) ;
                        let experience = format!("EXP: {} / {}", PLAYER_ONE.experience.to_string(), skills::get_experience_required_for_next_level(PLAYER_ONE.level as u32));

                        parent.spawn_bundle(labels::construct_label(character_name.as_str(), &asset_server, left, bottom - 25.0, font_size));
                        parent.spawn_bundle(labels::construct_label(level.as_str(), &asset_server, left, bottom - 45.0, font_size));
                        parent.spawn_bundle(labels::construct_label(experience.as_str(), &asset_server, left, bottom - 65.0, font_size));
                    }
                });
        });      
}

pub fn despawn_avatar_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<AvatarWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
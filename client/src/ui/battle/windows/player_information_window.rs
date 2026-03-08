
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;
use crate::ui::components::labels;
use crate::constants::images;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;

use crate::PLAYER_ONE_ACTION;
use crate::PLAYER_TWO_ACTION;
use crate::PLAYER_THREE_ACTION;

use crate::PLAYER_ONE_TARGET;
use crate::PLAYER_TWO_TARGET;
use crate::PLAYER_THREE_TARGET;



#[derive(Component)]
pub struct PlayerInformationWindow;









// ----------------------------------------------
// Function builds Player Information window

pub fn build_player_information_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {

    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(1.0), Val::Px(710.0)),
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
        .insert(Name::new("PlayerInformationWindow"))
        .insert(PlayerInformationWindow)

        .with_children(|parent| {

            let left = 9.0;
            let mut bottom = 70.0;
            let width = AVATAR_PORTRAIT_WIDTH;
            let height = AVATAR_PORTRAIT_HEIGHT;
            let font_size = 13.0;

            let character_1_portrait_image_file_path = images::get_portrait_from_level("warrior");
            let character_2_portrait_image_file_path = images::get_portrait_from_level("wizard");
            let character_3_portrait_image_file_path = images::get_portrait_from_level("healer");

            
            parent // PLAYER
                .spawn_bundle(buttons::construct_character_portrait_button( &asset_server, left, bottom, width, height, character_3_portrait_image_file_path))
                ;
            
            unsafe {
                let health = format!("HP: {} / {}", PLAYER_THREE.enhanced_stats.health, PLAYER_THREE.max_health);
                let mana = format!("MP: {} / {}", PLAYER_THREE.enhanced_stats.mana, PLAYER_THREE.max_mana);
                let stamina = format!("SP: {} / {}", PLAYER_THREE.enhanced_stats.stamina, PLAYER_THREE.max_stamina);
                let target = format!("Target: {:?}", PLAYER_THREE_TARGET.chosen_target);
                let action = format!("Action: {:?}", PLAYER_THREE_ACTION);

                parent.spawn_bundle(labels::construct_label(health.as_str(), &asset_server, left, bottom - 22.0, font_size));
                parent.spawn_bundle(labels::construct_label(mana.as_str(), &asset_server, left, bottom - 35.0, font_size));
                parent.spawn_bundle(labels::construct_label(stamina.as_str(), &asset_server, left, bottom - 48.0, font_size));
                parent.spawn_bundle(labels::construct_label(target.as_str(), &asset_server, left, bottom - 61.0, font_size));
                parent.spawn_bundle(labels::construct_label(action.as_str(), &asset_server, left, bottom - 74.0, font_size));
            }


            bottom += 230.0;

            parent // PLAYER
                .spawn_bundle(buttons::construct_character_portrait_button( &asset_server, left, bottom, width, height, character_2_portrait_image_file_path))
                ;
            
            unsafe {
                let health = format!("HP: {} / {}", PLAYER_TWO.enhanced_stats.health, PLAYER_TWO.max_health);
                let mana = format!("MP: {} / {}", PLAYER_TWO.enhanced_stats.mana, PLAYER_TWO.max_mana);
                let stamina = format!("SP: {} / {}", PLAYER_TWO.enhanced_stats.stamina, PLAYER_TWO.max_stamina);
                let target = format!("Target: {:?}", PLAYER_TWO_TARGET.chosen_target);
                let action = format!("Action: {:?}", PLAYER_TWO_ACTION);

                parent.spawn_bundle(labels::construct_label(health.as_str(), &asset_server, left, bottom - 25.0, font_size));
                parent.spawn_bundle(labels::construct_label(mana.as_str(), &asset_server, left, bottom - 38.0, font_size));
                parent.spawn_bundle(labels::construct_label(stamina.as_str(), &asset_server, left, bottom - 51.0, font_size));
                parent.spawn_bundle(labels::construct_label(target.as_str(), &asset_server, left, bottom - 64.0, font_size));
                parent.spawn_bundle(labels::construct_label(action.as_str(), &asset_server, left, bottom - 77.0, font_size));
            }
            

            

            bottom += 230.0;

            parent // PLAYER
                .spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, character_1_portrait_image_file_path))
                ;

            unsafe {
                let health = format!("HP: {} / {}", PLAYER_ONE.enhanced_stats.health, PLAYER_ONE.max_health);
                let mana = format!("MP: {} / {}", PLAYER_ONE.enhanced_stats.mana, PLAYER_ONE.max_mana);
                let stamina = format!("SP: {} / {}", PLAYER_ONE.enhanced_stats.stamina, PLAYER_ONE.max_stamina);
                let target = format!("Target: {:?}", PLAYER_ONE_TARGET.chosen_target);
                let action = format!("Action: {:?}", PLAYER_ONE_ACTION);

                parent.spawn_bundle(labels::construct_label(health.as_str(), &asset_server, left, bottom - 25.0, font_size));
                parent.spawn_bundle(labels::construct_label(mana.as_str(), &asset_server, left, bottom - 38.0, font_size));
                parent.spawn_bundle(labels::construct_label(stamina.as_str(), &asset_server, left, bottom - 51.0, font_size));
                parent.spawn_bundle(labels::construct_label(target.as_str(), &asset_server, left, bottom - 64.0, font_size));
                parent.spawn_bundle(labels::construct_label(action.as_str(), &asset_server, left, bottom - 77.0, font_size));
            }
        });    
}

pub fn despawn_player_information_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<PlayerInformationWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
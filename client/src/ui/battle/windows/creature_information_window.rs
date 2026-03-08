
use bevy::prelude::*;
use crate::ui::ui_constants::*;

use crate::ui::components::buttons;
use crate::ui::components::labels;

use crate::constants::images;

use crate::CREATURE_ONE;
use crate::CREATURE_TWO;
use crate::CREATURE_THREE;

use crate::CREATURE_ONE_ACTION;
use crate::CREATURE_TWO_ACTION;
use crate::CREATURE_THREE_ACTION;

use crate::CREATURE_ONE_TARGET;
use crate::CREATURE_TWO_TARGET;
use crate::CREATURE_THREE_TARGET;






#[derive(Component)]
pub struct CreatureInformationWindow;










// ----------------------------------------------
// Function builds Creature Information window

pub fn build_creature_information_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {

    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(1.0), Val::Px(75.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT + STATISTICS_PANEL_HEIGHT - 50.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("CreatureInformationWindow"))
        .insert(CreatureInformationWindow)


        // .with_children(|parent| {

            // // Equipment Panel: Fill background
            // parent  
            //     .spawn_bundle(NodeBundle {
            //         style: Style {
            //             size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
            //             ..Default::default()
            //         },
            //         color: Color::rgb(0.2, 0.2, 0.2).into(),
            //         ..Default::default()
            //     })
                    
                .with_children(|parent| {

                    let mut left = 5.0;
                    let bottom = 5.0;
                    let width = BATTLE_CREATURE_PORTRAIT_WIDTH;
                    let height = BATTLE_CREATURE_PORTRAIT_HEIGHT;
                    let font_size = 13.0;

                    unsafe {

                        let mut creature_portrait = images::get_creature_portrait(&CREATURE_ONE);
                    
                        parent // CREATURE
                            .spawn_bundle(buttons::construct_character_portrait_button( &asset_server, left, bottom, width, height, creature_portrait.as_str()))
                        ;

                        
                        let health = format!("HP: {} / {}", CREATURE_ONE.enhanced_stats.health, CREATURE_ONE.max_health);
                        let mana = format!("MP: {} / {}", CREATURE_ONE.enhanced_stats.mana, CREATURE_ONE.max_mana);
                        let stamina = format!("SP: {} / {}", CREATURE_ONE.enhanced_stats.stamina, CREATURE_ONE.max_stamina);
                        let target = format!("Target: {:?}", CREATURE_ONE_TARGET.chosen_target);
                        let action = format!("Action: {:?}", CREATURE_ONE_ACTION);

                        parent.spawn_bundle(labels::construct_label(health.as_str(), &asset_server, left + 110.0 , bottom + 80.0 - 22.0, font_size));
                        parent.spawn_bundle(labels::construct_label(mana.as_str(), &asset_server, left + 110.0, bottom + 80.0- 35.0, font_size));
                        parent.spawn_bundle(labels::construct_label(stamina.as_str(), &asset_server, left + 110.0, bottom + 80.0- 48.0, font_size));
                        parent.spawn_bundle(labels::construct_label(target.as_str(), &asset_server, left + 110.0, bottom + 80.0- 61.0, font_size));
                        parent.spawn_bundle(labels::construct_label(action.as_str(), &asset_server, left + 110.0, bottom + 80.0- 74.0, font_size));
                    

                    

                        left += 280.0;

                        creature_portrait = images::get_creature_portrait(&CREATURE_TWO);
                    
                        parent // CREATURE
                            .spawn_bundle(buttons::construct_character_portrait_button( &asset_server, left, bottom, width, height, creature_portrait.as_str()))
                        ;
                    

                        let health = format!("HP: {} / {}", CREATURE_TWO.enhanced_stats.health, CREATURE_TWO.max_health);
                        let mana = format!("MP: {} / {}", CREATURE_TWO.enhanced_stats.mana, CREATURE_TWO.max_mana);
                        let stamina = format!("SP: {} / {}", CREATURE_TWO.enhanced_stats.stamina, CREATURE_TWO.max_stamina);
                        let target = format!("Target: {:?}", CREATURE_TWO_TARGET.chosen_target);
                        let action = format!("Action: {:?}", CREATURE_TWO_ACTION);

                        parent.spawn_bundle(labels::construct_label(health.as_str(), &asset_server, left + 110.0 , bottom + 80.0 - 22.0, font_size));
                        parent.spawn_bundle(labels::construct_label(mana.as_str(), &asset_server, left + 110.0, bottom + 80.0- 35.0, font_size));
                        parent.spawn_bundle(labels::construct_label(stamina.as_str(), &asset_server, left + 110.0, bottom + 80.0- 48.0, font_size));
                        parent.spawn_bundle(labels::construct_label(target.as_str(), &asset_server, left + 110.0, bottom + 80.0- 61.0, font_size));
                        parent.spawn_bundle(labels::construct_label(action.as_str(), &asset_server, left + 110.0, bottom + 80.0- 74.0, font_size));
                    

                    

                        left += 280.0;

                        creature_portrait = images::get_creature_portrait(&CREATURE_THREE);
                    
                        parent // CREATURE
                            .spawn_bundle(buttons::construct_character_portrait_button( &asset_server, left, bottom, width, height, creature_portrait.as_str()))
                            ;

                    
                        let health = format!("HP: {} / {}", CREATURE_THREE.enhanced_stats.health, CREATURE_THREE.max_health);
                        let mana = format!("MP: {} / {}", CREATURE_THREE.enhanced_stats.mana, CREATURE_THREE.max_mana);
                        let stamina = format!("SP: {} / {}", CREATURE_THREE.enhanced_stats.stamina, CREATURE_THREE.max_stamina);
                        let target = format!("Target: {:?}", CREATURE_THREE_TARGET.chosen_target);
                        let action = format!("Action: {:?}", CREATURE_THREE_ACTION);

                        parent.spawn_bundle(labels::construct_label(health.as_str(), &asset_server, left + 110.0 , bottom + 80.0 - 22.0, font_size));
                        parent.spawn_bundle(labels::construct_label(mana.as_str(), &asset_server, left + 110.0, bottom + 80.0- 35.0, font_size));
                        parent.spawn_bundle(labels::construct_label(stamina.as_str(), &asset_server, left + 110.0, bottom + 80.0- 48.0, font_size));
                        parent.spawn_bundle(labels::construct_label(target.as_str(), &asset_server, left + 110.0, bottom + 80.0- 61.0, font_size));
                        parent.spawn_bundle(labels::construct_label(action.as_str(), &asset_server, left + 110.0, bottom + 80.0- 74.0, font_size));
                    }

                    
                });
    // });      
}

pub fn despawn_creature_information_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<CreatureInformationWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
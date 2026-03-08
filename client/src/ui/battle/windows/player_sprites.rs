
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;
use serde::Deserialize;
use serde::Serialize;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;

use crate::battle::battle_ui::IdleCounter;
use crate::battle::battle_ui::PlayerSelected;

use crate::animation;

use crate::generators::creature_generator;

use crate::battle::battle_system::TargetType;





use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;

use crate::CREATURE_ONE;
use crate::CREATURE_TWO;
use crate::CREATURE_THREE;

use crate::PLAYER_ONE_TARGET;
use crate::PLAYER_TWO_TARGET;
use crate::PLAYER_THREE_TARGET;




#[derive(Component, Reflect, Inspectable)]
pub struct CharacterTypeCollection( pub CharacterType );

#[derive(PartialEq, Copy, Clone, Reflect, Inspectable, Debug, Serialize, Deserialize, Eq, Hash)]
pub enum CharacterType {
    Player1,
    Player2,
    Player3,
    Creature1,
    Creature2,
    Creature3,
    None
}

#[derive(Component)]
pub struct BattleWindowPlayerSprites (u32);








pub fn build_player_sprites_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    idle_counter_state: Res<State<IdleCounter>>,
    mut sprite_query: Query<(Entity, &BattleWindowPlayerSprites), With<BattleWindowPlayerSprites>>,
    selected_player_state: ResMut<State<PlayerSelected>>
) {
    let selected_player = selected_player_state.current().clone();

    let idle_count: u32 = idle_counter_state.current().clone().0;
    
    // despawn sprites that were created the round before last (i.e. two rounds ago). NOTE: If you delete the previous sprites (idle_count -1) you get flickering, so to always keep a sprite on the screen you have to print 003, delete 001 and keep 002 untouched, and so on.
    if idle_count >= 2 {
        let previous_idle_count:u32 = idle_count -2 ;
        
        for (entity, sprite) in sprite_query.iter_mut(){
            
            let embedded_idle_count = sprite.0;

            if embedded_idle_count <= previous_idle_count {
                commands.entity(entity).despawn_recursive();
            }       
        }
    }

    let number_of_idle_animations: u32= 18;
    let image_reference_number: u32 = idle_count % number_of_idle_animations;
    

    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(0.0), Val::Px(0.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("BattleWindowPlayerSprites"))
        .insert(BattleWindowPlayerSprites (idle_count) )


        .with_children(|parent| {

            // Fill background for battle window 
            parent 
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .with_children(|parent| {


                    let mut players_left = PLAYER_ANIMATION_PLACEMENT_LEFT;
                    let mut creatures_left = CREATURE_ANIMATION_PLACEMENT_LEFT;

                    
                    unsafe {

                        // get the sprite style based on the players level
                        let player_1_sprite_style = animation::get_sprite_scaling_for_player_1(&PLAYER_ONE);
                        let player_2_sprite_style = animation::get_sprite_scaling_for_player_2(&PLAYER_TWO);
                        let player_3_sprite_style = animation::get_sprite_scaling_for_player_3(&PLAYER_THREE);

                        // get the image resize values of the player sprites image relative to player level and speciality type
                        let player_1_scaling = animation::get_sprite_scaling(&PLAYER_ONE);
                        let player_2_scaling = animation::get_sprite_scaling(&PLAYER_TWO);
                        let player_3_scaling = animation::get_sprite_scaling(&PLAYER_THREE);
                        let creature_1_scaling = animation::get_sprite_scaling(&CREATURE_ONE);
                        let creature_2_scaling = animation::get_sprite_scaling(&CREATURE_TWO);
                        let creature_3_scaling = animation::get_sprite_scaling(&CREATURE_THREE);


                        // choose the animation image based on idle_count
                        let player_1_image: String = match image_reference_number {
                            0..=9 => "animations/players/warrior/Paladin_".to_owned() + player_1_sprite_style.as_str() + "/PNG/PNG Sequences/Idle/Idle_00" + image_reference_number.to_string().as_str() + ".png",
                            10..=18 => "animations/players/warrior/Paladin_".to_owned() + player_1_sprite_style.as_str() + "/PNG/PNG Sequences/Idle/Idle_0" + image_reference_number.to_string().as_str() + ".png",
                            _ => {
                                println!("idle counter went beyond 18 in build_battle_window()");
                                "animations/players/warrior/warrior/Paladin_".to_owned() + player_1_sprite_style.as_str() + "/PNG/PNG Sequences/Idle/Idle_000.png"
                            }
                        };

                        let player_2_image: String = match image_reference_number {
                            0..=9 => "animations/players/mage/Elementals_".to_owned() + player_2_sprite_style.as_str() + "/PNG/PNG Sequences/Idle/Idle_00" + image_reference_number.to_string().as_str() + ".png",
                            10..=18 => "animations/players/mage/Elementals_".to_owned() + player_2_sprite_style.as_str() + "/PNG/PNG Sequences/Idle/Idle_0" + image_reference_number.to_string().as_str() + ".png",
                            _ => {
                                println!("idle counter went beyond 18 in build_battle_window()");
                                "animations/players/mage/Elementals_".to_owned() + player_2_sprite_style.as_str() + "/PNG/PNG Sequences/Idle/Idle_000.png"
                            }
                        };

                        let player_3_image: String = match image_reference_number {
                            0..=9 => "animations/players/healer/Priest_".to_owned() + player_3_sprite_style.as_str() + "/PNG/PNG Sequences/Idle/Idle_00" + image_reference_number.to_string().as_str() + ".png",
                            10..=18 => "animations/players/healer/Priest_".to_owned() + player_3_sprite_style.as_str() + "/PNG/PNG Sequences/Idle/Idle_0" + image_reference_number.to_string().as_str() + ".png",
                            _ => {
                                println!("idle counter went beyond 18 in build_battle_window()");
                                "animations/players/healer/Priest_".to_owned() + player_3_sprite_style.as_str() + "/PNG/PNG Sequences/Idle/Idle_000.png"
                            }
                        };
    
                        // ----------------------------------------------------
                        // -------- PLAYER 1
                        // ----------------------------------------------------
    
                        parent
                                .spawn_bundle(buttons::build_player_sprite(&asset_server, players_left, PLAYER_ANIMATION_PLACEMENT_BOTTOM, &player_1_image, player_1_scaling))
                                .with_children(|parent| {
                                    parent.spawn_bundle(buttons::construct_button_text_with_bottom("P1", &asset_server, 140.0));
                                })
                                .insert(CharacterTypeCollection(CharacterType::Player1))
                                ;
                        if selected_player == PlayerSelected::Player1 {
                            parent
                                .spawn_bundle(buttons::build_battle_window_arrow(&asset_server, players_left + 50.0, PLAYER_ANIMATION_PLACEMENT_BOTTOM - 40.0, "arrows/arrow-player.png"))
                                ;
                        }
                        
                        players_left += CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER;


                        // ----------------------------------------------------
                        // -------- PLAYER 2
                        // ----------------------------------------------------
                            
                        parent
                            .spawn_bundle(buttons::build_player_sprite(&asset_server, players_left, PLAYER_ANIMATION_PLACEMENT_BOTTOM, &player_2_image, player_2_scaling))
                            .with_children(|parent| {
                                parent.spawn_bundle(buttons::construct_button_text_with_bottom("P2", &asset_server, 140.0));
                            })
                            .insert(CharacterTypeCollection(CharacterType::Player2))
                            ;

                        if selected_player == PlayerSelected::Player2 {
                            parent
                                .spawn_bundle(buttons::build_battle_window_arrow(&asset_server, players_left + 50.0, PLAYER_ANIMATION_PLACEMENT_BOTTOM - 40.0, "arrows/arrow-player.png"))
                                ;
                        }

                        players_left += CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER;


                        // ----------------------------------------------------
                        // -------- PLAYER 3
                        // ----------------------------------------------------
                            
                        parent
                            .spawn_bundle(buttons::build_player_sprite(&asset_server, players_left, PLAYER_ANIMATION_PLACEMENT_BOTTOM, &player_3_image, player_3_scaling))
                            .with_children(|parent| {
                                parent.spawn_bundle(buttons::construct_button_text_with_bottom("P3", &asset_server, 140.0));
                            })
                            .insert(CharacterTypeCollection(CharacterType::Player2))
                            ;

                        if selected_player == PlayerSelected::Player3 {
                            parent
                                .spawn_bundle(buttons::build_battle_window_arrow(&asset_server, players_left + 50.0, PLAYER_ANIMATION_PLACEMENT_BOTTOM - 40.0, "arrows/arrow-player.png"))
                                ;
                        }



                        let creature_1_name: &str = creature_generator::get_sprite_name_from_player_name(CREATURE_ONE.name.clone());
                        let creature_2_name: &str = creature_generator::get_sprite_name_from_player_name(CREATURE_TWO.name.clone());
                        let creature_3_name: &str = creature_generator::get_sprite_name_from_player_name(CREATURE_THREE.name.clone());

                        let creature_1_soul = creature_generator::convert_soul_type_to_string(CREATURE_ONE.soul.clone());
                        let creature_2_soul = creature_generator::convert_soul_type_to_string(CREATURE_TWO.soul.clone());
                        let creature_3_soul = creature_generator::convert_soul_type_to_string(CREATURE_THREE.soul.clone());


                        let creature_1_label = "Lvl: ".to_owned() + CREATURE_ONE.level.to_string().as_str() + " | " + creature_generator::create_user_friendly_creature_name(CREATURE_ONE.name.clone()).as_str();
                        let creature_2_label = "Lvl: ".to_owned() + CREATURE_TWO.level.to_string().as_str() + " | " + creature_generator::create_user_friendly_creature_name(CREATURE_TWO.name.clone()).as_str();
                        let creature_3_label = "Lvl: ".to_owned() + CREATURE_THREE.level.to_string().as_str() + " | " + creature_generator::create_user_friendly_creature_name(CREATURE_THREE.name.clone()).as_str();


                        let creature_1_image: String = match image_reference_number {
                            0..=9 => "animations/creatures/".to_owned() + creature_1_soul.as_str() + "/" + creature_1_name + "/PNG/PNG Sequences/Idle/Idle_00" + image_reference_number.to_string().as_str() + ".png",
                            10..=18 => "animations/creatures/".to_owned() + creature_1_soul.as_str() + "/" + creature_1_name + "/PNG/PNG Sequences/Idle/Idle_0" + image_reference_number.to_string().as_str() + ".png",
                            _ => {
                                println!("idle counter went beyond 18 in build_battle_window()");
                                "animations/creatures/".to_owned() + creature_1_soul.as_str() + "/" + creature_1_name + "/PNG/PNG Sequences/Idle/Idle_000.png"
                            }
                        };

                        let creature_2_image: String = match image_reference_number {
                            0..=9 => "animations/creatures/".to_owned() + creature_2_soul.as_str() + "/" + creature_2_name + "/PNG/PNG Sequences/Idle/Idle_00" + image_reference_number.to_string().as_str() + ".png",
                            10..=18 => "animations/creatures/".to_owned() + creature_2_soul.as_str() + "/" + creature_2_name + "/PNG/PNG Sequences/Idle/Idle_0" + image_reference_number.to_string().as_str() + ".png",
                            _ => {
                                println!("idle counter went beyond 18 in build_battle_window()");
                                "animations/creatures/".to_owned() + creature_2_soul.as_str() + "/" + creature_2_name + "/PNG/PNG Sequences/Idle/Idle_000.png"
                            }
                        };

                        let creature_3_image: String = match image_reference_number {
                            0..=9 => "animations/creatures/".to_owned() + creature_3_soul.as_str() + "/" + creature_3_name + "/PNG/PNG Sequences/Idle/Idle_00" + image_reference_number.to_string().as_str() + ".png",
                            10..=18 => "animations/creatures/".to_owned() + creature_3_soul.as_str() + "/" + creature_3_name + "/PNG/PNG Sequences/Idle/Idle_0" + image_reference_number.to_string().as_str() + ".png",
                            _ => {
                                println!("idle counter went beyond 18 in build_battle_window()");
                                "animations/creatures/".to_owned() + creature_3_soul.as_str() + "/" + creature_3_name + "/PNG/PNG Sequences/Idle/Idle_000.png"
                            }
                        };
                        

                        // ----------------------------------------------------
                        // -------- CREATURE 1
                        // ----------------------------------------------------

                        parent 
                            .spawn_bundle(buttons::build_player_sprite(&asset_server, creatures_left, CREATURE_ANIMATION_PLACEMENT_BOTTOM, &creature_1_image, creature_1_scaling))
                            .with_children(|parent| {
                                parent.spawn_bundle(buttons::construct_button_text_with_bottom(&creature_1_label, &asset_server, 140.0));
                            })
                            .insert(CharacterTypeCollection(CharacterType::Creature1))
                            ;
                        
                        if PLAYER_ONE_TARGET.chosen_target == TargetType::Creature1 {
                            parent
                                .spawn_bundle(buttons::build_battle_window_arrow(&asset_server, creatures_left + 50.0, CREATURE_ANIMATION_PLACEMENT_BOTTOM + 150.0, "arrows/arrow-enemy-for-player-1.png"))
                                ;
                        } else if PLAYER_TWO_TARGET.chosen_target == TargetType::Creature1 {
                            parent
                                .spawn_bundle(buttons::build_battle_window_arrow(&asset_server, creatures_left + 50.0, CREATURE_ANIMATION_PLACEMENT_BOTTOM + 150.0, "arrows/arrow-enemy-for-player-2.png"))
                                ;
                        } else if PLAYER_THREE_TARGET.chosen_target == TargetType::Creature1 {
                            parent
                                .spawn_bundle(buttons::build_battle_window_arrow(&asset_server, creatures_left + 50.0, CREATURE_ANIMATION_PLACEMENT_BOTTOM + 150.0, "arrows/arrow-enemy-for-player-3.png"))
                                ;
                        }

                        creatures_left += CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER;
                        

                        // ----------------------------------------------------
                        // -------- CREATURE 2
                        // ----------------------------------------------------
                            
                        parent 
                            .spawn_bundle(buttons::build_player_sprite(&asset_server, creatures_left, CREATURE_ANIMATION_PLACEMENT_BOTTOM, &creature_2_image, creature_2_scaling))
                            .with_children(|parent| {
                                parent.spawn_bundle(buttons::construct_button_text_with_bottom(&creature_2_label, &asset_server, 140.0));
                            })
                            .insert(CharacterTypeCollection(CharacterType::Creature2))
                            ;
                    
                        if PLAYER_ONE_TARGET.chosen_target == TargetType::Creature2 {
                            parent
                                .spawn_bundle(buttons::build_battle_window_arrow(&asset_server, creatures_left + 50.0, CREATURE_ANIMATION_PLACEMENT_BOTTOM + 150.0, "arrows/arrow-enemy-for-player-1.png"))
                                ;
                        } else if PLAYER_TWO_TARGET.chosen_target == TargetType::Creature2 {
                            parent
                                .spawn_bundle(buttons::build_battle_window_arrow(&asset_server, creatures_left + 50.0, CREATURE_ANIMATION_PLACEMENT_BOTTOM + 150.0, "arrows/arrow-enemy-for-player-2.png"))
                                ;
                        } else if PLAYER_THREE_TARGET.chosen_target == TargetType::Creature2 {
                            parent
                                .spawn_bundle(buttons::build_battle_window_arrow(&asset_server, creatures_left + 50.0, CREATURE_ANIMATION_PLACEMENT_BOTTOM + 150.0, "arrows/arrow-enemy-for-player-3.png"))
                                ;
                        }
                        
                        creatures_left += CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER;
                        

                        // ----------------------------------------------------
                        // -------- CREATURE 3
                        // ----------------------------------------------------
                        
                        parent
                            .spawn_bundle(buttons::build_player_sprite(&asset_server, creatures_left, CREATURE_ANIMATION_PLACEMENT_BOTTOM, &creature_3_image, creature_3_scaling))
                            .with_children(|parent| {
                                parent.spawn_bundle(buttons::construct_button_text_with_bottom(&creature_3_label, &asset_server, 140.0));
                            })
                            .insert(CharacterTypeCollection(CharacterType::Creature3))
                            ;

                        if PLAYER_ONE_TARGET.chosen_target == TargetType::Creature3 {
                            parent
                                .spawn_bundle(buttons::build_battle_window_arrow(&asset_server, creatures_left + 50.0, CREATURE_ANIMATION_PLACEMENT_BOTTOM + 150.0, "arrows/arrow-enemy-for-player-1.png"))
                                ;
                        } else if PLAYER_TWO_TARGET.chosen_target == TargetType::Creature3 {
                            parent
                                .spawn_bundle(buttons::build_battle_window_arrow(&asset_server, creatures_left + 50.0, CREATURE_ANIMATION_PLACEMENT_BOTTOM + 150.0, "arrows/arrow-enemy-for-player-2.png"))
                                ;
                        } else if PLAYER_THREE_TARGET.chosen_target == TargetType::Creature3 {
                            parent
                                .spawn_bundle(buttons::build_battle_window_arrow(&asset_server, creatures_left + 50.0, CREATURE_ANIMATION_PLACEMENT_BOTTOM + 150.0, "arrows/arrow-enemy-for-player-3.png"))
                                ;
                        }
                    }
                })
                ;
        });    
}

pub fn despawn_player_sprites_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<BattleWindowPlayerSprites>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
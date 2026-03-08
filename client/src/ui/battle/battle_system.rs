use rand::Rng;
use std::thread;
use std::sync::{Arc,Mutex};
use std::time::Duration;
use serde::{Serialize, Deserialize};

use crate::ui::inventory::inventory_logic::Inventory;
use crate::spellbook::SpellBook;
use crate::runebook::RuneBook;
use crate::Action;
use crate::load;
use crate::constants::aggro::AggroCounter;
use crate::constants::{aggro, creature_spawner};
use crate::animation;
use crate::ui::battle::windows::player_sprites::CharacterType;
use crate::generators::creature_generator;
use crate::take_turn;
use crate::take_turn_on_self;
use crate::check_deaths;
use crate::determine_battle_intelligence;
use crate::battle::battle_feed::Colour;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;
use crate::CREATURE_ONE;
use crate::CREATURE_TWO;
use crate::CREATURE_THREE;

use crate::PLAYER_ONE_SPELLBOOK;
use crate::PLAYER_TWO_SPELLBOOK;
use crate::PLAYER_THREE_SPELLBOOK;

use crate::PLAYER_ONE_RUNEBOOK;
use crate::PLAYER_TWO_RUNEBOOK;
use crate::PLAYER_THREE_RUNEBOOK;

use crate::CREATURE_ONE_ACTION;
use crate::CREATURE_TWO_ACTION;
use crate::CREATURE_THREE_ACTION;

use crate::PLAYER_ONE_TARGET;
use crate::PLAYER_TWO_TARGET;
use crate::PLAYER_THREE_TARGET;
use crate::CREATURE_ONE_TARGET;
use crate::CREATURE_TWO_TARGET;
use crate::CREATURE_THREE_TARGET;

use crate::USER_FRIENDLY_ACTOR_NAME;
use crate::USER_FRIENDLY_TARGET_NAME;

use crate::ACTIVE_ACTION_SPRITES;

use crate::OVERWORLD_ZONE;

use crate::END_OF_BATTLE;

use crate::CREATURE_ONE_IS_A_WARLORD;
use crate::CREATURE_TWO_IS_A_WARLORD;
use crate::CREATURE_THREE_IS_A_WARLORD;

use crate::FEED;



#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq, Hash)]
pub struct Target {
    pub chosen_target: TargetType,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq, Hash)]
pub enum TargetType {
    Player1,
    Player2,
    Player3,
    Creature1,
    Creature2,
    Creature3,
    None
}


fn choose_target(creature_number: u32, aggro_counter: &AggroCounter) -> u32 {

    let target_player:u32 = match creature_number {
        1 => {
            if aggro_counter.creature_1_player_1 > aggro_counter.creature_1_player_2 {
                if aggro_counter.creature_1_player_1 > aggro_counter.creature_1_player_3 {
                    1
                } else {
                    3
                }

            } else {
                if aggro_counter.creature_1_player_2 > aggro_counter.creature_1_player_3 {
                    2
                } else {
                    3
                }
            }
        }
        2 => {
            if aggro_counter.creature_1_player_1 > aggro_counter.creature_1_player_2 {
                if aggro_counter.creature_1_player_1 > aggro_counter.creature_1_player_3 {
                    1
                } else {
                    3
                }

            } else {
                if aggro_counter.creature_1_player_2 > aggro_counter.creature_1_player_3 {
                    2
                } else {
                    3
                }
            }
        }
        3 => {
            if aggro_counter.creature_1_player_1 > aggro_counter.creature_1_player_2 {
                if aggro_counter.creature_1_player_1 > aggro_counter.creature_1_player_3 {
                    1
                } else {
                    3
                }

            } else {
                if aggro_counter.creature_1_player_2 > aggro_counter.creature_1_player_3 {
                    2
                } else {
                    3
                }
            }
        }
        _ => 0,
    };

    target_player
    
}


pub unsafe fn load_battle() {
    
    let inventory_01: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");

    CREATURE_ONE = creature_spawner::spawn_creature(&OVERWORLD_ZONE, &CREATURE_ONE_IS_A_WARLORD);
    CREATURE_TWO = creature_spawner::spawn_creature(&OVERWORLD_ZONE, &CREATURE_TWO_IS_A_WARLORD);
    CREATURE_THREE = creature_spawner::spawn_creature(&OVERWORLD_ZONE, &CREATURE_THREE_IS_A_WARLORD);

    // CREATURE_ONE = load::load_saved_player("/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/aquatic/Archer_3.json");
    // CREATURE_TWO = load::load_saved_player("/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/aquatic/Archer_3.json");
    // CREATURE_THREE = load::load_saved_player("/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/aquatic/Archer_3.json");

    CREATURE_ONE.action = Action::None;
    CREATURE_TWO.action = Action::None;
    CREATURE_THREE.action = Action::None;

    CREATURE_ONE_ACTION = Action::None;
    CREATURE_TWO_ACTION = Action::None;
    CREATURE_THREE_ACTION = Action::None;

    CREATURE_ONE.character_type = CharacterType::Creature1;
    CREATURE_TWO.character_type = CharacterType::Creature2;
    CREATURE_THREE.character_type = CharacterType::Creature3;


    let boss_inventory_01: Inventory = load::_load_new_inventory();

    let creature_spellbook_01: SpellBook = load::load_creature_spellbook();
    let creature_runebook_01: RuneBook = load::load_creature_runebook();

    let boss_spellbook = Arc::new(Mutex::new(creature_spellbook_01));
    let boss_runebook = Arc::new(Mutex::new(creature_runebook_01));

    // -------------------------------------------------

    // set atomic references
    let boss = Arc::new(Mutex::new(&mut CREATURE_ONE));
    let boss_1 = Arc::clone(&boss);
    let boss_check_death = Arc::clone(&boss);
    let boss_effects = Arc::clone(&boss);
    let creature_1_is_creature_2s_target = Arc::clone(&boss);
    let creature_1_is_creature_3s_target = Arc::clone(&boss);

    let boss_2 = Arc::new(Mutex::new(&mut CREATURE_TWO));
    let boss_2_check_death = Arc::clone(&boss_2);
    let boss_2_effects = Arc::clone(&boss_2);
    let creature_2_is_creature_1s_target = Arc::clone(&boss_2);
    let creature_2_is_creature_3s_target = Arc::clone(&boss_2);

    let boss_3 = Arc::new(Mutex::new(&mut CREATURE_THREE));
    let boss_3_check_death = Arc::clone(&boss_3);
    let boss_3_effects = Arc::clone(&boss_3);
    let creature_3_is_creature_1s_target = Arc::clone(&boss_3);
    let creature_3_is_creature_2s_target = Arc::clone(&boss_3);

    let boss_inventory = Arc::new(Mutex::new(boss_inventory_01));
    let boss_1_inventory = Arc::clone(&boss_inventory);
    let boss_2_inventory = Arc::clone(&boss_inventory);
    let boss_3_inventory = Arc::clone(&boss_inventory);

    // -------------------------------------------------

    let player_1 = Arc::new(Mutex::new(&mut PLAYER_ONE));
    let player_1_turn = Arc::clone(&player_1);
    let player_1_experience = Arc::clone(&player_1);
    let player_1_check_death = Arc::clone(&player_1);
    let player_1_is_player_2s_target = Arc::clone(&player_1);
    let player_1_is_player_3s_target = Arc::clone(&player_1);
    let player_1_creature_1s_target = Arc::clone(&player_1);
    let player_1_creature_2s_target = Arc::clone(&player_1);
    let player_1_creature_3s_target = Arc::clone(&player_1);
    let player_1_effects = Arc::clone(&player_1);
    
    let player_2 = Arc::new(Mutex::new(&mut PLAYER_TWO));
    let player_2_turn = Arc::clone(&player_2);
    let player_2_experience = Arc::clone(&player_2);
    let player_2_check_death = Arc::clone(&player_2);
    let player_2_is_player_1s_target = Arc::clone(&player_2);
    let player_2_is_player_3s_target = Arc::clone(&player_2);
    let player_2_creature_1s_target = Arc::clone(&player_2);
    let player_2_creature_2s_target = Arc::clone(&player_2);
    let player_2_creature_3s_target = Arc::clone(&player_2);
    let player_2_effects = Arc::clone(&player_2);

    let player_3 = Arc::new(Mutex::new(&mut PLAYER_THREE));
    let player_3_turn = Arc::clone(&player_3);
    let player_3_experience = Arc::clone(&player_3);
    let player_3_check_death = Arc::clone(&player_3);
    let player_3_is_player_1s_target = Arc::clone(&player_3);
    let player_3_is_player_2s_target = Arc::clone(&player_3);
    let player_3_creature_1s_target = Arc::clone(&player_3);
    let player_3_creature_2s_target = Arc::clone(&player_3);
    let player_3_creature_3s_target = Arc::clone(&player_3);
    let player_3_effects = Arc::clone(&player_3);

    // -------------------------------------------------

    let inventory = Arc::new(Mutex::new(inventory_01));
    let inventory_player_1_turn = Arc::clone(&inventory);
    let inventory_player_2_turn = Arc::clone(&inventory);
    let inventory_player_3_turn = Arc::clone(&inventory);
    let inventory_player_1_check_death = Arc::clone(&inventory);
    let inventory_player_2_check_death = Arc::clone(&inventory);
    let inventory_player_3_check_death = Arc::clone(&inventory);

    let spellbook_player_1 = Arc::new(Mutex::new(PLAYER_ONE_SPELLBOOK.clone()));
    let spellbook_player_2 = Arc::new(Mutex::new(PLAYER_TWO_SPELLBOOK.clone()));
    let spellbook_player_3 = Arc::new(Mutex::new(PLAYER_THREE_SPELLBOOK.clone()));

    let runebook_player_1 = Arc::new(Mutex::new(PLAYER_ONE_RUNEBOOK.clone()));
    let runebook_player_2 = Arc::new(Mutex::new(PLAYER_TWO_RUNEBOOK.clone()));
    let runebook_player_3 = Arc::new(Mutex::new(PLAYER_THREE_RUNEBOOK.clone()));

    // -------------------------------------------------

    let active_action_sprites_mutex = Arc::new(Mutex::new(&mut ACTIVE_ACTION_SPRITES));
    let active_action_sprites_mutex_in_action_thread = Arc::clone(&active_action_sprites_mutex);
    let active_action_sprites_mutex_in_pop_sprites_thread = Arc::clone(&active_action_sprites_mutex);

    // -------------------------------------------------

    let _actions_thread = thread::spawn(move || {

        let mut aggro_counter: AggroCounter = AggroCounter::new();

        let mut count: u32 = 1;

        while !END_OF_BATTLE {
            
            println!("{}, {}", count.to_string(), "actions still running..."); 
            count += 1;

            let spellbook_player_1 = spellbook_player_1.lock().unwrap();
            let spellbook_player_2 = spellbook_player_2.lock().unwrap();
            let spellbook_player_3 = spellbook_player_3.lock().unwrap();

            let runebook_player_1 = runebook_player_1.lock().unwrap();
            let runebook_player_2 = runebook_player_2.lock().unwrap();
            let runebook_player_3 = runebook_player_3.lock().unwrap();

            let boss_spellbook = boss_spellbook.lock().unwrap();
            let boss_runebook = boss_runebook.lock().unwrap();

            let mut active_action_sprites = active_action_sprites_mutex_in_action_thread.lock().unwrap();


            // ----------------------------------------------------
            // -------- PLAYER 1
            // ----------------------------------------------------

            USER_FRIENDLY_ACTOR_NAME = creature_generator::create_user_friendly_creature_name( PLAYER_ONE.name.clone() );

            // check for no creature selected
            if PLAYER_ONE_TARGET.chosen_target != TargetType::None {
                
                let player = player_1_turn.lock().unwrap();

                let inventory = inventory_player_1_turn.lock().unwrap();


                // check for confusion
                if PLAYER_ONE.check_confuse() {
                    randomise_target(CharacterType::Player1);
                }


                // player does action
                if PLAYER_ONE_TARGET.chosen_target == TargetType::Player1 {
                    
                    // increment aggro counter
                    aggro_counter = aggro::update_aggro_counter(aggro_counter, player.clone(), player.clone());

                    USER_FRIENDLY_TARGET_NAME = creature_generator::create_user_friendly_creature_name( PLAYER_ONE.name.clone() );

                    take_turn_on_self::take_turn_on_self(player, &spellbook_player_1, &runebook_player_1, inventory, &mut active_action_sprites);

                    // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------
                    let player = player_1_turn.lock().unwrap();
                    // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------

                    check_deaths::check_death_of_player( player );


                } else {
                    let target = match PLAYER_ONE_TARGET.chosen_target {
                        // TargetType::Player1 =>                                               // NOTE: This condition is already caught by the above if statement. ALSO NOTE: take_turn() will encounter an endless mutex lock issue if "player" and "enemy" point to the same variable.
                        TargetType::Player2 => player_2_is_player_1s_target.lock().unwrap(),
                        TargetType::Player3 => player_3_is_player_1s_target.lock().unwrap(),
                        TargetType::Creature1 => boss.lock().unwrap(),
                        TargetType::Creature2 => boss_2.lock().unwrap(),
                        TargetType::Creature3 => boss_3.lock().unwrap(),
                        // TargetType::None => 
                        _ => {
                            println!("Error with player_1_turn: TargetType did not match correctly, please investigate.");
                            boss.lock().unwrap()                                                // NOTE: This condition should never be reached, but Boss_1 is passed to keep the compiler happy.
                        },
                    };

                    // increment aggro counter
                    aggro_counter = aggro::update_aggro_counter(aggro_counter, player.clone(), target.clone());

                    USER_FRIENDLY_TARGET_NAME = creature_generator::create_user_friendly_creature_name( target.name.clone() );

                    take_turn::take_turn(player, target, &spellbook_player_1, &runebook_player_1, inventory, &mut active_action_sprites);

                    // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------
                    let target = match PLAYER_ONE_TARGET.chosen_target {
                        // TargetType::Player1 =>                                               // NOTE: This condition is already caught by the above if statement. ALSO NOTE: take_turn() will encounter an endless mutex lock issue if "player" and "enemy" point to the same variable.
                        TargetType::Player2 => player_2_is_player_1s_target.lock().unwrap(),
                        TargetType::Player3 => player_3_is_player_1s_target.lock().unwrap(),
                        TargetType::Creature1 => boss.lock().unwrap(),
                        TargetType::Creature2 => boss_2.lock().unwrap(),
                        TargetType::Creature3 => boss_3.lock().unwrap(),
                        // TargetType::None => 
                        _ => {
                            println!("Error with player_1_turn: TargetType did not match correctly, please investigate.");
                            boss.lock().unwrap()                                                // NOTE: This condition should never be reached, but Boss_1 is passed to keep the compiler happy.
                        },
                    };
                    // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------

                    if PLAYER_ONE_TARGET.chosen_target == TargetType::Player2 {
                        check_deaths::check_death_of_player( target );
                    } else {

                        let player_1 = player_1_experience.lock().unwrap();
                        let player_2 = player_2_experience.lock().unwrap();
                        let player_3 = player_3_experience.lock().unwrap();
                        let inventory = inventory_player_1_check_death.lock().unwrap();
                        
                        check_deaths::check_death_of_creature(player_1, player_2, player_3, target, inventory);

                    }
                }
            }
            // ----------------------------------------------------



            // ----------------------------------------------------
            // -------- PLAYER 2
            // ----------------------------------------------------

            USER_FRIENDLY_ACTOR_NAME = creature_generator::create_user_friendly_creature_name( PLAYER_TWO.name.clone() );

            // check for no creature selected
            if PLAYER_TWO_TARGET.chosen_target != TargetType::None {
                
                let player = player_2_turn.lock().unwrap();

                let inventory = inventory_player_2_turn.lock().unwrap();


                // check for confusion
                if PLAYER_TWO.check_confuse() {
                    randomise_target(CharacterType::Player2);
                }


                // player does action
                if PLAYER_TWO_TARGET.chosen_target == TargetType::Player2 {
                    
                    // increment aggro counter
                    aggro_counter = aggro::update_aggro_counter(aggro_counter, player.clone(), player.clone());

                    USER_FRIENDLY_TARGET_NAME = creature_generator::create_user_friendly_creature_name( PLAYER_TWO.name.clone() );

                    take_turn_on_self::take_turn_on_self(player, &spellbook_player_2, &runebook_player_2, inventory, &mut active_action_sprites);

                    // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------
                    let player = player_2_turn.lock().unwrap();
                    // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------

                    check_deaths::check_death_of_player( player );


                } else {
                    let target = match PLAYER_TWO_TARGET.chosen_target {
                        TargetType::Player1 => player_1_is_player_2s_target.lock().unwrap(),
                        // TargetType::Player2 =>                                                       // NOTE: This condition is already caught by the above if statement. ALSO NOTE: take_turn() will encounter an endless mutex lock issue if "player" and "enemy" point to the same variable.
                        TargetType::Player3 => player_3_is_player_2s_target.lock().unwrap(),
                        TargetType::Creature1 => boss.lock().unwrap(),
                        TargetType::Creature2 => boss_2.lock().unwrap(),
                        TargetType::Creature3 => boss_3.lock().unwrap(),
                        // TargetType::None => 
                        _ => {
                            println!("Error with player_2_turn: TargetType did not match correctly, please investigate.");
                            boss.lock().unwrap()                                                        // NOTE: This condition should never be reached, but Player_1 is passed to keep the compiler happy.
                        },
                    };

                    // increment aggro counter
                    aggro_counter = aggro::update_aggro_counter(aggro_counter, player.clone(), target.clone());

                    USER_FRIENDLY_TARGET_NAME = creature_generator::create_user_friendly_creature_name( target.name.clone() );

                    take_turn::take_turn(player, target, &spellbook_player_2, &runebook_player_2, inventory, &mut active_action_sprites);

                    // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------
                    let target = match PLAYER_TWO_TARGET.chosen_target {
                        TargetType::Player1 => player_1_is_player_2s_target.lock().unwrap(),
                        // TargetType::Player2 =>                                                       // NOTE: This condition is already caught by the above if statement. ALSO NOTE: take_turn() will encounter an endless mutex lock issue if "player" and "enemy" point to the same variable.
                        TargetType::Player3 => player_3_is_player_2s_target.lock().unwrap(),
                        TargetType::Creature1 => boss.lock().unwrap(),
                        TargetType::Creature2 => boss_2.lock().unwrap(),
                        TargetType::Creature3 => boss_3.lock().unwrap(),
                        // TargetType::None => 
                        _ => {
                            println!("Error with player_2_turn: TargetType did not match correctly, please investigate.");
                            boss.lock().unwrap()                                                        // NOTE: This condition should never be reached, but Player_1 is passed to keep the compiler happy.
                        },
                    };
                    // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------

                    if PLAYER_TWO_TARGET.chosen_target == TargetType::Player1 {
                        check_deaths::check_death_of_player( target );
                    } else {

                        let player_1 = player_1_experience.lock().unwrap();
                        let player_2 = player_2_experience.lock().unwrap();
                        let player_3 = player_3_experience.lock().unwrap();
                        let inventory = inventory_player_2_check_death.lock().unwrap();

                        check_deaths::check_death_of_creature(player_1, player_2, player_3, target, inventory);
                    }
                }
            }
            // ----------------------------------------------------


    
            // ----------------------------------------------------
            // -------- PLAYER 3
            // ----------------------------------------------------

            USER_FRIENDLY_ACTOR_NAME = creature_generator::create_user_friendly_creature_name( PLAYER_THREE.name.clone() );

            // check for no creature selected
            if PLAYER_THREE_TARGET.chosen_target != TargetType::None {
                
                let player = player_3_turn.lock().unwrap();

                let inventory = inventory_player_3_turn.lock().unwrap();


                // check for confusion
                if PLAYER_THREE.check_confuse() {
                    randomise_target(CharacterType::Player2);
                }


                // player does action
                if PLAYER_THREE_TARGET.chosen_target == TargetType::Player2 {
                    
                    // increment aggro counter
                    aggro_counter = aggro::update_aggro_counter(aggro_counter, player.clone(), player.clone());

                    USER_FRIENDLY_TARGET_NAME = creature_generator::create_user_friendly_creature_name( PLAYER_THREE.name.clone() );

                    take_turn_on_self::take_turn_on_self(player, &spellbook_player_3, &runebook_player_3, inventory, &mut active_action_sprites);

                    // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------
                    let player = player_3_turn.lock().unwrap();
                    // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------

                    check_deaths::check_death_of_player( player );


                } else {
                    let target = match PLAYER_THREE_TARGET.chosen_target {
                        TargetType::Player1 => player_1_is_player_3s_target.lock().unwrap(),
                        TargetType::Player2 => player_2_is_player_3s_target.lock().unwrap(),    
                        // TargetType::Player3 =>                                                       // NOTE: This condition is already caught by the above if statement. ALSO NOTE: take_turn() will encounter an endless mutex lock issue if "player" and "enemy" point to the same variable.
                        TargetType::Creature1 => boss.lock().unwrap(),
                        TargetType::Creature2 => boss_2.lock().unwrap(),
                        TargetType::Creature3 => boss_3.lock().unwrap(),
                        // TargetType::None => 
                        _ => {
                            println!("Error with player_3_turn: TargetType did not match correctly, please investigate.");
                            boss.lock().unwrap()                                                        // NOTE: This condition should never be reached, but Player_3 is passed to keep the compiler happy.
                        },
                    };

                    // increment aggro counter
                    aggro_counter = aggro::update_aggro_counter(aggro_counter, player.clone(), target.clone());

                    USER_FRIENDLY_TARGET_NAME = creature_generator::create_user_friendly_creature_name( target.name.clone() );

                    take_turn::take_turn(player, target, &spellbook_player_3, &runebook_player_3, inventory, &mut active_action_sprites);

                    // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------
                    let target = match PLAYER_THREE_TARGET.chosen_target {
                        TargetType::Player1 => player_1_is_player_3s_target.lock().unwrap(),
                        TargetType::Player2 => player_2_is_player_3s_target.lock().unwrap(),    
                        // TargetType::Player3 =>                                                       // NOTE: This condition is already caught by the above if statement. ALSO NOTE: take_turn() will encounter an endless mutex lock issue if "player" and "enemy" point to the same variable.
                        TargetType::Creature1 => boss.lock().unwrap(),
                        TargetType::Creature2 => boss_2.lock().unwrap(),
                        TargetType::Creature3 => boss_3.lock().unwrap(),
                        // TargetType::None => 
                        _ => {
                            println!("Error with player_3_turn: TargetType did not match correctly, please investigate.");
                            boss.lock().unwrap()                                                        // NOTE: This condition should never be reached, but Player_3 is passed to keep the compiler happy.
                        },
                    };
                    // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------

                    if PLAYER_THREE_TARGET.chosen_target == TargetType::Player1 || PLAYER_THREE_TARGET.chosen_target == TargetType::Player2 {
                        check_deaths::check_death_of_player( target );
                    } else {

                        let player_1 = player_1_experience.lock().unwrap();
                        let player_2 = player_2_experience.lock().unwrap();
                        let player_3 = player_3_experience.lock().unwrap();
                        let inventory = inventory_player_3_check_death.lock().unwrap();

                        check_deaths::check_death_of_creature(player_1, player_2, player_3, target, inventory);
                    }
                }
            }
            // ----------------------------------------------------



            // check end of game - check all players dead ---------
            let player_1 = player_1_check_death.lock().unwrap();
            let player_2 = player_2_check_death.lock().unwrap();
            let player_3 = player_3_check_death.lock().unwrap();

            END_OF_BATTLE = check_deaths::check_death_of_all_players(player_1, player_2, player_3);

            if END_OF_BATTLE {
                // save the rewards for use in rewards window
                load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/client/state/drops-state.json");
            }

            // ----------------------------------------------------
            
            
            
            // ----------------------------------------------------
            // -------- CREATURE 1
            // ----------------------------------------------------

            let mut boss = boss_1.lock().unwrap();
            let boss_inventory = boss_1_inventory.lock().unwrap();

            USER_FRIENDLY_ACTOR_NAME = creature_generator::create_user_friendly_creature_name( boss.name.clone() );


            let (chosen_target, chosen_target_type) = match choose_target(1, &aggro_counter) {
                1 => (&PLAYER_ONE, TargetType::Player1),
                2 => (&PLAYER_TWO, TargetType::Player2),
                3 => (&PLAYER_THREE, TargetType::Player3),
                _ => {
                    println!("Error: choose_target() did not select player 1 or 2 in _actions_thread(), please investigate.");
                    (&PLAYER_ONE, TargetType::Player1)
                },
            };

            let (_action, new_chosen_target) = determine_battle_intelligence::use_battle_intelligence(
                &CREATURE_ONE, 
                chosen_target,
                &CREATURE_TWO, 
                &CREATURE_THREE, 
                chosen_target_type, 
                TargetType::Creature1, 
                TargetType::Creature2, 
                TargetType::Creature3);
        
            let action = Action::None;  // ONLY USED FOR TESTING

            boss.action = action;
            CREATURE_ONE_ACTION = action;

            CREATURE_ONE_TARGET = Target { chosen_target: new_chosen_target };


            // check for confusion
            if CREATURE_ONE.check_confuse() {
                randomise_target(CharacterType::Creature1);
            }

            
            // check if creature is targetting itself
            if new_chosen_target == TargetType::Creature1 {

                USER_FRIENDLY_TARGET_NAME = creature_generator::create_user_friendly_creature_name( boss.name.clone() );

                take_turn_on_self::take_turn_on_self(boss, &boss_spellbook, &boss_runebook, boss_inventory, &mut active_action_sprites);

                // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------
                let boss = boss_1.lock().unwrap();
                // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------

                check_deaths::check_death_of_creatures_target( boss );

            } else {
                let target = match new_chosen_target {
                    TargetType::Player1 => player_1_creature_1s_target.lock().unwrap(),
                    TargetType::Player2 => player_2_creature_1s_target.lock().unwrap(),
                    TargetType::Player3 => player_3_creature_1s_target.lock().unwrap(),
                    // TargetType::Creature1 =>                                                         // NOTE: This condition is already caught by the above if statement. ALSO NOTE: take_turn() will encounter an endless mutex lock issue if "player" and "enemy" point to the same variable.
                    TargetType::Creature2 => creature_2_is_creature_1s_target.lock().unwrap(),
                    TargetType::Creature3 => creature_3_is_creature_1s_target.lock().unwrap(),
                    // TargetType::None =>
                    _ => {
                        println!("Error with creature_1_turn: TargetType did not match correctly, please investigate.");
                        player_1_creature_1s_target.lock().unwrap()                                      // NOTE: This condition should never be reached, but Player_1 is passed to keep the compiler happy.
                    },                                    
                };

                USER_FRIENDLY_TARGET_NAME = creature_generator::create_user_friendly_creature_name( target.name.clone() );

                take_turn::take_turn(boss, target, &boss_spellbook, &boss_runebook, boss_inventory, &mut active_action_sprites);


                // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------
                let target = match new_chosen_target {
                    TargetType::Player1 => player_1_creature_1s_target.lock().unwrap(),
                    TargetType::Player2 => player_2_creature_1s_target.lock().unwrap(),
                    TargetType::Player3 => player_3_creature_1s_target.lock().unwrap(),
                    // TargetType::Creature1 =>                                                         // NOTE: This condition is already caught by the above if statement. ALSO NOTE: take_turn() will encounter an endless mutex lock issue if "player" and "enemy" point to the same variable.
                    TargetType::Creature2 => creature_2_is_creature_1s_target.lock().unwrap(),
                    TargetType::Creature3 => creature_3_is_creature_1s_target.lock().unwrap(),
                    // TargetType::None =>
                    _ => {
                        println!("Error with creature_1_turn: TargetType did not match correctly, please investigate.");
                        player_1_creature_1s_target.lock().unwrap()                                      // NOTE: This condition should never be reached, but Player_1 is passed to keep the compiler happy.
                    },                                    
                };
                // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------

                check_deaths::check_death_of_creatures_target(target);
            }         
            // ----------------------------------------------------
            



            // ----------------------------------------------------
            // -------- CREATURE 2
            // ----------------------------------------------------

            let mut boss = boss_2.lock().unwrap();
            let boss_inventory = boss_2_inventory.lock().unwrap();

            USER_FRIENDLY_ACTOR_NAME = creature_generator::create_user_friendly_creature_name( boss.name.clone() );


            let (chosen_target, chosen_target_type) = match choose_target(1, &aggro_counter) {
                1 => (&PLAYER_ONE, TargetType::Player1),
                2 => (&PLAYER_TWO, TargetType::Player2),
                3 => (&PLAYER_THREE, TargetType::Player3),
                _ => {
                    println!("Error: choose_target() did not select player 1 or 2 in _actions_thread(), please investigate.");
                    (&PLAYER_ONE, TargetType::Player1)
                },
            };


            let (_action, new_chosen_target) = determine_battle_intelligence::use_battle_intelligence(
                &CREATURE_TWO, 
                chosen_target,
                &CREATURE_ONE, 
                &CREATURE_THREE, 
                chosen_target_type, 
                TargetType::Creature2, 
                TargetType::Creature1, 
                TargetType::Creature3);
            
            let action = Action::None;  // ONLY USED FOR TESTING

            boss.action = action;
            CREATURE_TWO_ACTION = action;

            CREATURE_TWO_TARGET = Target { chosen_target: new_chosen_target };


            // check for confusion
            if CREATURE_TWO.check_confuse() {
                randomise_target(CharacterType::Creature2);
            }

            
            // check if creature is targetting itself
            if new_chosen_target == TargetType::Creature2 {

                USER_FRIENDLY_TARGET_NAME = creature_generator::create_user_friendly_creature_name( boss.name.clone() );

                take_turn_on_self::take_turn_on_self(boss, &boss_spellbook, &boss_runebook, boss_inventory, &mut active_action_sprites);

                // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------
                let boss = boss_2.lock().unwrap();
                // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------

                check_deaths::check_death_of_creatures_target( boss );

            } else {
                let target = match new_chosen_target {
                    TargetType::Player1 => player_1_creature_2s_target.lock().unwrap(),
                    TargetType::Player2 => player_2_creature_2s_target.lock().unwrap(),
                    TargetType::Player3 => player_3_creature_2s_target.lock().unwrap(),
                    TargetType::Creature1 => creature_1_is_creature_2s_target.lock().unwrap(),
                    // TargetType::Creature2 =>                                                         // NOTE: This condition is already caught by the above if statement. ALSO NOTE: take_turn() will encounter an endless mutex lock issue if "player" and "enemy" point to the same variable.
                    TargetType::Creature3 => creature_3_is_creature_2s_target.lock().unwrap(),
                    // TargetType::None =>
                    _ => {
                        println!("Error with creature_2_turn: TargetType did not match correctly, please investigate.");
                        player_1_creature_2s_target.lock().unwrap()                                      // NOTE: This condition should never be reached, but Player_1 is passed to keep the compiler happy.
                    },                                    
                };

                USER_FRIENDLY_TARGET_NAME = creature_generator::create_user_friendly_creature_name( target.name.clone() );

                take_turn::take_turn(boss, target, &boss_spellbook, &boss_runebook, boss_inventory, &mut active_action_sprites);


                // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------
                let target = match new_chosen_target {
                    TargetType::Player1 => player_1_creature_2s_target.lock().unwrap(),
                    TargetType::Player2 => player_2_creature_2s_target.lock().unwrap(),
                    TargetType::Player3 => player_3_creature_2s_target.lock().unwrap(),
                    TargetType::Creature1 => creature_1_is_creature_2s_target.lock().unwrap(),
                    // TargetType::Creature2 =>                                                         // NOTE: This condition is already caught by the above if statement. ALSO NOTE: take_turn() will encounter an endless mutex lock issue if "player" and "enemy" point to the same variable.
                    TargetType::Creature3 => creature_3_is_creature_2s_target.lock().unwrap(),
                    // TargetType::None =>
                    _ => {
                        println!("Error with creature_2_turn: TargetType did not match correctly, please investigate.");
                        player_1_creature_2s_target.lock().unwrap()                                      // NOTE: This condition should never be reached, but Player_1 is passed to keep the compiler happy.
                    },                                    
                };
                // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------

                check_deaths::check_death_of_creatures_target(target);
            }         
            // ----------------------------------------------------



            
            // ----------------------------------------------------
            // -------- CREATURE 3
            // ----------------------------------------------------

            let mut boss = boss_3.lock().unwrap();
            let boss_inventory = boss_3_inventory.lock().unwrap();

            USER_FRIENDLY_ACTOR_NAME = creature_generator::create_user_friendly_creature_name( boss.name.clone() );


            let (chosen_target, chosen_target_type) = match choose_target(1, &aggro_counter) {
                1 => (&PLAYER_ONE, TargetType::Player1),
                2 => (&PLAYER_TWO, TargetType::Player2),
                3 => (&PLAYER_THREE, TargetType::Player3),
                _ => {
                    println!("Error: choose_target() did not select player 1 or 2 in _actions_thread(), please investigate.");
                    (&PLAYER_ONE, TargetType::Player1)
                },
            };


            let (_action, new_chosen_target) = determine_battle_intelligence::use_battle_intelligence(
                &CREATURE_THREE, 
                chosen_target,
                &CREATURE_ONE, 
                &CREATURE_TWO, 
                chosen_target_type, 
                TargetType::Creature3, 
                TargetType::Creature1, 
                TargetType::Creature2);
            
            let action = Action::None;  // ONLY USED FOR TESTING

            boss.action = action;
            CREATURE_THREE_ACTION = action;

            CREATURE_THREE_TARGET = Target { chosen_target: new_chosen_target };


            // check for confusion
            if CREATURE_THREE.check_confuse() {
                randomise_target(CharacterType::Creature3);
            }

            
            // check if creature is targetting itself
            if new_chosen_target == TargetType::Creature3 {

                USER_FRIENDLY_TARGET_NAME = creature_generator::create_user_friendly_creature_name( boss.name.clone() );

                take_turn_on_self::take_turn_on_self(boss, &boss_spellbook, &boss_runebook, boss_inventory, &mut active_action_sprites);

                // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------
                let boss = boss_3.lock().unwrap();
                // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------

                check_deaths::check_death_of_creatures_target( boss );

            } else {
                let target = match new_chosen_target {
                    TargetType::Player1 => player_1_creature_3s_target.lock().unwrap(),
                    TargetType::Player2 => player_2_creature_3s_target.lock().unwrap(),
                    TargetType::Player3 => player_3_creature_3s_target.lock().unwrap(),
                    TargetType::Creature1 => creature_1_is_creature_3s_target.lock().unwrap(),
                    TargetType::Creature2 => creature_2_is_creature_3s_target.lock().unwrap(),
                    // TargetType::Creature3 =>                                                         // NOTE: This condition is already caught by the above if statement. ALSO NOTE: take_turn() will encounter an endless mutex lock issue if "player" and "enemy" point to the same variable.
                    // TargetType::None =>
                    _ => {
                        println!("Error with creature_2_turn: TargetType did not match correctly, please investigate.");
                        player_1_creature_3s_target.lock().unwrap()                                      // NOTE: This condition should never be reached, but Player_1 is passed to keep the compiler happy.
                    },                                    
                };

                USER_FRIENDLY_TARGET_NAME = creature_generator::create_user_friendly_creature_name( target.name.clone() );

                take_turn::take_turn(boss, target, &boss_spellbook, &boss_runebook, boss_inventory, &mut active_action_sprites);


                // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------
                let target = match new_chosen_target {
                    TargetType::Player1 => player_1_creature_3s_target.lock().unwrap(),
                    TargetType::Player2 => player_2_creature_3s_target.lock().unwrap(),
                    TargetType::Player3 => player_3_creature_3s_target.lock().unwrap(),
                    TargetType::Creature1 => creature_1_is_creature_3s_target.lock().unwrap(),
                    TargetType::Creature2 => creature_2_is_creature_3s_target.lock().unwrap(),
                    // TargetType::Creature3 =>                                                         // NOTE: This condition is already caught by the above if statement. ALSO NOTE: take_turn() will encounter an endless mutex lock issue if "player" and "enemy" point to the same variable.
                    // TargetType::None =>
                    _ => {
                        println!("Error with creature_2_turn: TargetType did not match correctly, please investigate.");
                        player_1_creature_3s_target.lock().unwrap()                                      // NOTE: This condition should never be reached, but Player_1 is passed to keep the compiler happy.
                    },                                    
                };
                // ------- DUPLICATION CODE TO SIMPLIFY BY PASSING A MUTABLE REFERENCE -------

                check_deaths::check_death_of_creatures_target(target);
            }         
            // ----------------------------------------------------


            // check end of game - check all creatures dead -------
            let boss_1 = boss_check_death.lock().unwrap();
            let boss_2 = boss_2_check_death.lock().unwrap();
            let boss_3 = boss_3_check_death.lock().unwrap();

            END_OF_BATTLE = check_deaths::check_death_of_all_enemies(boss_1, boss_2, boss_3);

            if END_OF_BATTLE {
                // save the rewards for use in rewards window
                load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/client/state/drops-state.json");
            }

            // ----------------------------------------------------
            drop(active_action_sprites);
            // ----------------------------------------------------

            thread::sleep(Duration::from_millis(1000));
            // thread::sleep(Duration::from_millis(200));
        }
    });


    let _effects_thread = thread::spawn(move || {

        let regen_mana = 0;
        let regen_health = 0;
        let regen_stamina = 0;

        // let mut count = 1;

        while !END_OF_BATTLE {
        
            // println!("{}, {}", count.to_string(), "effects still running..."); 
            // count += 1;

            let mut player_1 = player_1_effects.lock().unwrap();
            player_1.regenerate(regen_health, regen_mana, regen_stamina);
            player_1.poisoned();
            player_1.recovering();
            player_1.bleeding();
            player_1.exhausting();
            player_1.mana_draining();
            player_1.potion_tick_down();
            player_1.spell_effect_tick_down();
            player_1.ability_effect_tick_down();
            drop(player_1);


            let mut player_2 = player_2_effects.lock().unwrap();
            player_2.regenerate(regen_health, regen_mana, regen_stamina);
            player_2.poisoned();
            player_2.recovering();
            player_2.bleeding();
            player_2.exhausting();
            player_2.mana_draining();
            player_2.potion_tick_down();
            player_2.spell_effect_tick_down();
            player_2.ability_effect_tick_down();
            drop(player_2);


            let mut player_3 = player_3_effects.lock().unwrap();
            player_3.regenerate(regen_health, regen_mana, regen_stamina);
            player_3.poisoned();
            player_3.recovering();
            player_3.bleeding();
            player_3.exhausting();
            player_3.mana_draining();
            player_3.potion_tick_down();
            player_3.spell_effect_tick_down();
            player_3.ability_effect_tick_down();
            drop(player_3);


            let mut boss = boss_effects.lock().unwrap();
            boss.regenerate(regen_health, regen_mana, regen_stamina);
            boss.poisoned();
            boss.recovering();
            boss.bleeding();
            boss.exhausting();
            boss.mana_draining();
            boss.potion_tick_down();
            boss.spell_effect_tick_down();
            boss.ability_effect_tick_down();
            drop(boss);

            let mut boss = boss_2_effects.lock().unwrap();
            boss.regenerate(regen_health, regen_mana, regen_stamina);
            boss.poisoned();
            boss.recovering();
            boss.bleeding();
            boss.exhausting();
            boss.mana_draining();
            boss.potion_tick_down();
            boss.spell_effect_tick_down();
            boss.ability_effect_tick_down();
            drop(boss);

            let mut boss = boss_3_effects.lock().unwrap();
            boss.regenerate(regen_health, regen_mana, regen_stamina);
            boss.poisoned();
            boss.recovering();
            boss.bleeding();
            boss.exhausting();
            boss.mana_draining();
            boss.potion_tick_down();
            boss.spell_effect_tick_down();
            boss.ability_effect_tick_down();
            drop(boss);
            
            thread::sleep(Duration::from_millis(1000));
        }
    });


    let _pop_sprites_thread = thread::spawn(move || {

        // let mut count = 1;

        while !END_OF_BATTLE {

            // println!("{}, {}", count.to_string(), "pop sprites thread still running ..."); 
            // count += 1;
            
            let mut active_action_sprites = active_action_sprites_mutex_in_pop_sprites_thread.lock().unwrap();
            
            animation::pop_first_active_effect(&mut active_action_sprites);
            
            drop(active_action_sprites);

            thread::sleep(Duration::from_millis(200));
        }
    });

    // actions_thread.join().unwrap();
    // effects_thread.join().unwrap();
    // pop_sprites_thread.join().unwrap();
}

fn randomise_target(character_type: CharacterType) {

    unsafe {
        match character_type {
            CharacterType::Player1 => match rand::thread_rng().gen_range(1..=6) {
                1 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 1", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_ONE_TARGET.chosen_target = TargetType::Player1
                },
                2 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 2", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_ONE_TARGET.chosen_target = TargetType::Player2
                },
                3 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 3", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_ONE_TARGET.chosen_target = TargetType::Player3
                },
                4 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 1", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_ONE_TARGET.chosen_target = TargetType::Creature1
                },
                5 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 2", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_ONE_TARGET.chosen_target = TargetType::Creature2
                },
                6 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 3", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_ONE_TARGET.chosen_target = TargetType::Creature3
                },
                _ => {}
            },
            CharacterType::Player2 => match rand::thread_rng().gen_range(1..=6) {
                1 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 1", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_TWO_TARGET.chosen_target = TargetType::Player1
                },
                2 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 2", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_TWO_TARGET.chosen_target = TargetType::Player2
                },
                3 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 3", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_TWO_TARGET.chosen_target = TargetType::Player3
                },
                4 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 1", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_TWO_TARGET.chosen_target = TargetType::Creature1
                },
                5 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 2", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_TWO_TARGET.chosen_target = TargetType::Creature2
                },
                6 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 3", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_TWO_TARGET.chosen_target = TargetType::Creature3
                },
                _ => {}
            },
            CharacterType::Player3 => match rand::thread_rng().gen_range(1..=6) {
                1 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 1", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_THREE_TARGET.chosen_target = TargetType::Player1
                },
                2 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 2", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_THREE_TARGET.chosen_target = TargetType::Player2
                },
                3 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 3", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_THREE_TARGET.chosen_target = TargetType::Player3
                },
                4 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 1", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_THREE_TARGET.chosen_target = TargetType::Creature1
                },
                5 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 2", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_THREE_TARGET.chosen_target = TargetType::Creature2
                },
                6 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 3", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    PLAYER_THREE_TARGET.chosen_target = TargetType::Creature3
                },
                _ => {}
            },
            CharacterType::Creature1 => match rand::thread_rng().gen_range(1..=5) {
                1 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 1", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_ONE_TARGET.chosen_target = TargetType::Player1
                },
                2 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 2", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_ONE_TARGET.chosen_target = TargetType::Player2
                },
                3 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 3", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_ONE_TARGET.chosen_target = TargetType::Player3
                },
                4 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 1", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_ONE_TARGET.chosen_target = TargetType::Creature1
                },
                5 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 2", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_ONE_TARGET.chosen_target = TargetType::Creature2
                },
                6 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 3", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_ONE_TARGET.chosen_target = TargetType::Creature3
                },
                _ => {}
            },
            CharacterType::Creature2 => match rand::thread_rng().gen_range(1..=5) {
                1 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 1", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_TWO_TARGET.chosen_target = TargetType::Player1
                },
                2 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 2", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_TWO_TARGET.chosen_target = TargetType::Player2
                },
                3 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 3", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_TWO_TARGET.chosen_target = TargetType::Player3
                },
                4 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 1", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_TWO_TARGET.chosen_target = TargetType::Creature1
                },
                5 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 2", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_TWO_TARGET.chosen_target = TargetType::Creature2
                },
                6 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 3", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_TWO_TARGET.chosen_target = TargetType::Creature3
                },
                _ => {}
            },
            CharacterType::Creature3 => match rand::thread_rng().gen_range(1..=5) {
                1 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 1", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_THREE_TARGET.chosen_target = TargetType::Player1
                },
                2 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 2", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_THREE_TARGET.chosen_target = TargetType::Player2
                },
                3 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Player 3", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_THREE_TARGET.chosen_target = TargetType::Player3
                },
                4 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 1", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_THREE_TARGET.chosen_target = TargetType::Creature1
                },
                5 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 2", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_THREE_TARGET.chosen_target = TargetType::Creature2
                },
                6 => {
                    FEED.add_feed_element( format!("{} is confused. Now targetting Creature 3", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
                    CREATURE_THREE_TARGET.chosen_target = TargetType::Creature3
                },
                _ => {}
            },
            CharacterType::None => {}
        }
    }
    
    
}
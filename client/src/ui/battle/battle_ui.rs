
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;
use bevy_stat_bars::*;
use bevy::time::FixedTimestep;

use crate::arathia::GameState;

use crate::battle::battle_feed::Feed;

use crate::ui::overlay::overlay_ui::SidePanelState;
use crate::ui::overlay::overlay_ui::RefreshSidePanelState;

use crate::ui::ui_constants::*;

use crate::ui::overlay::windows::avatars;
use crate::ui::overlay::windows::resources;


use crate::constants::keyboard;

use crate::battle::windows::background;
use crate::battle::windows::action_sprites;
use crate::battle::windows::player_sprites;

use crate::battle::windows::creature_information_window;
use crate::battle::windows::player_information_window;

use crate::battle::windows::stat_bars;
use crate::battle::windows::stat_bars::*;

use crate::battle::windows::hotbars;

use crate::battle::windows::battle_feed_window;

use crate::battle::windows::effect_icons;

use crate::battle::systems::hotbar_slot_system;
use crate::battle::systems::target_system;
use crate::battle::systems::end_battle_system;

use crate::battle::battle_logic;

use crate::battle::battle_system;




#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct IdleCounter ( pub u32 );

#[derive(Debug, Clone, Eq, PartialEq, Hash, Reflect, Inspectable)]
pub enum PlayerSelected {
    Player1,
    Player2,
    Player3,
    None,
}


#[derive(Component)]
pub struct BattleStatesWindow;

#[derive(Component)]
pub struct BattleStatesTextfield;






#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct BattleFeed ( Feed );




#[derive(Component)]
struct BarWindow;





pub struct BattlePlugin;

impl Plugin for BattlePlugin {
    fn build(&self, app: &mut App) {

        app
            .add_state(PlayerSelected::None)

            .add_state(IdleCounter ( 0 ))

            .register_type::<Health>()
            .register_type::<Magic>()
            .register_type::<Stamina>()
            .register_type::<Experience>()
            .register_type::<WizardCharacter>()
            .add_statbar_component_observer::<Health>()
            .add_statbar_component_observer::<Magic>()
            .add_statbar_component_observer::<Stamina>()
            .add_statbar_component_observer::<Experience>()

            // --------------------------------------------
            // CODE FOR STATUS BARS - THIS WAS INTRODUCED AS A WAY TO REDUCE THE NUMBER OF READ/WRITE TO FILES, BUT _with_run_criteria() causes the with_system() functions to run at startup of the game and, therefore, to appear on the main screen.
            // .add_system_set(
            //     SystemSet::new()
            //         .with_run_criteria(FixedTimestep::step(TIMESTEP_4_PER_SECOND))
            //         .with_system(despawn_status_bars.label("status bar refreshing"))
            //         .with_system(build_status_bar.after("status bar refreshing"))
            // )
            // // --------------------------------------------

            .add_system_set(
                SystemSet::new()
                    .with_run_criteria(FixedTimestep::step(TIMESTEP_4_PER_SECOND))
                    .with_system(end_battle_system::activate_end_battle_system)
            )

            .add_system_set(
                SystemSet::new()
                    .with_run_criteria(FixedTimestep::step(TIMESTEP_8_PER_SECOND))
                    .with_system(cycle_animation_counters)
            )
            

            .add_system_set(
                SystemSet::on_enter(GameState::Battle)
                    .with_system(battle_logic::initialise_battle_state.label("order"))

                    .with_system(background::build_background_window.after("order"))
                    
                    .with_system(battle_feed_window::build_feed_window.after("order"))
                    .with_system(start_battle.after("order"))
                    .with_system(reset_refresh_side_panel_state.after("order"))
                    .with_system(hotbars::build_hotbar_window.after("order"))
                    .with_system(avatars::despawn_avatar_window)
                    .with_system(resources::despawn_resource_window)

            )
            .add_system_set(
                SystemSet::on_update(GameState::Battle)


                    .with_system(player_sprites::build_player_sprites_window)

                    .with_system(action_sprites::despawn_action_sprites_window.label("spell_sprite_order"))
                    .with_system(action_sprites::build_action_sprites_window.after("spell_sprite_order"))

                    .with_system(target_system::activate_target_system)
                    .with_system(keyboard::keyboard_event_system)
                    .with_system(hotbar_slot_system::activate_hotbar_slot_system)

                    // THESE BELOW SYSTEMS HAVE A HUGE PERFORMANCE OVERHEAD, CORRECT THESE
                    .with_system(despawn_status_bars.label("status bar refreshing"))
                    .with_system(stat_bars::build_status_bars.after("status bar refreshing"))

                    .with_system(battle_feed_window::despawn_feed_window.label("feed_ordering"))
                    .with_system(battle_feed_window::build_feed_window.after("feed_ordering"))  

                    .with_system(player_information_window::despawn_player_information_window.label("player_information_ordering"))
                    .with_system(player_information_window::build_player_information_window.after("player_information_ordering"))  

                    .with_system(creature_information_window::despawn_creature_information_window.label("creature_information_ordering"))
                    .with_system(creature_information_window::build_creature_information_window.after("creature_information_ordering"))  

                    .with_system(effect_icons::despawn_effect_icons_window.label("effects_ordering"))
                    .with_system(effect_icons::build_effect_icons_window.after("effects_ordering"))  
                    
            )

            .add_system_set(
                SystemSet::on_exit(GameState::Battle)

                    .with_system(background::despawn_background_window)
                    .with_system(player_sprites::despawn_player_sprites_window)

                    .with_system(battle_feed_window::despawn_feed_window)
                    .with_system(despawn_status_bars)
                    .with_system(hotbars::despawn_hotbar_window)
                    .with_system(refresh_overlay_side_window)
                    .with_system(reset_states_for_battle)
                    .with_system(player_information_window::despawn_player_information_window)
                    .with_system(creature_information_window::despawn_creature_information_window)

                    .with_system(avatars::build_avatar_window)
                    .with_system(ensure_side_panel_state_set_to_avatar)
            )
            ;
    }
}



// ----------------------------------------------
// Function starts the battle

fn start_battle() {
    unsafe {
        battle_system::load_battle()
    }
}



// // ----------------------------------------------
// // Function reset all variables used in battle

// fn initialise_battle_state(
// ) {
//     //! It is important to reset the stats at the beginning of game:
//     //! If stats are reset at the end of the game, this reseting phase is skipped when the player crashes out of the battle early (i.e. for end_of_game)

//     unsafe {

//         // -- Players
//         // Reset Player stats:

//         // Player One ------------------
        
//         PLAYER_ONE.enhanced_stats.health = PLAYER_ONE.max_health;
//         PLAYER_ONE.enhanced_stats.mana = PLAYER_ONE.max_mana;
//         PLAYER_ONE.enhanced_stats.stamina = PLAYER_ONE.max_stamina;
        
//         // effects
//         PLAYER_ONE.root = [0, 0, 0, 0];
//         PLAYER_ONE.stun = [0, 0, 0, 0];
//         PLAYER_ONE.mesmerise = [0, 0, 0, 0];
        
//         PLAYER_ONE.reflection = [0, 0, 0, 0];

//         PLAYER_ONE.dampen = [0, 0, 0, 0];
//         PLAYER_ONE.anger = [0, 0, 0, 0];
//         PLAYER_ONE.serum = [0, 0, 0, 0];
//         PLAYER_ONE.hate = [0, 0, 0, 0];
//         PLAYER_ONE.forget = [0, 0, 0, 0];
//         PLAYER_ONE.confuse = [0, 0, 0, 0];

//         PLAYER_ONE.poison = [0, 0, 0];
//         PLAYER_ONE.recover = [0, 0, 0];

//         PLAYER_ONE.crush = [0, 0, 0, 0];
//         PLAYER_ONE.interrupt = [0, 0, 0, 0];
//         PLAYER_ONE.fury = [0, 0, 0, 0, 0];

//         PLAYER_ONE.bleed = [0, 0, 0];
//         PLAYER_ONE.exhaust = [0, 0, 0];
//         PLAYER_ONE.mana_drain = [0, 0, 0];

//         PLAYER_ONE.flurry = 0;
//         PLAYER_ONE.heavy_blow = 0;

//         // potions
//         PLAYER_ONE.damage_potion = [0, 0, 0, 0];
//         PLAYER_ONE.defence_potion = [0, 0, 0, 0];
//         PLAYER_ONE.magic_defence_potion = [0, 0, 0, 0];

//         // action
//         PLAYER_ONE.action = Action::None;


//         // Player Two ------------------

//         PLAYER_TWO.enhanced_stats.health = PLAYER_TWO.max_health;
//         PLAYER_TWO.enhanced_stats.mana = PLAYER_TWO.max_mana;
//         PLAYER_TWO.enhanced_stats.stamina = PLAYER_TWO.max_stamina;

//         // effects
//         PLAYER_TWO.root = [0, 0, 0, 0];
//         PLAYER_TWO.stun = [0, 0, 0, 0];
//         PLAYER_TWO.mesmerise = [0, 0, 0, 0];
        
//         PLAYER_TWO.reflection = [0, 0, 0, 0];

//         PLAYER_TWO.dampen = [0, 0, 0, 0];
//         PLAYER_TWO.anger = [0, 0, 0, 0];
//         PLAYER_TWO.serum = [0, 0, 0, 0];
//         PLAYER_TWO.hate = [0, 0, 0, 0];
//         PLAYER_TWO.forget = [0, 0, 0, 0];
//         PLAYER_TWO.confuse = [0, 0, 0, 0];

//         PLAYER_TWO.poison = [0, 0, 0];
//         PLAYER_TWO.recover = [0, 0, 0];

//         PLAYER_TWO.crush = [0, 0, 0, 0];
//         PLAYER_TWO.interrupt = [0, 0, 0, 0];
//         PLAYER_TWO.fury = [0, 0, 0, 0, 0];

//         PLAYER_TWO.bleed = [0, 0, 0];
//         PLAYER_TWO.exhaust = [0, 0, 0];
//         PLAYER_TWO.mana_drain = [0, 0, 0];

//         PLAYER_TWO.flurry = 0;
//         PLAYER_TWO.heavy_blow = 0;

//         // potions
//         PLAYER_TWO.damage_potion = [0, 0, 0, 0];
//         PLAYER_TWO.defence_potion = [0, 0, 0, 0];
//         PLAYER_TWO.magic_defence_potion = [0, 0, 0, 0];

//         // action
//         PLAYER_TWO.action = Action::None;
        

//         // Reset Player Action
//         PLAYER_ONE_ACTION= Action::None;
//         PLAYER_TWO_ACTION= Action::None;


//         // Reset Player Target
//         PLAYER_ONE_TARGET= Target { chosen_target: TargetType::None };
//         PLAYER_TWO_TARGET= Target { chosen_target: TargetType::None };
        

//         // ---------------------------------------------

//         // -- Creatures
//         // // Reset creature states

//         // Reset creature actions
//         CREATURE_ONE_ACTION= Action::None;
//         CREATURE_TWO_ACTION= Action::None;
//         CREATURE_THREE_ACTION= Action::None;

//         // Reset creature targets
//         CREATURE_ONE_TARGET= Target { chosen_target: TargetType::None };
//         CREATURE_TWO_TARGET= Target { chosen_target: TargetType::None };
//         CREATURE_THREE_TARGET= Target { chosen_target: TargetType::None };
//         // ---------------------------------------------

//         // -- Effects
//         // Reset effect sprites vector 
//         ACTIVE_EFFECTS = Vec::new();
//         // ---------------------------------------------

//         // -- Feed
//         // Reset feed elements
//         FEED = battle_feed::new_feed();
//         // ---------------------------------------------

//         // -- End of Battle
//         // Reset End of Battle
//         END_OF_BATTLE = false;
//         // ---------------------------------------------


//         // -- Warlord
//         // Roll for Warlord spawns on creature 1, 2 and 3
//         // NOTE: I had to put this here because the battleground was printing before "WARLORD_HAS_SPAWNED = true" would be set within creature_spawner.rs/spawn_creature()
//         WARLORD_HAS_SPAWNED = false;
//         CREATURE_ONE_IS_A_WARLORD = false;
//         CREATURE_TWO_IS_A_WARLORD = false;
//         CREATURE_THREE_IS_A_WARLORD = false;

//         if rand::thread_rng().gen_range(1..=25) == 1{
//             WARLORD_HAS_SPAWNED = true;
//             CREATURE_ONE_IS_A_WARLORD = true;
//         }
//         if rand::thread_rng().gen_range(1..=25) == 1{
//             WARLORD_HAS_SPAWNED = true;
//             CREATURE_TWO_IS_A_WARLORD = false;
//         }
//         if rand::thread_rng().gen_range(1..=25) == 1{
//             WARLORD_HAS_SPAWNED = true;
//             CREATURE_THREE_IS_A_WARLORD = false;
//         }
//         // ---------------------------------------------
//     }


//     let drops = Inventory::default();
//     drops.save_drops();

//     let experience = rewards_logic::Experience::default();
//     experience.save_experience();

// }



// ----------------------------------------------
// Function refreshes RefreshSidePanelState and SidePanelState after battle

fn refresh_overlay_side_window(
    side_panel_state: ResMut<State<SidePanelState>>,
    mut refresh_side_panel_state: ResMut<State<RefreshSidePanelState>>,
) {
    let current_state = side_panel_state.current().clone();

    if current_state == SidePanelState::Avatars {
        
        refresh_side_panel_state.set(RefreshSidePanelState::Avatars).expect("refresh_overlay_side_window failed to change RefreshSidePanelState to Avatars");
    }

    if current_state == SidePanelState::Resources {
        
        refresh_side_panel_state.set(RefreshSidePanelState::Resources).expect("refresh_overlay_side_window failed to change RefreshSidePanelState to Resources");
    }
}



// ----------------------------------------------
// Function sets RefreshSidePanelState to None

fn reset_refresh_side_panel_state(
    mut refresh_side_panel_state: ResMut<State<RefreshSidePanelState>>,
) {
    let current_state = refresh_side_panel_state.current().clone();

    if current_state != RefreshSidePanelState::None {
        
        refresh_side_panel_state.set(RefreshSidePanelState::None).expect("refresh_overlay_side_window failed to change RefreshSidePanelState to None");
    }
}



// ----------------------------------------------
// Function sets SidePanelState to Avatar

fn ensure_side_panel_state_set_to_avatar (
    mut side_panel_state: ResMut<State<SidePanelState>>,
) {
    // reset PlayerSelected to None
    if *side_panel_state.current() != SidePanelState::Avatars {
        side_panel_state.set( SidePanelState::Avatars ).expect("ensure_side_panel_state_set_to_avatar failed to change SidePanelState to Avatars");
    }
}



// ----------------------------------------------
// Function resets selected player state

fn reset_states_for_battle (
    mut player_selected_state: ResMut<State<PlayerSelected>>,
) {
    // reset PlayerSelected to None
    if *player_selected_state.current() != PlayerSelected::None {
        player_selected_state.set( PlayerSelected::None ).expect("reset_states_for_battle failed to change PlayerSelected to None");
    }
}



// ----------------------------------------------
// Function cycles animation counter

fn cycle_animation_counters(
    mut idle_counter_state: ResMut<State<IdleCounter>>,
) {
    let mut idle_count: u32 = idle_counter_state.current().clone().0;
    
    idle_count += 1;
    idle_counter_state.set(IdleCounter( idle_count )).expect("cycle_animation_counters() failed to increment IdleCounter");
}
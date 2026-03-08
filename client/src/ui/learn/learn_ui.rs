use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::arathia::GameState;

use crate::ui::crafting::crafting_logic::CraftingRequirements;

use crate::ui::learn::windows::learn_menu_window;
use crate::ui::learn::windows::learn_spell_list_windows;
use crate::ui::learn::windows::learn_ability_list_windows;
use crate::ui::learn::windows::learn_summon_list_window;
use crate::ui::learn::windows::learn_buttons_window;

use crate::ui::learn::systems::learn_button_system;
use crate::ui::learn::systems::learn_menu_button_system;
use crate::ui::learn::systems::learn_slot_system;

use crate::ui::general::notification_window;






#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum LearnListState {
    Spell,
    Spell2,
    Spell3,
    Ability,
    Ability2,
    Summon,
    None
}

#[derive(Component, Inspectable)]
pub struct LearnSlot;

#[derive(Component)]
pub struct CraftingRequirementsData {
    pub requirements: CraftingRequirements
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Component)]
pub struct CraftChoice {
    pub crafting_requirements: CraftingRequirements,
}



pub struct LearnPlugin;

impl Plugin for LearnPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_state(LearnListState::None)
            .add_state(CraftChoice {crafting_requirements: CraftingRequirements::default() } )

            .add_system_set(
                SystemSet::on_enter(GameState::Learning)
                    .with_system(learn_menu_window::build_learning_menu_window)
            )
            .add_system_set(
                SystemSet::on_update(GameState::Learning)
                    .with_system(learn_menu_button_system::build_learn_menu_button_system) 
                    .with_system(learn_slot_system::build_learn_slot_system)
                    .with_system(learn_button_system::build_learn_button_system)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::Learning)
                    .with_system(learn_menu_window::despawn_learning_menu_window)
                    .with_system(learn_buttons_window::despawn_learn_buttons_window)
                    .with_system(notification_window::despawn_notification_window)
                    .with_system(reset_states_for_learn)
            )


            .add_system_set(
                SystemSet::on_exit(LearnListState::None)
                    .with_system(learn_buttons_window::build_learn_buttons_window)
            )

            

            .add_system_set(
                SystemSet::on_enter(LearnListState::Spell)
                    .with_system(learn_spell_list_windows::build_spell_list_window)
            )
            .add_system_set(
                SystemSet::on_exit(LearnListState::Spell)
                    .with_system(learn_spell_list_windows::close_spell_list_window)
                    .with_system(notification_window::despawn_notification_window)
            )

            .add_system_set(
                SystemSet::on_enter(LearnListState::Spell2)
                    .with_system(learn_spell_list_windows::build_spell_list_window_2)
            )
            .add_system_set(
                SystemSet::on_exit(LearnListState::Spell2)
                .with_system(learn_spell_list_windows::close_spell_list_window)
                .with_system(notification_window::despawn_notification_window)
            )

            .add_system_set(
                SystemSet::on_enter(LearnListState::Spell3)
                    .with_system(learn_spell_list_windows::build_spell_list_window_3)
            )
            .add_system_set(
                SystemSet::on_exit(LearnListState::Spell3)
                .with_system(learn_spell_list_windows::close_spell_list_window)
                .with_system(notification_window::despawn_notification_window)
            )


            .add_system_set(
                SystemSet::on_enter(LearnListState::Ability)
                    .with_system(learn_ability_list_windows::build_ability_list_window)
            )
            .add_system_set(
                SystemSet::on_exit(LearnListState::Ability)
                    .with_system(learn_ability_list_windows::close_ability_list_window)
                    .with_system(notification_window::despawn_notification_window)
            )


            .add_system_set(
                SystemSet::on_enter(LearnListState::Ability2)
                    .with_system(learn_ability_list_windows::build_ability_list_window_2)
            )
            .add_system_set(
                SystemSet::on_exit(LearnListState::Ability2)
                    .with_system(learn_ability_list_windows::close_ability_list_window)
                    .with_system(notification_window::despawn_notification_window)
            )


            .add_system_set(
                SystemSet::on_enter(LearnListState::Summon)
                    .with_system(learn_summon_list_window::build_summon_list_window)
            )
            .add_system_set(
                SystemSet::on_exit(LearnListState::Summon)
                    .with_system(learn_summon_list_window::close_summon_list_window)
                    .with_system(notification_window::despawn_notification_window)
            )
            ;
    }
}



// ----------------------------------------------
// Function reset Learn window states

fn reset_states_for_learn (
    mut learn_list_state: ResMut<State<LearnListState>>,
    mut craft_choice_state: ResMut<State<CraftChoice>>,
) {
    // reset LearnListState to None
    if *learn_list_state.current() != LearnListState::None {
        learn_list_state.set( LearnListState::None ).expect("reset_states_for_shop failed to change LearnListState to None");
    }

    // reset GetSelectedInventoryItem to 0
    if craft_choice_state.current().crafting_requirements != CraftingRequirements::default() {
        craft_choice_state.set( CraftChoice {crafting_requirements: CraftingRequirements::default()} ).expect("reset_states_for_shop failed to change ShopChoice to CraftingRequirements::default()");
    }
}
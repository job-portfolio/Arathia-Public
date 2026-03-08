
use bevy::prelude::*;

use crate::Action;
use crate::constants::keyboard;

use crate::arathia::GameState;

use crate::ui::options::windows::options_menu;

use crate::ui::options::windows::keyboard_window;

use crate::ui::options::windows::hotbar_window;
use crate::ui::options::windows::hotbar_assign_window;
use crate::ui::options::windows::hotbar_assign_key_window;
use crate::ui::options::windows::hotbar_assign_key_window::ActionChoice;

use crate::ui::options::systems::hotbar_choose_new_action_system;
use crate::ui::options::systems::hotbar_page_system;
use crate::ui::options::systems::hotbar_slot_system;
use crate::ui::options::systems::hotbar_confirm_button_system;
use crate::ui::options::systems::keyboard_slot_system;
use crate::ui::options::systems::option_menu_button_system;




#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct HotbarChoice( pub u32 );


#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum OptionsState {
    Keyboard,
    Keyboard2,
    Hotbar,
    Music,
    Mouse,
    AssignKey,
    AssignHotbarPage1,
    AssignHotbarPage2,
    AssignHotbarPage3,
    AssignHotbarPage4,
    AssignHotbarPage5,
    AssignHotbarPage6,
    AssignHotbarPage7,
    None,
}


#[derive(Component)]
struct ConfirmButton;




pub struct OptionsPlugin;

impl Plugin for OptionsPlugin {
    fn build(&self, app: &mut App) {

        app
            .add_state(OptionsState::None)
            .add_state(ActionChoice (Action::None) )
            .add_state(HotbarChoice (0) )

            .add_system_set(
                SystemSet::on_enter(GameState::Options)
                    .with_system(options_menu::build_options_menu_window)
            )
            .add_system_set(
                SystemSet::on_update(GameState::Options)
                    .with_system(option_menu_button_system::build_options_menu_button_system)
                    .with_system(keyboard_slot_system::build_keyboard_slot_system)
                    .with_system(hotbar_confirm_button_system::build_confirm_button_system)
                    .with_system(hotbar_slot_system::activate_hotbar_slot_system_for_options)
                    .with_system(hotbar_page_system::activate_hotbar_page_system)
                    .with_system(hotbar_choose_new_action_system::activate_choose_new_action_for_hotbar_slot_system)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::Options)
                    .with_system(options_menu::close_options_menu_window)
                    .with_system(keyboard_window::close_keyboard_window)
                    .with_system(hotbar_window::close_hotbar_window)
                    .with_system(hotbar_assign_key_window::close_assign_key_window)
                    .with_system(hotbar_assign_window::close_assign_hotbar_window)
                    .with_system(reset_states_for_options)
            )


            .add_system_set(
                SystemSet::on_enter(OptionsState::Keyboard)
                    .with_system(keyboard_window::build_keyboard_window)
            )
            .add_system_set(
                SystemSet::on_exit(OptionsState::Keyboard)
                    .with_system(keyboard_window::close_keyboard_window)
            )

            .add_system_set(
                SystemSet::on_enter(OptionsState::Keyboard2)
                    .with_system(keyboard_window::build_keyboard_window_2)
            )
            .add_system_set(
                SystemSet::on_exit(OptionsState::Keyboard2)
                    .with_system(keyboard_window::close_keyboard_window)
            )

            .add_system_set(
                SystemSet::on_enter(OptionsState::Hotbar)
                    .with_system(hotbar_window::build_hotbar_window)
            )
            .add_system_set(
                SystemSet::on_exit(OptionsState::Hotbar)
                    .with_system(hotbar_window::close_hotbar_window)
            )


            .add_system_set(
                SystemSet::on_enter(OptionsState::AssignKey)
                    .with_system(hotbar_assign_key_window::build_assign_key_window)
            )
            .add_system_set(
                SystemSet::on_update(OptionsState::AssignKey)
                    .with_system(keyboard::capture_keyboard_input_system)
            )
            .add_system_set(
                SystemSet::on_exit(OptionsState::AssignKey)
                    .with_system(hotbar_assign_key_window::close_assign_key_window)
            )


            .add_system_set(
                SystemSet::on_enter(OptionsState::AssignHotbarPage1)
                    .with_system(hotbar_assign_window::build_assign_hotbar_window_page_1)
            )
            .add_system_set(
                SystemSet::on_exit(OptionsState::AssignHotbarPage1)
                    .with_system(hotbar_assign_window::close_assign_hotbar_window)
            )

            .add_system_set(
                SystemSet::on_enter(OptionsState::AssignHotbarPage2)
                    .with_system(hotbar_assign_window::build_assign_hotbar_window_page_2)
            )
            .add_system_set(
                SystemSet::on_exit(OptionsState::AssignHotbarPage2)
                    .with_system(hotbar_assign_window::close_assign_hotbar_window)
            )

            .add_system_set(
                SystemSet::on_enter(OptionsState::AssignHotbarPage3)
                    .with_system(hotbar_assign_window::build_assign_hotbar_window_page_3)
            )
            .add_system_set(
                SystemSet::on_exit(OptionsState::AssignHotbarPage3)
                    .with_system(hotbar_assign_window::close_assign_hotbar_window)
            )

            .add_system_set(
                SystemSet::on_enter(OptionsState::AssignHotbarPage4)
                    .with_system(hotbar_assign_window::build_assign_hotbar_window_page_4)
            )
            .add_system_set(
                SystemSet::on_exit(OptionsState::AssignHotbarPage4)
                    .with_system(hotbar_assign_window::close_assign_hotbar_window)
            )

            .add_system_set(
                SystemSet::on_enter(OptionsState::AssignHotbarPage5)
                    .with_system(hotbar_assign_window::build_assign_hotbar_window_page_5)
            )
            .add_system_set(
                SystemSet::on_exit(OptionsState::AssignHotbarPage5)
                    .with_system(hotbar_assign_window::close_assign_hotbar_window)
            )

            .add_system_set(
                SystemSet::on_enter(OptionsState::AssignHotbarPage6)
                    .with_system(hotbar_assign_window::build_assign_hotbar_window_page_6)
            )
            .add_system_set(
                SystemSet::on_exit(OptionsState::AssignHotbarPage6)
                    .with_system(hotbar_assign_window::close_assign_hotbar_window)
            )

            .add_system_set(
                SystemSet::on_enter(OptionsState::AssignHotbarPage7)
                    .with_system(hotbar_assign_window::build_assign_hotbar_window_page_7)
            )
            .add_system_set(
                SystemSet::on_exit(OptionsState::AssignHotbarPage7)
                    .with_system(hotbar_assign_window::close_assign_hotbar_window)
            )
            ;
    }
}




// ----------------------------------------------
// Function resets the option window states

fn reset_states_for_options (
    mut hotbar_choice_state: ResMut<State<HotbarChoice>>,
    mut options_state: ResMut<State<OptionsState>>,
    mut action_choice: ResMut<State<ActionChoice>>,
) {
    // reset HotbarChoice to 0
    if hotbar_choice_state.current().0 != 0 {
        hotbar_choice_state.set( HotbarChoice (0) ).expect("reset_states_for_options failed to change OptionsState to Hotbar");
    }

    // reset OptionsState to None
    if *options_state.current() != OptionsState::None {
        options_state.set(OptionsState::None).expect("reset_states_for_options failed to change OptionsState to None");
    }

    // set ActionChoice to None
    if action_choice.current().0 != Action::None {
        action_choice.set( ActionChoice (Action::None) ).expect("reset_states_for_options failed to change OptionsState to Hotbar");
    }
}
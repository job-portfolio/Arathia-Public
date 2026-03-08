
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::options::options_ui::OptionsState;

use crate::ui::options::windows::keyboard_window::KeyboardSlot;

use crate::Action;

use crate::ui::options::windows::hotbar_assign_key_window::ActionChoice;




pub fn build_keyboard_slot_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &Action),
        (Changed<Interaction>, With<Button>, With<KeyboardSlot>)>,
    mut action_choice_state: ResMut<State<ActionChoice>>,
    mut options_state: ResMut<State<OptionsState>>,
) {
    for (interaction, mut color, action) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                
                *color = PRESSED_BUTTON.into();

                println!("build_keyboard_slot_system: Clicked!");

                // set ActionChoice to action
                if action_choice_state.current().clone().0 != *action {
                    action_choice_state.set( ActionChoice (*action) ).expect("build_keyboard_slot_system failed to change ActionChoice to action");
                }

                // set OptionsState to AssignKey
                if options_state.current().clone() != OptionsState::AssignKey {
                    options_state.set(OptionsState::AssignKey).expect("build_options_button_system failed to change options_state to OptionType::Keyboard");
                }
            }
            Interaction::Hovered => {
                *color = HOVERED_BUTTON.into();
            }
            Interaction::None => {
                *color = NORMAL_BUTTON.into();
            }
        }
    }
}

use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::options::options_ui::OptionsState;

use crate::ui::options::windows::hotbar_assign_key_window::ConfirmButton;



pub fn build_confirm_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor),
        (Changed<Interaction>, With<Button>, With<ConfirmButton>)>,
    mut options_state: ResMut<State<OptionsState>>,
) {
    for (interaction, mut color) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                
                *color = PRESSED_BUTTON.into();

                println!("build_confirm_button_system: Clicked!");

                // set OptionsState to Keyboard
                if options_state.current().clone() != OptionsState::Keyboard {
                    options_state.set(OptionsState::Keyboard).expect("build_options_button_system failed to change options_state to OptionType::Keyboard");
                }

                // SETTING AND SAVING THE KEYBOARD CONFIGURATION IS HANDLED BY KEYBOARD.RS capture_keyboard_input_system()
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
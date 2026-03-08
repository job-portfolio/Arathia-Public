
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::options::options_ui::OptionsState;

use crate::ui::options::windows::options_menu::OptionButtons;
use crate::ui::options::windows::options_menu::OptionType;





pub fn build_options_menu_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &OptionButtons),
        (Changed<Interaction>, With<Button>)>,
    mut options_state: ResMut<State<OptionsState>>,
) {
    for (interaction, mut color, classic_button) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {
                *color = PRESSED_BUTTON.into();
                match classic_button.0 {
                    OptionType::Keyboard => {

                        // set OptionsState to Keyboard
                        if options_state.current().clone() != OptionsState::Keyboard {
                            options_state.set(OptionsState::Keyboard).expect("build_options_button_system failed to change options_state to OptionType::Keyboard");
                        }
                    },
                    OptionType::Keyboard2 => {

                        // set OptionsState to Keyboard
                        if options_state.current().clone() != OptionsState::Keyboard2 {
                            options_state.set(OptionsState::Keyboard2).expect("build_options_button_system failed to change options_state to OptionType::Keyboard2");
                        }
                    },
                    OptionType::Hotbar => {

                        // set OptionsState to Keyboard
                        if options_state.current().clone() != OptionsState::Hotbar {
                            options_state.set(OptionsState::Hotbar).expect("build_options_button_system failed to change options_state to OptionType::Keyboard");
                        }
                    },
                    OptionType::Music => {

                        // set OptionsState to Music
                        if options_state.current().clone() != OptionsState::Music {
                            options_state.set(OptionsState::Music).expect("build_options_button_system failed to change options_state to OptionType::Music");
                        }
                    },
                    OptionType::Mouse => {

                        // set OptionsState to Mouse
                        if options_state.current().clone() != OptionsState::Mouse {
                            options_state.set(OptionsState::Mouse).expect("build_options_button_system failed to change options_state to OptionType::Mouse");
                        } 
                    }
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
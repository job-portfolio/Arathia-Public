
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::options::windows::hotbar_assign_window::PageNumbers;
use crate::ui::options::windows::hotbar_assign_window::PageNumber;

use crate::ui::options::options_ui::OptionsState;





pub fn activate_hotbar_page_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &PageNumbers),
        (Changed<Interaction>, With<Button>)>,
    mut option_state: ResMut<State<OptionsState>>,
) {
    for (interaction, mut color, page_numbers) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {

                *color = PRESSED_BUTTON.into();

                println!("build_hotbar_page_system: Clicked!");

                match page_numbers.0 {
                    PageNumber::One => {

                        // set OptionsState to Options
                        if option_state.current().clone() != OptionsState::AssignHotbarPage1 {
                            option_state.set(OptionsState::AssignHotbarPage1).expect("build_hotbar_page_system failed to change OptionsState state to AssignHotbarPage1");
                        }
                    },
                    PageNumber::Two => {

                        // set OptionsState to Options
                        if option_state.current().clone() != OptionsState::AssignHotbarPage2 {
                            option_state.set(OptionsState::AssignHotbarPage2).expect("build_hotbar_page_system failed to change OptionsState to AssignHotbarPage2");
                        }
                    }
                    PageNumber::Three => {

                        // set OptionsState to Options
                        if option_state.current().clone() != OptionsState::AssignHotbarPage3 {
                            option_state.set(OptionsState::AssignHotbarPage3).expect("build_hotbar_page_system failed to change OptionsState state to AssignHotbarPage3");
                        }
                    },
                    PageNumber::Four => {

                        // set OptionsState to Options
                        if option_state.current().clone() != OptionsState::AssignHotbarPage4 {
                            option_state.set(OptionsState::AssignHotbarPage4).expect("build_hotbar_page_system failed to change OptionsState state to AssignHotbarPage4");
                        }
                    }
                    PageNumber::Five => {

                        // set OptionsState to Options
                        if option_state.current().clone() != OptionsState::AssignHotbarPage5 {
                            option_state.set(OptionsState::AssignHotbarPage5).expect("build_hotbar_page_system failed to change OptionsState state to AssignHotbarPage5");
                        }
                    }
                    PageNumber::Six => {

                        // set OptionsState to Options
                        if option_state.current().clone() != OptionsState::AssignHotbarPage6 {
                            option_state.set(OptionsState::AssignHotbarPage6).expect("build_hotbar_page_system failed to change OptionsState state to AssignHotbarPage6");
                        }
                    }

                    PageNumber::Seven => {

                        // set OptionsState to Options
                        if option_state.current().clone() != OptionsState::AssignHotbarPage7 {
                            option_state.set(OptionsState::AssignHotbarPage7).expect("build_hotbar_page_system failed to change OptionsState state to AssignHotbarPage7");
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
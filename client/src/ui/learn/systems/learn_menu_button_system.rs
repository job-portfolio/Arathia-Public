
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::learn::windows::learn_menu_window::MainLearnButtons;
use crate::ui::learn::windows::learn_menu_window::LearnType;

use crate::ui::learn::learn_ui::LearnListState;





// ----------------------------------------------
// Function builds Learn Menu Button system

pub fn build_learn_menu_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &MainLearnButtons),
        (Changed<Interaction>, With<Button>)>,
    mut learn_list_state: ResMut<State<LearnListState>>,
) {
    for (interaction, mut color, classic_button) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {
                *color = PRESSED_BUTTON.into();
                match classic_button.0 {
                    LearnType::Spell => {

                        // set GameState to Options
                        if learn_list_state.current().clone() != LearnListState::Spell {
                            learn_list_state.set(LearnListState::Spell).expect("Main_Learn_Button_System failed to change LearnListState state to Spell");
                        }
                    },
                    LearnType::Spell2 => {

                        // set LearnListState to Options
                        if learn_list_state.current().clone() != LearnListState::Spell2 {
                            learn_list_state.set(LearnListState::Spell2).expect("Main_Crafting_Button_System failed to change LearnListState to Spell2");
                        }
                    }
                    LearnType::Spell3 => {

                        // set LearnListState to Options
                        if learn_list_state.current().clone() != LearnListState::Spell3 {
                            learn_list_state.set(LearnListState::Spell3).expect("Main_Crafting_Button_System failed to change LearnListState to Spell3");
                        }
                    }
                    LearnType::Ability => {

                        // set LearnListState to Options
                        if learn_list_state.current().clone() != LearnListState::Ability {
                            learn_list_state.set(LearnListState::Ability).expect("Main_Learn_Button_System failed to change LearnListState state to Ability");
                        }
                    },
                    LearnType::Ability2 => {

                        // set LearnListState to Options
                        if learn_list_state.current().clone() != LearnListState::Ability2 {
                            learn_list_state.set(LearnListState::Ability2).expect("Main_Learn_Button_System failed to change LearnListState state to Ability2");
                        }
                    },
                    LearnType::Summon => {

                        // set LearnListState to Options
                        if learn_list_state.current().clone() != LearnListState::Summon {
                            learn_list_state.set(LearnListState::Summon).expect("Main_Learn_Button_System failed to change LearnListState state to Summon");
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
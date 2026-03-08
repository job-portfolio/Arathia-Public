
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::BookType;
use crate::BookButtons;


#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum BookWindowState {
    Player1SpellBook,
    Player1RuneBook,
    Player2SpellBook,
    Player2RuneBook,
    Player3SpellBook,
    Player3RuneBook,
    None
}






// ----------------------------------------------
// Function builds Book Menu Button System

pub fn build_book_menu_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &BookButtons),
        (Changed<Interaction>, With<Button>)>,
    mut book_window_state: ResMut<State<BookWindowState>>,
) {
    for (interaction, mut color, classic_button) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {
                *color = PRESSED_BUTTON.into();
                match classic_button.0 {
                    BookType::Player1SpellBook => {

                        // set GameState to Player1SpellBook
                        if book_window_state.current().clone() != BookWindowState::Player1SpellBook {
                            book_window_state.set(BookWindowState::Player1SpellBook).expect("Main_Learn_Button_System failed to change BookWindowState state to Player1SpellBook");
                        }
                    },
                    BookType::Player1RuneBook => {

                        // set BookWindowState to Player1RuneBook
                        if book_window_state.current().clone() != BookWindowState::Player1RuneBook {
                            book_window_state.set(BookWindowState::Player1RuneBook).expect("Main_Crafting_Button_System failed to change BookWindowState to Player1RuneBook");
                        }
                    }
                    BookType::Player2SpellBook => {

                        // set BookWindowState to Player2SpellBook
                        if book_window_state.current().clone() != BookWindowState::Player2SpellBook {
                            book_window_state.set(BookWindowState::Player2SpellBook).expect("Main_Crafting_Button_System failed to change BookWindowState to Player2SpellBook");
                        }
                    }
                    BookType::Player2RuneBook => {

                        // set BookWindowState to Player2RuneBook
                        if book_window_state.current().clone() != BookWindowState::Player2RuneBook {
                            book_window_state.set(BookWindowState::Player2RuneBook).expect("Main_Learn_Button_System failed to change BookWindowState state to Player2RuneBook");
                        }
                    },
                    BookType::Player3SpellBook => {

                        // set BookWindowState to Player3SpellBook
                        if book_window_state.current().clone() != BookWindowState::Player3SpellBook {
                            book_window_state.set(BookWindowState::Player3SpellBook).expect("Main_Learn_Button_System failed to change BookWindowState state to Player3SpellBook");
                        }
                    },
                    BookType::Player3RuneBook => {

                        // set BookWindowState to Player3RuneBook
                        if book_window_state.current().clone() != BookWindowState::Player3RuneBook {
                            book_window_state.set(BookWindowState::Player3RuneBook).expect("Main_Learn_Button_System failed to change BookWindowState state to Player3RuneBook");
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
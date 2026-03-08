
use bevy::prelude::*;

use crate::arathia::GameState;

use crate::ui::ui_constants::*;

use crate::ui::character_creation::windows::creation::FinishButton;

use crate::load;





pub fn finish_character_creation_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor),
        (Changed<Interaction>, With<Button>, With<FinishButton>)>,
    mut game_state: ResMut<State<GameState>>,
) {
    for (interaction, mut color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {

                *color = PRESSED_BUTTON.into();

                load::load_new_game();

                // set GameState to Nexus
                if game_state.current().clone() != GameState::Nexus {
                    game_state.set(GameState::Nexus).expect("finish_character_creation_button_system() failed to change GameState to Nexus");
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
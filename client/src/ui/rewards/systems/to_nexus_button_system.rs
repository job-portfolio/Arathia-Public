
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::END_OF_BATTLE;

use crate::ui::rewards::windows::rewards_window::ToNexusButton;
use crate::arathia::GameState;



pub fn build_to_nexus_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor),
        (Changed<Interaction>, With<Button>, With<ToNexusButton>)>,
    mut game_state: ResMut<State<GameState>>,
) {
    for (interaction, mut color) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                
                *color = PRESSED_BUTTON.into();

                println!("build_to_nexus_button_system: Clicked!");

                // set GameState to Nexus
                if game_state.current().clone() != GameState::Nexus {
                    game_state.set(GameState::Nexus).expect("build_to_nexus_button_system failed to change GameState to Nexus");
                }

                unsafe {
                    END_OF_BATTLE = false;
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
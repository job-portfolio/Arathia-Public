
use bevy::prelude::*;
use bevy::app::AppExit;

use crate::load;
use crate::arathia::GameState;

use crate::ui::ui_constants::*;

use crate::splash_screen::windows::splash_window::SplashButtons;
use crate::splash_screen::windows::splash_window::SplashButtonType;



pub fn activate_splash_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &SplashButtons),
        (Changed<Interaction>, With<Button>)>,
    mut game_state: ResMut<State<GameState>>,
    mut exit: EventWriter<AppExit>
) {
    for (interaction, mut color, splash_button) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {
                *color = PRESSED_BUTTON.into();
                match splash_button.0 {
                    SplashButtonType::NewGame => {

                        // open CharacterCreation window
                        if game_state.current().clone() != GameState::CharacterCreation {
                            game_state.set(GameState::CharacterCreation).expect("build_splash_button_system failed to change game_state to GameState::CharacterCreation");
                        }
                    },
                    SplashButtonType::SavedGame => {

                        load::load_saved_game();

                        // go to nexus
                        if game_state.current().clone() != GameState::Nexus {
                            game_state.set(GameState::Nexus).expect("build_splash_button_system failed to change game_state to GameState::Nexus");
                        }
                    },
                    SplashButtonType::Exit => {

                        // Exit game
                        exit.send(AppExit);
                    },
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
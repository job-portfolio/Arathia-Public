
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use bevy::app::AppExit;

use crate::arathia::GameState;

use crate::ui::overlay::overlay_ui::OverlayMenuButtons;
use crate::ui::overlay::overlay_ui::ButtonType;


pub fn build_bottom_panel_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &OverlayMenuButtons),
        (Changed<Interaction>, With<Button>)>,
    mut game_state: ResMut<State<GameState>>,
    mut exit: EventWriter<AppExit>,
) {
    for (interaction, mut color, classic_button) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {
                *color = PRESSED_BUTTON.into();
                match classic_button.0 {
                    ButtonType::Profile => {
                        
                        // set GameState to Profile
                        if game_state.current().clone() != GameState::Profile {
                            game_state.set(GameState::Profile).expect("Overlay Button System failed to change GameState to Battle");
                        }
                    }
                    ButtonType::Bag => {

                        // set GameState to Inventory
                        if game_state.current().clone() != GameState::Inventory {
                            game_state.set(GameState::Inventory).expect("Overlay Button System failed to change state to Inventory");
                        }
                    },
                    ButtonType::Books => {

                        // set GameState to Crafting
                        if game_state.current().clone() != GameState::Books {
                            game_state.set(GameState::Books).expect("Overlay Button System failed to change state to Crafting");
                        }
                    },
                    ButtonType::Craft => {

                        // set GameState to Crafting
                        if game_state.current().clone() != GameState::Crafting {
                            game_state.set(GameState::Crafting).expect("Overlay Button System failed to change state to Crafting");
                        }
                    },
                    ButtonType::Shop => {
                        
                        // set GameState to Shop
                        if game_state.current().clone() != GameState::Shop {
                            game_state.set(GameState::Shop).expect("Overlay Button System failed to change GameState to Battle");
                        }
                    }
                    ButtonType::Learn => {

                        // set GameState to Learning
                        if game_state.current().clone() != GameState::Learning {
                            game_state.set(GameState::Learning).expect("Overlay Button System failed to change state to Learning");
                        }
                    }
                    ButtonType::Battle => {

                        // set GameState to Battle
                        if game_state.current().clone() != GameState::Battle {
                            game_state.set(GameState::Battle).expect("Overlay Button System failed to change GameState to Battle");
                        }
                    }
                    ButtonType::Options => {

                        // set GameState to Options
                        if game_state.current().clone() != GameState::Options {
                            game_state.set(GameState::Options).expect("Overlay Button System failed to change GameState to Options");
                        }
                    }
                    ButtonType::Exit => {
                        exit.send(AppExit);
                    }
                    ButtonType::Player1 => {
                        
                    }
                    ButtonType::Player2 => {
                        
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
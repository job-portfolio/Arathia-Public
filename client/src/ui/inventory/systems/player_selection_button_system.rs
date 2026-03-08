
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::inventory::windows::player_selection_window::PlayerButtons;
use crate::ui::inventory::windows::player_selection_window::ButtonType;

use crate::ui::overlay::overlay_ui::PlayerSelected;






pub fn player_selection_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &PlayerButtons),
        (Changed<Interaction>, With<PlayerButtons>)>,
    mut player_selected_state: ResMut<State<PlayerSelected>>,
) {
    for (interaction, mut color, classic_player) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                *color = PRESSED_BUTTON.into();
                match classic_player.0 {
                    ButtonType::Player1 => {

                        println!("player_select_button_system: BUTTON TYPE PLAYER 1 TRIGGERED");

                        let player_selection = player_selected_state.current().clone();

                        if player_selection != PlayerSelected::Player1 {

                            player_selected_state.set(PlayerSelected::Player1).expect("PlayerSelected not changed to Player1");

                            println!("PlayerSelection set to player1");
                        }
                    }
                    ButtonType::Player2 => {
                        println!("player_select_button_system: BUTTON TYPE PLAYER 2 TRIGGERED");

                        let player_selection = player_selected_state.current().clone();

                        if player_selection != PlayerSelected::Player2 {

                            player_selected_state.set(PlayerSelected::Player2).expect("PlayerSelected not changed to Player2");

                            println!("PlayerSelection set to player2");
                        }
                    }
                    ButtonType::Player3 => {
                        println!("player_select_button_system: BUTTON TYPE PLAYER 3 TRIGGERED");

                        let player_selection = player_selected_state.current().clone();

                        if player_selection != PlayerSelected::Player3 {

                            player_selected_state.set(PlayerSelected::Player3).expect("PlayerSelected not changed to Player3");

                            println!("PlayerSelection set to player3");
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
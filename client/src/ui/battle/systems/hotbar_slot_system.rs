
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::battle::windows::hotbars::ActionType;
use crate::battle::windows::hotbars::HotbarSlot;

use crate::battle::battle_ui::PlayerSelected;



use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;

use crate::PLAYER_ONE_ACTION;
use crate::PLAYER_TWO_ACTION;
use crate::PLAYER_THREE_ACTION;






pub fn activate_hotbar_slot_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &ActionType),
        (Changed<Interaction>, With<Button>, With<HotbarSlot>)>,
    player_selected_state: ResMut<State<PlayerSelected>>,
) {
    for (interaction, mut color, action_type) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {

                println!("activate_hotbar_slot_system: Clicked!");

                *color = PRESSED_BUTTON.into();

                let action = action_type.0;

                match player_selected_state.current().clone() {

                    PlayerSelected::Player1 => {

                        unsafe {
                            if PLAYER_ONE_ACTION != action {
                                PLAYER_ONE_ACTION = action;
                                PLAYER_ONE.set_action(action);
                            }
                        }
                    },
                    PlayerSelected::Player2 => {

                        unsafe {
                            if PLAYER_TWO_ACTION != action {
                                PLAYER_TWO_ACTION = action;
                                PLAYER_TWO.set_action(action);
                            }
                        }
                    },
                    PlayerSelected::Player3 => {

                        unsafe {
                            if PLAYER_THREE_ACTION != action {
                                PLAYER_THREE_ACTION = action;
                                PLAYER_THREE.set_action(action);
                            }
                        }
                    },
                    PlayerSelected::None => {}
                };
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
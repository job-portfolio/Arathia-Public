
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::battle::battle_ui::PlayerSelected;

use crate::battle::windows::player_sprites::CharacterTypeCollection;
use crate::battle::windows::player_sprites::CharacterType;

use crate::battle::battle_system::Target;
use crate::battle::battle_system::TargetType;


use crate::PLAYER_ONE_TARGET;
use crate::PLAYER_TWO_TARGET;
use crate::PLAYER_THREE_TARGET;





pub fn activate_target_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &CharacterTypeCollection),
        (Changed<Interaction>, With<Button>)>,
    selected_player_state: ResMut<State<PlayerSelected>>,
) {
    let selected_player = selected_player_state.current().clone();

    for (interaction, mut color, classic_button) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {
                *color = PRESSED_BUTTON.into();
                match classic_button.0 {
                    CharacterType::Player1 => {
                        
                        unsafe {
                            if selected_player == PlayerSelected::Player1 && PLAYER_ONE_TARGET.chosen_target != TargetType::Player1 {
                                PLAYER_ONE_TARGET = Target { chosen_target: TargetType::Player1 };
                            } else if selected_player == PlayerSelected::Player2 && PLAYER_TWO_TARGET.chosen_target != TargetType::Player1 {
                                PLAYER_TWO_TARGET = Target { chosen_target: TargetType::Player1 };
                            } else if selected_player == PlayerSelected::Player3 && PLAYER_THREE_TARGET.chosen_target != TargetType::Player1 {
                                PLAYER_THREE_TARGET = Target { chosen_target: TargetType::Player1 };
                            }
                        }
                    },
                    CharacterType::Player2 => {

                        unsafe {
                            if selected_player == PlayerSelected::Player1 && PLAYER_ONE_TARGET.chosen_target != TargetType::Player2 {
                                PLAYER_ONE_TARGET = Target { chosen_target: TargetType::Player2 };
                            } else if selected_player == PlayerSelected::Player2 && PLAYER_TWO_TARGET.chosen_target != TargetType::Player2 {
                                PLAYER_TWO_TARGET = Target { chosen_target: TargetType::Player2 };
                            } else if selected_player == PlayerSelected::Player3 && PLAYER_THREE_TARGET.chosen_target != TargetType::Player2 {
                                PLAYER_THREE_TARGET = Target { chosen_target: TargetType::Player2 };
                            }
                        }
                    },
                    CharacterType::Player3 => {

                        unsafe {
                            if selected_player == PlayerSelected::Player1 && PLAYER_ONE_TARGET.chosen_target != TargetType::Player3 {
                                PLAYER_ONE_TARGET = Target { chosen_target: TargetType::Player3 };
                            } else if selected_player == PlayerSelected::Player2 && PLAYER_TWO_TARGET.chosen_target != TargetType::Player3 {
                                PLAYER_TWO_TARGET = Target { chosen_target: TargetType::Player3 };
                            } else if selected_player == PlayerSelected::Player3 && PLAYER_THREE_TARGET.chosen_target != TargetType::Player3 {
                                PLAYER_THREE_TARGET = Target { chosen_target: TargetType::Player3 };
                            }
                        }
                    }
                    CharacterType::Creature1 => {
                        
                        unsafe {
                            if selected_player == PlayerSelected::Player1 && PLAYER_ONE_TARGET.chosen_target != TargetType::Creature1 {
                                PLAYER_ONE_TARGET = Target { chosen_target: TargetType::Creature1 };
                            } else if selected_player == PlayerSelected::Player2 && PLAYER_TWO_TARGET.chosen_target != TargetType::Creature1 {
                                PLAYER_TWO_TARGET = Target { chosen_target: TargetType::Creature1 };
                            } else if selected_player == PlayerSelected::Player3 && PLAYER_THREE_TARGET.chosen_target != TargetType::Creature1 {
                                PLAYER_THREE_TARGET = Target { chosen_target: TargetType::Creature1 };
                            }
                        }
                    },
                    CharacterType::Creature2 => {
                        
                        unsafe {
                            if selected_player == PlayerSelected::Player1 && PLAYER_ONE_TARGET.chosen_target != TargetType::Creature2 {
                                PLAYER_ONE_TARGET = Target { chosen_target: TargetType::Creature2 };
                            } else if selected_player == PlayerSelected::Player2 && PLAYER_TWO_TARGET.chosen_target != TargetType::Creature2 {
                                PLAYER_TWO_TARGET = Target { chosen_target: TargetType::Creature2 };
                            } else if selected_player == PlayerSelected::Player3 && PLAYER_THREE_TARGET.chosen_target != TargetType::Creature2 {
                                PLAYER_THREE_TARGET = Target { chosen_target: TargetType::Creature2 };
                            }
                        }
                    }
                    CharacterType::Creature3 => {

                        unsafe {
                            if selected_player == PlayerSelected::Player1 && PLAYER_ONE_TARGET.chosen_target != TargetType::Creature3 {
                                PLAYER_ONE_TARGET = Target { chosen_target: TargetType::Creature3 };
                            } else if selected_player == PlayerSelected::Player2 && PLAYER_TWO_TARGET.chosen_target != TargetType::Creature3 {
                                PLAYER_TWO_TARGET = Target { chosen_target: TargetType::Creature3 };
                            } else if selected_player == PlayerSelected::Player3 && PLAYER_THREE_TARGET.chosen_target != TargetType::Creature3 {
                                PLAYER_THREE_TARGET = Target { chosen_target: TargetType::Creature3 };
                            }
                        }
                    }
                    CharacterType::None => {}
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
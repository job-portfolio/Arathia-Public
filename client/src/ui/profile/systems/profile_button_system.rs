
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::profile::profile_ui::ProfileState;

use crate::ui::profile::windows::profile_window::ProfileButtons;
use crate::ui::profile::windows::profile_window::ProfileType;



pub fn build_profile_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &ProfileButtons),
        (Changed<Interaction>, With<Button>)>,
    mut profile_state: ResMut<State<ProfileState>>,
) {
    for (interaction, mut color, classic_button) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {
                *color = PRESSED_BUTTON.into();
                match classic_button.0 {
                    ProfileType::Player1 => {
                        if *profile_state.current() != ProfileState::Player1 {
                            profile_state.set(ProfileState::Player1).expect("build_profile_button_system failed to change profile_state to ProfileType::Player1");
                        }
                    },
                    ProfileType::Player2 => {
                        if *profile_state.current() != ProfileState::Player2 {
                            profile_state.set(ProfileState::Player2).expect("build_profile_button_system failed to change profile_state to ProfileType::Player2");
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
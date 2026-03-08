

use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::overlay::windows::side_panel_toggle::SideButtons;
use crate::ui::overlay::windows::side_panel_toggle::SideButtonType;

use crate::ui::overlay::overlay_ui::SidePanelState;



pub fn build_side_panel_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &SideButtons),
        (Changed<Interaction>, With<Button>)>,
    mut side_panel_state: ResMut<State<SidePanelState>>,
) {
    for (interaction, mut color, classic_button) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {
                *color = PRESSED_BUTTON.into();
                match classic_button.0 {
                    SideButtonType::Avatars => {

                        if side_panel_state.current().clone() != SidePanelState::Avatars {
                            side_panel_state.set(SidePanelState::Avatars).expect("build_side_panel_button_system failed to change SidePanelState state to Avatars");
                        }
                    },
                    SideButtonType::Resources => {

                        if side_panel_state.current().clone() != SidePanelState::Resources {
                            side_panel_state.set(SidePanelState::Resources).expect("build_side_panel_button_system failed to change SidePanelState to Resources");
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
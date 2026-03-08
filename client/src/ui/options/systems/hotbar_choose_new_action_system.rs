
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::battle::windows::hotbars::ActionType;
use crate::ui::options::windows::hotbar_assign_window::SetHotbarSlot;

use crate::ui::options::options_ui::HotbarChoice;
use crate::ui::options::options_ui::OptionsState;

use crate::constants::hotbar;





pub fn activate_choose_new_action_for_hotbar_slot_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &ActionType),
        (Changed<Interaction>, With<Button>, With<SetHotbarSlot>)>,
    hotbar_choice_state: ResMut<State<HotbarChoice>>,
    mut options_state: ResMut<State<OptionsState>>,
) {
    for (interaction, mut color, action_type) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {

                println!("activate_hotbar_slot_system_for_options: Clicked!");

                *color = PRESSED_BUTTON.into();

                let action = action_type.0;

                let hotbar_index = hotbar_choice_state.current().0;

                hotbar::set_new_action_to_hotbar(hotbar_index, action);


                // set OptionsState to AssignHotbar
                if options_state.current().clone() != OptionsState::Hotbar {
                    options_state.set(OptionsState::Hotbar).expect("activate_choose_new_action_for_hotbar_slot_system failed to change OptionsState to Hotbar");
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
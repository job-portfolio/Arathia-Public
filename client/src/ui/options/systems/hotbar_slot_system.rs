
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::options::options_ui::HotbarChoice;
use crate::ui::options::options_ui::OptionsState;
use crate::ui::options::windows::hotbar_window::SlotNumber;
use crate::battle::windows::hotbars::HotbarSlot;



pub fn activate_hotbar_slot_system_for_options(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &SlotNumber),
        (Changed<Interaction>, With<Button>, With<HotbarSlot>)>,
    mut hotbar_choice_state: ResMut<State<HotbarChoice>>,
    mut options_state: ResMut<State<OptionsState>>,
) {
    for (interaction, mut color, slot_number) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {

                println!("activate_hotbar_slot_system_for_options: Clicked!");

                *color = PRESSED_BUTTON.into();

                // set HotbarChoice to slot_number
                if hotbar_choice_state.current().clone().0 != slot_number.0 {
                    hotbar_choice_state.set( HotbarChoice (slot_number.0) ).expect("activate_hotbar_slot_system_for_options failed to change HotbarChoice to slot_number");
                }

                // set OptionsState to AssignHotbar
                if options_state.current().clone() != OptionsState::AssignHotbarPage1 {
                    options_state.set(OptionsState::AssignHotbarPage1).expect("build_options_button_system failed to change options_state to OptionType::Keyboard");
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
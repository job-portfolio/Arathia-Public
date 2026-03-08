
use bevy::prelude::*;
use crate::ui::ui_constants::*;

use crate::ui::inventory::windows::organise_inventory_window::OrganiseButton;
use crate::ui::inventory::windows::organise_inventory_window::OrganiseState;










pub fn activate_organise_inventory_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor),
        (Changed<Interaction>, With<OrganiseButton>)>,
    mut organise_state: ResMut<State<OrganiseButton>>
) {
    for (interaction, mut color) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                *color = PRESSED_BUTTON.into();


                if organise_state.current().0 == OrganiseState::Off {
                    organise_state.set(OrganiseButton(OrganiseState::On)).expect("organise_inventory_system cannot change OrganiseButton to OrganiseState::On");
                    println!("Organisation state set to On");
                } else {
                    organise_state.set(OrganiseButton(OrganiseState::Off)).expect("organise_inventory_system cannot change OrganiseButton to OrganiseState::Off");
                    println!("Organisation state set to Off");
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
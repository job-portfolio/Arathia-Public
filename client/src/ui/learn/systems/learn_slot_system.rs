
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::learn::learn_ui::CraftingRequirementsData;
use crate::ui::learn::learn_ui::LearnSlot;
use crate::ui::learn::learn_ui::CraftChoice;

use crate::ui::general::item_details;
use crate::ui::general::item_details::ItemDetailsWindow;

use crate::ui::general::notification_window::NotificationWindow;





// ----------------------------------------------
// Function build Learn Slot system

pub fn build_learn_slot_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &CraftingRequirementsData),
        (Changed<Interaction>, With<Button>, With<LearnSlot>)>,
    mut crafting_choice: ResMut<State<CraftChoice>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut item_details_window_query: Query<Entity, With<ItemDetailsWindow>>,
    mut notification_window_query: Query<Entity, With<NotificationWindow>>,
) {
    for (interaction, mut color, crafting_requirements) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                
                *color = PRESSED_BUTTON.into();

                println!("build_learn_slot_system: Clicked!");

                // set the CraftChoice to the selected items CraftingRequirements
                let new_state = crafting_requirements.requirements.clone();
                let current_state = crafting_choice.current().crafting_requirements.clone();

                if current_state != new_state {
                    crafting_choice.set(CraftChoice { crafting_requirements: new_state } ).expect("build_crafting_slot_system was unable to set CraftChoice to crafting_requirements.requirements");
                }

                // despawn notification window
                for entity in notification_window_query.iter_mut(){
                    commands.entity(entity).despawn_recursive();
                }
                
                // despawn Item Details Window
                for entity in item_details_window_query.iter_mut(){
                    commands.entity(entity).despawn_recursive();
                }

                let item = crafting_requirements.requirements.get_item();
                
                // spawn Item Details Window
                item_details::build_item_details_window(&mut commands, &asset_server, &item);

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



use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::general::crafting_requirements::CraftingRequirementsWindow;
use crate::ui::general::item_details::ItemDetailsWindow;
use crate::ui::general::item_details;
use crate::ui::general::crafting_requirements;

use crate::ui::crafting::crafting_ui::CraftingSlot;
use crate::ui::crafting::crafting_ui::CraftingRequirementsData;
use crate::ui::crafting::crafting_ui::CraftChoice;
use crate::ui::overlay::overlay_ui::RefreshSidePanelState;

use crate::ui::general::notification_window::NotificationWindow;



pub fn build_craft_slot_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &CraftingRequirementsData),
        (Changed<Interaction>, With<Button>, With<CraftingSlot>)>,
    mut crafting_choice: ResMut<State<CraftChoice>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut window_query: Query<Entity, With<CraftingRequirementsWindow>>,
    mut refresh_side_panel_state: ResMut<State<RefreshSidePanelState>>,
    mut item_details_window_query: Query<Entity, With<ItemDetailsWindow>>,
    mut notifications_window_query: Query<Entity, With<NotificationWindow>>
) {
    for (interaction, mut color, crafting_requirements) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                
                *color = PRESSED_BUTTON.into();

                println!("build_crafting_slot_system: Clicked!");

                // set the CraftChoice to the selected items CraftingRequirements
                let new_state = crafting_requirements.requirements.clone();
                let current_state = crafting_choice.current().crafting_requirements.clone();

                if current_state != new_state {
                    crafting_choice.set(CraftChoice { crafting_requirements: new_state } ).expect("build_crafting_slot_system was unable to set CraftChoice to crafting_requirements.requirements");
                }

                // despawn CraftingRequirements window
                for entity in window_query.iter_mut(){
                    commands.entity(entity).despawn_recursive();
                }

                // despawn Item Details Window
                for entity in item_details_window_query.iter_mut(){
                    commands.entity(entity).despawn_recursive();
                }

                // despawn Notifications window
                for entity in notifications_window_query.iter_mut(){
                    commands.entity(entity).despawn_recursive();
                }

                // Ensure RefreshSidePanelState is set to None
                if refresh_side_panel_state.current().clone() != RefreshSidePanelState::None {
                    refresh_side_panel_state.set(RefreshSidePanelState::None).expect("build_crafting_slot_system failed to change RefreshSidePanelState to None");
                }

                let item = crafting_requirements.requirements.get_item();
                
                // spawn Item Details Window
                item_details::build_item_details_window(&mut commands, &asset_server, &item);


                crafting_requirements::build_crafting_requirements_window(&mut commands, &asset_server, &crafting_requirements.requirements);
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
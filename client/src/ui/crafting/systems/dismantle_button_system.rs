
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::overlay::overlay_ui::RefreshSidePanelState;

use crate::ui::crafting::crafting_ui::RefreshDismantleSlots;

use crate::ui::crafting::crafting_logic;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::load;

use crate::ui::crafting::windows::dismantle::SelectedDismantleItem;

use crate::ui::crafting::crafting_ui::DismantleButton;
use crate::ui::crafting::crafting_ui::DismantleCompleted;
use crate::ui::crafting::crafting_ui::CompletedType;

use crate::ui::general::notification_window;

use crate::PLAYER_ONE;


pub fn build_dismantle_button_system(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut interaction_query: Query<
        (&Interaction, &mut UiColor),
        (Changed<Interaction>, With<Button>, With<DismantleButton>)>,
    selected_item: ResMut<State<SelectedDismantleItem>>,
    mut refresh_side_panel_state: ResMut<State<RefreshSidePanelState>>,
    mut refresh_dismantle_slots: ResMut<State<RefreshDismantleSlots>>,
    mut dismantle_completed_state: ResMut<State<DismantleCompleted>>
    
) {
    for (interaction, mut color) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                
                *color = PRESSED_BUTTON.into();

                println!("build_dismantle_button_system: Clicked!");

                let inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");
                
                let reference = selected_item.current().clone().inventory_reference;

                unsafe {

                    let (dismantle_was_successful, title, message) = crafting_logic::dismantle_item_ui(&mut PLAYER_ONE, inventory , reference);

                    let colour = match dismantle_was_successful {
                        true => Color::GREEN,
                        false => Color::RED
                    };

                    notification_window::build_notification_window(&mut commands, &asset_server, title.as_str(), message.as_str(), colour)
                }


                // Refresh the overlay resources panel
                if refresh_side_panel_state.current().clone() == RefreshSidePanelState::None {
                    refresh_side_panel_state.set(RefreshSidePanelState::Resources).expect("build_dismantle_button_system failed to change RefreshSidePanelState to Avatars");
                }

                // Refresh the dismantle slots panel
                if refresh_dismantle_slots.current().clone() != RefreshDismantleSlots::True {
                    refresh_dismantle_slots.set(RefreshDismantleSlots::True).expect("build_dismantle_button_system was unable to set RefreshDismantleSlots to True");
                }

                // Set DismantleCompleted to true
                if dismantle_completed_state.current().0 == CompletedType::False {
                    dismantle_completed_state.set(DismantleCompleted (CompletedType::True) ).expect("build_dismantle_button_system was unable to set DismantleCompleted to CompletedType::True");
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
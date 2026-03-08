
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::crafting::crafting_logic;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::load;

use crate::ui::crafting::crafting_ui::DismantleCompleted;
use crate::ui::crafting::crafting_ui::CompletedType;
use crate::ui::crafting::crafting_ui::RefreshDismantleSlots;

use crate::ui::general::crafting_requirements::CraftingRequirementsWindow;
use crate::ui::general::item_details::ItemDetailsWindow;
use crate::ui::general::item_details;
use crate::ui::general::crafting_requirements;

use crate::ui::crafting::windows::dismantle::SelectedDismantleItem;
use crate::ui::crafting::windows::dismantle::DismantleSlot;

use crate::ui::general::notification_window::NotificationWindow;




// ---------------------------------------------
// Function build Dismantle Slot system

pub fn build_dismantle_slot_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &SelectedDismantleItem),
        (Changed<Interaction>, With<Button>, With<DismantleSlot>)>,
    mut selected_item: ResMut<State<SelectedDismantleItem>>,
    mut refresh_dismantle_slots: ResMut<State<RefreshDismantleSlots>>,
    mut window_query: Query<Entity, With<CraftingRequirementsWindow>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut item_details_window_query: Query<Entity, With<ItemDetailsWindow>>,
    mut dismantle_completed_state: ResMut<State<DismantleCompleted>>,
    mut notifications_window_query: Query<Entity, With<NotificationWindow>>
) {
    for (interaction, mut color, new_selected_item) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {

                println!("build_dismantle_slot_system: Clicked!");

                *color = PRESSED_BUTTON.into();

                if selected_item.current().inventory_reference.clone() != new_selected_item.inventory_reference {
                    selected_item.set(SelectedDismantleItem {inventory_reference: new_selected_item.inventory_reference}).expect("Interaction was unable to set SelectedDismantleItem to new_selected_item.inventory_reference");
                }
                
                if refresh_dismantle_slots.current().clone() != RefreshDismantleSlots::False {
                    refresh_dismantle_slots.set(RefreshDismantleSlots::False).expect("Interaction was unable to set RefreshDismantleSlots to True");
                }
                
                let inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");
                
                let item = inventory.get_item_with_safety(new_selected_item.inventory_reference).clone();
                let item_name = item.name.clone();
                
                let mut crafting_requirements = crafting_logic::get_crafting_requirements(item_name.as_str());
                crafting_requirements = crafting_logic::apply_dismantle_conversion(crafting_requirements);
                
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
                
                // spawn Item Details Window
                item_details::build_item_details_window(&mut commands, &asset_server, &item);

                
                crafting_requirements::build_crafting_requirements_window(&mut commands, &asset_server, &crafting_requirements);
                
                // Set DismantleCompleted to false
                if dismantle_completed_state.current().0 != CompletedType::False {
                    dismantle_completed_state.set(DismantleCompleted (CompletedType::False) ).expect("build_dismantle_slot_system was unable to set DismantleCompleted to CompletedType::False");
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
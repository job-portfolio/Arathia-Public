
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::inventory::windows::inventory_slots_window::SelectedInventoryItem;
use crate::ui::inventory::windows::inventory_slots_window::InventorySlot;
use crate::ui::inventory::windows::inventory_slots_window::InventoryWindow;

use crate::ui::inventory::systems::equip_button_system::EquipButtonState;
use crate::ui::inventory::systems::equip_button_system::GetSelectedInventoryItem;

use crate::ui::general::item_details;
use crate::ui::general::item_details::ItemDetailsWindow;

use crate::ui::inventory::windows::organise_inventory_window::OrganiseButton;

use crate::ui::inventory::inventory_ui::SwapEvent;

use crate::ui::inventory::windows::organise_inventory_window::OrganiseState;

use crate::ui::inventory::inventory_logic::Inventory;
use crate::load;

use crate::ui::general::notification_window::NotificationWindow;





pub fn activate_inventory_slot_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &SelectedInventoryItem),
        (Changed<Interaction>, With<Button>, With<InventorySlot>)>,
    mut equip_button_state: ResMut<State<EquipButtonState>>,
    mut global_selected_item: ResMut<State<GetSelectedInventoryItem>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut window_query: Query<Entity, With<ItemDetailsWindow>>,
    mut inventory_window_query: Query<Entity, With<InventoryWindow>>,
    organise_state: ResMut<State<OrganiseButton>>,
    mut event: EventWriter<SwapEvent>,
    mut notification_window_query: Query<Entity, With<NotificationWindow>>,
) {
    for (interaction, mut color, selected_item) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {

                println!("inventory_slot_system: Clicked!");
                
                *color = PRESSED_BUTTON.into();

                // despawn notification window
                for entity in notification_window_query.iter_mut(){
                    commands.entity(entity).despawn_recursive();
                }

                
                let organisation_mode_is_active = check_organisation_state(&organise_state.current().0);

                // organise the inventory
                if organisation_mode_is_active {
                    if global_selected_item.current().inventory_reference == 0 {
                        global_selected_item.set(GetSelectedInventoryItem {inventory_reference: selected_item.inventory_reference}).expect("inventory_slot_system was unable to set GetSelectedInventoryItem inventory reference to selected_item.inventory_reference");
                    } else {
                        // swap inventory items.

                        let mut inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");

                        let item_1_reference: u32 = selected_item.inventory_reference;
                        let item_2_reference: u32 = global_selected_item.current().inventory_reference;

                        let item_1 = inventory.get_item_with_safety(item_1_reference);
                        let item_2 = inventory.get_item_with_safety(item_2_reference);

                        inventory.insert_item_at_index(item_2_reference, item_1);
                        inventory.insert_item_at_index(item_1_reference, item_2);

                        inventory.save_inventory();

                        // despawn inventory window
                        for entity in inventory_window_query.iter_mut(){
                            commands.entity(entity).despawn_recursive();
                        }

                        event.send( SwapEvent() );

                        global_selected_item.set(GetSelectedInventoryItem {inventory_reference: 0}).expect("inventory_slot_system was unable to set GetSelectedInventoryItem inventory_reference to zero");
                    }
                    ;
                // equip item process
                } else {

                    if equip_button_state.current().clone() != EquipButtonState::Equip {
                        println!("EquipButtonState::Equip state has set");
                        equip_button_state.set(EquipButtonState::Equip).expect("inventory_slot_system was unable to set EquipButtonState to Equip");
                    }

                    if global_selected_item.current().inventory_reference.clone() != selected_item.inventory_reference{
                        global_selected_item.set(GetSelectedInventoryItem {inventory_reference: selected_item.inventory_reference}).expect("inventory_slot_system was unable to set GetSelectedInventoryItem to selected_item.inventory_reference");
                    }

                    // despawn Item Details window
                    for entity in window_query.iter_mut(){
                        commands.entity(entity).despawn_recursive();
                    }

                    let inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");

                    let reference = selected_item.inventory_reference;

                    let item = inventory.get_item_with_safety(reference);
                    
                    // spawn Item Details Window
                    item_details::build_item_details_window(&mut commands, &asset_server, &item);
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


fn check_organisation_state(organise_state: &OrganiseState) -> bool {

    if organise_state.clone() == OrganiseState::On {
        true
    } else {
        false
    }
}
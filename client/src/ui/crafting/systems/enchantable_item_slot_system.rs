
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::inventory::inventory_logic::Inventory;
use crate::load;

use crate::ui::crafting::windows::enchantable_items::SelectedEnchantableItem;
use crate::ui::crafting::windows::enchantable_items::EnchantableItemSlot;

use crate::ui::general::item_details;
use crate::ui::general::item_details::ItemDetailsWindow;

use crate::ui::crafting::crafting_ui::RefreshEnchantSlots;

use crate::ui::general::notification_window::NotificationWindow;






// ---------------------------------------------
// Function build Enchantable Item Slot system

pub fn build_enchantable_item_slot_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &SelectedEnchantableItem),
        (Changed<Interaction>, With<Button>, With<EnchantableItemSlot>)>,
    mut selected_item: ResMut<State<SelectedEnchantableItem>>,
    mut refresh_enchanting_slots: ResMut<State<RefreshEnchantSlots>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut item_details_window_query: Query<Entity, With<ItemDetailsWindow>>,
    mut notifications_window_query: Query<Entity, With<NotificationWindow>>
) {
    for (interaction, mut color, new_selected_item) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {

                println!("build_dismantle_slot_system: Clicked!");

                *color = PRESSED_BUTTON.into();

                if selected_item.current().inventory_reference.clone() != new_selected_item.inventory_reference {
                    selected_item.set(SelectedEnchantableItem {inventory_reference: new_selected_item.inventory_reference}).expect("Interaction was unable to set SelectedEnchantableItem to new_selected_item.inventory_reference");
                }

                if refresh_enchanting_slots.current().clone() != RefreshEnchantSlots::False {
                    refresh_enchanting_slots.set(RefreshEnchantSlots::False).expect("Interaction was unable to set RefreshEnchantSlots to True");
                }

                let inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");

                let item = inventory.get_item_with_safety(new_selected_item.inventory_reference).clone();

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
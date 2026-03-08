
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::inventory::inventory_logic::Inventory;
use crate::load;

use crate::ui::crafting::windows::enchanting_scrolls::SelectedEnchantingScrollItem;
use crate::ui::crafting::windows::enchanting_scrolls::EnchantingScrollSlot;

use crate::ui::general::scroll_details::ScrollDetailsWindow;
use crate::ui::general::scroll_details;

use crate::ui::general::notification_window::NotificationWindow;






// ---------------------------------------------
// Function build Enchanting Scroll Slot system

pub fn build_enchanting_scroll_slot_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &SelectedEnchantingScrollItem),
        (Changed<Interaction>, With<Button>, With<EnchantingScrollSlot>)>,
    mut selected_item: ResMut<State<SelectedEnchantingScrollItem>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut window_query: Query<Entity, With<ScrollDetailsWindow>>,
    mut notifications_window_query: Query<Entity, With<NotificationWindow>>
) {
    for (interaction, mut color, new_selected_item) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {

                println!("build_dismantle_slot_system: Clicked!");

                *color = PRESSED_BUTTON.into();

                if selected_item.current().inventory_reference.clone() != new_selected_item.inventory_reference {
                    selected_item.set(SelectedEnchantingScrollItem {inventory_reference: new_selected_item.inventory_reference}).expect("Interaction was unable to set SelectedEnchantingScrollItem to new_selected_item.inventory_reference");
                }

                let inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");

                let item = inventory.get_item_with_safety(new_selected_item.inventory_reference).clone();

                // despawn Item Details window
                for entity in window_query.iter_mut(){
                    commands.entity(entity).despawn_recursive();
                }

                // despawn Notifications window
                for entity in notifications_window_query.iter_mut(){
                    commands.entity(entity).despawn_recursive();
                }

                // spawn Item Details Window
                scroll_details::build_scroll_details_window(&mut commands, &asset_server, &item);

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
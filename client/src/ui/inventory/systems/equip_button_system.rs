
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::inventory::windows::equip_button_window::EquipButton;

use crate::ui::overlay::overlay_ui::PlayerSelected;

use crate::ui::inventory::inventory_logic::Inventory;
use crate::load;
use crate::items::SlotType;

use crate::ui::general::notification_window;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;



#[derive(Debug, Clone, Eq, PartialEq, Hash, Component)]
pub struct GetSelectedEquipmentItem {
    pub item_slot_reference: u32,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Component)]
pub struct GetSelectedInventoryItem {
    pub inventory_reference: u32,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum EquipButtonState {
    Equip,
    Unequip,
    None,
    Refresh
}






pub fn equip_button_system(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut interaction_query: Query<
        (&Interaction, &mut UiColor),
        (Changed<Interaction>, With<EquipButton>)>,
    selected_item: ResMut<State<GetSelectedInventoryItem>>,
    player_selected: ResMut<State<PlayerSelected>>,
    mut equip_button_state: ResMut<State<EquipButtonState>>
) {
    for (interaction, mut color) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {

                *color = PRESSED_BUTTON.into();

                let mut inventory_01: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");

                unsafe {
                    let player = match player_selected.current().clone() {
                        PlayerSelected::Player1 => &mut PLAYER_ONE,
                        PlayerSelected::Player2 => &mut PLAYER_TWO,
                        PlayerSelected::Player3 => &mut PLAYER_THREE,
                        PlayerSelected::None => &mut PLAYER_ONE
                    };
                
                    let reference = selected_item.current().inventory_reference;

                    let item = inventory_01.get_item_with_safety(reference);

                    if item.slot == SlotType::Unequippable {

                        let notification_title = format!("Item not equipped");
                        let notification_message = format!("{} is not an equippable item", item.name);

                        notification_window::build_notification_window(&mut commands, &asset_server, notification_title.as_str(), notification_message.as_str(), Color::RED);

                    } else if player.level >= item.level {

                        item.equip_item_ui(player);

                        inventory_01.remove_item(reference);
                        inventory_01.save_inventory();

                        equip_button_state.set(EquipButtonState::Refresh).expect("EQUIP_BUTTON_SYSTEM cannot change EquipButtonState to Refresh");

                        // notification window
                        let notification_title = format!("Item Equipped successfully!");
                        let notification_message = format!("{}", item.name);

                        notification_window::build_notification_window(&mut commands, &asset_server, notification_title.as_str(), notification_message.as_str(), Color::GREEN);

                    } else {

                        let notification_title = format!("Item not equipped");
                        let notification_message = format!("{} does not meet the level requirement to equip the item. Player level is {}. Level requirement is {}", player.name, player.level, item.level);

                        notification_window::build_notification_window(&mut commands, &asset_server, notification_title.as_str(), notification_message.as_str(), Color::RED);
                    }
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
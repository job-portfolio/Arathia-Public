
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::inventory::systems::equip_button_system::GetSelectedEquipmentItem;
use crate::ui::inventory::systems::equip_button_system::EquipButtonState;

use crate::ui::inventory::windows::unequip_button_window::UnequipButton;

use crate::ui::overlay::overlay_ui::PlayerSelected;

use crate::ui::inventory::inventory_logic::Inventory;
use crate::load;

use crate::ui::general::notification_window;



use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;









pub fn unequip_button_system(
    mut commands: Commands, 
    asset_server: Res<AssetServer>,
    mut interaction_query: Query<
        (&Interaction, &mut UiColor),
        (Changed<Interaction>, With<UnequipButton>)>,
    selected_item: ResMut<State<GetSelectedEquipmentItem>>,
    player_selected: ResMut<State<PlayerSelected>>,
    mut equip_button_state: ResMut<State<EquipButtonState>>
) {
    for (interaction, mut color) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                println!("UNEQUIP_BUTTON_SYSTEM: CLICKED");
                *color = PRESSED_BUTTON.into();

                println!("UNEQUIP_BUTTON_SYSTEM: selected_item: {}", selected_item.current().item_slot_reference);

                let inventory_01: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");
    
                let reference = selected_item.current().item_slot_reference;

                unsafe {

                    let player = match player_selected.current().clone() {
                        PlayerSelected::Player1 => &mut PLAYER_ONE,
                        PlayerSelected::Player2 => &mut PLAYER_TWO,
                        PlayerSelected::Player3 => &mut PLAYER_THREE,
                        PlayerSelected::None => &mut PLAYER_ONE
                    };

                    player.unequip_item_ui(inventory_01, reference);
                }

                equip_button_state.set(EquipButtonState::Refresh).expect("EQUIP_BUTTON_SYSTEM cannot change EquipButtonState to Refresh");


                // spawn notification window
                let notification_title = format!("Item has been unequipped");
                let notification_message = format!("");

                notification_window::build_notification_window(&mut commands, &asset_server, notification_title.as_str(), notification_message.as_str(), Color::GREEN);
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
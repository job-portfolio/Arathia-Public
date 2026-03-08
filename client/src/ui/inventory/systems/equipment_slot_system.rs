
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::inventory::systems::equip_button_system::GetSelectedEquipmentItem;
use crate::ui::inventory::systems::equip_button_system::EquipButtonState;

use crate::ui::overlay::overlay_ui::PlayerSelected;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;

use crate::ui::inventory::windows::equipment_window::EquipmentSlot;
use crate::ui::inventory::windows::equipment_window::SelectedEquipmentItem;

use crate::ui::general::item_details;
use crate::ui::general::item_details::ItemDetailsWindow;

use crate::ui::general::notification_window::NotificationWindow;

use crate::character::Player;




pub fn activate_equipment_slot_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &SelectedEquipmentItem),
        (Changed<Interaction>, With<Button>, With<EquipmentSlot>)>,
    mut equip_button_state: ResMut<State<EquipButtonState>>,
    mut global_selected_item: ResMut<State<GetSelectedEquipmentItem>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut window_query: Query<Entity, With<ItemDetailsWindow>>,
    player_selected_state: ResMut<State<PlayerSelected>>,
    mut notification_window_query: Query<Entity, With<NotificationWindow>>
) {
    for (interaction, mut color, selected_item) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                
                *color = PRESSED_BUTTON.into();

                println!("equipment_slot_system: Clicked!");
                
                if equip_button_state.current().clone() != EquipButtonState::Unequip {
                    println!("EquipButtonState::Unequip state has set");
                    equip_button_state.set(EquipButtonState::Unequip).expect("Interaction was unable to set EquipButtonState to Unequip");
                }

                if global_selected_item.current().item_slot_reference.clone() != selected_item.item_slot_reference{
                    global_selected_item.set(GetSelectedEquipmentItem {item_slot_reference: selected_item.item_slot_reference}).expect("Interaction was unable to set GetSelectedEquipmentItem to selected_item.item_slot_reference");
                }

                // despawn Notification window
                for entity in notification_window_query.iter_mut(){
                    commands.entity(entity).despawn_recursive();
                }

                // despawn Item Details window
                for entity in window_query.iter_mut(){
                    commands.entity(entity).despawn_recursive();
                }

                let reference = selected_item.item_slot_reference;

                let player_selected = player_selected_state.current().clone();

                let player: &Player = match player_selected {
                    PlayerSelected::Player1 => unsafe{&PLAYER_ONE},
                    PlayerSelected::Player2 => unsafe{&PLAYER_TWO},
                    PlayerSelected::Player3 => unsafe{&PLAYER_THREE},
                    PlayerSelected::None => unsafe{&PLAYER_ONE}
                };

                let item = player.get_equipped_item(reference);
                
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
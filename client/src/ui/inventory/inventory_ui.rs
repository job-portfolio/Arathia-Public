use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::arathia::GameState;

use crate::ui::overlay::overlay_ui::PlayerSelected;

use crate::ui;

use crate::ui::inventory::windows::player_selection_window;
use crate::ui::inventory::windows::equip_button_window;
use crate::ui::inventory::windows::unequip_button_window;
use crate::ui::inventory::windows::inventory_slots_window;
use crate::ui::inventory::windows::equipment_window;

use crate::ui::inventory::windows::organise_inventory_window;
use crate::ui::inventory::windows::organise_inventory_window::OrganiseButton;
use crate::ui::inventory::windows::organise_inventory_window::OrganiseState;

use crate::ui::inventory::systems::player_selection_button_system;
use crate::ui::inventory::systems::equip_button_system;
use crate::ui::inventory::systems::unequip_button_system;

use crate::ui::inventory::systems::equip_button_system::EquipButtonState;
use crate::ui::inventory::systems::equip_button_system::GetSelectedEquipmentItem;
use crate::ui::inventory::systems::equip_button_system::GetSelectedInventoryItem;

use crate::ui::inventory::systems::equipment_slot_system;
use crate::ui::inventory::systems::inventory_slot_system;
use crate::ui::inventory::systems::organise_inventory_system;

use crate::ui::inventory::systems::swap_event_system;

use crate::ui::general::notification_window;





#[derive(Clone, Inspectable)]
pub struct SwapEvent();





pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_state(EquipButtonState::None)
            .add_state(GetSelectedInventoryItem {inventory_reference: 0})
            .add_state(GetSelectedEquipmentItem {item_slot_reference: 0})
            .add_state(OrganiseButton(OrganiseState::None))

            .add_event::<SwapEvent>()

            .add_system_set(
                SystemSet::on_enter(GameState::Inventory)
                    .with_system(inventory_slots_window::create_inventory_slots_window)
                    .with_system(equipment_window::create_equipment_window)
                    .with_system(player_selection_window::build_player_selection_window)
                    .with_system(set_organise_state_to_off)
            )
            .add_system_set(
                SystemSet::on_update(GameState::Inventory)
                    .with_system(inventory_slot_system::activate_inventory_slot_system)
                    .with_system(equipment_slot_system::activate_equipment_slot_system)
                    .with_system(equip_button_system::equip_button_system)
                    .with_system(unequip_button_system::unequip_button_system)
                    .with_system(player_selection_button_system::player_selection_button_system)
                    .with_system(organise_inventory_system::activate_organise_inventory_system)
                    .with_system(swap_event_system::activate_swap_event_system)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::Inventory)
                    .with_system(inventory_slots_window::despawn_inventory_slots_window)
                    .with_system(equipment_window::despawn_equipment_window) 
                    .with_system(player_selection_window::despawn_player_selection_window)
                    .with_system(ui::general::item_details::despawn_item_details_window)
                    .with_system(equip_button_window::despawn_equip_button_window)
                    .with_system(unequip_button_window::despawn_unequip_button_window)
                    .with_system(reset_states_for_inventory)
                    .with_system(organise_inventory_window::despawn_organise_inventory_window)
                    .with_system(notification_window::despawn_notification_window)
            )

            .add_system_set(
                SystemSet::on_enter(PlayerSelected::Player1)
                    .with_system(equipment_window::despawn_equipment_window)
                    .with_system(equipment_window::create_equipment_window)
            )

            .add_system_set(
                SystemSet::on_enter(PlayerSelected::Player2)
                    .with_system(equipment_window::despawn_equipment_window)
                    .with_system(equipment_window::create_equipment_window)
            )

            .add_system_set(
                SystemSet::on_enter(PlayerSelected::Player3)
                    .with_system(equipment_window::despawn_equipment_window)
                    .with_system(equipment_window::create_equipment_window)
            )

            .add_system_set(
                SystemSet::on_enter(EquipButtonState::Equip)
                    .with_system(equip_button_window::build_equip_button_window)

            )
            .add_system_set(
                SystemSet::on_exit(EquipButtonState::Equip)
                    .with_system(equip_button_window::despawn_equip_button_window)
            )

            .add_system_set(
                SystemSet::on_enter(EquipButtonState::Unequip)
                    .with_system(unequip_button_window::build_unequip_button_window)
            )
            .add_system_set(
                SystemSet::on_exit(EquipButtonState::Unequip)
                .with_system(unequip_button_window::despawn_unequip_button_window)
            )

            .add_system_set(
                SystemSet::on_enter(OrganiseButton(OrganiseState::Off))
                    .with_system(organise_inventory_window::build_organise_inventory_on_window)
            )
            .add_system_set(
                SystemSet::on_exit(OrganiseButton(OrganiseState::Off))
                    .with_system(organise_inventory_window::despawn_organise_inventory_window)
            )
            .add_system_set(
                SystemSet::on_enter(OrganiseButton(OrganiseState::On))
                    .with_system(organise_inventory_window::build_organise_inventory_off_window)
            )
            .add_system_set(
                SystemSet::on_exit(OrganiseButton(OrganiseState::On))
                    .with_system(organise_inventory_window::despawn_organise_inventory_window)
            )

            .add_system_set(
                SystemSet::on_enter(EquipButtonState::Refresh)
                    .with_system(inventory_slots_window::despawn_inventory_slots_window.label("refresh_windows"))
                    .with_system(inventory_slots_window::create_inventory_slots_window.after("refresh_windows"))
                    .with_system(equipment_window::despawn_equipment_window.after("refresh_windows")) 
                    .with_system(equipment_window::create_equipment_window.after("refresh_windows"))
            )
            ;
    }
}








// ----------------------------------------------
// Reset states

fn reset_states_for_inventory (
    mut equip_button_state: ResMut<State<EquipButtonState>>,
    mut selected_inventory_item_state: ResMut<State<GetSelectedInventoryItem>>,
    mut selected_equipment_item_state: ResMut<State<GetSelectedEquipmentItem>>,
    mut organise_state: ResMut<State<OrganiseButton>>
) {
    // reset EquipButtonState to None
    if *equip_button_state.current() != EquipButtonState::None {
        equip_button_state.set( EquipButtonState::None ).expect("reset_states_for_options failed to change OptionsState to Hotbar");
    }

    // reset GetSelectedInventoryItem to 0
    if selected_inventory_item_state.current().inventory_reference != 0 {
        selected_inventory_item_state.set( GetSelectedInventoryItem {inventory_reference: 0} ).expect("reset_states_for_options failed to change OptionsState to None");
    }

    // set GetSelectedEquipmentItem to 0
    if selected_equipment_item_state.current().item_slot_reference != 0 {
        selected_equipment_item_state.set( GetSelectedEquipmentItem {item_slot_reference: 0} ).expect("reset_states_for_options failed to change OptionsState to Hotbar");
    }

    // set OrganiseButton to OrganiseState::None
    if organise_state.current().0 != OrganiseState::None {
        organise_state.set(OrganiseButton(OrganiseState::None)).expect("reset_states_for_options cannot change OrganiseButton to OrganiseState::None");
    }
}



fn set_organise_state_to_off(
    mut organise_state: ResMut<State<OrganiseButton>>
){
    if organise_state.current().0 == OrganiseState::None {
        organise_state.set(OrganiseButton(OrganiseState::Off)).expect("set_organise_state_to_off cannot change OrganiseButton to OrganiseState::Off");
        println!("INITIAL: Organisation state set to Off");
    }
}
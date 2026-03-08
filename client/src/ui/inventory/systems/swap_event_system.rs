
use bevy::prelude::*;

use crate::ui::inventory::inventory_ui::SwapEvent;

use crate::ui::inventory::windows::inventory_slots_window;





pub fn activate_swap_event_system(
    mut swap_event: EventReader<SwapEvent>,
    commands: Commands, 
    asset_server: Res<AssetServer>
) {
    
    // NOTE: Inventory window has already been despawns within the swap process of inventory_slot_system()
    if let Some(_event) = swap_event.iter().next() {
        println!("SWAP EVENT FIRED");
        inventory_slots_window::create_inventory_slots_window(commands, asset_server);
    }
}
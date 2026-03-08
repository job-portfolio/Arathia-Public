
use crate::character::Player;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::battle::battle_feed::Colour;

use crate::FEED;
use crate::USER_FRIENDLY_TARGET_NAME;




pub unsafe fn assign_stamina_potion(stamina: u32, item_name: &str, mut target: std::sync::MutexGuard<&mut Player>, mut inventory: std::sync::MutexGuard<Inventory>) {
    
    // check potion in inventory
    let (result, inventory_reference) = inventory.check_item_exists(item_name);

    if result == false {
        FEED.add_feed_element( format!("There is no {} potion in the inventory", item_name) , Colour::Orange );
        return
    }

    // check for full stamina    
    if target.enhanced_stats.stamina == target.max_stamina { 
        FEED.add_feed_element( format!("{} stamina is already full", USER_FRIENDLY_TARGET_NAME) , Colour::Orange );
        return
    }

    // Remove potion from inventory and apply stamina
    inventory.remove_item(inventory_reference);

    target.endure(stamina);
}

use crate::character::Player;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::battle::battle_feed::Colour;

use crate::FEED;
use crate::USER_FRIENDLY_ACTOR_NAME;
use crate::USER_FRIENDLY_TARGET_NAME;




pub unsafe fn assign_health_potion(heal: u32, stamina_cost: u32, item_name: &str, mut actor: std::sync::MutexGuard<&mut Player>, mut target: std::sync::MutexGuard<&mut Player>, mut inventory: std::sync::MutexGuard<Inventory>) {
    
    // check potion in inventory
    let (result, inventory_reference) = inventory.check_item_exists(item_name);

    if result == false {
        FEED.add_feed_element( format!("There is no {} potion in the inventory", item_name) , Colour::Orange );
        return
    }

    // check for sufficient stamina
    if actor.enhanced_stats.stamina < stamina_cost {
        FEED.add_feed_element( format!("{} has insufficient stamina to use {:?}.", USER_FRIENDLY_ACTOR_NAME, item_name) , Colour::Orange );
        return
    }
    
    // check for full health    
    if target.enhanced_stats.health == target.max_health { 
        FEED.add_feed_element( format!("{} health is already full", USER_FRIENDLY_TARGET_NAME) , Colour::Orange );
        return
    }
    
    // Remove potion from inventory and apply heal
    inventory.remove_item(inventory_reference);

    actor.enhanced_stats.stamina -= stamina_cost;

    target.heal(heal);
}

use crate::Action;
use crate::character::Player;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::battle::battle_feed::Colour;

use crate::FEED;
use crate::USER_FRIENDLY_ACTOR_NAME;



pub unsafe fn assign_damage_potion(action: Action, damage: u32, duration: u32, next_use_countdown: u32, stamina_cost: u32, item_name: &str, mut actor: std::sync::MutexGuard<&mut Player>, mut target: std::sync::MutexGuard<&mut Player>, mut inventory: std::sync::MutexGuard<Inventory>) {
    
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

    // check potion is not already active
    if target.damage_potion.1 != 0 {
        FEED.add_feed_element( format!("{} is already active.", item_name) , Colour::Orange );
        return
    }

    // check next_use_countdown is 0
    if target.damage_potion.3 != 0 {
        FEED.add_feed_element( format!("{} was applied recently, you must wait {} to use that potion again.", item_name, target.damage_potion.3) , Colour::Orange );
        return
    }

    // Remove potion from inventory and apply mana
    inventory.remove_item(inventory_reference);

    actor.enhanced_stats.stamina -= stamina_cost;
    
    target.enhanced_stats.physical_attack += damage;
    target.enhanced_stats.magical_attack += damage;
    target.damage_potion = (action, duration, damage, next_use_countdown);
}
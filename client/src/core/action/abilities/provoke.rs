
use crate::Action;
use crate::character::Player;
use crate::skills;
use crate::runebook::RuneBook;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::constants::reagents;
use crate::battle::battle_feed::Colour;
use crate::constants::aggro;

use crate::FEED;
use crate::USER_FRIENDLY_ACTOR_NAME;
use crate::USER_FRIENDLY_TARGET_NAME;




pub unsafe fn assign_provoke(stamina_cost: u32, action: Action, mut actor: std::sync::MutexGuard<&mut Player>, runebook: &std::sync::MutexGuard<RuneBook>, inventory: std::sync::MutexGuard<Inventory>) {    

    // check for learnt melee ability
    if !runebook.ability_learnt(action) { 
        FEED.add_feed_element( format!("{} has not learnt {:?}", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    // check for sufficient stamina
    if actor.enhanced_stats.stamina < stamina_cost {
        FEED.add_feed_element( format!("{} has insufficient stamina to use {:?}", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    // consume reagents
    let insufficient_reagents = reagents::consume_reagents( reagents::get_reagent_requirements(&action), inventory );

    if insufficient_reagents {
        FEED.add_feed_element( format!("{} has insufficient reagents to cast {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    let aggro_value = aggro::get_aggro_value(action);
    // THE FUNCTIONALITY FOR AGGROCOUNTER IS HANDLED BEFORE TAKE_TURN IN BATTLE_SYSTEM

    actor.enhanced_stats.stamina -= stamina_cost;
    actor.physical_hits += 1;
    skills::check_rewards(actor);

    FEED.add_feed_element( format!("{} taunted {} with {:?} for {} {}", USER_FRIENDLY_ACTOR_NAME, USER_FRIENDLY_TARGET_NAME, action, aggro_value.to_string(), " aggro points") , Colour::White );
}
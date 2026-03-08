
use crate::Action;
use crate::character::Player;
use crate::skills;
use crate::runebook::RuneBook;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::constants::reagents;
use crate::battle::battle_feed::Colour;
use crate::core::action::protection;

use crate::FEED;
use crate::USER_FRIENDLY_ACTOR_NAME;
use crate::USER_FRIENDLY_TARGET_NAME;




pub unsafe fn assign_slash(mut damage: u32, stamina_cost: u32, action: Action, mut actor: std::sync::MutexGuard<&mut Player>, mut target: std::sync::MutexGuard<&mut Player>, runebook: &std::sync::MutexGuard<RuneBook>, inventory: std::sync::MutexGuard<Inventory>) {    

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

    // additional damage generated from physical attack stat
    let extra_attack = actor.enhanced_stats.physical_attack;
    let extra_defence = target.enhanced_stats.physical_defence;

    // check damage is not negative
    let check: i32 = damage as i32 + extra_attack as i32 - extra_defence as i32;
    
    if check < 0 {
        damage = 0;
    } else {
        damage = check as u32
    }
    // -------------------------------------

    // check if target is protected
    if target.check_protect() {

        damage = protection::distribute_direct_damage_to_protector(&target, damage);
    }
    // -------------------------------------

    actor.enhanced_stats.stamina -= stamina_cost;
    actor.physical_damage += damage;
    actor.physical_hits += 1;
    skills::check_rewards(actor);
    
    target.set_damage(damage);
    target.absorbed_damage += damage;

    FEED.add_feed_element( format!("{} hit with {:?} for {} {}", USER_FRIENDLY_ACTOR_NAME, action, damage.to_string(), " damage") , Colour::White );
    FEED.add_feed_element( format!("{} | health: {}", USER_FRIENDLY_TARGET_NAME, target.health().to_string()) , Colour::Orange );
}
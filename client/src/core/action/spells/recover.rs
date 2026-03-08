
use crate::Action;
use crate::character::Player;
use crate::skills;
use crate::spellbook::SpellBook;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::constants::reagents;

use crate::battle::battle_feed::Colour;

use crate::FEED;
use crate::USER_FRIENDLY_ACTOR_NAME;
use crate::USER_FRIENDLY_TARGET_NAME;



pub unsafe fn assign_recover(mut heal: u32, duration: u32, mana_cost: u32, action: Action, mut actor: std::sync::MutexGuard<&mut Player>, mut target: std::sync::MutexGuard<&mut Player>, spellbook: &std::sync::MutexGuard<SpellBook>, inventory: std::sync::MutexGuard<Inventory>) {
    
    // check for learnt spell
    if !spellbook.spell_learnt(action) { 
        FEED.add_feed_element( format!("{} has not learnt {:?}", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    // check for sufficient mana
    if actor.enhanced_stats.mana < mana_cost {
        FEED.add_feed_element( format!("{} has insufficient mana to cast {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    // check for full health    
    if target.enhanced_stats.health == target.max_health { 
        FEED.add_feed_element( format!("{} health is already full", USER_FRIENDLY_TARGET_NAME) , Colour::Orange );
        return
    }

    // consume reagents
    let insufficient_reagents = reagents::consume_reagents( reagents::get_reagent_requirements(&action), inventory );

    if insufficient_reagents {
        FEED.add_feed_element( format!("{} has insufficient reagents to cast {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    // additional healing generated from magical attack stat
    heal += actor.enhanced_stats.magical_attack / duration;

    // --
    actor.enhanced_stats.mana -= mana_cost;
    actor.healed_damage += heal * duration;
    actor.healed_hits += 1;

    target.recover = (action, duration, heal);

    FEED.add_feed_element( format!("{} has begun recovering", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );

    skills::check_rewards(actor);
}

use crate::Action;
use crate::character::Player;
use crate::skills;
use crate::spellbook::SpellBook;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::constants::reagents;
use crate::battle::battle_feed::Colour;
// use crate::take_turn_on_self;
// use crate::animation::ActiveAction;
// use std::sync::{Arc,Mutex};

use crate::FEED;
use crate::USER_FRIENDLY_ACTOR_NAME;
use crate::USER_FRIENDLY_TARGET_NAME;


pub unsafe fn assign_anger(duration: u32, next_use_countdown: u32, mana_cost: u32, action: Action, mut actor: std::sync::MutexGuard<&mut Player>, mut target: std::sync::MutexGuard<&mut Player>, spellbook: &std::sync::MutexGuard<SpellBook>, inventory: std::sync::MutexGuard<Inventory>) {

    // check for learnt spell
    if !spellbook.spell_learnt(action) { 
        FEED.add_feed_element( format!("You have not learnt {:?}", action) , Colour::Orange );
        return
    }

    // check for sufficient mana
    if actor.enhanced_stats.mana < mana_cost {
        FEED.add_feed_element( format!("{} has insufficient mana to cast {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    // consume reagents
    let insufficient_reagents = reagents::consume_reagents( reagents::get_reagent_requirements(&action), inventory );

    if insufficient_reagents {
        FEED.add_feed_element( format!("{} has insufficient reagents to cast {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    actor.enhanced_stats.mana -= mana_cost;
    actor.magical_hits += 1;
    skills::check_rewards(actor);

    target.anger = (action, duration, 0, next_use_countdown);

    FEED.add_feed_element( format!("{} has been angered", USER_FRIENDLY_TARGET_NAME) , Colour::Purple );
}
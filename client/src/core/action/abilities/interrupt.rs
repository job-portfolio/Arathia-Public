
use crate::Action;
use crate::character::Player;
use crate::skills;
use crate::runebook::RuneBook;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::constants::reagents;
use crate::battle::battle_feed::Colour;


use crate::FEED;
use crate::USER_FRIENDLY_ACTOR_NAME;
use crate::USER_FRIENDLY_TARGET_NAME;





pub unsafe fn assign_interrupt(stamina_cost: u32, duration: u32, next_use_countdown: u32, action: Action, mut actor: std::sync::MutexGuard<&mut Player>, mut target: std::sync::MutexGuard<&mut Player>, runebook: &std::sync::MutexGuard<RuneBook>, inventory: std::sync::MutexGuard<Inventory>) {
    
    // check for learnt spell
    if !runebook.ability_learnt(action) { 
        FEED.add_feed_element( format!("{} has not learnt {:?}", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    // check for sufficient stamina
    if actor.enhanced_stats.stamina < stamina_cost {
        FEED.add_feed_element( format!("{} has insufficient stamina to use {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    // consume reagents
    let insufficient_reagents = reagents::consume_reagents( reagents::get_reagent_requirements(&action), inventory );

    if insufficient_reagents {
        FEED.add_feed_element( format!("{} has insufficient reagents to cast {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }
    

    let magery_reduction: u16 = match action {
        Action::LesserInterrupt => target.enhanced_stats.magery / 20 * 2,
        Action::MinorInterrupt => target.enhanced_stats.magery / 20 * 3,
        Action::Interrupt => target.enhanced_stats.magery / 20 * 4,
        Action::MajorInterrupt => target.enhanced_stats.magery / 20 * 5,
        Action::GreaterInterrupt => target.enhanced_stats.magery / 20 * 6,
        _ => {
            println!("Error: assign_interrupt() failed to match Interrupt, please investigate");
            0
        }
    };

    actor.enhanced_stats.stamina -= stamina_cost;
    actor.magical_hits += 1;
    skills::check_rewards(actor);

    target.enhanced_stats.magery -= magery_reduction;
    target.interrupt = (action, duration, magery_reduction, next_use_countdown);

    FEED.add_feed_element( format!("{} cast {:?} on {}.", USER_FRIENDLY_ACTOR_NAME, action, USER_FRIENDLY_TARGET_NAME) , Colour::Orange );
}
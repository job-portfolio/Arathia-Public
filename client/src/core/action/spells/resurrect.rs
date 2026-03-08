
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





pub unsafe fn assign_resurrect(mana_cost: u32, action: Action, mut actor: std::sync::MutexGuard<&mut Player>, mut target: std::sync::MutexGuard<&mut Player>, spellbook: &std::sync::MutexGuard<SpellBook>, inventory: std::sync::MutexGuard<Inventory>) {
    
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
    if target.enhanced_stats.health != 0 { 
        FEED.add_feed_element( format!("{} is not dead, {:?} has no effect.", USER_FRIENDLY_TARGET_NAME, action) , Colour::Orange );
        return
    }

    // check target is valid (i.e. cannot resurrect self)
    if actor.name == target.name {
        FEED.add_feed_element( format!("{} cannot resurrect themselves", USER_FRIENDLY_TARGET_NAME) , Colour::Orange );
        return
    }

    // check target resurrect next_use_counter is zero
    if target.resurrect != 0 {
        FEED.add_feed_element( format!("{} can be resurrected in {} turns", USER_FRIENDLY_TARGET_NAME, target.resurrect) , Colour::Orange );
        return
    }

    // consume reagents
    let insufficient_reagents = reagents::consume_reagents( reagents::get_reagent_requirements(&action), inventory );

    if insufficient_reagents {
        FEED.add_feed_element( format!("{} has insufficient reagents to cast {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    // resurrect the target
    match action {
        Action::LesserResurrect => {
            target.enhanced_stats.health = target.max_health / 5;
            target.enhanced_stats.mana = target.max_mana / 5;
            target.enhanced_stats.stamina = target.max_stamina / 5;
            target.resurrect = 300;
        },
        Action::MinorResurrect => {
            target.enhanced_stats.health = (target.max_health / 5) * 2;
            target.enhanced_stats.mana = (target.max_mana / 5) * 2;
            target.enhanced_stats.stamina = (target.max_stamina / 5) * 2;
            target.resurrect = 240;
        },
        Action::Resurrect => {
            target.enhanced_stats.health = (target.max_health / 5) * 3;
            target.enhanced_stats.mana = (target.max_mana / 5) * 3;
            target.enhanced_stats.stamina = (target.max_stamina / 5) * 3;
            target.resurrect = 180;
        },
        Action::MajorResurrect => {
            target.enhanced_stats.health = (target.max_health / 5) * 4;
            target.enhanced_stats.mana = (target.max_mana / 5) * 4;
            target.enhanced_stats.stamina = (target.max_stamina / 5) * 4;
            target.resurrect = 120;
        },
        Action::GreaterResurrect => {
            target.enhanced_stats.health = target.max_health;
            target.enhanced_stats.mana = target.max_mana;
            target.enhanced_stats.stamina = target.max_stamina;
            target.resurrect = 60;
        },
        _ => println!("Error: assign_resurrect() failed to match the resurrect spell level, please investigate")
    }

    actor.enhanced_stats.mana -= mana_cost;
    actor.healed_damage += target.enhanced_stats.health;
    actor.healed_hits += 1;
    
    skills::check_rewards(actor);
}

use rand::Rng;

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



pub unsafe fn assign_flurry(mut damage: u32, stamina_cost: u32, action: Action, mut actor: std::sync::MutexGuard<&mut Player>, mut target: std::sync::MutexGuard<&mut Player>, runebook: &std::sync::MutexGuard<RuneBook>, inventory: std::sync::MutexGuard<Inventory>) {
    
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

    // additional damage generated from magical attack stat
    let extra_attack = actor.enhanced_stats.physical_attack;
    let extra_defence = target.enhanced_stats.physical_defence;

    let check: i32 = damage as i32 + extra_attack as i32 - extra_defence as i32;
    
    if check < 0 {
        damage = 0;
    } else {
        damage = check as u32
    }
    // -------------------------------------


    let (double, triple, quadruple) = match action {
        Action::LesserFlurry => {
            let double = match rand::thread_rng().gen_range(1..=2) {
                1 => true,
                _ => false,
            };
            (double, false, false)
        },
        Action::MinorFlurry => (true, false, false),
        Action::Flurry => {
            let triple = match rand::thread_rng().gen_range(1..=2) {
                1 => true,
                _ => false,
            };
            (true, triple, false)
        },
        Action::MajorFlurry => (true, true, false),
        Action::GreaterFlurry => {
            let quadruple = match rand::thread_rng().gen_range(1..=10) {
                1..=3 => true,
                _ => false,
            };
            (true, true, quadruple)
        },
        _ => (false, false, false)
    };

    // check if target is protected
    if target.check_protect() {

        if quadruple {
            damage *= 4;
            damage = protection::distribute_direct_damage_to_protector(&target, damage);
            damage /= 4;
        } else if triple {
            damage *= 3;
            damage = protection::distribute_direct_damage_to_protector(&target, damage);
            damage /= 3;
        } else if double {
            damage *= 2;
            damage = protection::distribute_direct_damage_to_protector(&target, damage);
            damage /= 2;
        } else {
            damage = protection::distribute_direct_damage_to_protector(&target, damage);
        }

        
    }
    // -------------------------------------

    if quadruple {
        FEED.add_feed_element( format!("{} hit with {:?} for {} {}", USER_FRIENDLY_ACTOR_NAME, action, damage.to_string(), " damage") , Colour::White );
        FEED.add_feed_element( format!("{} hit with {:?} for {} {}", USER_FRIENDLY_ACTOR_NAME, action, damage.to_string(), " damage") , Colour::White );
        FEED.add_feed_element( format!("{} hit with {:?} for {} {}", USER_FRIENDLY_ACTOR_NAME, action, damage.to_string(), " damage") , Colour::White );
        FEED.add_feed_element( format!("{} hit with {:?} for {} {}", USER_FRIENDLY_ACTOR_NAME, action, damage.to_string(), " damage") , Colour::White );
        damage *= 4
    } else if triple {
        FEED.add_feed_element( format!("{} hit with {:?} for {} {}", USER_FRIENDLY_ACTOR_NAME, action, damage.to_string(), " damage") , Colour::White );
        FEED.add_feed_element( format!("{} hit with {:?} for {} {}", USER_FRIENDLY_ACTOR_NAME, action, damage.to_string(), " damage") , Colour::White );
        FEED.add_feed_element( format!("{} hit with {:?} for {} {}", USER_FRIENDLY_ACTOR_NAME, action, damage.to_string(), " damage") , Colour::White );
        damage *= 3
    } else if double {
        FEED.add_feed_element( format!("{} hit with {:?} for {} {}", USER_FRIENDLY_ACTOR_NAME, action, damage.to_string(), " damage") , Colour::White );
        FEED.add_feed_element( format!("{} hit with {:?} for {} {}", USER_FRIENDLY_ACTOR_NAME, action, damage.to_string(), " damage") , Colour::White );
        damage *= 2
    } else {
        FEED.add_feed_element( format!("{} missed with {:?}. Single hit for {} {}", USER_FRIENDLY_ACTOR_NAME, action, damage.to_string(), " damage") , Colour::White );
    }

    actor.enhanced_stats.stamina -= stamina_cost;
    actor.flurry = 30;
    actor.physical_damage += damage;
    actor.physical_hits += 1;
    skills::check_rewards(actor);

    target.absorbed_damage += damage;

}

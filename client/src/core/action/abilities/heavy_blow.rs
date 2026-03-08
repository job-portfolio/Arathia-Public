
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





pub unsafe fn assign_heavy_blow(mut damage: u32, stamina_cost: u32, action: Action, mut actor: std::sync::MutexGuard<&mut Player>, mut target: std::sync::MutexGuard<&mut Player>, runebook: &std::sync::MutexGuard<RuneBook>, inventory: std::sync::MutexGuard<Inventory>) {
    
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
    

    let roll: u32 = rand::thread_rng().gen_range(1..=100);

    let (damage_increase_percentage, critical_strike) = match action {
        Action::LesserHeavyBlow => {
            let damage_increase_percentage = 10;

            let critical_strike = match roll {
                1..=10 => true,
                _ => false
            };

            ( damage_increase_percentage, critical_strike )
        },
        Action::MinorHeavyBlow => {
            let damage_increase_percentage = 20;

            let critical_strike = match roll {
                1..=20 => true,
                _ => false
            };

            ( damage_increase_percentage, critical_strike )
        },
        Action::HeavyBlow => {
            let damage_increase_percentage = 30;

            let critical_strike = match roll {
                1..=30 => true,
                _ => false
            };

            ( damage_increase_percentage, critical_strike )
        },
        Action::MajorHeavyBlow => {
            let damage_increase_percentage = 40;

            let critical_strike = match roll {
                1..=40 => true,
                _ => false
            };

            ( damage_increase_percentage, critical_strike )
        },
        Action::GreaterHeavyBlow => {
            let damage_increase_percentage = 50;

            let critical_strike = match roll {
                1..=50 => true,
                _ => false
            };

            ( damage_increase_percentage, critical_strike )
        },
        _ => (0, false)
    };

    // assign increased damage
    damage += (damage / 100) * damage_increase_percentage;


    // check if target is protected
    if target.check_protect() {

        damage = protection::distribute_direct_damage_to_protector(&target, damage);
    }
    // -------------------------------------


    // assign crit if roll was successful
    if critical_strike {
        damage += (30/damage) * damage;         // 30% damage increase if critical strike
        FEED.add_feed_element( format!("{} hit with {:?} for critical damage {}", USER_FRIENDLY_ACTOR_NAME, action, damage) , Colour::Orange );
    } else {
        FEED.add_feed_element( format!("{} hit with {:?} for {}", USER_FRIENDLY_ACTOR_NAME, action, damage) , Colour::Orange );
    }


    actor.enhanced_stats.stamina -= stamina_cost;
    actor.heavy_blow = 30;
    actor.physical_damage += damage;
    actor.physical_hits += 1;
    skills::check_rewards(actor);

    target.absorbed_damage += damage;

}
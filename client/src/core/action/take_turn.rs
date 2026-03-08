
use rand::Rng;

use crate::Action;
use crate::character::Player;
use crate::spellbook::SpellBook;
use crate::runebook::RuneBook;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::animation::ActiveAction;
use crate::animation;
use crate::battle::battle_feed::Colour;

use crate::core::action::actions;
use crate::procs;
use crate::check_prevention::*;

use crate::core::action::abilities::bleed::*;
use crate::core::action::abilities::crush::*;
use crate::core::action::abilities::exhaust::*;
use crate::core::action::abilities::flurry::*;
use crate::core::action::abilities::fury::*;
use crate::core::action::abilities::heavy_blow::*;
use crate::core::action::abilities::interrupt::*;
use crate::core::action::abilities::mana_drain::*;
use crate::core::action::abilities::protect::*;
use crate::core::action::abilities::provoke::*;
use crate::core::action::abilities::slash::*;

use crate::core::action::potions::damage::*;
use crate::core::action::potions::defence::*;
use crate::core::action::potions::health::*;
use crate::core::action::potions::magic_defence::*;
use crate::core::action::potions::mana::*;
use crate::core::action::potions::stamina::*;

use crate::core::action::spells::anger::*;
use crate::core::action::spells::calm::*;
use crate::core::action::spells::clarity::*;
use crate::core::action::spells::confuse::*;
use crate::core::action::spells::cure::*;
use crate::core::action::spells::dampen::*;
use crate::core::action::spells::dry::*;
use crate::core::action::spells::fire::*;
use crate::core::action::spells::focus::*;
use crate::core::action::spells::forget::*;
use crate::core::action::spells::hate::*;
use crate::core::action::spells::heal::*;
use crate::core::action::spells::kindness::*;
use crate::core::action::spells::mobility::*;
use crate::core::action::spells::mesmerise::*;
use crate::core::action::spells::pacify::*;
use crate::core::action::spells::pervade::*;
use crate::core::action::spells::poison::*;
use crate::core::action::spells::recover::*;
use crate::core::action::spells::reflection::*;
use crate::core::action::spells::remember::*;
use crate::core::action::spells::resurrect::*;
use crate::core::action::spells::root::*;
use crate::core::action::spells::serum::*;
use crate::core::action::spells::stun::*;
use crate::core::action::spells::venom::*;

use crate::take_turn_on_self;


use crate::FEED;
use crate::USER_FRIENDLY_ACTOR_NAME;
use crate::USER_FRIENDLY_TARGET_NAME;






pub unsafe fn take_turn(mut actor: std::sync::MutexGuard<&mut Player>, mut target: std::sync::MutexGuard<&mut Player>, spellbook: &std::sync::MutexGuard<SpellBook>, runebook: &std::sync::MutexGuard<RuneBook>, inventory: std::sync::MutexGuard<Inventory>, active_effects: &mut Vec<ActiveAction>) {

    let (is_spell, is_ability, is_potion) = actions::action_type(actor.action);

    let is_stunned = actor.check_stun();
    let is_mesmerised = actor.check_mesmerise();
    let is_rooted = actor.check_root();
    let is_dampened = actor.check_dampen();
    let is_angered = actor.check_anger();
    let is_serum = actor.check_serum();
    let is_hateful = actor.check_hate();
    let is_forgetful = actor.check_forget();

    let is_poisoned = target.check_poison();
    let is_reflection = target.check_reflection();

    let is_crushed = actor.check_crush();

    
    if actor.action == Action::None {
        return
    }

    if target.enhanced_stats.health == 0 {
        
        FEED.add_feed_element( format!("{}'s target is already dead.", USER_FRIENDLY_ACTOR_NAME) , Colour::Orange );
        return
    }

    

    // -- check for effects
    if is_spell {

        // check for active mesmerise effect
        if is_mesmerised {
            FEED.add_feed_element( format!("{} is mesmerised.", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
            return
        }

        // check for active crush effect
        if is_crushed {
            FEED.add_feed_element( format!("{} is crushed.", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
            return
        }

    } else if is_ability {

        // check for active stun effect
        if is_stunned {
            FEED.add_feed_element( format!("{} is stunned.", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
            return
        }
    }


    // check for active root effect
    if is_rooted {
        FEED.add_feed_element( format!("{} is rooted.", USER_FRIENDLY_ACTOR_NAME) , Colour::Purple );
        // AWAITING CODE THAT PREVENTS PLAYER MOVEMENT, BUT MOVEMENT IS NOT IN THE BATTLE SYSTEM YET
    }


    // -- check for miss/evasion, fizzle/resist and physical_critical/magical_critical 
    let mut critical_effect_physical = 0;
    let mut critical_effect_magical = 0;

    let roll = rand::thread_rng().gen_range(1..=1000);
    
    if is_spell {

        // TURNED OFF FOR TESTING
        // if roll >= actor.character.magery {        // check for fizzle
        //     FEED.add_feed_element( format!("{} fizzled {:?}!", USER_FRIENDLY_ACTOR_NAME, actor.action) , Colour::Gray );
        //     return
        // }
        
        // TURNED OFF FOR TESTING
        // if roll <= target.character.resist {         // check for resist
        //     FEED.add_feed_element( format!("{} resisted {:?}!", USER_FRIENDLY_TARGET_NAME, actor.action) , Colour::Gray );
        //     return
        // }
        if roll <= actor.enhanced_stats.critical {      // check for critical strike
            critical_effect_magical = rand::thread_rng().gen_range(1..=actor.enhanced_stats.magical_attack);
            FEED.add_feed_element( format!("{} scored a critical hit! {} extra damage!", USER_FRIENDLY_ACTOR_NAME, critical_effect_magical) , Colour::Turquoise );
        }
        
    } else if is_ability {
        if roll >= actor.enhanced_stats.accuracy{       // check for miss
            FEED.add_feed_element( format!("{} missed {:?} on {}!", USER_FRIENDLY_ACTOR_NAME, actor.action, USER_FRIENDLY_TARGET_NAME) , Colour::Gray );
            return
        }
        if roll <= target.enhanced_stats.evasion {        // check for evasion
            FEED.add_feed_element( format!("{} evaded {:?}!", USER_FRIENDLY_TARGET_NAME, actor.action) , Colour::Gray );
            return
        }
        if roll <= actor.enhanced_stats.critical {      // check for critical strike
            critical_effect_physical = rand::thread_rng().gen_range(1..=actor.enhanced_stats.physical_attack);
            FEED.add_feed_element( format!("{} scored a critical hit! {} extra damage!", USER_FRIENDLY_ACTOR_NAME, critical_effect_physical) , Colour::Turquoise );
        }
    } else if is_potion {
        // this code is meant to be blank because nothing prevents potion drinking
    }

    // check for procs
    if is_ability {

        // check if weapon has a proc
        let weapon_has_proc: bool = actor.check_item_for_proc("right_hand");

        if weapon_has_proc {

            // roll for proc
            let proc_roll: u32 = rand::thread_rng().gen_range(1..=100);
            if proc_roll <= 5 {
            
                let (item_name, proc, proc_damage) = procs::assign_weapon_proc(actor.clone());
                
                FEED.add_feed_element( format!("{} cast {} for {} {}!", item_name, proc, proc_damage.to_string(), " damage") , Colour::White );
                
                target.enhanced_stats.health -= proc_damage;
            }
        }

        // check if shield has a proc
        let shield_has_proc: bool = actor.check_item_for_proc("left_hand");

        if shield_has_proc {

            // roll for proc
            let proc_roll: u32 = rand::thread_rng().gen_range(1..=100);
            if proc_roll <= 5 {

                let (item_name, proc, proc_heal) = procs::assign_shield_proc(actor.clone());

                FEED.add_feed_element( format!("{} triggered {}!", item_name, proc) , Colour::White );

                actor.heal(proc_heal);
            }
        }
    }


    // check for reflection
    if is_spell {
        if is_reflection {

            FEED.add_feed_element( format!("{} has {:?}. {} is now targetting himself with {:?}.", USER_FRIENDLY_TARGET_NAME, target.reflection.0, USER_FRIENDLY_ACTOR_NAME, actor.action) , Colour::Purple );
            take_turn_on_self::take_turn_on_self(actor, spellbook, runebook, inventory, active_effects);
            return
        }
    }


    // store details of this turn in active_effects, so it can be printed to the screen
    active_effects.push( 
        animation::create_active_effect( actor.clone(), target.clone(), actor.action.clone() )
    );


    
    // -- take action
    match actor.action() {    

        // Abilities

        Action::LesserBleed => {
            let duration = 6;
            let damage = 1 + critical_effect_physical / duration;
            let stamina_cost = 2;
            assign_bleed(damage, duration, stamina_cost, Action::LesserBleed, actor, target, runebook, inventory)
        },
        Action::MinorBleed => {
            let duration = 8;
            let damage = 3 + critical_effect_physical / duration;
            let stamina_cost = 9;
            assign_bleed(damage, duration, stamina_cost, Action::MinorBleed, actor, target, runebook, inventory)
        },
        Action::Bleed => {
            let duration = 12;
            let damage = 10 + critical_effect_physical / duration;
            let stamina_cost = 36;
            assign_bleed(damage, duration, stamina_cost, Action::Bleed, actor, target, runebook, inventory)
        },
        Action::MajorBleed => {
            let duration = 14;
            let damage = 39 + critical_effect_physical / duration;
            let stamina_cost = 154;
            assign_bleed(damage, duration, stamina_cost, Action::MajorBleed, actor, target, runebook, inventory)
        },
        Action::GreaterBleed => {
            let duration = 18;
            let damage = 137 + critical_effect_physical / duration;
            let stamina_cost = 653;
            assign_bleed(damage, duration, stamina_cost, Action::GreaterBleed, actor, target, runebook, inventory)
        },


        Action::LesserCrush => {
            let duration = 10;
            let next_use_countdown = 60;
            let mana_cost = 2;
            assign_crush(duration, next_use_countdown, mana_cost, Action::LesserCrush, actor, target, runebook, inventory)

        }
        Action::MinorCrush => {
            let duration = 12;
            let next_use_countdown = 60;
            let mana_cost = 9;
            assign_crush(duration, next_use_countdown, mana_cost, Action::MinorCrush, actor, target, runebook, inventory)
        }
        Action::Crush => {
            let duration = 14;
            let next_use_countdown = 60;
            let mana_cost = 36;
            assign_crush(duration, next_use_countdown, mana_cost, Action::Crush, actor, target, runebook, inventory)
        }
        Action::MajorCrush => {
            let duration = 16;
            let next_use_countdown = 60;
            let mana_cost = 154;
            assign_crush(duration, next_use_countdown, mana_cost, Action::MajorCrush, actor, target, runebook, inventory)
        }
        Action::GreaterCrush => {
            let duration = 18;
            let next_use_countdown = 60;
            let mana_cost = 653;
            assign_crush(duration, next_use_countdown, mana_cost, Action::GreaterCrush, actor, target, runebook, inventory)
        }


        Action::LesserExhaust => {
            let duration = 6;
            let damage = 1 + critical_effect_physical / duration;
            let stamina_cost = 2;
            assign_exhaust(damage, duration, stamina_cost, Action::LesserExhaust, actor, target, runebook, inventory)
        },
        Action::MinorExhaust => {
            let duration = 8;
            let damage = 3 + critical_effect_physical / duration;
            let stamina_cost = 9;
            assign_exhaust(damage, duration, stamina_cost, Action::MinorExhaust, actor, target, runebook, inventory)
        },
        Action::Exhaust => {
            let duration = 12;
            let damage = 10 + critical_effect_physical / duration;
            let stamina_cost = 36;
            assign_exhaust(damage, duration, stamina_cost, Action::Exhaust, actor, target, runebook, inventory)
        },
        Action::MajorExhaust => {
            let duration = 14;
            let damage = 39 + critical_effect_physical / duration;
            let stamina_cost = 154;
            assign_exhaust(damage, duration, stamina_cost, Action::MajorExhaust, actor, target, runebook, inventory)
        },
        Action::GreaterExhaust => {
            let duration = 18;
            let damage = 137 + critical_effect_physical / duration;
            let stamina_cost = 653;
            assign_exhaust(damage, duration, stamina_cost, Action::GreaterExhaust, actor, target, runebook, inventory)
        },


        Action::LesserFlurry => {
            let next_use_counter_is_zero: bool = actor.check_flurry_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 2;
                let damage: u32 = 2 + critical_effect_physical;
                assign_flurry(damage, stamina_cost, Action::LesserFlurry, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::LesserFlurry, actor.heavy_blow) , Colour::Orange );
            }
        },
        Action::MinorFlurry => {
            let next_use_counter_is_zero: bool = actor.check_flurry_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 9;
                let damage = 6 + critical_effect_physical;
                assign_flurry(damage, stamina_cost, Action::MinorFlurry, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::LesserFlurry, actor.heavy_blow) , Colour::Orange );
            }
        },
        Action::Flurry => {
            let next_use_counter_is_zero: bool = actor.check_flurry_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 36;
                let damage = 16 + critical_effect_physical;
                assign_flurry(damage, stamina_cost, Action::Flurry, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::LesserFlurry, actor.heavy_blow) , Colour::Orange );
            }
        },
        Action::MajorFlurry => {
            let next_use_counter_is_zero: bool = actor.check_flurry_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 154;
                let damage = 55 + critical_effect_physical;
                assign_flurry(damage, stamina_cost, Action::MajorFlurry, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::LesserFlurry, actor.heavy_blow) , Colour::Orange );
            }
        },
        Action::GreaterFlurry => {
            let next_use_counter_is_zero: bool = actor.check_flurry_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 653;
                let damage = 171 + critical_effect_physical;
                assign_flurry(damage, stamina_cost, Action::GreaterFlurry, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::LesserFlurry, actor.heavy_blow) , Colour::Orange );
            }
        },


        Action::LesserFury => {
            let next_use_counter_is_zero: bool = actor.check_fury_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 2;
                assign_fury(stamina_cost, Action::LesserFury, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::LesserFury, actor.heavy_blow) , Colour::Orange );
            }
            
        },
        Action::MinorFury => {
            let next_use_counter_is_zero: bool = actor.check_fury_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 9;
                assign_fury(stamina_cost, Action::MinorFury, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::MinorFury, actor.heavy_blow) , Colour::Orange );
            }
        },
        Action::Fury => {
            let next_use_counter_is_zero: bool = actor.check_fury_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 36;
                assign_fury(stamina_cost, Action::Fury, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::Fury, actor.heavy_blow) , Colour::Orange );
            }
        },
        Action::MajorFury => {
            let next_use_counter_is_zero: bool = actor.check_fury_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 154;
                assign_fury(stamina_cost, Action::MajorFury, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::MajorFury, actor.heavy_blow) , Colour::Orange );
            }
        },
        Action::GreaterFury => {
            let next_use_counter_is_zero: bool = actor.check_fury_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 653;
                assign_fury(stamina_cost, Action::GreaterFury, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::GreaterFury, actor.heavy_blow) , Colour::Orange );
            }
        },


        Action::LesserHeavyBlow => {
            let next_use_counter_is_zero: bool = actor.check_heavy_blow_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 2;
                let damage = 2 + critical_effect_physical;
                assign_heavy_blow(damage, stamina_cost, Action::LesserHeavyBlow, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::LesserHeavyBlow, actor.heavy_blow) , Colour::Orange );
            }
        },
        Action::MinorHeavyBlow => {
            let next_use_counter_is_zero: bool = actor.check_heavy_blow_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 9;
                let damage = 6 + critical_effect_physical;
                assign_heavy_blow(damage, stamina_cost, Action::MinorHeavyBlow, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::MinorHeavyBlow, actor.heavy_blow) , Colour::Orange );
            }
        },
        Action::HeavyBlow => {
            let next_use_counter_is_zero: bool = actor.check_heavy_blow_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 36;
                let damage = 16 + critical_effect_physical;
                assign_heavy_blow(damage, stamina_cost, Action::HeavyBlow, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::HeavyBlow, actor.heavy_blow) , Colour::Orange );
            }
        },
        Action::MajorHeavyBlow => {
            let next_use_counter_is_zero: bool = actor.check_heavy_blow_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 154;
                let damage = 55 + critical_effect_physical;
                assign_heavy_blow(damage, stamina_cost, Action::MajorHeavyBlow, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::MajorHeavyBlow, actor.heavy_blow) , Colour::Orange );
            }
        },
        Action::GreaterHeavyBlow => {
            let next_use_counter_is_zero: bool = actor.check_heavy_blow_next_use_counter();

            if next_use_counter_is_zero {
                let stamina_cost: u32 = 653;
                let damage = 171 + critical_effect_physical;
                assign_heavy_blow(damage, stamina_cost, Action::GreaterHeavyBlow, actor, target, runebook, inventory)
            } else {
                FEED.add_feed_element( format!("{} cannot use {:?} because next_use_counter is {}.", USER_FRIENDLY_ACTOR_NAME, Action::GreaterHeavyBlow, actor.heavy_blow) , Colour::Orange );
            }
        },


        Action::LesserInterrupt => {
            let duration = 10;
            let next_use_countdown = 60;
            let stamina_cost = 2;
            assign_interrupt(stamina_cost, duration, next_use_countdown, Action::LesserInterrupt, actor, target, runebook, inventory)

        }
        Action::MinorInterrupt => {
            let duration = 12;
            let next_use_countdown = 60;
            let stamina_cost = 9;
            assign_interrupt(stamina_cost, duration, next_use_countdown, Action::MinorInterrupt, actor, target, runebook, inventory)
        }
        Action::Interrupt => {
            let duration = 14;
            let next_use_countdown = 60;
            let stamina_cost = 36;
            assign_interrupt(stamina_cost, duration, next_use_countdown, Action::Interrupt, actor, target, runebook, inventory)
        }
        Action::MajorInterrupt => {
            let duration = 16;
            let next_use_countdown = 60;
            let stamina_cost = 154;
            assign_interrupt(stamina_cost, duration, next_use_countdown, Action::MajorInterrupt, actor, target, runebook, inventory)
        }
        Action::GreaterInterrupt => {
            let duration = 18;
            let next_use_countdown = 60;
            let stamina_cost = 653;
            assign_interrupt(stamina_cost, duration, next_use_countdown, Action::GreaterInterrupt, actor, target, runebook, inventory)
        }


        Action::LesserManaDrain => {
            let duration = 6;
            let damage = 1 + critical_effect_physical / duration;
            let stamina_cost = 2;
            assign_mana_drain(damage, duration, stamina_cost, Action::LesserManaDrain, actor, target, runebook, inventory)
        },
        Action::MinorManaDrain => {
            let duration = 8;
            let damage = 3 + critical_effect_physical / duration;
            let stamina_cost = 9;
            assign_mana_drain(damage, duration, stamina_cost, Action::MinorManaDrain, actor, target, runebook, inventory)
        },
        Action::ManaDrain => {
            let duration = 12;
            let damage = 10 + critical_effect_physical / duration;
            let stamina_cost = 36;
            assign_mana_drain(damage, duration, stamina_cost, Action::ManaDrain, actor, target, runebook, inventory)
        },
        Action::MajorManaDrain => {
            let duration = 14;
            let damage = 39 + critical_effect_physical / duration;
            let stamina_cost = 154;
            assign_mana_drain(damage, duration, stamina_cost, Action::MajorManaDrain, actor, target, runebook, inventory)
        },
        Action::GreaterManaDrain => {
            let duration = 18;
            let damage = 137 + critical_effect_physical / duration;
            let stamina_cost = 653;
            assign_mana_drain(damage, duration, stamina_cost, Action::GreaterManaDrain, actor, target, runebook, inventory)
        },


        Action::LesserProtect => {
            let duration = 6;
            let stamina_cost = 2;
            let next_use_counter = 0;
            assign_protect(duration, next_use_counter, stamina_cost, Action::LesserProtect, actor, target, runebook, inventory)
        },
        Action::MinorProtect => {
            let duration = 8;
            let stamina_cost = 9;
            let next_use_counter = 0;
            assign_protect(duration, next_use_counter, stamina_cost, Action::MinorProtect, actor, target, runebook, inventory)
        },
        Action::Protect => {
            let duration = 12;
            let stamina_cost = 36;
            let next_use_counter = 0;
            assign_protect(duration, next_use_counter, stamina_cost, Action::Protect, actor, target, runebook, inventory)
        },
        Action::MajorProtect => {
            let duration = 14;
            let stamina_cost = 154;
            let next_use_counter = 0;
            assign_protect(duration, next_use_counter, stamina_cost, Action::MajorProtect, actor, target, runebook, inventory)
        },
        Action::GreaterProtect => {
            let duration = 18;
            let stamina_cost = 653;
            let next_use_counter = 0;
            assign_protect(duration, next_use_counter, stamina_cost, Action::GreaterProtect, actor, target, runebook, inventory)
        },


        Action::LesserProvoke => {
            let stamina_cost = 2;
            assign_provoke(stamina_cost, Action::LesserProvoke, actor, runebook, inventory)
        },
        Action::MinorProvoke => {
            let stamina_cost = 9;
            assign_provoke(stamina_cost, Action::MinorProvoke, actor, runebook, inventory)
        },
        Action::Provoke => {
            let stamina_cost = 36;
            assign_provoke(stamina_cost, Action::Provoke, actor, runebook, inventory)
        },
        Action::MajorProvoke => {
            let stamina_cost = 154;
            assign_provoke(stamina_cost, Action::MajorProvoke, actor, runebook, inventory)
        },
        Action::GreaterProvoke => {
            let stamina_cost = 653;
            assign_provoke(stamina_cost, Action::GreaterProvoke, actor, runebook, inventory)
        },


        Action::LesserSlash => {
            let damage = 1 + critical_effect_physical;
            let stamina_cost = 0;
            assign_slash(damage, stamina_cost, Action::LesserSlash, actor, target, runebook, inventory)
        },
        Action::MinorSlash => {
            let damage = 5 + critical_effect_physical;
            let stamina_cost = 3;
            assign_slash(damage, stamina_cost, Action::MinorSlash, actor, target, runebook, inventory)
        },
        Action::Slash => {
            let damage = 25 + critical_effect_physical;
            let stamina_cost = 9;
            assign_slash(damage, stamina_cost, Action::Slash, actor, target, runebook, inventory)
        },
        Action::MajorSlash => {
            let damage = 125 + critical_effect_physical;
            let stamina_cost = 27;
            assign_slash(damage, stamina_cost, Action::MajorSlash, actor, target, runebook, inventory)
        },
        Action::GreaterSlash => {
            let damage = 600 + critical_effect_physical;
            let stamina_cost = 81;
            assign_slash(damage, stamina_cost, Action::GreaterSlash, actor, target, runebook, inventory)
        },



        // Spells
        Action::LesserAnger => {
            let duration = 10;
            let next_use_countdown = 30;
            let mana_cost = 2;
            assign_anger(duration, next_use_countdown, mana_cost, Action::LesserAnger, actor, target, spellbook, inventory)
        }
        Action::MinorAnger => {
            let duration = 12;
            let next_use_countdown = 30;
            let mana_cost = 9;
            assign_anger(duration, next_use_countdown, mana_cost, Action::MinorAnger, actor, target, spellbook, inventory)
        }
        Action::Anger => {
            let duration = 14;
            let next_use_countdown = 30;
            let mana_cost = 36;
            assign_anger(duration, next_use_countdown, mana_cost, Action::Anger, actor, target, spellbook, inventory)
        }
        Action::MajorAnger => {
            let duration = 16;
            let next_use_countdown = 30;
            let mana_cost = 154;
            assign_anger(duration, next_use_countdown, mana_cost, Action::MajorAnger, actor, target, spellbook, inventory)
        }
        Action::GreaterAnger => {
            let duration = 18;
            let next_use_countdown = 30;
            let mana_cost = 653;
            assign_anger(duration, next_use_countdown, mana_cost, Action::GreaterAnger, actor, target, spellbook, inventory)
        }


        Action::LesserCalm => {
            let mana_cost = 2;
            assign_calm(mana_cost, Action::LesserCalm, actor, target, spellbook, inventory)
        }
        Action::MinorCalm => {
            let mana_cost = 9;
            assign_calm(mana_cost, Action::MinorCalm, actor, target, spellbook, inventory)
        }
        Action::Calm => {
            let mana_cost = 36;
            assign_calm(mana_cost, Action::Calm, actor, target, spellbook, inventory)
        }
        Action::MajorCalm => {
            let mana_cost = 154;
            assign_calm(mana_cost, Action::MajorCalm, actor, target, spellbook, inventory)
        }
        Action::GreaterCalm => {
            let mana_cost = 653;
            assign_calm(mana_cost, Action::GreaterCalm, actor, target, spellbook, inventory)
        }


        Action::LesserClarify => {
            let mana_cost = 2;
            assign_clarify(mana_cost, Action::LesserClarify, actor, target, spellbook, inventory)
        }
        Action::MinorClarify => {
            let mana_cost = 9;
            assign_clarify(mana_cost, Action::MinorClarify, actor, target, spellbook, inventory)
        }
        Action::Clarify => {
            let mana_cost = 36;
            assign_clarify(mana_cost, Action::Clarify, actor, target, spellbook, inventory)
        }
        Action::MajorClarify => {
            let mana_cost = 154;
            assign_clarify(mana_cost, Action::MajorClarify, actor, target, spellbook, inventory)
        }
        Action::GreaterClarify => {
            let mana_cost = 653;
            assign_clarify(mana_cost, Action::GreaterClarify, actor, target, spellbook, inventory)
        }


        Action::LesserConfuse => {
            let duration = 10;
            let next_use_countdown = 30;
            let mana_cost = 2;
            assign_confuse(duration, next_use_countdown, mana_cost, Action::LesserConfuse, actor, target, spellbook, inventory)
        },
        Action::MinorConfuse => {
            let duration = 12;
            let next_use_countdown = 30;
            let mana_cost = 9;
            assign_confuse(duration, next_use_countdown, mana_cost, Action::MinorConfuse, actor, target, spellbook, inventory)
        },
        Action::Confuse => {
            let duration = 14;
            let next_use_countdown = 30;
            let mana_cost = 36;
            assign_confuse(duration, next_use_countdown, mana_cost, Action::Confuse, actor, target, spellbook, inventory)
        },
        Action::MajorConfuse => {
            let duration = 16;
            let next_use_countdown = 30;
            let mana_cost = 154;
            assign_confuse(duration, next_use_countdown, mana_cost, Action::MajorConfuse, actor, target, spellbook, inventory)
        },
        Action::GreaterConfuse => {
            let duration = 18;
            let next_use_countdown = 30;
            let mana_cost = 653;
            assign_confuse(duration, next_use_countdown, mana_cost, Action::GreaterConfuse, actor, target, spellbook, inventory)
        },


        Action::LesserCure => {

            // check for active prevention spell
            let spell_is_allowed = prevention_checker(Action::LesserCure, is_hateful, actor.clone().hate, actor.clone().name);

            if spell_is_allowed {
                
                let mana_cost = 2;
                assign_cure(mana_cost, Action::LesserCure, actor, target, spellbook, inventory)
            }
        }
        Action::MinorCure => {
            let spell_is_allowed = prevention_checker(Action::MinorCure, is_hateful, actor.clone().hate, actor.clone().name);

            if spell_is_allowed {
                
                let mana_cost = 2;
                assign_cure(mana_cost, Action::MinorCure, actor, target, spellbook, inventory)
            }
        }
        Action::Cure => {
            let spell_is_allowed = prevention_checker(Action::Cure, is_hateful, actor.clone().hate, actor.clone().name);

            if spell_is_allowed {
                
                let mana_cost = 2;
                assign_cure(mana_cost, Action::Cure, actor, target, spellbook, inventory)
            }
        }
        Action::MajorCure => {
            let spell_is_allowed = prevention_checker(Action::MajorCure, is_hateful, actor.clone().hate,  actor.clone().name);

            if spell_is_allowed {
                
                let mana_cost = 2;
                assign_cure(mana_cost, Action::MajorCure, actor, target, spellbook, inventory)
            }
        }
        Action::GreaterCure => {
            let spell_is_allowed = prevention_checker(Action::GreaterCure, is_hateful, actor.clone().hate,  actor.clone().name);

            if spell_is_allowed {

                let mana_cost = 2;
                assign_cure(mana_cost, Action::GreaterCure, actor, target, spellbook, inventory)
            }
        }


        Action::LesserDampen => {
            let duration = 10;
            let next_use_countdown = 30;
            let mana_cost = 2;
            assign_dampen(duration, next_use_countdown, mana_cost, Action::LesserDampen, actor, target, spellbook, inventory)
        }
        Action::MinorDampen => {
            let duration = 12;
            let next_use_countdown = 30;
            let mana_cost = 9;
            assign_dampen(duration, next_use_countdown, mana_cost, Action::LesserDampen, actor, target, spellbook, inventory)
        }
        Action::Dampen => {
            let duration = 14;
            let next_use_countdown = 30;
            let mana_cost = 36;
            assign_dampen(duration, next_use_countdown, mana_cost, Action::LesserDampen, actor, target, spellbook, inventory)
        }
        Action::MajorDampen => {
            let duration = 16;
            let next_use_countdown = 30;
            let mana_cost = 154;
            assign_dampen(duration, next_use_countdown, mana_cost, Action::LesserDampen, actor, target, spellbook, inventory)
        }
        Action::GreaterDampen => {
            let duration = 18;
            let next_use_countdown = 30;
            let mana_cost = 653;
            assign_dampen(duration, next_use_countdown, mana_cost, Action::LesserDampen, actor, target, spellbook, inventory)
        }


        Action::LesserDry => {
            let mana_cost = 2;
            assign_dry(mana_cost, Action::LesserDry, actor, target, spellbook, inventory)
        }
        Action::MinorDry => {
            let mana_cost = 9;
            assign_dry(mana_cost, Action::MinorDry, actor, target, spellbook, inventory)
        }
        Action::Dry => {
            let mana_cost = 36;
            assign_dry(mana_cost, Action::Dry, actor, target, spellbook, inventory)
        }
        Action::MajorDry => {
            let mana_cost = 154;
            assign_dry(mana_cost, Action::MajorDry, actor, target, spellbook, inventory)
        }
        Action::GreaterDry => {
            let mana_cost = 653;
            assign_dry(mana_cost, Action::GreaterDry, actor, target, spellbook, inventory)
        }


        Action::FireTouch => {
            let damage = 3 + actor.enhanced_stats.magical_attack + critical_effect_magical;
            let mana_cost = 3;
            assign_fire(damage, mana_cost, Action::FireTouch, actor, target, spellbook, inventory)
        },
        Action::FireDart => {
            
            let spell_is_allowed = prevention_checker(Action::FireDart, is_dampened, actor.clone().dampen, actor.clone().name);
            
            if spell_is_allowed {
                
                let damage = 9 + actor.enhanced_stats.magical_attack + critical_effect_magical;
                let mana_cost = 10;
                assign_fire(damage, mana_cost, Action::FireDart, actor, target, spellbook, inventory)
            }
        },
        Action::FireChannel => {
            let spell_is_allowed = prevention_checker(Action::FireChannel, is_dampened, actor.clone().dampen, actor.clone().name);

            if spell_is_allowed {

                let damage = 27 + actor.enhanced_stats.magical_attack + critical_effect_magical;
                let mana_cost = 33;
                assign_fire(damage, mana_cost, Action::FireChannel, actor, target, spellbook, inventory)
            }
        },
        Action::Fireball => {
            let spell_is_allowed = prevention_checker(Action::Fireball, is_dampened, actor.clone().dampen, actor.clone().name);

            if spell_is_allowed {

                let damage = 81 + actor.enhanced_stats.magical_attack + critical_effect_magical;
                let mana_cost = 111;
                assign_fire(damage, mana_cost, Action::Fireball, actor, target, spellbook, inventory)
            }
        },
        Action::Meteor => {
            let spell_is_allowed = prevention_checker(Action::Meteor, is_dampened, actor.clone().dampen, actor.clone().name);

            if spell_is_allowed {

                let damage = 243 + actor.enhanced_stats.magical_attack + critical_effect_magical;
                let mana_cost = 370;
                assign_fire(damage, mana_cost, Action::Meteor, actor, target, spellbook, inventory)
            }
        },
        Action::Explosion => {
            let spell_is_allowed = prevention_checker(Action::Explosion, is_dampened, actor.clone().dampen, actor.clone().name);

            if spell_is_allowed {

                let damage = 729 + actor.enhanced_stats.magical_attack + critical_effect_magical;
                let mana_cost = 1235;
                assign_fire(damage, mana_cost, Action::Explosion, actor, target, spellbook, inventory)
            }
        },


        Action::LesserFocus => {
            let mana_cost = 2;
            assign_focus(mana_cost, Action::LesserFocus, actor, target, spellbook, inventory)
        }
        Action::MinorFocus => {
            let mana_cost = 9;
            assign_focus(mana_cost, Action::MinorFocus, actor, target, spellbook, inventory)
        }
        Action::Focus => {
            let mana_cost = 36;
            assign_focus(mana_cost, Action::Focus, actor, target, spellbook, inventory)
        }
        Action::MajorFocus => {
            let mana_cost = 154;
            assign_focus(mana_cost, Action::MajorFocus, actor, target, spellbook, inventory)
        }
        Action::GreaterFocus => {
            let mana_cost = 653;
            assign_focus(mana_cost, Action::GreaterFocus, actor, target, spellbook, inventory)
        }


        Action::LesserForget => {
            let duration = 10;
            let next_use_countdown = 30;
            let mana_cost = 2;
            assign_forget(duration, next_use_countdown, mana_cost, Action::LesserForget, actor, target, spellbook, inventory)
        }
        Action::MinorForget => {
            let duration = 12;
            let next_use_countdown = 30;
            let mana_cost = 9;
            assign_forget(duration, next_use_countdown, mana_cost, Action::LesserForget, actor, target, spellbook, inventory)
        }
        Action::Forget => {
            let duration = 14;
            let next_use_countdown = 30;
            let mana_cost = 36;
            assign_forget(duration, next_use_countdown, mana_cost, Action::LesserForget, actor, target, spellbook, inventory)
        }
        Action::MajorForget => {
            let duration = 16;
            let next_use_countdown = 30;
            let mana_cost = 154;
            assign_forget(duration, next_use_countdown, mana_cost, Action::LesserForget, actor, target, spellbook, inventory)
        }
        Action::GreaterForget => {
            let duration = 18;
            let next_use_countdown = 30;
            let mana_cost = 653;
            assign_forget(duration, next_use_countdown, mana_cost, Action::LesserForget, actor, target, spellbook, inventory)
        }


        Action::LesserHate => {
            let duration = 10;
            let next_use_countdown = 30;
            let mana_cost = 2;
            assign_hate(duration, next_use_countdown, mana_cost, Action::LesserHate, actor, target, spellbook, inventory)
        }
        Action::MinorHate => {
            let duration = 12;
            let next_use_countdown = 30;
            let mana_cost = 9;
            assign_hate(duration, next_use_countdown, mana_cost, Action::LesserHate, actor, target, spellbook, inventory)
        }
        Action::Hate => {
            let duration = 14;
            let next_use_countdown = 30;
            let mana_cost = 36;
            assign_hate(duration, next_use_countdown, mana_cost, Action::LesserHate, actor, target, spellbook, inventory)
        }
        Action::MajorHate => {
            let duration = 16;
            let next_use_countdown = 30;
            let mana_cost = 154;
            assign_hate(duration, next_use_countdown, mana_cost, Action::LesserHate, actor, target, spellbook, inventory)
        }
        Action::GreaterHate => {
            let duration = 18;
            let next_use_countdown = 30;
            let mana_cost = 653;
            assign_hate(duration, next_use_countdown, mana_cost, Action::LesserHate, actor, target, spellbook, inventory)
        }


        Action::LesserKindness => {
            let mana_cost = 2;
            assign_kindness(mana_cost, Action::LesserKindness, actor, target, spellbook, inventory)
        }
        Action::MinorKindness => {
            let mana_cost = 9;
            assign_kindness(mana_cost, Action::MinorKindness, actor, target, spellbook, inventory)
        }
        Action::Kindness => {
            let mana_cost = 36;
            assign_kindness(mana_cost, Action::Kindness, actor, target, spellbook, inventory)
        }
        Action::MajorKindness => {
            let mana_cost = 154;
            assign_kindness(mana_cost, Action::MajorKindness, actor, target, spellbook, inventory)
        }
        Action::GreaterKindness => {
            let mana_cost = 653;
            assign_kindness(mana_cost, Action::GreaterKindness, actor, target, spellbook, inventory)
        }
        

        Action::LesserHeal => {
            let spell_is_allowed = prevention_checker(Action::LesserHeal, is_angered, actor.clone().anger, actor.clone().name);

            // check for active poison
            if is_poisoned {
                FEED.add_feed_element( format!("{:?} has no effect on {} because they are poisoned!", Action::LesserHeal, USER_FRIENDLY_TARGET_NAME), Colour::Orange );
                return
            }

            if spell_is_allowed {
                
                let heal = 6 + actor.enhanced_stats.magical_attack + critical_effect_magical;
                let mana_cost = 2;
                assign_heal(heal, mana_cost, Action::LesserHeal, actor, target, spellbook, inventory)
            }
        }
        Action::MinorHeal => {
            let spell_is_allowed = prevention_checker(Action::MinorHeal, is_angered, actor.clone().anger, actor.clone().name);

            // check for active poison
            if is_poisoned {
                FEED.add_feed_element( format!("{:?} has no effect on {} because they are poisoned!", Action::MinorHeal, USER_FRIENDLY_TARGET_NAME), Colour::Orange );
                return
            }

            if spell_is_allowed {
                
                let heal = 24 + actor.enhanced_stats.magical_attack + critical_effect_magical;
                let mana_cost = 9;
                assign_heal(heal, mana_cost, Action::MinorHeal, actor, target, spellbook, inventory)
            }
        }
        Action::Heal => {
            let spell_is_allowed = prevention_checker(Action::Heal, is_angered, actor.clone().anger, actor.clone().name);

            // check for active poison
            if is_poisoned {
                FEED.add_feed_element( format!("{:?} has no effect on {} because they are poisoned!", Action::Heal, USER_FRIENDLY_TARGET_NAME), Colour::Orange );
                return
            }

            if spell_is_allowed {
                
                let heal = 96 + actor.enhanced_stats.magical_attack + critical_effect_magical;
                let mana_cost = 36;
                assign_heal(heal, mana_cost, Action::Heal, actor, target, spellbook, inventory)
            }
        }
        Action::MajorHeal => {
            let spell_is_allowed = prevention_checker(Action::MajorHeal, is_angered, actor.clone().anger, actor.clone().name);

            // check for active poison
            if is_poisoned {
                FEED.add_feed_element( format!("{:?} has no effect on {} because they are poisoned!", Action::MajorHeal, USER_FRIENDLY_TARGET_NAME), Colour::Orange );
                return
            }

            if spell_is_allowed {
                
                let heal = 384 + actor.enhanced_stats.magical_attack + critical_effect_magical;
                let mana_cost = 154;
                assign_heal(heal, mana_cost, Action::MajorHeal, actor, target, spellbook, inventory)
            }
        }
        Action::GreaterHeal => {
            let spell_is_allowed = prevention_checker(Action::GreaterHeal, is_angered, actor.clone().anger, actor.clone().name);

            // check for active poison
            if is_poisoned {
                FEED.add_feed_element( format!("{:?} has no effect on {} because they are poisoned!", Action::GreaterHeal, USER_FRIENDLY_TARGET_NAME), Colour::Orange );
                return
            }

            if spell_is_allowed {
                
                let heal = 1536 + actor.enhanced_stats.magical_attack + critical_effect_magical;
                let mana_cost = 653;
                assign_heal(heal, mana_cost, Action::GreaterHeal, actor, target, spellbook, inventory)
            }
        }
        

        Action::LesserMesmerise => {
            let duration = 10;
            let next_use_countdown = 60;
            let mana_cost = 2;
            assign_mesmerise(duration, next_use_countdown, mana_cost, Action::LesserMesmerise, actor, target, spellbook, inventory)

        }
        Action::MinorMesmerise => {
            let duration = 12;
            let next_use_countdown = 60;
            let mana_cost = 9;
            assign_mesmerise(duration, next_use_countdown, mana_cost, Action::MinorMesmerise, actor, target, spellbook, inventory)
        }
        Action::Mesmerise => {
            let duration = 14;
            let next_use_countdown = 60;
            let mana_cost = 36;
            assign_mesmerise(duration, next_use_countdown, mana_cost, Action::Mesmerise, actor, target, spellbook, inventory)
        }
        Action::MajorMesmerise => {
            let duration = 16;
            let next_use_countdown = 60;
            let mana_cost = 154;
            assign_mesmerise(duration, next_use_countdown, mana_cost, Action::MajorMesmerise, actor, target, spellbook, inventory)
        }
        Action::GreaterMesmerise => {
            let duration = 18;
            let next_use_countdown = 60;
            let mana_cost = 653;
            assign_mesmerise(duration, next_use_countdown, mana_cost, Action::GreaterMesmerise, actor, target, spellbook, inventory)
        }


        Action::LesserMobility => {
            let mana_cost = 2;
            assign_mobility(mana_cost, Action::LesserMobility, actor, target, spellbook, inventory)
        }
        Action::MinorMobility => {
            let mana_cost = 9;
            assign_mobility(mana_cost, Action::MinorMobility, actor, target, spellbook, inventory)
        }
        Action::Mobility => {
            let mana_cost = 36;
            assign_mobility(mana_cost, Action::Mobility, actor, target, spellbook, inventory)
        }
        Action::MajorMobility => {
            let mana_cost = 154;
            assign_mobility(mana_cost, Action::MajorMobility, actor, target, spellbook, inventory)
        }
        Action::GreaterMobility => {
            let mana_cost = 653;
            assign_mobility(mana_cost, Action::GreaterMobility, actor, target, spellbook, inventory)
        }


        Action::LesserPacify => {
            let mana_cost = 2;
            assign_pacify(mana_cost, Action::LesserPacify, actor, target, spellbook, inventory)
        }
        Action::MinorPacify => {
            let mana_cost = 9;
            assign_pacify(mana_cost, Action::MinorPacify, actor, target, spellbook, inventory)
        }
        Action::Pacify => {
            let mana_cost = 36;
            assign_pacify(mana_cost, Action::Pacify, actor, target, spellbook, inventory)
        }
        Action::MajorPacify => {
            let mana_cost = 154;
            assign_pacify(mana_cost, Action::MajorPacify, actor, target, spellbook, inventory)
        }
        Action::GreaterPacify => {
            let mana_cost = 653;
            assign_pacify(mana_cost, Action::GreaterPacify, actor, target, spellbook, inventory)
        }
        

        Action::LesserPoison => {
            let spell_is_allowed = prevention_checker(Action::LesserPoison, is_serum, actor.clone().serum, actor.clone().name);

            if spell_is_allowed {
                
                let duration = 6;
                let damage = 1 + critical_effect_magical / duration;
                let mana_cost = 2;
                assign_poison(damage, duration, mana_cost, Action::LesserPoison, actor, target, spellbook, inventory)
            }
        },
        Action::MinorPoison => {
            let spell_is_allowed = prevention_checker(Action::MinorPoison, is_serum, actor.clone().serum, actor.clone().name);

            if spell_is_allowed {
                
                let duration = 8;
                let damage = 3 + critical_effect_magical / duration;
                let mana_cost = 9;
                assign_poison(damage, duration, mana_cost, Action::MinorPoison, actor, target, spellbook, inventory)
            }
        },
        Action::Poison => {
            let spell_is_allowed = prevention_checker(Action::Poison, is_serum, actor.clone().serum, actor.clone().name);

            if spell_is_allowed {
                
                let duration = 12;
                let damage = 10 + critical_effect_magical / duration;
                let mana_cost = 36;
                assign_poison(damage, duration, mana_cost, Action::Poison, actor, target, spellbook, inventory)
            }
        },
        Action::MajorPoison => {
            let spell_is_allowed = prevention_checker(Action::MajorPoison, is_serum, actor.clone().serum, actor.clone().name);

            if spell_is_allowed {
                
                let duration = 14;
                let damage = 39 + critical_effect_magical / duration;
                let mana_cost = 154;
                assign_poison(damage, duration, mana_cost, Action::MajorPoison, actor, target, spellbook, inventory)
            }
        },
        Action::GreaterPoison => {
            let spell_is_allowed = prevention_checker(Action::GreaterPoison, is_serum, actor.clone().serum, actor.clone().name);

            if spell_is_allowed {
                
                let duration = 18;
                let damage = 137 + critical_effect_magical / duration;
                let mana_cost = 653;
                assign_poison(damage, duration, mana_cost, Action::GreaterPoison, actor, target, spellbook, inventory)
            }
        },
        

        Action::LesserRecover => {
            let spell_is_allowed = prevention_checker(Action::LesserRecover, is_forgetful, actor.clone().forget, actor.clone().name);

            // check for active poison
            if is_poisoned {
                FEED.add_feed_element( format!("{:?} has no effect on {} because they are poisoned!", Action::LesserHeal, USER_FRIENDLY_TARGET_NAME), Colour::Orange );
                return
            }

            if spell_is_allowed {
                
                let duration = 6;
                let heal = 1 + critical_effect_magical / duration;
                let mana_cost = 2;
                assign_recover(heal, duration, mana_cost, Action::LesserRecover, actor, target, spellbook, inventory)
            }
        }
        Action::MinorRecover => {
            let spell_is_allowed = prevention_checker(Action::MinorRecover, is_forgetful, actor.clone().forget, actor.clone().name);

            // check for active poison
            if is_poisoned {
                FEED.add_feed_element( format!("{:?} has no effect on {} because they are poisoned!", Action::LesserHeal, USER_FRIENDLY_TARGET_NAME), Colour::Orange );
                return
            }

            if spell_is_allowed {
                
                let duration = 8;
                let heal = 3 + critical_effect_magical / duration;
                let mana_cost = 9;
                assign_recover(heal, duration, mana_cost, Action::LesserRecover, actor, target, spellbook, inventory)
            }
        }
        Action::Recover => {
            let spell_is_allowed = prevention_checker(Action::Recover, is_forgetful, actor.clone().forget, actor.clone().name);

            if spell_is_allowed {
                
                let duration = 12;
                let heal = 10 + critical_effect_magical / duration;
                let mana_cost = 36;
                assign_recover(heal, duration, mana_cost, Action::LesserRecover, actor, target, spellbook, inventory)
            }
        }
        Action::MajorRecover => {
            let spell_is_allowed = prevention_checker(Action::MajorRecover, is_forgetful, actor.clone().forget, actor.clone().name);

            // check for active poison
            if is_poisoned {
                FEED.add_feed_element( format!("{:?} has no effect on {} because they are poisoned!", Action::LesserHeal, USER_FRIENDLY_TARGET_NAME), Colour::Orange );
                return
            }

            if spell_is_allowed {
                
                let duration = 3;
                let heal = 39 + critical_effect_magical / duration;
                let mana_cost = 154;
                assign_recover(heal, duration, mana_cost, Action::LesserRecover, actor, target, spellbook, inventory)
            }
        }
        Action::GreaterRecover => {
            let spell_is_allowed = prevention_checker(Action::GreaterRecover, is_forgetful, actor.clone().forget, actor.clone().name);

            // check for active poison
            if is_poisoned {
                FEED.add_feed_element( format!("{:?} has no effect on {} because they are poisoned!", Action::LesserHeal, USER_FRIENDLY_TARGET_NAME), Colour::Orange );
                return
            }
            
            if spell_is_allowed {
                
                let duration = 18;
                let heal = 137 + critical_effect_magical / duration;
                let mana_cost = 653;
                assign_recover(heal, duration, mana_cost, Action::LesserRecover, actor, target, spellbook, inventory)
            }
        }


        Action::LesserReflection => {
            let duration = 10;
            let next_use_countdown = 30;
            let mana_cost = 2;
            assign_reflection(duration, next_use_countdown, mana_cost, Action::LesserReflection, actor, target, spellbook, inventory)
        },
        Action::MinorReflection => {
            let duration = 12;
            let next_use_countdown = 30;
            let mana_cost = 9;
            assign_reflection(duration, next_use_countdown, mana_cost, Action::MinorReflection, actor, target, spellbook, inventory)
        },
        Action::Reflection => {
            let duration = 14;
            let next_use_countdown = 30;
            let mana_cost = 36;
            assign_reflection(duration, next_use_countdown, mana_cost, Action::Reflection, actor, target, spellbook, inventory)
        },
        Action::MajorReflection => {
            let duration = 16;
            let next_use_countdown = 30;
            let mana_cost = 154;
            assign_reflection(duration, next_use_countdown, mana_cost, Action::MajorReflection, actor, target, spellbook, inventory)
        },
        Action::GreaterReflection => {
            let duration = 18;
            let next_use_countdown = 30;
            let mana_cost = 653;
            assign_reflection(duration, next_use_countdown, mana_cost, Action::GreaterReflection, actor, target, spellbook, inventory)
        },


        Action::LesserRemember => {
            let mana_cost = 2;
            assign_remember(mana_cost, Action::LesserRemember, actor, target, spellbook, inventory)
        }
        Action::MinorRemember => {
            let mana_cost = 9;
            assign_remember(mana_cost, Action::MinorRemember, actor, target, spellbook, inventory)
        }
        Action::Remember => {
            let mana_cost = 36;
            assign_remember(mana_cost, Action::Remember, actor, target, spellbook, inventory)
        }
        Action::MajorRemember => {
            let mana_cost = 154;
            assign_remember(mana_cost, Action::MajorRemember, actor, target, spellbook, inventory)
        }
        Action::GreaterRemember => {
            let mana_cost = 653;
            assign_remember(mana_cost, Action::GreaterRemember, actor, target, spellbook, inventory)
        }


        Action::LesserResurrect => {
            let mana_cost = 2;
            assign_resurrect(mana_cost, Action::LesserResurrect, actor, target, spellbook, inventory)
        }
        Action::MinorResurrect => {
            let mana_cost = 9;
            assign_resurrect(mana_cost, Action::MinorResurrect, actor, target, spellbook, inventory)
        }
        Action::Resurrect => {
            let mana_cost = 36;
            assign_resurrect(mana_cost, Action::Resurrect, actor, target, spellbook, inventory)
        }
        Action::MajorResurrect => {
            let mana_cost = 154;
            assign_resurrect(mana_cost, Action::MajorResurrect, actor, target, spellbook, inventory)
        }
        Action::GreaterResurrect => {
            let mana_cost = 653;
            assign_resurrect(mana_cost, Action::GreaterResurrect, actor, target, spellbook, inventory)
        }
        

        Action::LesserRoot => {
            let duration = 10;
            let next_use_countdown = 60;
            let mana_cost = 2;
            assign_root(duration, next_use_countdown, mana_cost, Action::LesserRoot, actor, target, spellbook, inventory)
        }
        Action::MinorRoot => {
            let duration = 12;
            let next_use_countdown = 60;
            let mana_cost = 9;
            assign_root(duration, next_use_countdown, mana_cost, Action::MinorRoot, actor, target, spellbook, inventory)
        }
        Action::Root => {
            let duration = 14;
            let next_use_countdown = 60;
            let mana_cost = 36;
            assign_root(duration, next_use_countdown, mana_cost, Action::Root, actor, target, spellbook, inventory)
        }
        Action::MajorRoot => {
            let duration = 16;
            let next_use_countdown = 60;
            let mana_cost = 154;
            assign_root(duration, next_use_countdown, mana_cost, Action::MajorRoot, actor, target, spellbook, inventory)
        }
        Action::GreaterRoot => {
            let duration = 18;
            let next_use_countdown = 60;
            let mana_cost = 653;
            assign_root(duration, next_use_countdown, mana_cost, Action::GreaterRoot, actor, target, spellbook, inventory)
        }
        

        Action::LesserSerum => {
            let duration = 10;
            let next_use_countdown = 30;
            let mana_cost = 2;
            assign_serum(duration, next_use_countdown, mana_cost, Action::LesserSerum, actor, target, spellbook, inventory)
        }
        Action::MinorSerum => {
            let duration = 12;
            let next_use_countdown = 30;
            let mana_cost = 9;
            assign_serum(duration, next_use_countdown, mana_cost, Action::LesserSerum, actor, target, spellbook, inventory)
        }
        Action::Serum => {
            let duration = 14;
            let next_use_countdown = 30;
            let mana_cost = 36;
            assign_serum(duration, next_use_countdown, mana_cost, Action::LesserSerum, actor, target, spellbook, inventory)
        }
        Action::MajorSerum => {
            let duration = 16;
            let next_use_countdown = 30;
            let mana_cost = 154;
            assign_serum(duration, next_use_countdown, mana_cost, Action::LesserSerum, actor, target, spellbook, inventory)
        }
        Action::GreaterSerum => {
            let duration = 18;
            let next_use_countdown = 30;
            let mana_cost = 653;
            assign_serum(duration, next_use_countdown, mana_cost, Action::LesserSerum, actor, target, spellbook, inventory)
        }


        Action::LesserStun => {
            let duration = 10;
            let next_use_countdown = 60;
            let mana_cost = 2;
            assign_stun(duration, next_use_countdown, mana_cost, Action::LesserStun, actor, target, spellbook, inventory)

        }
        Action::MinorStun => {
            let duration = 12;
            let next_use_countdown = 60;
            let mana_cost = 9;
            assign_stun(duration, next_use_countdown, mana_cost, Action::MinorStun, actor, target, spellbook, inventory)
        }
        Action::Stun => {
            let duration = 14;
            let next_use_countdown = 60;
            let mana_cost = 36;
            assign_stun(duration, next_use_countdown, mana_cost, Action::Stun, actor, target, spellbook, inventory)
        }
        Action::MajorStun => {
            let duration = 16;
            let next_use_countdown = 60;
            let mana_cost = 154;
            assign_stun(duration, next_use_countdown, mana_cost, Action::MajorStun, actor, target, spellbook, inventory)
        }
        Action::GreaterStun => {
            let duration = 18;
            let next_use_countdown = 60;
            let mana_cost = 653;
            assign_stun(duration, next_use_countdown, mana_cost, Action::GreaterStun, actor, target, spellbook, inventory)
        }
        

        Action::LesserPervade => {
            let mana_cost = 2;
            assign_pervade(mana_cost, Action::LesserPervade, actor, target, spellbook, inventory)
        }
        Action::MinorPervade => {
            let mana_cost = 9;
            assign_pervade(mana_cost, Action::MinorPervade, actor, target, spellbook, inventory)
        }
        Action::Pervade => {
            let mana_cost = 36;
            assign_pervade(mana_cost, Action::Pervade, actor, target, spellbook, inventory)
        }
        Action::MajorPervade => {
            let mana_cost = 154;
            assign_pervade(mana_cost, Action::MajorPervade, actor, target, spellbook, inventory)
        }
        Action::GreaterPervade => {
            let mana_cost = 653;
            assign_pervade(mana_cost, Action::GreaterPervade, actor, target, spellbook, inventory)
        }


        Action::LesserVenom => {
            let mana_cost = 2;
            assign_venom(mana_cost, Action::LesserVenom, actor, target, spellbook, inventory)
        }
        Action::MinorVenom => {
            let mana_cost = 9;
            assign_venom(mana_cost, Action::MinorVenom, actor, target, spellbook, inventory)
        }
        Action::Venom => {
            let mana_cost = 36;
            assign_venom(mana_cost, Action::Venom, actor, target, spellbook, inventory)
        }
        Action::MajorVenom => {
            let mana_cost = 154;
            assign_venom(mana_cost, Action::MajorVenom, actor, target, spellbook, inventory)
        }
        Action::GreaterVenom => {
            let mana_cost = 653;
            assign_venom(mana_cost, Action::GreaterVenom, actor, target, spellbook, inventory)
        }


        // Potions
        Action::LesserHealth => {
            let heal = 6;
            let stamina_cost = 2;
            assign_health_potion(heal, stamina_cost, "Lesser Health", actor, target, inventory)
        },
        Action::MinorHealth => {
            let heal = 24;
            let stamina_cost = 9;
            assign_health_potion(heal, stamina_cost, "Minor Health", actor, target, inventory)
        },
        Action::Health => {
            let heal = 96;
            let stamina_cost = 36;
            assign_health_potion(heal, stamina_cost, "Health", actor, target, inventory)
        },
        Action::MajorHealth => {
            let heal = 384;
            let stamina_cost = 2;
            assign_health_potion(heal, stamina_cost, "Major Health", actor, target, inventory)
        },
        Action::GreaterHealth => {
            let heal = 1536;
            let stamina_cost = 653;
            assign_health_potion(heal, stamina_cost, "Greater Health", actor, target, inventory)
        },


        Action::LesserMana => {
            let replenish = 6;
            let stamina_cost = 2;
            assign_mana_potion(replenish, stamina_cost, "Lesser Mana", actor, target, inventory)
        },
        Action::MinorMana => {
            let replenish = 24;
            let stamina_cost = 9;
            assign_mana_potion(replenish, stamina_cost, "Minor Mana", actor, target, inventory)
        },
        Action::Mana => {
            let replenish = 96;
            let stamina_cost = 36;
            assign_mana_potion(replenish, stamina_cost, "Mana", actor, target, inventory)
        },
        Action::MajorMana => {
            let replenish = 384;
            let stamina_cost = 2;
            assign_mana_potion(replenish, stamina_cost, "Major Mana", actor, target, inventory)
        },
        Action::GreaterMana => {
            let replenish = 1536;
            let stamina_cost = 653;
            assign_mana_potion(replenish, stamina_cost, "Greater Mana", actor, target, inventory)
        },


        Action::LesserStamina => {
            let replenish = 6;
            assign_stamina_potion(replenish, "Lesser Stamina", target, inventory)
        },
        Action::MinorStamina => {
            let replenish = 24;
            assign_stamina_potion(replenish, "Minor Stamina", target, inventory)
        },
        Action::Stamina => {
            let replenish = 96;
            assign_stamina_potion(replenish, "Stamina", target, inventory)
        },
        Action::MajorStamina => {
            let replenish = 384;
            assign_stamina_potion(replenish, "Major Stamina", target, inventory)
        },
        Action::GreaterStamina => {
            let replenish = 1536;
            assign_stamina_potion(replenish, "Greater Stamina", target, inventory)
        },


        Action::LesserDamage => {
            let damage = 3;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 2;
            assign_damage_potion(Action::LesserDamage, damage, duration, next_use_countdown, stamina_cost, "Lesser Damage", actor, target, inventory)
        },
        Action::MinorDamage => {
            let damage = 9;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 9;
            assign_damage_potion(Action::MinorDamage, damage, duration, next_use_countdown, stamina_cost, "Minor Damage", actor, target, inventory)
        },
        Action::Damage => {
            let damage = 27;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 36;
            assign_damage_potion(Action::Damage, damage, duration, next_use_countdown, stamina_cost, "Damage", actor, target, inventory)
        },
        Action::MajorDamage => {
            let damage = 81;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 154;
            assign_damage_potion(Action::MajorDamage ,damage, duration, next_use_countdown, stamina_cost, "Major Damage", actor, target, inventory)
        },
        Action::GreaterDamage => {
            let damage = 243;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 653;
            assign_damage_potion(Action::GreaterDamage, damage, duration, next_use_countdown, stamina_cost, "Greater Damage", actor, target, inventory)
        },


        Action::LesserDefence => {
            let defence = 3;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 2;
            assign_defence_potion(Action::LesserDefence, defence, duration, next_use_countdown, stamina_cost, "Lesser Defence", actor, target, inventory)
        },
        Action::MinorDefence => {
            let defence = 9;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 9;
            assign_defence_potion(Action::MinorDefence, defence, duration, next_use_countdown, stamina_cost, "Minor Defence", actor, target, inventory)
        },
        Action::Defence => {
            let defence = 27;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 36;
            assign_defence_potion(Action::Defence, defence, duration, next_use_countdown, stamina_cost, "Defence", actor, target, inventory)
        },
        Action::MajorDefence => {
            let defence = 81;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 154;
            assign_defence_potion(Action::MajorDefence, defence, duration, next_use_countdown, stamina_cost, "Major Defence", actor, target, inventory)
        },
        Action::GreaterDefence => {
            let defence = 243;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 653;
            assign_defence_potion(Action::GreaterDefence, defence, duration, next_use_countdown, stamina_cost, "Greater Defence", actor, target, inventory)
        },


        Action::LesserMagicDefence => {
            let defence = 3;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 2;
            assign_magic_defence_potion(Action::LesserMagicDefence, defence, duration, next_use_countdown, stamina_cost, "Lesser Magic Defence", actor, target, inventory)
        },
        Action::MinorMagicDefence => {
            let defence = 9;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 9;
            assign_magic_defence_potion(Action::MinorMagicDefence, defence, duration, next_use_countdown, stamina_cost, "Minor Magic Defence", actor, target, inventory)
        },
        Action::MagicDefence => {
            let defence = 27;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 36;
            assign_magic_defence_potion(Action::MagicDefence, defence, duration, next_use_countdown, stamina_cost, "Magic Defence", actor, target, inventory)
        },
        Action::MajorMagicDefence => {
            let defence = 81;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 154;
            assign_magic_defence_potion(Action::MajorMagicDefence, defence, duration, next_use_countdown, stamina_cost, "Major Magic Defence", actor, target, inventory)
        },
        Action::GreaterMagicDefence => {
            let defence = 243;
            let duration: u32 = 10;
            let next_use_countdown: u32 = 60;
            let stamina_cost = 653;
            assign_magic_defence_potion(Action::GreaterMagicDefence, defence, duration, next_use_countdown, stamina_cost, "Greater Magic Defence", actor, target, inventory)
        },


        // Passive
        Action::Bandage => {

            FEED.add_feed_element( format!("{} is bandaging...", USER_FRIENDLY_ACTOR_NAME), Colour::Purple );

            let health_recovery_value = match actor.level {
                1..=10 => actor.level as u32,
                11..=20 => actor.level as u32,
                21..=30 => actor.level as u32 * 2 ,
                31..=40 => actor.level as u32 * 5,
                _ => actor.level as u32 * 13,

            };

            actor.bandage(health_recovery_value);
        },
        Action::Meditate => {
            
            FEED.add_feed_element( format!("{} is meditating...", USER_FRIENDLY_ACTOR_NAME), Colour::Purple );

            let mana_recovery_value = match actor.level {
                1..=10 => actor.level as u32,
                11..=20 => actor.level as u32,
                21..=30 => actor.level as u32 * 2 ,
                31..=40 => actor.level as u32 * 5,
                _ => actor.level as u32 * 13,

            };

            actor.meditate(mana_recovery_value);
        },
        Action::Rest => {

            FEED.add_feed_element( format!("{} is resting...", USER_FRIENDLY_ACTOR_NAME), Colour::Purple );

            let stamina_recovery_value = match actor.level {
                1..=10 => actor.level as u32,
                11..=20 => actor.level as u32,
                21..=30 => actor.level as u32 * 2 ,
                31..=40 => actor.level as u32 * 5,
                _ => actor.level as u32 * 13,

            };

            actor.rest(stamina_recovery_value);
        },


        // Take no action
        Action::None => {},
    }
}
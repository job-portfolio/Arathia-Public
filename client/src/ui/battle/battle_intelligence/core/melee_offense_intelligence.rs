
use rand::Rng;

use crate::Action;
use crate::Player;
use crate::TargetType;
use crate::SpellType;
use crate::spellbook;
use crate::AbilityType;
use crate::runebook;



pub fn query_melee_offense_intelligence(
    actor: &Player,
    actor_as_target_type: TargetType,
    actors_original_target: TargetType,
) -> (Action, TargetType) {

    // cure stun if active
    if actor.check_stun() {
        println!("stun");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Calm, &actor.level);
        return (action, actor_as_target_type)
    }

    // cure confuse if active
    if actor.check_confuse() {
        println!("confuse");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Clarify, &actor.level);
        return (action, actor_as_target_type)
    }

    // 20% chance to activate Fury if Fury not already active
    if !actor.check_fury() {
        match rand::thread_rng().gen_range(1..=5) {
            1 => {
                println!("fury");
                let action = runebook::get_ability_level_from_ability_type(AbilityType::Fury, &actor.level);
                return (action, actor_as_target_type)
            },
            _ => {}
        }
    }

    // roll for melee action
    let (action, target) : (Action, TargetType) = match rand::thread_rng().gen_range(1..=100) {        // randomise creatures action
        1..=25 => {
            let action = runebook::get_ability_level_from_ability_type(AbilityType::Slash, &actor.level);
            (action, actors_original_target)
        },
        26..=35 => {
            let action = runebook::get_ability_level_from_ability_type(AbilityType::Bleed, &actor.level);
            (action, actors_original_target)
        },
        36..=45 => {
            let action = runebook::get_ability_level_from_ability_type(AbilityType::ManaDrain, &actor.level);
            (action, actors_original_target)
        },
        46..=55 => {
            let action = runebook::get_ability_level_from_ability_type(AbilityType::Exhaust, &actor.level);
            (action, actors_original_target)
        },
        56..=65 => {
            let action = runebook::get_ability_level_from_ability_type(AbilityType::Flurry, &actor.level);
            (action, actors_original_target)
        },
        66..=75 => {
            let action = runebook::get_ability_level_from_ability_type(AbilityType::Interrupt, &actor.level);
            (action, actors_original_target)
        },
        76..=85 => {
            let action = runebook::get_ability_level_from_ability_type(AbilityType::Crush, &actor.level);
            (action, actors_original_target)
        },
        86..=100 => {
            let action = runebook::get_ability_level_from_ability_type(AbilityType::HeavyBlow, &actor.level);
            (action, actors_original_target)
        },
        _ => {
            println!("Error: roll for melee action in query_melee_offense_intelligence() failed to match, please investigate");
            (Action::None, actors_original_target)
        },
    };

    return (action, target)
    
}
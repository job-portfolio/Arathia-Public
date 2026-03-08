
use rand::Rng;

use crate::Action;
use crate::Player;
use crate::TargetType;
use crate::SpellType;
use crate::spellbook;




pub fn query_magic_offense_intelligence(
    actor: &Player,
    target: &Player,
    actor_as_target_type: TargetType,
    actors_original_target: TargetType,
) -> (Action, TargetType) {

    // NOTE: The check for Mesmerise is already handled by defence_intelligence.rs

    // cure confuse if active
    if actor.check_confuse() {
        println!("confuse");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Clarify, &actor.level);
        return (action, actor_as_target_type)
    }

    // cure dampen if active
    if actor.check_dampen() {
        println!("dampen");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Dry, &actor.level);
        return (action, actor_as_target_type)
    }

    // cure serum if active
    if actor.check_serum() {
        println!("serum");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Venom, &actor.level);
        return (action, actor_as_target_type)
    }

    // remove reflection from target if active
    if target.check_reflection() {
        println!("removing reflection from target");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Pervade, &actor.level);
        return (action, actors_original_target)
    }


    // roll for magic action
    let (action, target) : (Action, TargetType) = match rand::thread_rng().gen_range(1..=100) {        // randomise creatures action
        1..=35 => {
            let action = spellbook::get_spell_level_from_spell_type(SpellType::Fire, &actor.level);
            (action, actors_original_target)
        },
        36..=52 => {
            let action = spellbook::get_spell_level_from_spell_type(SpellType::Poison, &actor.level);
            (action, actors_original_target)
        },
        53..=62 => {
            let action = spellbook::get_spell_level_from_spell_type(SpellType::Dampen, &actor.level);
            (action, actors_original_target)
        },
        63..=72 => {
            let action = spellbook::get_spell_level_from_spell_type(SpellType::Mesmerise, &actor.level);
            (action, actors_original_target)
        },
        73..=79 => {
            let action = spellbook::get_spell_level_from_spell_type(SpellType::Stun, &actor.level);
            (action, actors_original_target)
        },
        80..=85 => {
            let action = spellbook::get_spell_level_from_spell_type(SpellType::Anger, &actor.level);
            (action, actors_original_target)
        },
        86..=90 => {
            let action = spellbook::get_spell_level_from_spell_type(SpellType::Hate, &actor.level);
            (action, actors_original_target)
        },
        91..=95 => {
            let action = spellbook::get_spell_level_from_spell_type(SpellType::Serum, &actor.level);
            (action, actors_original_target)
        },
        96..=100 => {
            let action = spellbook::get_spell_level_from_spell_type(SpellType::Forget, &actor.level);
            (action, actors_original_target)
        },
        _ => {
            println!("Error: roll for magic action in query_magic_offense_intelligence() failed to match, please investigate");
            (Action::None, actors_original_target)
        },
    };

    return (action, target)
    
}

use crate::Action;
use crate::Player;
use crate::TargetType;
use crate::SpellType;
use crate::spellbook;


pub fn query_defence_intelligence(
    actor: &Player,
    actor_as_target_type: TargetType,
) -> (Action, TargetType) {

    // ------ DEFEND FROM MAGIC ATTACKS ------ //
    if actor.check_mesmerise() {
        println!("mesmerise s");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Focus, &actor.level);
        return (action, actor_as_target_type)
    }

    if !actor.check_reflection() {
        println!("reflection s");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Reflection, &actor.level);
        return (action, actor_as_target_type)
    }
    // --------------------------------------- //


    // ----------- ENABLE RECOVER ------------ //
    if actor.check_forget() {
        println!("remember s");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Remember, &actor.level);
        return (action, actor_as_target_type)
    }

    // if actor health is less than 80%
    if actor.health() < (actor.max_health / 10) * 8 {

        // use recover if it is not already active
        if !actor.check_recover() {
            println!("recover s");
            let action = spellbook::get_spell_level_from_spell_type(SpellType::Recover, &actor.level);
            return (action, actor_as_target_type)
        }
        
    }
    // --------------------------------------- //


    // ------------- ENABLE HEAL ------------- //
    if actor.check_hate() {
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Kindness, &actor.level);
        return (action, actor_as_target_type)
    }

    if actor.check_poison() {
        println!("poison s");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Cure, &actor.level);
        return (action, actor_as_target_type)
    }

    if actor.check_anger() {
        println!("anger s");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Pacify, &actor.level);
        return (action, actor_as_target_type)
    }

    // if actor health is less than 50%, heal actor
    if actor.health() < actor.max_health / 2 {
        println!("heal s");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Heal, &actor.level);
        return (action, actor_as_target_type)
    }
    // --------------------------------------- //
    

    // ----------- ENABLE MOVEMENT ----------- //
    if actor.check_root() {
        println!("root s");
        let action = spellbook::get_spell_level_from_spell_type(SpellType::Mobility, &actor.level);
        return (action, actor_as_target_type)
    }
    // --------------------------------------- //

    (Action::None, actor_as_target_type)

}
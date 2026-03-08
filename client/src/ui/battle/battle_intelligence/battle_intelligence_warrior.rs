
use crate::Player;
use crate::Action;
use crate::defence_intelligence;
use crate::melee_offense_intelligence;
use crate::TargetType;
use crate::passive_skill_operating;



pub fn determine_warrior_action(
    warrior: &Player, 
    warriors_original_target: TargetType,
    warrior_as_target_type: TargetType,
) -> (Action, TargetType) {


    // ------------------------------------
    // DETERMINE IF PASSIVE SKILL IS ACTIVE
    // ------------------------------------

    let passive_skill_is_active = passive_skill_operating::check_for_active_passive_skill(warrior);

    if passive_skill_is_active {
        return (warrior.action, warrior_as_target_type)
    }



    // ----------------------------------
    // DETERMINE IF WARRIOR NEEDS TO REST
    // ----------------------------------


    let mut warrior_has_sufficient_stamina = true;
    let mut warrior_has_sufficient_mana = true;

    // check warrior has sufficient stamina
    let stamina_requirement = match warrior.level {
        1..=10 => 2,
        11..=20 => 9,
        21..=30 => 36,
        31..=40 => 154,
        _ => 653,
    };

    if warrior.enhanced_stats.stamina < stamina_requirement {

        warrior_has_sufficient_stamina = false;
    }

    // check warrior has sufficient mana
    let mana_requirement = match warrior.level {
        1..=10 => 2,
        11..=20 => 9,
        21..=30 => 36,
        31..=40 => 154,
        _ => 653,
    };

    if warrior.enhanced_stats.mana < mana_requirement {

        warrior_has_sufficient_mana = false;
    } 


    if !warrior_has_sufficient_stamina && !warrior_has_sufficient_mana {

        return (Action::Rest, warrior_as_target_type)
    }
    // ---------------------------------------



    // ------------------------------------------
    // DETERMINE IF WARRIOR NEEDS TO BE DEFENSIVE
    // ------------------------------------------

    if warrior.enhanced_stats.health < (warrior.max_health / 10) * 7 {

        let (action, target) = defence_intelligence::query_defence_intelligence(warrior, warrior_as_target_type);

        // Action::None signifies that no defensive move was required, so we can shift to offensive move.
        if action != Action::None {

            // warrior performs a defensive action
            return (action, target)
        }
    }

    
    // ------------------------------------
    // WARRIOR PERFORMS AN OFFENSIVE ACTION
    // ------------------------------------

    
    // warrior performs an offensive melee action
    let (action, target) = melee_offense_intelligence::query_melee_offense_intelligence(warrior, warrior_as_target_type, warriors_original_target);

    return (action, target)
}

use crate::Player;
use crate::Action;
use crate::defence_intelligence;
use crate::magic_offense_intelligence;
use crate::melee_offense_intelligence;
use crate::TargetType;
use crate::passive_skill_operating;




pub fn determine_warlord_action(
    warlord: &Player, 
    target: &Player,
    warlords_original_target: TargetType,
    warlord_as_target_type: TargetType,
) -> (Action, TargetType) {

    
    // ------------------------------------
    // DETERMINE IF PASSIVE SKILL IS ACTIVE
    // ------------------------------------

    let passive_skill_is_active = passive_skill_operating::check_for_active_passive_skill(warlord);

    if passive_skill_is_active {
        return (warlord.action, warlord_as_target_type)
    }



    // ----------------------------------
    // DETERMINE IF WARLORD NEEDS TO REST
    // ----------------------------------


    let mut warlord_has_sufficient_stamina = true;
    let mut warlord_has_sufficient_mana = true;

    // check warlord has sufficient stamina
    let stamina_requirement = match warlord.level {
        1..=10 => 2,
        11..=20 => 9,
        21..=30 => 36,
        31..=40 => 154,
        _ => 653,
    };

    if warlord.enhanced_stats.stamina < stamina_requirement {

        warlord_has_sufficient_stamina = false;
    }

    // check warlord has sufficient mana
    let mana_requirement = match warlord.level {
        1..=10 => 2,
        11..=20 => 9,
        21..=30 => 36,
        31..=40 => 154,
        _ => 653,
    };

    if warlord.enhanced_stats.mana < mana_requirement {

        warlord_has_sufficient_mana = false;
    } 


    if !warlord_has_sufficient_stamina && !warlord_has_sufficient_mana {

        return (Action::Rest, warlord_as_target_type)
    }
    // ---------------------------------------



    // ------------------------------------------
    // DETERMINE IF WARLORD NEEDS TO BE DEFENSIVE
    // ------------------------------------------

    if warlord.enhanced_stats.health < (warlord.max_health / 10) * 7 {

        let (action, target) = defence_intelligence::query_defence_intelligence(warlord, warlord_as_target_type);

        if action != Action::None {

            // warlord performs a defensive action
            return (action, target)
        }
    }

    
    // ------------------------------------
    // WARLORD PERFORMS AN OFFENSIVE ACTION
    // ------------------------------------

    // Action::None above signifies that no defensive move was required, so we can shift to offensive move.
    if warlord_has_sufficient_stamina {

        let (action, target) = melee_offense_intelligence::query_melee_offense_intelligence(warlord, warlord_as_target_type, warlords_original_target);

        // warlord performs an offensive melee action
        return (action, target)

    } else if warlord_has_sufficient_mana {

        let (action, target) = magic_offense_intelligence::query_magic_offense_intelligence(warlord, target, warlord_as_target_type, warlords_original_target);

        // warlord performs an offensive magic action
        return (action, target)

    } else {
        println!("Error: Warlord did not perform an action from determine_warlord_action(), please investigate.");
        return (Action::None, warlords_original_target)
    }
}
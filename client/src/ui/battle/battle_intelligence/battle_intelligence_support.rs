
use rand::Rng; 

use crate::Player;
use crate::Action;
use crate::defence_intelligence;
use crate::melee_offense_intelligence;
use crate::TargetType;
use crate::passive_skill_operating;




pub fn determine_support_action(
    support: &Player, 
    other_creature_1: &Player, 
    other_creature_2: &Player, 
    supports_original_target: TargetType,
    support_as_target_type: TargetType,
    other_creature_1_as_target_type: TargetType,
    other_creature_2_as_target_type: TargetType
) -> (Action, TargetType) {


    // ------------------------------------
    // DETERMINE IF PASSIVE SKILL IS ACTIVE
    // ------------------------------------

    let passive_skill_is_active = passive_skill_operating::check_for_active_passive_skill(support);

    if passive_skill_is_active {
        return (support.action, support_as_target_type)
    }



    // --------------------------------------
    // DETERMINE IF SUPPORT NEEDS TO MEDITATE
    // --------------------------------------

    let mut support_has_sufficient_mana = true;

    // check support has sufficient mana
    let mana_requirement = match support.level {
        1..=10 => 2,
        11..=20 => 9,
        21..=30 => 36,
        31..=40 => 154,
        _ => 653,
    };

    if support.enhanced_stats.mana < mana_requirement {

        support_has_sufficient_mana = false;
    } 


    if !support_has_sufficient_mana {

        return (Action::Meditate, support_as_target_type)
    }

    

    // ------------------------------------------
    // DETERMINE IF SUPPORT NEEDS TO BE DEFENSIVE
    // ------------------------------------------

    if support.enhanced_stats.health < (support.max_health / 10) * 7 {

        let (action, target) = defence_intelligence::query_defence_intelligence(support, support_as_target_type);

        if action != Action::None {

            // support performs a defensive action
            return (action, target)
        }
    }


    
    // --------------------------------------
    // RANDOMLY CHOOSE WHAT TEAM MATE TO HELP
    // --------------------------------------
    
    let team_mate_choose_roll = rand::thread_rng().gen_range(1..=2);

    let (team_mate, other_team_mate): (&Player, &Player) = match team_mate_choose_roll {
        1 => (other_creature_1, other_creature_2),
        _ => (other_creature_2, other_creature_1),
    };

    let (team_mate_as_target_type, other_team_mate_as_target_type): (TargetType, TargetType) = match team_mate_choose_roll {
        1 => (other_creature_1_as_target_type, other_creature_2_as_target_type),
        _ => (other_creature_2_as_target_type, other_creature_1_as_target_type)
    };


    
    // ----------------------------------------------------------
    // DETERMINE IF SUPPORT NEEDS TO BE DEFENSIVE FOR TEAM MATE 1
    // ----------------------------------------------------------

    if team_mate.health() != 0 {

        if team_mate.enhanced_stats.health < (team_mate.max_health / 10) * 7 {

            let (action, target) = defence_intelligence::query_defence_intelligence(team_mate, team_mate_as_target_type);

            if action != Action::None {

                // support performs a defensive action
                return (action, target)
            }
        }
    }


    
    // ----------------------------------------------------------
    // DETERMINE IF SUPPORT NEEDS TO BE DEFENSIVE FOR TEAM MATE 2
    // ----------------------------------------------------------

    if other_team_mate.health() != 0 {

        if other_team_mate.enhanced_stats.health < (other_team_mate.max_health / 10) * 7 {

            let (action, target) = defence_intelligence::query_defence_intelligence(other_team_mate, other_team_mate_as_target_type);

            // Action::None above signifies that no defensive move was required, so we can shift to offensive move.
            if action != Action::None {

                // support performs a defensive action
                return (action, target)
            }
        }
    }


    
    // ------------------------------------------------------------------------
    // DETERMINE IF SUPPORT NEEDS TO REST BEFORE PERFORMING AN OFFENSIVE ACTION
    // ------------------------------------------------------------------------

    let mut support_has_sufficient_stamina = true;

    // check support has sufficient stamina
    let stamina_requirement = match support.level {
        1..=10 => 2,
        11..=20 => 9,
        21..=30 => 36,
        31..=40 => 154,
        _ => 653,
    };

    if support.enhanced_stats.stamina < stamina_requirement {

        support_has_sufficient_stamina = false;
    } 


    if !support_has_sufficient_stamina {

        return (Action::Rest, support_as_target_type)
    }


    
    // ------------------------------------
    // SUPPORT PERFORMS AN OFFENSIVE ACTION
    // ------------------------------------

    let (action, target) = melee_offense_intelligence::query_melee_offense_intelligence(support, support_as_target_type, supports_original_target);

    return (action, target)
}
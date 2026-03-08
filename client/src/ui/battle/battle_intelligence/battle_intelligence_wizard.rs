
use crate::Player;
use crate::Action;
use crate::defence_intelligence;
use crate::magic_offense_intelligence;
use crate::TargetType;
use crate::passive_skill_operating;



pub fn determine_wizard_action(
    wizard: &Player, 
    target: &Player,
    wizards_original_target: TargetType,
    wizard_as_target_type: TargetType,
) -> (Action, TargetType) {


    // ------------------------------------
    // DETERMINE IF PASSIVE SKILL IS ACTIVE
    // ------------------------------------

    let passive_skill_is_active = passive_skill_operating::check_for_active_passive_skill(wizard);

    if passive_skill_is_active {
        return (wizard.action, wizard_as_target_type)
    }



    // -------------------------------------
    // DETERMINE IF WIZARD NEEDS TO MEDITATE
    // -------------------------------------


    let mut wizard_has_sufficient_mana = true;

    // check wizard has sufficient mana
    let mana_requirement = match wizard.level {
        1..=10 => 2,
        11..=20 => 9,
        21..=30 => 36,
        31..=40 => 154,
        _ => 653,
    };

    if wizard.enhanced_stats.mana < mana_requirement {

        wizard_has_sufficient_mana = false;
    } 


    if !wizard_has_sufficient_mana {

        return (Action::Meditate, wizard_as_target_type)
    }
    // ---------------------------------------



    // ------------------------------------------
    // DETERMINE IF WIZARD NEEDS TO BE DEFENSIVE
    // ------------------------------------------

    if wizard.enhanced_stats.health < (wizard.max_health / 10) * 7 {

        let (action, target) = defence_intelligence::query_defence_intelligence(wizard, wizard_as_target_type);

        // Action::None signifies that no defensive move was required, so we can shift to offensive move.
        if action != Action::None {

            // wizard performs a defensive action
            return (action, target)
        }
    }

    
    // ------------------------------------
    // WIZARD PERFORMS AN OFFENSIVE ACTION
    // ------------------------------------

    
    // wizard performs an offensive magic action
    let (action, target) = magic_offense_intelligence::query_magic_offense_intelligence(wizard, target, wizard_as_target_type, wizards_original_target);

    return (action, target)
}
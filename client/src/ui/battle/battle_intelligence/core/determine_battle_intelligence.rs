
use crate::Player;
use crate::Action;
use crate::Speciality;
use crate::TargetType;
use crate::battle_intelligence_support;
use crate::battle_intelligence_warlord;
use crate::battle_intelligence_warrior;
use crate::battle_intelligence_wizard;


// Function determine the type of battle intelligence to use and attributes that to the creatures
pub fn use_battle_intelligence(
    actor: &Player, 
    target: &Player,
    other_creature_1: &Player, 
    other_creature_2: &Player, 
    actors_original_target: TargetType,
    actor_as_target_type: TargetType,
    other_creature_1_as_target_type: TargetType,
    other_creature_2_as_target_type: TargetType
) -> (Action, TargetType) {

    match actor.special {
        Speciality::Normal => battle_intelligence_support::determine_support_action(actor, other_creature_1, other_creature_2, actors_original_target, actor_as_target_type, other_creature_1_as_target_type, other_creature_2_as_target_type),
        Speciality::Warlord => battle_intelligence_warlord::determine_warlord_action(actor, target, actors_original_target, actor_as_target_type),
        Speciality::Warrior => battle_intelligence_warrior::determine_warrior_action(actor, actors_original_target, actor_as_target_type),
        Speciality::Wizard => battle_intelligence_wizard::determine_wizard_action(actor, target, actors_original_target, actor_as_target_type)
    }
}
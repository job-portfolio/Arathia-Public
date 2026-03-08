
use crate::actions;
use crate::Action;
use crate::battle::battle_feed::Colour;

use crate::FEED;



// check if spell casting is prevented by an active prevention spell
pub unsafe fn prevention_checker(action: Action, primary_check: bool, effect: (Action, u32, u32, u32), player_name: String) -> bool {
    
    // check if the prevention spell type is active. If not, no prevention is active so can exit function.
    if primary_check == true {
        return false
    }

    
    // Prevention spell is active, so check if the level of the prevention spell. If the level of the prevention spell is equal-to or greater-than the spell attempting to be cast, then block it.
    let prevention_action = effect.0;
    let prevention_action_level = actions::get_action_level(prevention_action);

    // get level of the action being attempted
    let action_level = actions::get_action_level(action);
    
    
    if prevention_action_level >= action_level {
        FEED.add_feed_element( format!("{}'s {:?} blocked by {:?}!", player_name, action, prevention_action), Colour::Purple );
        return false
    }
    
    true
}

use crate::Player;
use crate::Action;

pub fn check_for_active_passive_skill(actor: &Player) -> bool {

    

    // check for active bandage
    if actor.action == Action::Bandage {

        // check for over 60% health
        if actor.health() < (actor.max_health / 10) * 6 {

            // continue meditating
            return true
        }
    }

    // check for active meditate
    if actor.action == Action::Meditate {

        // check for over 60% mana
        if actor.mana() < (actor.max_mana / 10) * 6 {

            // continue meditating
            return true
        }
    }


    // check for active rest
    if actor.action == Action::Rest {

        // check for over 60% stamina
        if actor.stamina() < (actor.max_stamina / 10) * 6 {

            // continue meditating
            return true
        }
    }

    // no active passive skill OR passive skill has sufficiently recuperated 60% of HP, MP or SP.
    false

}
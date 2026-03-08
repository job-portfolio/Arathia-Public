
use crate::actions;
use crate::Action;
use crate::character::Player;
use crate::skills;
use crate::spellbook::SpellBook;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::constants::reagents;

use crate::battle::battle_feed::Colour;

use crate::FEED;
use crate::USER_FRIENDLY_ACTOR_NAME;
use crate::USER_FRIENDLY_TARGET_NAME;



pub unsafe fn assign_pervade(mana_cost: u32, action: Action, mut actor: std::sync::MutexGuard<&mut Player>, mut target: std::sync::MutexGuard<&mut Player>, spellbook: &std::sync::MutexGuard<SpellBook>, inventory: std::sync::MutexGuard<Inventory>) {
    
    // check spell effect is active
    let is_reflection = target.check_reflection();

    if !is_reflection {
        FEED.add_feed_element( format!("{}'s target {} does not have reflection", USER_FRIENDLY_ACTOR_NAME, USER_FRIENDLY_TARGET_NAME) , Colour::Orange );
        return
    }

    // check for learnt spell
    if !spellbook.spell_learnt(action) { 
        FEED.add_feed_element( format!("You have not learnt {:?}", action) , Colour::Orange );
        return
    }

    // check for sufficient mana
    if actor.enhanced_stats.mana < mana_cost {
        FEED.add_feed_element( format!("{} has insufficient mana to cast {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    // consume reagents
    let insufficient_reagents = reagents::consume_reagents( reagents::get_reagent_requirements(&action), inventory );

    if insufficient_reagents {
        FEED.add_feed_element( format!("{} has insufficient reagents to cast {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    let (effect_spell, _, _, next_use_countdown) = target.reflection;

    let effect_spell_level = actions::get_action_level(effect_spell);

    let cure_spell_level = actions::get_action_level(action);

    // check cure level is sufficient to cure
    if cure_spell_level < effect_spell_level {
        FEED.add_feed_element( format!("{}: {:?} is insufficient to cure {:?} on {}", USER_FRIENDLY_ACTOR_NAME, action, effect_spell, USER_FRIENDLY_TARGET_NAME) , Colour::Orange );
        return
    }

    actor.enhanced_stats.mana -= mana_cost;
    actor.magical_hits += 1;
    skills::check_rewards(actor);

    target.reflection = (Action::None, 0, 0, next_use_countdown);

    FEED.add_feed_element( format!("{} has been cured of {:?}", USER_FRIENDLY_TARGET_NAME, effect_spell) , Colour::Purple );
}
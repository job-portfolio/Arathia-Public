
use crate::Action;
use crate::character::Player;
use crate::skills;
use crate::runebook::RuneBook;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::constants::reagents;
use crate::battle::battle_feed::Colour;

use crate::FEED;
use crate::USER_FRIENDLY_ACTOR_NAME;



pub unsafe fn assign_fury(stamina_cost: u32, action: Action, mut actor: std::sync::MutexGuard<&mut Player>, mut target: std::sync::MutexGuard<&mut Player>, runebook: &std::sync::MutexGuard<RuneBook>, inventory: std::sync::MutexGuard<Inventory>) {
    
    // check for learnt ability
    if !runebook.ability_learnt(action) { 
        FEED.add_feed_element( format!("{} has not learnt {:?}", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    // check for sufficient stamina
    if actor.enhanced_stats.stamina < stamina_cost {
        FEED.add_feed_element( format!("{} has insufficient stamina to use {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    // consume reagents
    let insufficient_reagents = reagents::consume_reagents( reagents::get_reagent_requirements(&action), inventory );

    if insufficient_reagents {
        FEED.add_feed_element( format!("{} has insufficient reagents to cast {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );
        return
    }

    let (duration, increased_attack, decreased_defence) = match action {
        Action::LesserFury => {

            
            let increased_attack: u32 = (target.enhanced_stats.physical_attack / 100) * 20;
            let decreased_defence: u32 = (target.enhanced_stats.physical_attack / 100) * 20;
            let duration: u32 = 10;

            target.enhanced_stats.physical_attack += increased_attack;
            target.enhanced_stats.physical_defence -= decreased_defence;

            ( duration, increased_attack , decreased_defence )
        },
        Action::MinorFury => {

            let increased_attack: u32 = (target.enhanced_stats.physical_attack / 100) * 40;
            let decreased_defence: u32 = (target.enhanced_stats.physical_attack / 100) * 30;
            let duration: u32 = 12;

            target.enhanced_stats.physical_attack += increased_attack;
            target.enhanced_stats.physical_defence -= decreased_defence;

            ( duration, increased_attack , decreased_defence )
        },
        Action::Fury => {

            let increased_attack: u32 = (target.enhanced_stats.physical_attack / 100) * 60;
            let decreased_defence: u32 = (target.enhanced_stats.physical_attack / 100) * 40;
            let duration: u32 = 14;

            target.enhanced_stats.physical_attack += increased_attack;
            target.enhanced_stats.physical_defence -= decreased_defence;

            ( duration, increased_attack , decreased_defence )
        },
        Action::MajorFury => {

            let increased_attack: u32 = (target.enhanced_stats.physical_attack / 100) * 80;
            let decreased_defence: u32 = (target.enhanced_stats.physical_attack / 100) * 50;
            let duration: u32 = 16;

            target.enhanced_stats.physical_attack += increased_attack;
            target.enhanced_stats.physical_defence -= decreased_defence;

            ( duration, increased_attack , decreased_defence )
        },
        Action::GreaterFury => {

            let increased_attack: u32 = (target.enhanced_stats.physical_attack / 100) * 100;
            let decreased_defence: u32 = (target.enhanced_stats.physical_attack / 100) * 60;
            let duration: u32 = 18;

            target.enhanced_stats.physical_attack += increased_attack;
            target.enhanced_stats.physical_defence -= decreased_defence;

            ( duration, increased_attack , decreased_defence )
        },
        _ => ( 0, 0, 0 )
    };

    let next_use_counter: u32 = 30;

    actor.enhanced_stats.stamina -= stamina_cost;
    target.fury = (action, duration, increased_attack, decreased_defence, next_use_counter);
    
    FEED.add_feed_element( format!("{} is in a state of fury: {:?}.", USER_FRIENDLY_ACTOR_NAME, action) , Colour::Orange );

    skills::check_rewards(actor);

}
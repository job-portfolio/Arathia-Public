
use crate::Action;
use crate::character::Player;
use crate::skills;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::ui::inventory::inventory_logic; //
use crate::load;
use crate::ui::rewards::rewards_logic;
use crate::ui::rewards::rewards_logic::Experience;
use crate::battle::battle_feed::Colour;

use crate::FEED;
use crate::USER_FRIENDLY_ACTOR_NAME;



pub fn check_death_of_all_players(player_1: std::sync::MutexGuard<&mut Player>, player_2: std::sync::MutexGuard<&mut Player>, player_3: std::sync::MutexGuard<&mut Player>) -> bool {

    if player_1.health() == 0 && player_2.health() == 0 && player_3.health() == 0 {
        return true         // end_of_game because all players are dead
    } else {
        return false
    }
}


pub fn check_death_of_all_enemies(creature_1: std::sync::MutexGuard<&mut Player>, creature_2: std::sync::MutexGuard<&mut Player>, creature_3: std::sync::MutexGuard<&mut Player>) -> bool {
    
    if creature_1.health() == 0 && creature_2.health() == 0 && creature_3.health() == 0 {
        return true         // end_of_game because all creatures are  dead
    } else {
        return false
    }
}


pub fn check_death_of_player(mut player: std::sync::MutexGuard<&mut Player>) {

    if player.health() == 0 {

        unsafe {
            FEED.add_feed_element( format!("{} has been defeated.", USER_FRIENDLY_ACTOR_NAME) , Colour::Orange );
        }

        player.action = Action::None;
    }
}

pub fn check_death_of_creatures_target(mut player: std::sync::MutexGuard<&mut Player>) {

    if player.health() == 0 {

        unsafe {
            FEED.add_feed_element( format!("{} has been defeated.", USER_FRIENDLY_ACTOR_NAME) , Colour::Orange );
        }

        player.action = Action::None;
    }
}


pub fn check_death_of_creature(player_1: std::sync::MutexGuard<&mut Player>, player_2: std::sync::MutexGuard<&mut Player>, player_3: std::sync::MutexGuard<&mut Player>, mut boss: std::sync::MutexGuard<&mut Player>, inventory: std::sync::MutexGuard<Inventory>) {
    
    if boss.health() == 0 && boss.experience != 0 {       // boss experience = 0 ensures players cannot farm experience from dead enemies

        unsafe {
            FEED.add_feed_element( format!("{} has been defeated. Players have been awarded {} experience", boss.name, boss.experience) , Colour::Orange );
        }

        let reward_xp = boss.experience.clone();
        boss.experience = 0;

        // Allocate: Experience
        skills::reward_experience(player_1, reward_xp);
        skills::reward_experience(player_2, reward_xp);
        skills::reward_experience(player_3, reward_xp);

        // Allocate: Dropped items
        let reward = rewards_logic::determine_reward(boss.clone());
        inventory_logic::distribute_reward(inventory, reward.clone());

        // Store drops from the battle to produce on 'end battle' rewards window
        let drops = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/client/state/drops-state.json");
        inventory_logic::distribute_reward_non_mutex(drops, reward);

        // Store exp from the battle to produce on 'end battle' rewards window
        let mut experience: Experience = load::load_state_experience("/Users/silent/Documents/Github/Arathia/Arathia/client/state/experience-state.json");
        experience.set_experience(reward_xp);
        experience.save_experience();

        // match load::load_state_experience("/Users/silent/Documents/Github/Arathia/Arathia/client/state/experience-state.json") {
        //     Ok(mut experience) => {
        //         experience.set_experience(reward_xp);
        //         experience.save_experience();
        //     },
        //     Err(e) => println!("take_turn encountered an error reading battle feed file: {}", e )
        // }
        //
    }
}
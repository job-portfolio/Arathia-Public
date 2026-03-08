
use crate::Player;
use crate::CharacterType;
use crate::battle::battle_feed::Colour;
use crate::generators::creature_generator;
use crate::Action;
// use crate::spellbook::SpellType;
// use crate::runebook::AbilityType;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;
use crate::CREATURE_ONE;
use crate::CREATURE_TWO;
use crate::CREATURE_THREE;

use crate::FEED;

use crate::USER_FRIENDLY_ACTOR_NAME;


pub fn distribute_direct_damage_to_protector(target: &std::sync::MutexGuard<&mut Player>, damage: u32) -> u32 {
    
    // match on ability_level to determine the percentage of damage passed to the protector.
    let (protected_player_damage, protector_damage) = match target.protect.0 {
        Action::LesserProtect => {
            let protector_damage = damage / 5;
            let protected_player_damage = damage - protector_damage;
            
            (protected_player_damage, protector_damage)
        },
        Action::MinorProtect => {
            let protector_damage = damage / 5 * 2;
            let protected_player_damage = damage - protector_damage;
            
            (protected_player_damage, protector_damage)
        },
        Action::Protect => {
            let protector_damage = damage / 5 * 3;
            let protected_player_damage = damage - protector_damage;

            (protected_player_damage, protector_damage)
        },
        Action::MajorProtect => {
            let protector_damage = damage / 5 * 4;
            let protected_player_damage = damage - protector_damage;

            (protected_player_damage, protector_damage)
        },
        Action::GreaterProtect => {
            let protector_damage = damage;
            let protected_player_damage = 0;

            (protected_player_damage, protector_damage)
        }
        _ => (0,0)
    };

    unsafe {
        match target.protect.2 {
            CharacterType::Player1 => {
                PLAYER_ONE.enhanced_stats.health -= protector_damage;
                PLAYER_ONE.absorbed_damage += protector_damage;

                let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( PLAYER_ONE.name.clone() );

                FEED.add_feed_element( format!("{} protected {} and absorbed {} damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
            },
            CharacterType::Player2 => {
                PLAYER_TWO.enhanced_stats.health -= protector_damage;
                PLAYER_TWO.absorbed_damage += protector_damage;

                let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( PLAYER_ONE.name.clone() );

                FEED.add_feed_element( format!("{} protected {} and absorbed {} damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
            },
            CharacterType::Player3 => {
                PLAYER_THREE.enhanced_stats.health -= protector_damage;
            
                let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( PLAYER_THREE.name.clone() );

                FEED.add_feed_element( format!("{} protected {} and absorbed {} damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
            },
            CharacterType::Creature1 => {
                CREATURE_ONE.enhanced_stats.health -= protector_damage;
                CREATURE_ONE.absorbed_damage += protector_damage;

                let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( PLAYER_ONE.name.clone() );

                FEED.add_feed_element( format!("{} protected {} and absorbed {} damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
            },
            CharacterType::Creature2 => {
                CREATURE_TWO.enhanced_stats.health -= protector_damage;
                CREATURE_TWO.absorbed_damage += protector_damage;

                let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( PLAYER_ONE.name.clone() );

                FEED.add_feed_element( format!("{} protected {} and absorbed {} damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
            },
            CharacterType::Creature3 => {
                CREATURE_THREE.enhanced_stats.health -= protector_damage;
                CREATURE_THREE.absorbed_damage += protector_damage;

                let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( PLAYER_ONE.name.clone() );

                FEED.add_feed_element( format!("{} protected {} and absorbed {} damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
            },
            CharacterType::None => {},
        };
    }
    // 
    

    protected_player_damage

    
}


pub fn distribute_damage_over_time_to_protector(target: &std::sync::MutexGuard<&mut Player>, damage: u32, action: Action) -> u32 {
    
    // match on ability_level to determine the percentage of damage passed to the protector.
    let (protected_player_damage, protector_damage) = match target.protect.0 {
        Action::LesserProtect => {
            let protector_damage = damage / 5;
            let protected_player_damage = damage - protector_damage;
            
            (protected_player_damage, protector_damage)
        },
        Action::MinorProtect => {
            let protector_damage = damage / 5 * 2;
            let protected_player_damage = damage - protector_damage;
            
            (protected_player_damage, protector_damage)
        },
        Action::Protect => {
            let protector_damage = damage / 5 * 3;
            let protected_player_damage = damage - protector_damage;

            (protected_player_damage, protector_damage)
        },
        Action::MajorProtect => {
            let protector_damage = damage / 5 * 4;
            let protected_player_damage = damage - protector_damage;

            (protected_player_damage, protector_damage)
        },
        Action::GreaterProtect => {
            let protector_damage = damage;
            let protected_player_damage = 0;

            (protected_player_damage, protector_damage)
        }
        _ => (0,0)
    };


    unsafe {
        match target.protect.2 {
            CharacterType::Player1 => {
                assign_dot_to_player_struct(action, protector_damage, &mut PLAYER_ONE);
            },
            CharacterType::Player2 => {
                assign_dot_to_player_struct(action, protector_damage, &mut PLAYER_TWO);
            },
            CharacterType::Player3 => {
                assign_dot_to_player_struct(action, protector_damage, &mut PLAYER_THREE);
            },
            CharacterType::Creature1 => {
                assign_dot_to_player_struct(action, protector_damage, &mut CREATURE_ONE);
            },
            CharacterType::Creature2 => {
                assign_dot_to_player_struct(action, protector_damage, &mut CREATURE_TWO);
            },
            CharacterType::Creature3 => {
                assign_dot_to_player_struct(action, protector_damage, &mut CREATURE_THREE);
            },
            CharacterType::None => {},
        };
    }
    // 
    
    protected_player_damage
}


unsafe fn assign_dot_to_player_struct(action: Action, protector_damage: u32, mut protector: &mut Player) {

    match action {

        // ---------------------
        // BLEED
        // ---------------------

        Action::LesserBleed => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 6;

            protector.bleed = (Action::LesserBleed, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} bleed damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::MinorBleed => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 8;

            protector.bleed = (Action::MinorBleed, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} bleed damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::Bleed => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 12;

            protector.bleed = (Action::Bleed, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} bleed damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::MajorBleed => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 14;

            protector.bleed = (Action::MajorBleed, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} bleed damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::GreaterBleed => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 18;

            protector.bleed = (Action::GreaterBleed, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} bleed damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },


        // ---------------------
        // Exhaust
        // ---------------------

        Action::LesserExhaust => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 6;

            protector.exhaust = (Action::LesserExhaust, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} stamina damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::MinorExhaust => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 8;

            protector.exhaust = (Action::MinorExhaust, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} stamina damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::Exhaust => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 12;

            protector.exhaust = (Action::Exhaust, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} stamina damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::MajorExhaust => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 14;

            protector.exhaust = (Action::MajorExhaust, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} stamina damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::GreaterExhaust => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 18;

            protector.exhaust = (Action::GreaterExhaust, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} stamina damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },


        // ---------------------
        // Mana Drain
        // ---------------------

        Action::LesserManaDrain => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 6;

            protector.mana_drain = (Action::LesserManaDrain, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} mana damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::MinorManaDrain => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 8;

            protector.mana_drain = (Action::MinorManaDrain, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} mana damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::ManaDrain => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 12;

            protector.mana_drain = (Action::ManaDrain, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} mana damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::MajorManaDrain => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 14;

            protector.mana_drain = (Action::MajorManaDrain, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} mana damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::GreaterManaDrain => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 18;

            protector.mana_drain = (Action::GreaterManaDrain, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} mana damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },


        // ---------------------
        // POISON
        // ---------------------

        Action::LesserPoison => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 6;

            protector.poison = (Action::LesserPoison, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} poison damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::MinorPoison => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 8;

            protector.poison = (Action::MinorPoison, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} poison damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::Poison => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 12;

            protector.poison = (Action::Poison, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} poison damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::MajorPoison => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 14;

            protector.poison = (Action::MajorPoison, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} poison damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },
        Action::GreaterPoison => {

            let user_friendly_protector_name = creature_generator::create_user_friendly_creature_name( protector.name.clone() );
            let duration: u32 = 18;

            protector.poison = (Action::GreaterPoison, duration, protector_damage);
            protector.absorbed_damage += protector_damage * duration;

            FEED.add_feed_element( format!("{} protected {} and absorbed {} poison damage.", USER_FRIENDLY_ACTOR_NAME, user_friendly_protector_name, protector_damage) , Colour::Orange );
        },

        _ => {
            println!("Error: assign_dot_to_player_struct() failed to match action, please investigate");
        }
    }
}

use crate::character::Player;
use crate::Action;

use crate::ui::battle::windows::player_sprites::CharacterType;



#[derive(Debug)]
pub struct AggroCounter {
    pub creature_1_player_1: u32,
    pub creature_1_player_2: u32,
    pub creature_1_player_3: u32,

    pub creature_2_player_1: u32,
    pub creature_2_player_2: u32,
    pub creature_2_player_3: u32,

    pub creature_3_player_1: u32,
    pub creature_3_player_2: u32,
    pub creature_3_player_3: u32,
}

impl AggroCounter {
    pub fn new() -> AggroCounter {
        AggroCounter {
            creature_1_player_1: 0,
            creature_1_player_2: 0,
            creature_1_player_3: 0,

            creature_2_player_1: 0,
            creature_2_player_2: 0,
            creature_2_player_3: 0,

            creature_3_player_1: 0,
            creature_3_player_2: 0,
            creature_3_player_3: 0,
        }
    }
}


pub unsafe fn update_aggro_counter(mut aggro_counter: AggroCounter, actor: Player, target: Player) -> AggroCounter {

    let aggro_value: u32 = get_aggro_value(actor.action);

    match target.character_type {

        // NOTE: When a player does a move on another player, the actor accrues aggro from all creatures
        CharacterType::Player1 => {
            if actor.character_type == CharacterType::Player2 {
                aggro_counter.creature_1_player_2 += aggro_value;
                aggro_counter.creature_2_player_2 += aggro_value;
                aggro_counter.creature_3_player_2 += aggro_value;
            } else if actor.character_type == CharacterType::Player3 {
                aggro_counter.creature_1_player_3 += aggro_value;
                aggro_counter.creature_2_player_3 += aggro_value;
                aggro_counter.creature_3_player_3 += aggro_value;
            }
        },
        CharacterType::Player2 => {
            if actor.character_type == CharacterType::Player1 {
                aggro_counter.creature_1_player_1 += aggro_value;
                aggro_counter.creature_2_player_1 += aggro_value;
                aggro_counter.creature_3_player_1 += aggro_value;
            } else if actor.character_type == CharacterType::Player3 {
                aggro_counter.creature_1_player_3 += aggro_value;
                aggro_counter.creature_2_player_3 += aggro_value;
                aggro_counter.creature_3_player_3 += aggro_value;
            }
        },
        CharacterType::Player3 => {
            if actor.character_type == CharacterType::Player2 {
                aggro_counter.creature_1_player_2 += aggro_value;
                aggro_counter.creature_2_player_2 += aggro_value;
                aggro_counter.creature_3_player_2 += aggro_value;
            } else if actor.character_type == CharacterType::Player3 {
                aggro_counter.creature_1_player_3 += aggro_value;
                aggro_counter.creature_2_player_3 += aggro_value;
                aggro_counter.creature_3_player_3 += aggro_value;
            }
        },

        // NOTE: When a player does a move on a creature, the actor accrues aggro from only that creatures
        CharacterType::Creature1 => {
            match actor.character_type {
                CharacterType::Player1 => {
                    aggro_counter.creature_1_player_1 += aggro_value;
                }
                CharacterType::Player2 => {
                    aggro_counter.creature_1_player_2 += aggro_value;
                }
                CharacterType::Player3 => {
                    aggro_counter.creature_1_player_3 += aggro_value;
                }
                _ => {}
            }
        },
        CharacterType::Creature2 => {
            match actor.character_type {
                CharacterType::Player1 => {
                    aggro_counter.creature_2_player_1 += aggro_value;
                }
                CharacterType::Player2 => {
                    aggro_counter.creature_2_player_2 += aggro_value;
                }
                CharacterType::Player3 => {
                    aggro_counter.creature_2_player_3 += aggro_value;
                }
                _ => {}
            }
        },
        CharacterType::Creature3 => {
            match actor.character_type {
                CharacterType::Player1 => {
                    aggro_counter.creature_3_player_1 += aggro_value;
                }
                CharacterType::Player2 => {
                    aggro_counter.creature_3_player_2 += aggro_value;
                }
                CharacterType::Player3 => {
                    aggro_counter.creature_3_player_3 += aggro_value;
                }
                _ => {}
            }
        },
        CharacterType::None => {
            println!("update_aggro_counter() was unable to match target.character_type, so null was passed");
        }
    }

    aggro_counter
}

pub fn get_aggro_value(action: Action) -> u32 {
    
    match action {
        
        // Abilities
        Action::LesserFury => 1,
        Action::MinorFury => 2,
        Action::Fury => 3,
        Action::MajorFury => 4,
        Action::GreaterFury => 5,

        Action::LesserCrush => 0,
        Action::MinorCrush => 2,
        Action::Crush => 3,
        Action::MajorCrush => 4,
        Action::GreaterCrush => 5,

        Action::LesserBleed => 1,
        Action::MinorBleed => 2,
        Action::Bleed => 3,
        Action::MajorBleed => 4,
        Action::GreaterBleed => 5,

        Action::LesserFlurry => 1,
        Action::MinorFlurry => 2,
        Action::Flurry => 3,
        Action::MajorFlurry => 4,
        Action::GreaterFlurry => 5,

        Action::LesserExhaust => 1,
        Action::MinorExhaust => 2,
        Action::Exhaust => 3,
        Action::MajorExhaust => 4,
        Action::GreaterExhaust => 5,

        Action::LesserHeavyBlow => 1,
        Action::MinorHeavyBlow => 2,
        Action::HeavyBlow => 3,
        Action::MajorHeavyBlow => 4,
        Action::GreaterHeavyBlow => 5,

        Action::LesserInterrupt => 1,
        Action::MinorInterrupt => 2,
        Action::Interrupt => 3,
        Action::MajorInterrupt => 4,
        Action::GreaterInterrupt => 5,

        Action::LesserManaDrain => 1,
        Action::MinorManaDrain => 2,
        Action::ManaDrain => 3,
        Action::MajorManaDrain => 4,
        Action::GreaterManaDrain => 5,

        Action::LesserProtect => 1,
        Action::MinorProtect => 2,
        Action::Protect => 3,
        Action::MajorProtect => 4,
        Action::GreaterProtect => 5,

        Action::LesserProvoke => 1,
        Action::MinorProvoke => 12,
        Action::Provoke => 15,
        Action::MajorProvoke => 24,
        Action::GreaterProvoke => 25,

        Action::LesserSlash => 1,
        Action::MinorSlash => 2,
        Action::Slash => 3,
        Action::MajorSlash => 4,
        Action::GreaterSlash => 5,

        // Spells
        Action::LesserAnger => 1,
        Action::MinorAnger => 2,
        Action::Anger => 3,
        Action::MajorAnger => 4,
        Action::GreaterAnger => 5,

        Action::LesserCalm => 1,
        Action::MinorCalm => 2,
        Action::Calm => 3,
        Action::MajorCalm => 4,
        Action::GreaterCalm => 5,

        Action::LesserClarify => 1,
        Action::MinorClarify => 2,
        Action::Clarify => 3,
        Action::MajorClarify => 4,
        Action::GreaterClarify => 5,

        Action::LesserConfuse => 1,
        Action::MinorConfuse => 2,
        Action::Confuse => 3,
        Action::MajorConfuse => 4,
        Action::GreaterConfuse => 5,
        
        Action::LesserCure => 1,
        Action::MinorCure => 2,
        Action::Cure => 3,
        Action::MajorCure => 4,
        Action::GreaterCure => 5,

        Action::LesserDampen => 1,
        Action::MinorDampen => 2,
        Action::Dampen => 3,
        Action::MajorDampen => 4,
        Action::GreaterDampen => 5,

        Action::LesserDry => 1,
        Action::MinorDry => 2,
        Action::Dry => 3,
        Action::MajorDry => 4,
        Action::GreaterDry => 5,

        Action::FireTouch => 1,
        Action::FireDart => 2,
        Action::FireChannel => 3,
        Action::Fireball => 4,
        Action::Meteor => 5,
        Action::Explosion => 6,

        Action::LesserFocus => 1,
        Action::MinorFocus => 2,
        Action::Focus => 3,
        Action::MajorFocus => 4,
        Action::GreaterFocus => 5,

        Action::LesserForget => 1,
        Action::MinorForget => 2,
        Action::Forget => 3,
        Action::MajorForget => 4,
        Action::GreaterForget => 5,

        Action::LesserHate => 1,
        Action::MinorHate => 2,
        Action::Hate => 3,
        Action::MajorHate => 4,
        Action::GreaterHate => 5,

        Action::LesserHeal => 1,
        Action::MinorHeal => 2,
        Action::Heal => 3,
        Action::MajorHeal => 4,
        Action::GreaterHeal => 5,

        Action::LesserKindness => 1,
        Action::MinorKindness => 2,
        Action::Kindness => 3,
        Action::MajorKindness => 4,
        Action::GreaterKindness => 5,

        Action::LesserMesmerise => 10,
        Action::MinorMesmerise => 20,
        Action::Mesmerise => 30,
        Action::MajorMesmerise => 40,
        Action::GreaterMesmerise => 50,

        Action::LesserMobility => 1,
        Action::MinorMobility => 2,
        Action::Mobility => 3,
        Action::MajorMobility => 4,
        Action::GreaterMobility => 5,

        Action::LesserPacify => 1,
        Action::MinorPacify => 2,
        Action::Pacify => 3,
        Action::MajorPacify => 4,
        Action::GreaterPacify => 5,

        Action::LesserPoison => 1,
        Action::MinorPoison => 2,
        Action::Poison => 3,
        Action::MajorPoison => 4,
        Action::GreaterPoison => 5,

        Action::LesserRecover => 1,
        Action::MinorRecover => 2,
        Action::Recover => 3,
        Action::MajorRecover => 4,
        Action::GreaterRecover => 5,

        Action::LesserReflection => 1,
        Action::MinorReflection => 2,
        Action::Reflection => 3,
        Action::MajorReflection => 4,
        Action::GreaterReflection => 5,

        Action::LesserRemember => 1,
        Action::MinorRemember => 2,
        Action::Remember => 3,
        Action::MajorRemember => 4,
        Action::GreaterRemember => 5,

        Action::LesserResurrect => 1,
        Action::MinorResurrect => 2,
        Action::Resurrect => 3,
        Action::MajorResurrect => 4,
        Action::GreaterResurrect => 5,

        Action::LesserRoot => 1,
        Action::MinorRoot => 2,
        Action::Root => 3,
        Action::MajorRoot => 4,
        Action::GreaterRoot => 5,

        Action::LesserSerum => 1,
        Action::MinorSerum => 2,
        Action::Serum => 3,
        Action::MajorSerum => 4,
        Action::GreaterSerum => 5,
        
        Action::LesserStun => 10,
        Action::MinorStun => 20,
        Action::Stun => 30,
        Action::MajorStun => 40,
        Action::GreaterStun => 50,

        Action::LesserPervade => 1,
        Action::MinorPervade => 2,
        Action::Pervade => 3,
        Action::MajorPervade => 4,
        Action::GreaterPervade => 5,

        Action::LesserVenom => 1,
        Action::MinorVenom => 2,
        Action::Venom => 3,
        Action::MajorVenom => 4,
        Action::GreaterVenom => 5,

        // Potions
        Action::LesserHealth => 1,
        Action::MinorHealth => 2,
        Action::Health => 3,
        Action::MajorHealth => 4,
        Action::GreaterHealth => 5,

        Action::LesserMana => 1,
        Action::MinorMana => 2,
        Action::Mana => 3,
        Action::MajorMana => 4,
        Action::GreaterMana => 5,

        Action::LesserStamina => 1,
        Action::MinorStamina => 2,
        Action::Stamina => 3,
        Action::MajorStamina => 4,
        Action::GreaterStamina => 5,

        Action::LesserDamage => 1,
        Action::MinorDamage => 2,
        Action::Damage => 3,
        Action::MajorDamage => 4,
        Action::GreaterDamage => 5,

        Action::LesserDefence => 1,
        Action::MinorDefence => 2,
        Action::Defence => 3,
        Action::MajorDefence => 4,
        Action::GreaterDefence => 5,

        Action::LesserMagicDefence => 1,
        Action::MinorMagicDefence => 2,
        Action::MagicDefence => 3,
        Action::MajorMagicDefence => 4,
        Action::GreaterMagicDefence => 5,

        // Passive
        Action::Bandage => 0,
        Action::Meditate => 0,
        Action::Rest => 0,

        Action::None => 0
    }
}
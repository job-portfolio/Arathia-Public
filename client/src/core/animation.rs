
use serde::{Serialize, Deserialize};

use crate::Action;
use crate::character::Player;
use crate::constants::animations;
use crate::character::Speciality;

use crate::ui::battle::windows::player_sprites::CharacterType;
use crate::ui::ui_constants::*;



const PLAYER_1_POSITION: Position = Position {
    x: PLAYER_ANIMATION_PLACEMENT_LEFT,
    y: PLAYER_ANIMATION_PLACEMENT_BOTTOM
};

const PLAYER_2_POSITION: Position = Position {
    x: PLAYER_ANIMATION_PLACEMENT_LEFT + CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER,
    y: PLAYER_ANIMATION_PLACEMENT_BOTTOM
};

const PLAYER_3_POSITION: Position = Position {
    x: PLAYER_ANIMATION_PLACEMENT_LEFT + CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER + CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER,
    y: PLAYER_ANIMATION_PLACEMENT_BOTTOM
};

const CREATURE_1_POSITION: Position = Position {
    x: CREATURE_ANIMATION_PLACEMENT_LEFT,
    y: CREATURE_ANIMATION_PLACEMENT_BOTTOM
};

const CREATURE_2_POSITION: Position = Position {
    x: CREATURE_ANIMATION_PLACEMENT_LEFT + CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER,
    y: CREATURE_ANIMATION_PLACEMENT_BOTTOM
};

const CREATURE_3_POSITION: Position = Position {
    x: CREATURE_ANIMATION_PLACEMENT_LEFT + CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER + CHARACTER_BUTTON_WIDTH + BATTLE_WIDTH_SPACER,
    y: CREATURE_ANIMATION_PLACEMENT_BOTTOM
};


#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}


#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActiveAction {
    pub positions: Vec<Position>,
    pub pngs: Vec<String>
}


impl Default for ActiveAction {
    fn default() -> ActiveAction {
        ActiveAction {
            positions: Vec::new(),
            pngs: Vec::new()
        }
    }
}


pub unsafe fn create_active_effect(actor: Player, target: Player, action: Action) -> ActiveAction {
    
    let actor_position: Position = match actor.character_type {
        CharacterType::Player1 => PLAYER_1_POSITION,
        CharacterType::Player2 => PLAYER_2_POSITION,
        CharacterType::Player3 => PLAYER_3_POSITION,
        CharacterType::Creature1 => CREATURE_1_POSITION,
        CharacterType::Creature2 => CREATURE_2_POSITION,
        CharacterType::Creature3 => CREATURE_3_POSITION,
        CharacterType::None => {
            println!("set_position() was unable to match the actor name, so Position | x:0.0, y:0.0 | was passed");
            Position { x: 0.0, y: 0.0 }
        }
    };

    let target_position: Position = match target.character_type {
        CharacterType::Player1 => PLAYER_1_POSITION,
        CharacterType::Player2 => PLAYER_2_POSITION,
        CharacterType::Player3 => PLAYER_3_POSITION,
        CharacterType::Creature1 => CREATURE_1_POSITION,
        CharacterType::Creature2 => CREATURE_2_POSITION,
        CharacterType::Creature3 => CREATURE_3_POSITION,
        CharacterType::None => {
            println!("set_position() was unable to match the actor name, so Position | x:0.0, y:0.0 | was passed");
            Position { x: 0.0, y: 0.0 }
        }
    };

    
    let x_difference:f32 = target_position.x - actor_position.x;
    let y_difference:f32 = target_position.y - actor_position.y;

    let png_count: u32 = animations::get_png_count(action);

    let x_interval: f32 = x_difference/png_count as f32;
    let y_interval: f32 = y_difference/png_count as f32;

    let mut positions: Vec<Position> = Vec::new();
    let mut pngs: Vec<String> = Vec::new();

    let graphics_vector = animations::get_png_vector(action);

    // add a sequence of positions relative to the number of png files the spell/ability collection has
    for n in 1..=png_count {
        
        let position = Position {
            x: actor_position.x + ( x_interval * n as f32),
            y: actor_position.y + ( y_interval * n as f32 ),
        };

        positions.push(position);
        
        let png_index = n -1;

        let png = graphics_vector[png_index as usize].to_string();

        pngs.push(png)
    }

    ActiveAction {
        positions: positions,
        pngs: pngs
    }
}

// Function:
//      Loop through all ActiveActions and pop the first element of positions vector.
//      If the Position vector has a length of 0, remove it from ActiveActions Vector
pub fn pop_first_active_effect(active_effects: &mut std::sync::MutexGuard<&mut Vec<ActiveAction>>) {

    let mut indexes_to_remove: Vec<usize> = Vec::new();

    for (index, active_effect) in active_effects.iter_mut().enumerate() {

        active_effect.positions.remove(0);
        active_effect.pngs.remove(0);

        if active_effect.positions.len() == 0 {
            indexes_to_remove.push(index);
        }
    }

    for index in indexes_to_remove.iter().rev() {
        active_effects.remove(*index);
    }
}


// Function calculates to what degree the sprite image should be resized taking into consider the level of the player and the speciality type of the creature.
pub fn get_sprite_scaling(player: &Player) -> f32 {

    let mut scale: f32 = match player.special {
        Speciality::Wizard => 0.75,             // wizards are 25% smaller
        Speciality::Warrior => 1.25,            // warriors are 25% larger
        Speciality::Warlord => 1.5,             // warlords are 50% larger
        Speciality::Normal => 1.0
    };
    
    // each level increases sprite size by 1%
    for _ in 2..=player.level {
        scale += 0.01
    }
    
    scale
}


// Function calculates the sprite style based on the players level. Return the name of the folder housing that sprites png set.
pub fn get_sprite_scaling_for_player_1(player: &Player) -> String {

    match player.level { 
        1..=19 => String::from("1"),
        20..=39 => String::from("2"),
        _ => String::from("3"),
    }
}


// Function calculates the sprite style based on the players level. Return the name of the folder housing that sprites png set.
pub fn get_sprite_scaling_for_player_2(player: &Player) -> String {

    match player.level { 
        1..=19 => String::from("3"),
        20..=39 => String::from("1"),
        _ => String::from("2"),
    }
}


// Function calculates the sprite style based on the players level. Return the name of the folder housing that sprites png set.
pub fn get_sprite_scaling_for_player_3(player: &Player) -> String {

    match player.level { 
        1..=19 => String::from("1"),
        20..=39 => String::from("2"),
        _ => String::from("3"),
    }
}



// pub fn get_sprite(action: Action) -> String {

//     match action {

    
//         // Abilities
//         Action::LesserFury => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorFury => String::from("animations/spells/fire/comet4.png"),
//         Action::Fury => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorFury => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterFury => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserCrush => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorCrush => String::from("animations/spells/fire/comet4.png"),
//         Action::Crush => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorCrush => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterCrush => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserBleed => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorBleed => String::from("animations/spells/fire/comet4.png"),
//         Action::Bleed => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorBleed => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterBleed => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserFlurry => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorFlurry => String::from("animations/spells/fire/comet4.png"),
//         Action::Flurry => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorFlurry => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterFlurry => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserExhaust => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorExhaust => String::from("animations/spells/fire/comet4.png"),
//         Action::Exhaust => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorExhaust => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterExhaust => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserHeavyBlow => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorHeavyBlow => String::from("animations/spells/fire/comet4.png"),
//         Action::HeavyBlow => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorHeavyBlow => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterHeavyBlow => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserInterrupt => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorInterrupt => String::from("animations/spells/fire/comet4.png"),
//         Action::Interrupt => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorInterrupt => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterInterrupt => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserManaDrain => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorManaDrain => String::from("animations/spells/fire/comet4.png"),
//         Action::ManaDrain => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorManaDrain => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterManaDrain => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserProtect => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorProtect => String::from("animations/spells/fire/comet4.png"),
//         Action::Protect => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorProtect => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterProtect => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserProvoke => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorProvoke => String::from("animations/spells/fire/comet4.png"),
//         Action::Provoke => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorProvoke => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterProvoke => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserSlash => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorSlash => String::from("animations/spells/fire/comet4.png"),
//         Action::Slash => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorSlash => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterSlash => String::from("animations/spells/fire/comet4.png"),

//         // Spells
//         Action::LesserAnger => String::from("animations/spells/anger/Explosion_1.png"),
//         Action::MinorAnger => String::from("animations/spells/anger/Explosion_1.png"),
//         Action::Anger => String::from("animations/spells/anger/Explosion_1.png"),
//         Action::MajorAnger => String::from("animations/spells/anger/Explosion_1.png"),
//         Action::GreaterAnger => String::from("animations/spells/anger/Explosion_1.png"),

//         Action::LesserCalm => String::from("animations/spells/calm/Explosion_1.png"),
//         Action::MinorCalm => String::from("animations/spells/calm/Explosion_1.png"),
//         Action::Calm => String::from("animations/spells/calm/Explosion_1.png"),
//         Action::MajorCalm => String::from("animations/spells/calm/Explosion_1.png"),
//         Action::GreaterCalm => String::from("animations/spells/calm/Explosion_1.png"),

//         Action::LesserClarify => String::from("animations/spells/clarify/spikes1.png"),
//         Action::MinorClarify => String::from("animations/spells/clarify/spikes1.png"),
//         Action::Clarify => String::from("animations/spells/clarify/spikes1.png"),
//         Action::MajorClarify => String::from("animations/spells/clarify/spikes1.png"),
//         Action::GreaterClarify => String::from("animations/spells/clarify/spikes1.png"),

//         Action::LesserConfuse => String::from("animations/spells/confuse/tornado1.png"),
//         Action::MinorConfuse => String::from("animations/spells/confuse/tornado1.png"),
//         Action::Confuse => String::from("animations/spells/confuse/tornado1.png"),
//         Action::MajorConfuse => String::from("animations/spells/confuse/tornado1.png"),
//         Action::GreaterConfuse => String::from("animations/spells/confuse/tornado1.png"),
        
//         Action::LesserCure => String::from("animations/spells/cure/Explosion_1.png"),
//         Action::MinorCure => String::from("animations/spells/cure/Explosion_1.png"),
//         Action::Cure => String::from("animations/spells/cure/Explosion_1.png"),
//         Action::MajorCure => String::from("animations/spells/cure/Explosion_1.png"),
//         Action::GreaterCure => String::from("animations/spells/cure/Explosion_1.png"),

//         Action::LesserDampen => String::from("animations/spells/dampen/water1.png"),
//         Action::MinorDampen => String::from("animations/spells/dampen/water1.png"),
//         Action::Dampen => String::from("animations/spells/dampen/water1.png"),
//         Action::MajorDampen => String::from("animations/spells/dampen/water1.png"),
//         Action::GreaterDampen => String::from("animations/spells/dampen/water1.png"),

//         Action::LesserDry => String::from("animations/spells/dry/Sun_strike1.png"),
//         Action::MinorDry => String::from("animations/spells/dry/Sun_strike1.png"),
//         Action::Dry => String::from("animations/spells/dry/Sun_strike1.png"),
//         Action::MajorDry => String::from("animations/spells/dry/Sun_strike1.png"),
//         Action::GreaterDry => String::from("animations/spells/dry/Sun_strike1.png"),

//         Action::FireTouch => String::from("animations/spells/fire/comet1.png"),
//         Action::FireDart => String::from("animations/spells/fire/comet1.png"),
//         Action::FireChannel => String::from("animations/spells/fire/comet1.png"),
//         Action::Fireball => String::from("animations/spells/fire/comet1.png"),
//         Action::Meteor => String::from("animations/spells/fire/comet1.png"),
//         Action::Explosion => String::from("animations/spells/fire/comet1.png"),

//         Action::LesserFocus => String::from("animations/spells/focus/Explosion1.png"),
//         Action::MinorFocus => String::from("animations/spells/focus/Explosion1.png"),
//         Action::Focus => String::from("animations/spells/focus/Explosion1.png"),
//         Action::MajorFocus => String::from("animations/spells/focus/Explosion1.png"),
//         Action::GreaterFocus => String::from("animations/spells/focus/Explosion1.png"),

//         Action::LesserForget => String::from("animations/spells/forget/Explosion_1.png"),
//         Action::MinorForget => String::from("animations/spells/forget/Explosion_1.png"),
//         Action::Forget => String::from("animations/spells/forget/Explosion_1.png"),
//         Action::MajorForget => String::from("animations/spells/forget/Explosion_1.png"),
//         Action::GreaterForget => String::from("animations/spells/forget/Explosion_1.png"),

//         Action::LesserHate => String::from("animations/spells/hate/Fx01_00.png"),
//         Action::MinorHate => String::from("animations/spells/hate/Fx01_00.png"),
//         Action::Hate => String::from("animations/spells/hate/Fx01_00.png"),
//         Action::MajorHate => String::from("animations/spells/hate/Fx01_00.png"),
//         Action::GreaterHate => String::from("animations/spells/hate/Fx01_00.png"),

//         Action::LesserHeal => String::from("animations/spells/heal/Fx04_00.png"),
//         Action::MinorHeal => String::from("animations/spells/heal/Fx04_00.png"),
//         Action::Heal => String::from("animations/spells/heal/Fx04_00.png"),
//         Action::MajorHeal => String::from("animations/spells/heal/Fx04_00.png"),
//         Action::GreaterHeal => String::from("animations/spells/heal/Fx04_00.png"),

//         Action::LesserKindness => String::from("animations/spells/kindness/Fx06_00.png"),
//         Action::MinorKindness => String::from("animations/spells/kindness/Fx06_00.png"),
//         Action::Kindness => String::from("animations/spells/kindness/Fx06_00.png"),
//         Action::MajorKindness => String::from("animations/spells/kindness/Fx06_00.png"),
//         Action::GreaterKindness => String::from("animations/spells/kindness/Fx06_00.png"),

//         Action::LesserMesmerise => String::from("animations/spells/mesmerise/spiral1.png"),
//         Action::MinorMesmerise => String::from("animations/spells/mesmerise/spiral1.png"),
//         Action::Mesmerise => String::from("animations/spells/mesmerise/spiral1.png"),
//         Action::MajorMesmerise => String::from("animations/spells/mesmerise/spiral1.png"),
//         Action::GreaterMesmerise => String::from("animations/spells/mesmerise/spiral1.png"),

//         Action::LesserMobility => String::from("animations/spells/mobility/Spikes1.png"),
//         Action::MinorMobility => String::from("animations/spells/mobility/Spikes1.png"),
//         Action::Mobility => String::from("animations/spells/mobility/Spikes1.png"),
//         Action::MajorMobility => String::from("animations/spells/mobility/Spikes1.png"),
//         Action::GreaterMobility => String::from("animations/spells/mobility/Spikes1.png"),

//         Action::LesserPacify => String::from("animations/spells/pacify/Explosion_1.png"),
//         Action::MinorPacify => String::from("animations/spells/pacify/Explosion_1.png"),
//         Action::Pacify => String::from("animations/spells/pacify/Explosion_1.png"),
//         Action::MajorPacify => String::from("animations/spells/pacify/Explosion_1.png"),
//         Action::GreaterPacify => String::from("animations/spells/pacify/Explosion_1.png"),

//         Action::LesserPervade => String::from("animations/spells/pervade/Fx09_00.png"),
//         Action::MinorPervade => String::from("animations/spells/pervade/Fx09_00.png"),
//         Action::Pervade => String::from("animations/spells/pervade/Fx09_00.png"),
//         Action::MajorPervade => String::from("animations/spells/pervade/Fx09_00.png"),
//         Action::GreaterPervade => String::from("animations/spells/pervade/Fx09_00.png"),

//         Action::LesserPoison => String::from("animations/spells/poison/scull1.png"),
//         Action::MinorPoison => String::from("animations/spells/poison/scull1.png"),
//         Action::Poison => String::from("animations/spells/poison/scull1.png"),
//         Action::MajorPoison => String::from("animations/spells/poison/scull1.png"),
//         Action::GreaterPoison => String::from("animations/spells/poison/scull1.png"),

//         Action::LesserRecover => String::from("animations/spells/recover/Bll_animation1_1.png"),
//         Action::MinorRecover => String::from("animations/spells/recover/Bll_animation1_1.png"),
//         Action::Recover => String::from("animations/spells/recover/Bll_animation1_1.png"),
//         Action::MajorRecover => String::from("animations/spells/recover/Bll_animation1_1.png"),
//         Action::GreaterRecover => String::from("animations/spells/recover/Bll_animation1_1.png"),

//         Action::LesserReflection => String::from("animations/spells/reflection/Fx02_00.png"),
//         Action::MinorReflection => String::from("animations/spells/reflection/Fx02_00.png"),
//         Action::Reflection => String::from("animations/spells/reflection/Fx02_00.png"),
//         Action::MajorReflection => String::from("animations/spells/reflection/Fx02_00.png"),
//         Action::GreaterReflection => String::from("animations/spells/reflection/Fx02_00.png"),

//         Action::LesserRemember => String::from("animations/spells/remember/Explosion_1.png"),
//         Action::MinorRemember => String::from("animations/spells/remember/Explosion_1.png"),
//         Action::Remember => String::from("animations/spells/remember/Explosion_1.png"),
//         Action::MajorRemember => String::from("animations/spells/remember/Explosion_1.png"),
//         Action::GreaterRemember => String::from("animations/spells/remember/Explosion_1.png"),

//         Action::LesserResurrect => String::from("animations/spells/resurrect/Fx05_00.png"),
//         Action::MinorResurrect => String::from("animations/spells/resurrect/Fx05_00.png"),
//         Action::Resurrect => String::from("animations/spells/resurrect/Fx05_00.png"),
//         Action::MajorResurrect => String::from("animations/spells/resurrect/Fx05_00.png"),
//         Action::GreaterResurrect => String::from("animations/spells/resurrect/Fx05_00.png"),

//         Action::LesserRoot => String::from("animations/spells/root/ice1.png"),
//         Action::MinorRoot => String::from("animations/spells/root/ice1.png"),
//         Action::Root => String::from("animations/spells/root/ice1.png"),
//         Action::MajorRoot => String::from("animations/spells/root/ice1.png"),
//         Action::GreaterRoot => String::from("animations/spells/root/ice1.png"),

//         Action::LesserSerum => String::from("animations/spells/serum/Explosion_1.png"),
//         Action::MinorSerum => String::from("animations/spells/serum/Explosion_1.png"),
//         Action::Serum => String::from("animations/spells/serum/Explosion_1.png"),
//         Action::MajorSerum => String::from("animations/spells/serum/Explosion_1.png"),
//         Action::GreaterSerum => String::from("animations/spells/serum/Explosion_1.png"),
        
//         Action::LesserStun => String::from("animations/spells/stun/tesla_ball1.png"),
//         Action::MinorStun => String::from("animations/spells/stun/tesla_ball1.png"),
//         Action::Stun => String::from("animations/spells/stun/tesla_ball1.png"),
//         Action::MajorStun => String::from("animations/spells/stun/tesla_ball1.png"),
//         Action::GreaterStun => String::from("animations/spells/stun/tesla_ball1.png"),

//         Action::LesserVenom => String::from("animations/spells/venom/Explosion_1.png"),
//         Action::MinorVenom => String::from("animations/spells/venom/Explosion_1.png"),
//         Action::Venom => String::from("animations/spells/venom/Explosion_1.png"),
//         Action::MajorVenom => String::from("animations/spells/venom/Explosion_1.png"),
//         Action::GreaterVenom => String::from("animations/spells/venom/Explosion_1.png"),

//         // Potions
//         Action::LesserHealth => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorHealth => String::from("animations/spells/fire/comet4.png"),
//         Action::Health => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorHealth => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterHealth => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserMana => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorMana => String::from("animations/spells/fire/comet4.png"),
//         Action::Mana => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorMana => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterMana => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserStamina => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorStamina => String::from("animations/spells/fire/comet4.png"),
//         Action::Stamina => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorStamina => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterStamina => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserDamage => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorDamage => String::from("animations/spells/fire/comet4.png"),
//         Action::Damage => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorDamage => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterDamage => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserDefence => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorDefence => String::from("animations/spells/fire/comet4.png"),
//         Action::Defence => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorDefence => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterDefence => String::from("animations/spells/fire/comet4.png"),

//         Action::LesserMagicDefence => String::from("animations/spells/fire/comet4.png"),
//         Action::MinorMagicDefence => String::from("animations/spells/fire/comet4.png"),
//         Action::MagicDefence => String::from("animations/spells/fire/comet4.png"),
//         Action::MajorMagicDefence => String::from("animations/spells/fire/comet4.png"),
//         Action::GreaterMagicDefence => String::from("animations/spells/fire/comet4.png"),

//         // Passive
//         Action::Bandage => String::from("animations/spells/fire/comet4.png"),
//         Action::Meditate => String::from("animations/spells/fire/comet4.png"),
//         Action::Rest => String::from("animations/spells/fire/comet4.png"),

//         Action::None => {
//             println!("Something unexpected happened because get_sprite() was called on Action::None");
//             String::from("")
//         }
//     }
// }
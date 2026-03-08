
use serde::{Serialize, Deserialize};
use bevy::prelude::*;



#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq, Hash, Component)]
pub enum Action {

    // Abilities
    LesserBleed,
    MinorBleed,
    Bleed,
    MajorBleed,
    GreaterBleed,

    LesserCrush,
    MinorCrush,
    Crush,
    MajorCrush,
    GreaterCrush,

    LesserExhaust,
    MinorExhaust,
    Exhaust,
    MajorExhaust,
    GreaterExhaust,

    LesserFlurry,
    MinorFlurry,
    Flurry,
    MajorFlurry,
    GreaterFlurry,

    LesserFury,
    MinorFury,
    Fury,
    MajorFury,
    GreaterFury,

    LesserHeavyBlow,
    MinorHeavyBlow,
    HeavyBlow,
    MajorHeavyBlow,
    GreaterHeavyBlow,

    LesserInterrupt,
    MinorInterrupt,
    Interrupt,
    MajorInterrupt,
    GreaterInterrupt,

    LesserManaDrain,
    MinorManaDrain,
    ManaDrain,
    MajorManaDrain,
    GreaterManaDrain,

    LesserProtect,
    MinorProtect,
    Protect,
    MajorProtect,
    GreaterProtect,

    LesserProvoke,
    MinorProvoke,
    Provoke,
    MajorProvoke,
    GreaterProvoke,

    LesserSlash,
    MinorSlash,
    Slash,
    MajorSlash,
    GreaterSlash,

    // Spells
    LesserAnger,
    MinorAnger,
    Anger,
    MajorAnger,
    GreaterAnger,

    LesserCalm,
    MinorCalm,
    Calm,
    MajorCalm,
    GreaterCalm,

    LesserClarify,
    MinorClarify,
    Clarify,
    MajorClarify,
    GreaterClarify,

    LesserConfuse,
    MinorConfuse,
    Confuse,
    MajorConfuse,
    GreaterConfuse,
    
    LesserCure,
    MinorCure,
    Cure,
    MajorCure,
    GreaterCure,

    LesserDampen,
    MinorDampen,
    Dampen,
    MajorDampen,
    GreaterDampen,

    LesserDry,
    MinorDry,
    Dry,
    MajorDry,
    GreaterDry,

    FireTouch,
    FireDart,
    FireChannel,
    Fireball,
    Meteor,
    Explosion,

    LesserFocus,
    MinorFocus,
    Focus,
    MajorFocus,
    GreaterFocus,

    LesserForget,
    MinorForget,
    Forget,
    MajorForget,
    GreaterForget,

    LesserHate,
    MinorHate,
    Hate,
    MajorHate,
    GreaterHate,

    LesserHeal,
    MinorHeal,
    Heal,
    MajorHeal,
    GreaterHeal,

    LesserKindness,
    MinorKindness,
    Kindness,
    MajorKindness,
    GreaterKindness,

    LesserMesmerise,
    MinorMesmerise,
    Mesmerise,
    MajorMesmerise,
    GreaterMesmerise,

    LesserMobility,
    MinorMobility,
    Mobility,
    MajorMobility,
    GreaterMobility,

    LesserPacify,
    MinorPacify,
    Pacify,
    MajorPacify,
    GreaterPacify,

    LesserPervade,
    MinorPervade,
    Pervade,
    MajorPervade,
    GreaterPervade,

    LesserPoison,
    MinorPoison,
    Poison,
    MajorPoison,
    GreaterPoison,

    LesserRecover,
    MinorRecover,
    Recover,
    MajorRecover,
    GreaterRecover,

    LesserReflection,
    MinorReflection,
    Reflection,
    MajorReflection,
    GreaterReflection,

    LesserRemember,
    MinorRemember,
    Remember,
    MajorRemember,
    GreaterRemember,

    LesserResurrect,
    MinorResurrect,
    Resurrect,
    MajorResurrect,
    GreaterResurrect,

    LesserRoot,
    MinorRoot,
    Root,
    MajorRoot,
    GreaterRoot,

    LesserSerum,
    MinorSerum,
    Serum,
    MajorSerum,
    GreaterSerum,
    
    LesserStun,
    MinorStun,
    Stun,
    MajorStun,
    GreaterStun,

    LesserVenom,
    MinorVenom,
    Venom,
    MajorVenom,
    GreaterVenom,

    // Potions
    LesserHealth,
    MinorHealth,
    Health,
    MajorHealth,
    GreaterHealth,

    LesserMana,
    MinorMana,
    Mana,
    MajorMana,
    GreaterMana,

    LesserStamina,
    MinorStamina,
    Stamina,
    MajorStamina,
    GreaterStamina,

    LesserDamage,
    MinorDamage,
    Damage,
    MajorDamage,
    GreaterDamage,

    LesserDefence,
    MinorDefence,
    Defence,
    MajorDefence,
    GreaterDefence,

    LesserMagicDefence,
    MinorMagicDefence,
    MagicDefence,
    MajorMagicDefence,
    GreaterMagicDefence,

    // Passive
    Bandage,
    Meditate,
    Rest,

    None
}


pub fn action_type(action: Action) -> (bool, bool, bool) {
    
    let mut is_spell = false;
    let mut is_ability = false;
    let mut is_potion = false;
    
    if 
        action == Action::LesserBleed
        || action == Action::MinorBleed
        || action == Action::Bleed
        || action == Action::MajorBleed
        || action == Action::GreaterBleed

        || action == Action::LesserCrush            
        || action == Action::MinorCrush
        || action == Action::Crush
        || action == Action::MajorCrush
        || action == Action::GreaterCrush

        || action == Action::LesserExhaust
        || action == Action::MinorExhaust
        || action == Action::Exhaust
        || action == Action::MajorExhaust
        || action == Action::GreaterExhaust

        || action == Action::LesserFlurry
        || action == Action::MinorFlurry
        || action == Action::Flurry
        || action == Action::MajorFlurry
        || action == Action::GreaterFlurry

        || action == Action::LesserFury
        || action == Action::MinorFury
        || action == Action::Fury
        || action == Action::MajorFury
        || action == Action::GreaterFury

        || action == Action::LesserHeavyBlow
        || action == Action::MinorHeavyBlow
        || action == Action::HeavyBlow
        || action == Action::MajorHeavyBlow
        || action == Action::GreaterHeavyBlow

        || action == Action::LesserInterrupt            
        || action == Action::MinorInterrupt
        || action == Action::Interrupt
        || action == Action::MajorInterrupt
        || action == Action::GreaterInterrupt

        || action == Action::LesserManaDrain
        || action == Action::MinorManaDrain
        || action == Action::ManaDrain
        || action == Action::MajorManaDrain
        || action == Action::GreaterManaDrain

        || action == Action::LesserProtect
        || action == Action::MinorProtect
        || action == Action::Protect
        || action == Action::MajorProtect
        || action == Action::GreaterProtect

        || action == Action::LesserProvoke
        || action == Action::MinorProvoke
        || action == Action::Provoke
        || action == Action::MajorProvoke
        || action == Action::GreaterProvoke

        || action == Action::LesserSlash
        || action == Action::MinorSlash
        || action == Action::Slash
        || action == Action::MajorSlash
        || action == Action::GreaterSlash
        
        {
            is_ability = true;
    } else if 
        action == Action::LesserHealth
        || action == Action::MinorHealth 
        || action == Action::Health
        || action == Action::MajorHealth
        || action == Action::GreaterHealth

        || action == Action::LesserMana
        || action == Action::MinorMana 
        || action == Action::Mana
        || action == Action::MajorMana
        || action == Action::GreaterMana

        || action == Action::LesserStamina
        || action == Action::MinorStamina 
        || action == Action::Stamina
        || action == Action::MajorStamina
        || action == Action::GreaterStamina

        || action == Action::LesserDamage
        || action == Action::MinorDamage 
        || action == Action::Damage
        || action == Action::MajorDamage
        || action == Action::GreaterDamage

        || action == Action::LesserDefence
        || action == Action::MinorDefence 
        || action == Action::Defence
        || action == Action::MajorDefence
        || action == Action::GreaterDefence

        || action == Action::LesserMagicDefence
        || action == Action::MinorMagicDefence 
        || action == Action::MagicDefence
        || action == Action::MajorMagicDefence
        || action == Action::GreaterMagicDefence
        {
            is_potion = true;
    } else {
        is_spell = true
    }

    (is_spell, is_ability, is_potion)
}


pub fn get_action_level(action: Action) -> u32 {

    match action {

        // Abilities
        Action::LesserBleed => 1,
        Action::MinorBleed => 2,
        Action::Bleed => 3,
        Action::MajorBleed => 4,
        Action::GreaterBleed => 5,

        Action::LesserCrush => 1,
        Action::MinorCrush => 2,
        Action::Crush => 3,
        Action::MajorCrush => 4,
        Action::GreaterCrush => 5,

        Action::LesserExhaust => 1,
        Action::MinorExhaust => 2,
        Action::Exhaust => 3,
        Action::MajorExhaust => 4,
        Action::GreaterExhaust => 5,

        Action::LesserFlurry => 1,
        Action::MinorFlurry => 2,
        Action::Flurry => 3,
        Action::MajorFlurry => 4,
        Action::GreaterFlurry => 5,

        Action::LesserFury => 1,
        Action::MinorFury => 2,
        Action::Fury => 3,
        Action::MajorFury => 4,
        Action::GreaterFury => 5,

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
        Action::MinorProvoke => 2,
        Action::Provoke => 3,
        Action::MajorProvoke => 4,
        Action::GreaterProvoke => 5,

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

        Action::FireTouch => 3,
        Action::FireDart => 3,
        Action::FireChannel => 3,
        Action::Fireball => 3,
        Action::Meteor => 3,
        Action::Explosion => 3,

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

        Action::LesserMesmerise => 1,
        Action::MinorMesmerise => 2,
        Action::Mesmerise => 3,
        Action::MajorMesmerise => 4,
        Action::GreaterMesmerise => 5,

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

        Action::LesserPervade => 1,
        Action::MinorPervade => 2,
        Action::Pervade => 3,
        Action::MajorPervade => 4,
        Action::GreaterPervade => 5,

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
        
        Action::LesserStun => 1,
        Action::MinorStun => 2,
        Action::Stun => 3,
        Action::MajorStun => 4,
        Action::GreaterStun => 5,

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
        Action::Bandage => 1,
        Action::Meditate => 1,
        Action::Rest => 1,

        Action::None => 1
    }
}
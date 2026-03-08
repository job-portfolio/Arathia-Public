
use serde::{Serialize, Deserialize};
use std::fs::File;

use crate::Action;

#[derive(Serialize, Deserialize, Clone)]
pub struct RuneBook {

    lesser_bleed: bool,
    minor_bleed: bool,
    bleed: bool,
    major_bleed: bool,
    greater_bleed: bool,

    lesser_crush: bool,
    minor_crush: bool,
    crush: bool,
    major_crush: bool,
    greater_crush: bool,

    lesser_exhaust: bool,
    minor_exhaust: bool,
    exhaust: bool,
    major_exhaust: bool,
    greater_exhaust: bool,

    lesser_flurry: bool,
    minor_flurry: bool,
    flurry: bool,
    major_flurry: bool,
    greater_flurry: bool,

    lesser_fury: bool,
    minor_fury: bool,
    fury: bool,
    major_fury: bool,
    greater_fury: bool,

    lesser_heavy_blow: bool,
    minor_heavy_blow: bool,
    heavy_blow: bool,
    major_heavy_blow: bool,
    greater_heavy_blow: bool,

    lesser_interrupt: bool,
    minor_interrupt: bool,
    interrupt: bool,
    major_interrupt: bool,
    greater_interrupt: bool,

    lesser_mana_drain: bool,
    minor_mana_drain: bool,
    mana_drain: bool,
    major_mana_drain: bool,
    greater_mana_drain: bool,

    lesser_protect: bool,
    minor_protect: bool,
    protect: bool,
    major_protect: bool,
    greater_protect: bool,

    lesser_provoke: bool,
    minor_provoke: bool,
    provoke: bool,
    major_provoke: bool,
    greater_provoke: bool,

    lesser_slash: bool,
    minor_slash: bool,
    slash: bool,
    major_slash: bool,
    greater_slash: bool,
}

impl RuneBook {
    pub fn save_runebook(&self, file_name: &str) {
        let filepath = "/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Rune-Book-".to_owned() + file_name + ".json";
        ::serde_json::to_writer(&File::create(filepath).unwrap(), self).unwrap();
    }
}


// function used to create a static variable in main.rs
pub const fn _new_runebook() -> RuneBook {
    RuneBook {

        lesser_bleed: false,
        minor_bleed: false,
        bleed: false,
        major_bleed: false,
        greater_bleed: false,

        lesser_crush: false,
        minor_crush: false,
        crush: false,
        major_crush: false,
        greater_crush: false,

        lesser_exhaust: false,
        minor_exhaust: false,
        exhaust: false,
        major_exhaust: false,
        greater_exhaust: false,

        lesser_flurry: false,
        minor_flurry: false,
        flurry: false,
        major_flurry: false,
        greater_flurry: false,

        lesser_fury: false,
        minor_fury: false,
        fury: false,
        major_fury: false,
        greater_fury: false,

        lesser_heavy_blow: false,
        minor_heavy_blow: false,
        heavy_blow: false,
        major_heavy_blow: false,
        greater_heavy_blow: false,

        lesser_interrupt: false,
        minor_interrupt: false,
        interrupt: false,
        major_interrupt: false,
        greater_interrupt: false,

        lesser_mana_drain: false,
        minor_mana_drain: false,
        mana_drain: false,
        major_mana_drain: false,
        greater_mana_drain: false,

        lesser_protect: false,
        minor_protect: false,
        protect: false,
        major_protect: false,
        greater_protect: false,

        lesser_provoke: false,
        minor_provoke: false,
        provoke: false,
        major_provoke: false,
        greater_provoke: false,

        lesser_slash: true,
        minor_slash: false,
        slash: false,
        major_slash: false,
        greater_slash: false,
    }
}

impl Default for RuneBook {
    fn default() -> RuneBook {
        RuneBook {

            lesser_bleed: false,
            minor_bleed: false,
            bleed: false,
            major_bleed: false,
            greater_bleed: false,

            lesser_crush: false,
            minor_crush: false,
            crush: false,
            major_crush: false,
            greater_crush: false,

            lesser_exhaust: false,
            minor_exhaust: false,
            exhaust: false,
            major_exhaust: false,
            greater_exhaust: false,

            lesser_flurry: false,
            minor_flurry: false,
            flurry: false,
            major_flurry: false,
            greater_flurry: false,

            lesser_fury: false,
            minor_fury: false,
            fury: false,
            major_fury: false,
            greater_fury: false,

            lesser_heavy_blow: false,
            minor_heavy_blow: false,
            heavy_blow: false,
            major_heavy_blow: false,
            greater_heavy_blow: false,

            lesser_interrupt: false,
            minor_interrupt: false,
            interrupt: false,
            major_interrupt: false,
            greater_interrupt: false,

            lesser_mana_drain: false,
            minor_mana_drain: false,
            mana_drain: false,
            major_mana_drain: false,
            greater_mana_drain: false,

            lesser_protect: false,
            minor_protect: false,
            protect: false,
            major_protect: false,
            greater_protect: false,

            lesser_provoke: false,
            minor_provoke: false,
            provoke: false,
            major_provoke: false,
            greater_provoke: false,

            lesser_slash: true,
            minor_slash: false,
            slash: false,
            major_slash: false,
            greater_slash: false,
        }
    }
}

impl RuneBook {
    pub fn generate_creature_runebook() -> RuneBook {
        RuneBook {

            lesser_bleed: true,
            minor_bleed: true,
            bleed: true,
            major_bleed: true,
            greater_bleed: true,

            lesser_crush: true,
            minor_crush: true,
            crush: true,
            major_crush: true,
            greater_crush: true,

            lesser_exhaust: true,
            minor_exhaust: true,
            exhaust: true,
            major_exhaust: true,
            greater_exhaust: true,

            lesser_flurry: true,
            minor_flurry: true,
            flurry: true,
            major_flurry: true,
            greater_flurry: true,

            lesser_fury: true,
            minor_fury: true,
            fury: true,
            major_fury: true,
            greater_fury: true,

            lesser_heavy_blow: true,
            minor_heavy_blow: true,
            heavy_blow: true,
            major_heavy_blow: true,
            greater_heavy_blow: true,

            lesser_interrupt: true,
            minor_interrupt: true,
            interrupt: true,
            major_interrupt: true,
            greater_interrupt: true,

            lesser_mana_drain: true,
            minor_mana_drain: true,
            mana_drain: true,
            major_mana_drain: true,
            greater_mana_drain: true,

            lesser_protect: true,
            minor_protect: true,
            protect: true,
            major_protect: true,
            greater_protect: true,

            lesser_provoke: true,
            minor_provoke: true,
            provoke: true,
            major_provoke: true,
            greater_provoke: true,

            lesser_slash: true,
            minor_slash: true,
            slash: true,
            major_slash: true,
            greater_slash: true,
        }
    }
}

impl RuneBook {
    pub fn get_lesser_fury(&self) -> bool {
        self.lesser_fury
    }
    pub fn get_minor_fury(&self) -> bool {
        self.minor_fury
    }
    pub fn get_fury(&self) -> bool {
        self.fury
    }
    pub fn get_major_fury(&self) -> bool {
        self.major_fury
    }
    pub fn get_greater_fury(&self) -> bool {
        self.greater_fury
    }

    pub fn get_lesser_crush(&self) -> bool {
        self.lesser_crush
    }            
    pub fn get_minor_crush(&self) -> bool {
        self.minor_crush
    }
    pub fn get_crush(&self) -> bool {
        self.crush
    }
    pub fn get_major_crush(&self) -> bool {
        self.major_crush
    }
    pub fn get_greater_crush(&self) -> bool {
        self.greater_crush
    }

    pub fn get_lesser_bleed(&self) -> bool {
        self.lesser_bleed
    }
    pub fn get_minor_bleed(&self) -> bool {
        self.minor_bleed
    }
    pub fn get_bleed(&self) -> bool {
        self.bleed
    }
    pub fn get_major_bleed(&self) -> bool {
        self.major_bleed
    }
    pub fn get_greater_bleed(&self) -> bool {
        self.greater_bleed
    }

    pub fn get_lesser_flurry(&self) -> bool {
        self.lesser_flurry
    }
    pub fn get_minor_flurry(&self) -> bool {
        self.minor_flurry
    }
    pub fn get_flurry(&self) -> bool {
        self.flurry
    }
    pub fn get_major_flurry(&self) -> bool {
        self.major_flurry
    }
    pub fn get_greater_flurry(&self) -> bool {
        self.greater_flurry
    }

    pub fn get_lesser_exhaust(&self) -> bool {
        self.lesser_exhaust
    }
    pub fn get_minor_exhaust(&self) -> bool {
        self.minor_exhaust
    }
    pub fn get_exhaust(&self) -> bool {
        self.exhaust
    }
    pub fn get_major_exhaust(&self) -> bool {
        self.major_exhaust
    }
    pub fn get_greater_exhaust(&self) -> bool {
        self.greater_exhaust
    }

    pub fn get_lesser_heavy_blow(&self) -> bool {
        self.lesser_heavy_blow
    }
    pub fn get_minor_heavy_blow(&self) -> bool {
        self.minor_heavy_blow
    }
    pub fn get_heavy_blow(&self) -> bool {
        self.heavy_blow
    }
    pub fn get_major_heavy_blow(&self) -> bool {
        self.major_heavy_blow
    }
    pub fn get_greater_heavy_blow(&self) -> bool {
        self.greater_heavy_blow
    }

    pub fn get_lesser_interrupt(&self) -> bool {
        self.lesser_interrupt
    }            
    pub fn get_minor_interrupt(&self) -> bool {
        self.minor_interrupt
    }
    pub fn get_interrupt(&self) -> bool {
        self.interrupt
    }
    pub fn get_major_interrupt(&self) -> bool {
        self.major_interrupt
    }
    pub fn get_greater_interrupt(&self) -> bool {
        self.greater_interrupt
    }

    pub fn get_lesser_mana_drain(&self) -> bool {
        self.lesser_mana_drain
    }
    pub fn get_minor_mana_drain(&self) -> bool {
        self.minor_mana_drain
    }
    pub fn get_mana_drain(&self) -> bool {
        self.mana_drain
    }
    pub fn get_major_mana_drain(&self) -> bool {
        self.major_mana_drain
    }
    pub fn get_greater_mana_drain(&self) -> bool {
        self.greater_mana_drain
    }

    pub fn get_lesser_protect(&self) -> bool {
        self.lesser_protect
    }
    pub fn get_minor_protect(&self) -> bool {
        self.minor_protect
    }
    pub fn get_protect(&self) -> bool {
        self.protect
    }
    pub fn get_major_protect(&self) -> bool {
        self.major_protect
    }
    pub fn get_greater_protect(&self) -> bool {
        self.greater_protect
    }

    pub fn get_lesser_provoke(&self) -> bool {
        self.lesser_provoke
    }
    pub fn get_minor_provoke(&self) -> bool {
        self.minor_provoke
    }
    pub fn get_provoke(&self) -> bool {
        self.provoke
    }
    pub fn get_major_provoke(&self) -> bool {
        self.major_provoke
    }
    pub fn get_greater_provoke(&self) -> bool {
        self.greater_provoke
    }

    pub fn get_lesser_slash(&self) -> bool {
        self.lesser_slash
    }
    pub fn get_minor_slash(&self) -> bool {
        self.minor_slash
    }
    pub fn get_slash(&self) -> bool {
        self.slash
    }
    pub fn get_major_slash(&self) -> bool {
        self.major_slash
    }
    pub fn get_greater_slash(&self) -> bool {
        self.greater_slash
    }
            
}

impl RuneBook {

    pub fn set_lesser_fury(&mut self) {
        self.lesser_fury = true
    }
    pub fn set_minor_fury(&mut self) {
        self.minor_fury = true
    }
    pub fn set_fury(&mut self) {
        self.fury = true
    }
    pub fn set_major_fury(&mut self) {
        self.major_fury = true
    }
    pub fn set_greater_fury(&mut self) {
        self.greater_fury = true
    }

    pub fn set_lesser_crush(&mut self) {
        self.lesser_crush = true
    }            
    pub fn set_minor_crush(&mut self) {
        self.minor_crush = true
    }
    pub fn set_crush(&mut self) {
        self.crush = true
    }
    pub fn set_major_crush(&mut self) {
        self.major_crush = true
    }
    pub fn set_greater_crush(&mut self) {
        self.greater_crush = true
    }

    pub fn set_lesser_bleed(&mut self) {
        self.lesser_bleed = true
    }
    pub fn set_minor_bleed(&mut self) {
        self.minor_bleed = true
    }
    pub fn set_bleed(&mut self) {
        self.bleed = true
    }
    pub fn set_major_bleed(&mut self) {
        self.major_bleed = true
    }
    pub fn set_greater_bleed(&mut self) {
        self.greater_bleed = true
    }

    pub fn set_lesser_flurry(&mut self) {
        self.lesser_flurry = true
    }
    pub fn set_minor_flurry(&mut self) {
        self.minor_flurry = true
    }
    pub fn set_flurry(&mut self) {
        self.flurry = true
    }
    pub fn set_major_flurry(&mut self) {
        self.major_flurry = true
    }
    pub fn set_greater_flurry(&mut self) {
        self.greater_flurry = true
    }

    pub fn set_lesser_exhaust(&mut self) {
        self.lesser_exhaust = true
    }
    pub fn set_minor_exhaust(&mut self) {
        self.minor_exhaust = true
    }
    pub fn set_exhaust(&mut self) {
        self.exhaust = true
    }
    pub fn set_major_exhaust(&mut self) {
        self.major_exhaust = true
    }
    pub fn set_greater_exhaust(&mut self) {
        self.greater_exhaust = true
    }

    pub fn set_lesser_heavy_blow(&mut self) {
        self.lesser_heavy_blow = true
    }
    pub fn set_minor_heavy_blow(&mut self) {
        self.minor_heavy_blow = true
    }
    pub fn set_heavy_blow(&mut self) {
        self.heavy_blow = true
    }
    pub fn set_major_heavy_blow(&mut self) {
        self.major_heavy_blow = true
    }
    pub fn set_greater_heavy_blow(&mut self) {
        self.greater_heavy_blow = true
    }

    pub fn set_lesser_interrupt(&mut self) {
        self.lesser_interrupt = true
    }            
    pub fn set_minor_interrupt(&mut self) {
        self.minor_interrupt = true
    }
    pub fn set_interrupt(&mut self) {
        self.interrupt = true
    }
    pub fn set_major_interrupt(&mut self) {
        self.major_interrupt = true
    }
    pub fn set_greater_interrupt(&mut self) {
        self.greater_interrupt = true
    }

    pub fn set_lesser_mana_drain(&mut self) {
        self.lesser_mana_drain = true
    }
    pub fn set_minor_mana_drain(&mut self) {
        self.minor_mana_drain = true
    }
    pub fn set_mana_drain(&mut self) {
        self.mana_drain = true
    }
    pub fn set_major_mana_drain(&mut self) {
        self.major_mana_drain = true
    }
    pub fn set_greater_mana_drain(&mut self) {
        self.greater_mana_drain = true
    }

    pub fn set_lesser_protect(&mut self) {
        self.lesser_protect = true
    }
    pub fn set_minor_protect(&mut self) {
        self.minor_protect = true
    }
    pub fn set_protect(&mut self) {
        self.protect = true
    }
    pub fn set_major_protect(&mut self) {
        self.major_protect = true
    }
    pub fn set_greater_protect(&mut self) {
        self.greater_protect = true
    }

    pub fn set_lesser_provoke(&mut self) {
        self.lesser_provoke = true
    }
    pub fn set_minor_provoke(&mut self) {
        self.minor_provoke = true
    }
    pub fn set_provoke(&mut self) {
        self.provoke = true
    }
    pub fn set_major_provoke(&mut self) {
        self.major_provoke = true
    }
    pub fn set_greater_provoke(&mut self) {
        self.greater_provoke = true
    }

    pub fn set_lesser_slash(&mut self) {
        self.lesser_slash = true
    }
    pub fn set_minor_slash(&mut self) {
        self.minor_slash = true
    }
    pub fn set_slash(&mut self) {
        self.slash = true
    }
    pub fn set_major_slash(&mut self) {
        self.major_slash = true
    }
    pub fn set_greater_slash(&mut self) {
        self.greater_slash = true
    }
            
}

impl RuneBook {
    pub fn ability_learnt(&self, action: Action) -> bool {
        
        match action {

            Action::LesserFury => self.get_lesser_fury(),
            Action::MinorFury => self.get_minor_fury(),
            Action::Fury => self.get_fury(),
            Action::MajorFury => self.get_major_fury(),
            Action::GreaterFury => self.get_greater_fury(),

            Action::LesserCrush => self.get_lesser_crush(),            
            Action::MinorCrush => self.get_minor_crush(),
            Action::Crush => self.get_crush(),
            Action::MajorCrush => self.get_major_crush(),
            Action::GreaterCrush => self.get_greater_crush(),

            Action::LesserBleed => self.get_lesser_bleed(),
            Action::MinorBleed => self.get_minor_bleed(),
            Action::Bleed => self.get_bleed(),
            Action::MajorBleed => self.get_major_bleed(),
            Action::GreaterBleed => self.get_greater_bleed(),

            Action::LesserFlurry => self.get_lesser_flurry(),
            Action::MinorFlurry => self.get_minor_flurry(),
            Action::Flurry => self.get_flurry(),
            Action::MajorFlurry => self.get_major_flurry(),
            Action::GreaterFlurry => self.get_greater_flurry(),

            Action::LesserExhaust => self.get_lesser_exhaust(),
            Action::MinorExhaust => self.get_minor_exhaust(),
            Action::Exhaust => self.get_exhaust(),
            Action::MajorExhaust => self.get_major_exhaust(),
            Action::GreaterExhaust => self.get_greater_exhaust(),

            Action::LesserHeavyBlow => self.get_lesser_heavy_blow(),
            Action::MinorHeavyBlow => self.get_minor_heavy_blow(),
            Action::HeavyBlow => self.get_heavy_blow(),
            Action::MajorHeavyBlow => self.get_major_heavy_blow(),
            Action::GreaterHeavyBlow => self.get_greater_heavy_blow(),

            Action::LesserInterrupt => self.get_lesser_interrupt(),            
            Action::MinorInterrupt => self.get_minor_interrupt(),
            Action::Interrupt => self.get_interrupt(),
            Action::MajorInterrupt => self.get_major_interrupt(),
            Action::GreaterInterrupt => self.get_greater_interrupt(),

            Action::LesserManaDrain => self.get_lesser_mana_drain(),
            Action::MinorManaDrain => self.get_minor_mana_drain(),
            Action::ManaDrain => self.get_mana_drain(),
            Action::MajorManaDrain => self.get_major_mana_drain(),
            Action::GreaterManaDrain => self.get_greater_mana_drain(),

            Action::LesserProtect => self.get_lesser_protect(),
            Action::MinorProtect => self.get_minor_protect(),
            Action::Protect => self.get_protect(),
            Action::MajorProtect => self.get_major_protect(),
            Action::GreaterProtect => self.get_greater_protect(),

            Action::LesserProvoke => self.get_lesser_provoke(),
            Action::MinorProvoke => self.get_minor_provoke(),
            Action::Provoke => self.get_provoke(),
            Action::MajorProvoke => self.get_major_provoke(),
            Action::GreaterProvoke => self.get_greater_provoke(),

            Action::LesserSlash => self.get_lesser_slash(),
            Action::MinorSlash => self.get_minor_slash(),
            Action::Slash => self.get_slash(),
            Action::MajorSlash => self.get_major_slash(),
            Action::GreaterSlash => self.get_greater_slash(),
            _ => false
        }
    }
}

impl RuneBook {
    pub fn ability_learnt_item_check(&self, item_name: &str) -> bool {
        
        match item_name {

            "Lesser Fury" => self.get_lesser_fury(),
            "Minor Fury" => self.get_minor_fury(),
            "Fury" => self.get_fury(),
            "Major Fury" => self.get_major_fury(),
            "Greater Fury" => self.get_greater_fury(),

            "Lesser Crush" => self.get_lesser_crush(),            
            "Minor Crush" => self.get_minor_crush(),
            "Crush" => self.get_crush(),
            "Major Crush" => self.get_major_crush(),
            "Greater Crush" => self.get_greater_crush(),

            "Lesser Bleed" => self.get_lesser_bleed(),
            "Minor Bleed" => self.get_minor_bleed(),
            "Bleed" => self.get_bleed(),
            "Major Bleed" => self.get_major_bleed(),
            "Greater Bleed" => self.get_greater_bleed(),

            "Lesser Flurry" => self.get_lesser_flurry(),
            "Minor Flurry" => self.get_minor_flurry(),
            "Flurry" => self.get_flurry(),
            "Major Flurry" => self.get_major_flurry(),
            "Greater Flurry" => self.get_greater_flurry(),

            "Lesser Exhaust" => self.get_lesser_exhaust(),
            "Minor Exhaust" => self.get_minor_exhaust(),
            "Exhaust" => self.get_exhaust(),
            "Major Exhaust" => self.get_major_exhaust(),
            "Greater Exhaust" => self.get_greater_exhaust(),

            "Lesser Heavy Blow" => self.get_lesser_heavy_blow(),
            "Minor Heavy Blow" => self.get_minor_heavy_blow(),
            "Heavy Blow" => self.get_heavy_blow(),
            "Major Heavy Blow" => self.get_major_heavy_blow(),
            "Greater Heavy Blow" => self.get_greater_heavy_blow(),

            "Lesser Interrupt" => self.get_lesser_interrupt(),            
            "Minor Interrupt" => self.get_minor_interrupt(),
            "Interrupt" => self.get_interrupt(),
            "Major Interrupt" => self.get_major_interrupt(),
            "Greater Interrupt" => self.get_greater_interrupt(),

            "Lesser Mana Drain" => self.get_lesser_mana_drain(),
            "Minor Mana Drain" => self.get_minor_mana_drain(),
            "Mana Drain" => self.get_mana_drain(),
            "Major Mana Drain" => self.get_major_mana_drain(),
            "Greater Mana Drain" => self.get_greater_mana_drain(),

            "Lesser Protect" => self.get_lesser_protect(),
            "Minor Protect" => self.get_minor_protect(),
            "Protect" => self.get_protect(),
            "Major Protect" => self.get_major_protect(),
            "Greater Protect" => self.get_greater_protect(),

            "Lesser Provoke" => self.get_lesser_provoke(),
            "Minor Provoke" => self.get_minor_provoke(),
            "Provoke" => self.get_provoke(),
            "Major Provoke" => self.get_major_provoke(),
            "Greater Provoke" => self.get_greater_provoke(),

            "Lesser Slash" => self.get_lesser_slash(),
            "Minor Slash" => self.get_minor_slash(),
            "Slash" => self.get_slash(),
            "Major Slash" => self.get_major_slash(),
            "Greater Slash" => self.get_greater_slash(),

            _ => {
                println!("Ability not found in runebook.rs/ability_learnt_item_check");
                return true
            }
        }
    }
}


#[derive(Clone)]
pub enum AbilityType {

    Bleed,
    Crush,
    Exhaust,
    Flurry,
    Fury,
    HeavyBlow,
    Interrupt,
    ManaDrain,
    _Protect,
    _Provoke,
    Slash,
}


pub fn get_ability_level_from_ability_type(spell_type: AbilityType, creature_level: &u8) -> Action {

    match spell_type {
        AbilityType::Bleed => match creature_level {
            1..=10 => Action::LesserBleed,
            11..=20 => Action::MinorBleed,
            21..=30 => Action::Bleed,
            31..=40 => Action::MajorBleed,
            _ => Action::GreaterBleed,
        },
        AbilityType::Crush => match creature_level {
            1..=10 => Action::LesserCrush,
            11..=20 => Action::MinorCrush,
            21..=30 => Action::Crush,
            31..=40 => Action::MajorCrush,
            _ => Action::GreaterCrush,
        },
        AbilityType::Exhaust => match creature_level {
            1..=10 => Action::LesserExhaust,
            11..=20 => Action::MinorExhaust,
            21..=30 => Action::Exhaust,
            31..=40 => Action::MajorExhaust,
            _ => Action::GreaterExhaust,
        },
        AbilityType::Flurry => match creature_level {
            1..=10 => Action::LesserFlurry,
            11..=20 => Action::MinorFlurry,
            21..=30 => Action::Flurry,
            31..=40 => Action::MajorFlurry,
            _ => Action::GreaterFlurry,
        },
        AbilityType::Fury => match creature_level {
            1..=10 => Action::LesserFury,
            11..=20 => Action::MinorFury,
            21..=30 => Action::Fury,
            31..=40 => Action::MajorFury,
            _ => Action::GreaterFury,
        },
        AbilityType::HeavyBlow => match creature_level {
            1..=10 => Action::LesserHeavyBlow,
            11..=20 => Action::MinorHeavyBlow,
            21..=30 => Action::HeavyBlow,
            31..=40 => Action::MajorHeavyBlow,
            _ => Action::GreaterHeavyBlow,
        },
        AbilityType::Interrupt => match creature_level {
            1..=10 => Action::LesserInterrupt,
            11..=20 => Action::MinorInterrupt,
            21..=30 => Action::Interrupt,
            31..=40 => Action::MajorInterrupt,
            _ => Action::GreaterInterrupt,
        },
        AbilityType::ManaDrain => match creature_level {
            1..=10 => Action::LesserManaDrain,
            11..=20 => Action::MinorManaDrain,
            21..=30 => Action::ManaDrain,
            31..=40 => Action::MajorManaDrain,
            _ => Action::GreaterManaDrain,
        },
        AbilityType::_Protect => match creature_level {
            1..=10 => Action::LesserProtect,
            11..=20 => Action::MinorProtect,
            21..=30 => Action::Protect,
            31..=40 => Action::MajorProtect,
            _ => Action::GreaterProtect,
        },
        AbilityType::_Provoke => match creature_level {
            1..=10 => Action::LesserProvoke,
            11..=20 => Action::MinorProvoke,
            21..=30 => Action::Provoke,
            31..=40 => Action::MajorProvoke,
            _ => Action::GreaterProvoke,
        },
        AbilityType::Slash => match creature_level {
            1..=10 => Action::LesserSlash,
            11..=20 => Action::MinorSlash,
            21..=30 => Action::Slash,
            31..=40 => Action::MajorSlash,
            _ => Action::GreaterSlash,
        },
    }
}
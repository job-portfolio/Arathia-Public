use serde::{Serialize, Deserialize};
use std::fs::File;

use crate::Action;

#[derive(Serialize, Deserialize, Clone)]
pub struct SpellBook {
    lesser_anger: bool,
    minor_anger: bool,
    anger: bool,
    major_anger: bool,
    greater_anger: bool,

    lesser_calm: bool,
    minor_calm: bool,
    calm: bool,
    major_calm: bool,
    greater_calm: bool,

    lesser_clarify: bool,
    minor_clarify: bool,
    clarify: bool,
    major_clarify: bool,
    greater_clarify: bool,

    lesser_confuse: bool,
    minor_confuse: bool,
    confuse: bool,
    major_confuse: bool,
    greater_confuse: bool,

    lesser_cure: bool,
    minor_cure: bool,
    cure: bool,
    major_cure: bool,
    greater_cure: bool,

    lesser_dampen: bool,
    minor_dampen: bool,
    dampen: bool,
    major_dampen: bool,
    greater_dampen: bool,

    lesser_dry: bool,
    minor_dry: bool,
    dry: bool,
    major_dry: bool,
    greater_dry: bool,

    fire_touch: bool,
    fire_dart: bool,
    fire_channel: bool,
    fireball: bool,
    meteor: bool,
    explosion: bool,

    lesser_focus: bool,
    minor_focus: bool,
    focus: bool,
    major_focus: bool,
    greater_focus: bool,

    lesser_forget: bool,
    minor_forget: bool,
    forget: bool,
    major_forget: bool,
    greater_forget: bool,

    lesser_hate: bool,
    minor_hate: bool,
    hate: bool,
    major_hate: bool,
    greater_hate: bool,

    lesser_heal: bool,
    minor_heal: bool,
    heal: bool,
    major_heal: bool,
    greater_heal: bool,

    lesser_kindness: bool,
    minor_kindness: bool,
    kindness: bool,
    major_kindness: bool,
    greater_kindness: bool,

    lesser_mesmerise: bool,
    minor_mesmerise: bool,
    mesmerise: bool,
    major_mesmerise: bool,
    greater_mesmerise: bool,

    lesser_pacify: bool,
    minor_pacify: bool,
    pacify: bool,
    major_pacify: bool,
    greater_pacify: bool,

    lesser_poison: bool,
    minor_poison: bool,
    poison: bool,
    major_poison: bool,
    greater_poison: bool,

    lesser_recover: bool,
    minor_recover: bool,
    recover: bool,
    major_recover: bool,
    greater_recover: bool,

    lesser_reflection: bool,
    minor_reflection: bool,
    reflection: bool,
    major_reflection: bool,
    greater_reflection: bool,

    lesser_remember: bool,
    minor_remember: bool,
    remember: bool,
    major_remember: bool,
    greater_remember: bool,

    lesser_resurrect: bool,
    minor_resurrect: bool,
    resurrect: bool,
    major_resurrect: bool,
    greater_resurrect: bool,

    lesser_root: bool,
    minor_root: bool,
    root: bool,
    major_root: bool,
    greater_root: bool,

    lesser_serum: bool,
    minor_serum: bool,
    serum: bool,
    major_serum: bool,
    greater_serum: bool,

    lesser_stun: bool,
    minor_stun: bool,
    stun: bool,
    major_stun: bool,
    greater_stun: bool,

    lesser_pervade: bool,
    minor_pervade: bool,
    pervade: bool,
    major_pervade: bool,
    greater_pervade: bool,

    lesser_venom: bool,
    minor_venom: bool,
    venom: bool,
    major_venom: bool,
    greater_venom: bool,
}

impl SpellBook {
    pub fn save_spellbook(&self, file_name: &str) {
        let filepath = "/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Spell-Book-".to_owned() + file_name + ".json";
        ::serde_json::to_writer(&File::create(filepath).unwrap(), self).unwrap();
    }
}


// function used to create a static variable in main.rs
pub const fn _new_spellbook() -> SpellBook {
    SpellBook {
        lesser_anger: false,
        minor_anger: false,
        anger: false,
        major_anger: false,
        greater_anger: false,

        lesser_calm: false,
        minor_calm: false,
        calm: false,
        major_calm: false,
        greater_calm: false,

        lesser_clarify: false,
        minor_clarify: false,
        clarify: false,
        major_clarify: false,
        greater_clarify: false,

        lesser_confuse: false,
        minor_confuse: false,
        confuse: false,
        major_confuse: false,
        greater_confuse: false,

        lesser_cure: false,
        minor_cure: false,
        cure: false,
        major_cure: false,
        greater_cure: false,

        lesser_dampen: false,
        minor_dampen: false,
        dampen: false,
        major_dampen: false,
        greater_dampen: false,

        lesser_dry: false,
        minor_dry: false,
        dry: false,
        major_dry: false,
        greater_dry: false,

        fire_touch: true,
        fire_dart: false,
        fire_channel: false,
        fireball: false,
        meteor: false,
        explosion: false,

        lesser_focus: false,
        minor_focus: false,
        focus: false,
        major_focus: false,
        greater_focus: false,

        lesser_forget: false,
        minor_forget: false,
        forget: false,
        major_forget: false,
        greater_forget: false,

        lesser_hate: false,
        minor_hate: false,
        hate: false,
        major_hate: false,
        greater_hate: false,

        lesser_heal: false,
        minor_heal: false,
        heal: false,
        major_heal: false,
        greater_heal: false,

        lesser_kindness: false,
        minor_kindness: false,
        kindness: false,
        major_kindness: false,
        greater_kindness: false,

        lesser_mesmerise: false,
        minor_mesmerise: false,
        mesmerise: false,
        major_mesmerise: false,
        greater_mesmerise: false,

        lesser_pacify: false,
        minor_pacify: false,
        pacify: false,
        major_pacify: false,
        greater_pacify: false,

        lesser_poison: false,
        minor_poison: false,
        poison: false,
        major_poison: false,
        greater_poison: false,

        lesser_recover: false,
        minor_recover: false,
        recover: false,
        major_recover: false,
        greater_recover: false,

        lesser_reflection: false,
        minor_reflection: false,
        reflection: false,
        major_reflection: false,
        greater_reflection: false,

        lesser_remember: false,
        minor_remember: false,
        remember: false,
        major_remember: false,
        greater_remember: false,

        lesser_resurrect: false,
        minor_resurrect: false,
        resurrect: false,
        major_resurrect: false,
        greater_resurrect: false,

        lesser_root: false,
        minor_root: false,
        root: false,
        major_root: false,
        greater_root: false,

        lesser_serum: false,
        minor_serum: false,
        serum: false,
        major_serum: false,
        greater_serum: false,

        lesser_stun: false,
        minor_stun: false,
        stun: false,
        major_stun: false,
        greater_stun: false,

        lesser_pervade: false,
        minor_pervade: false,
        pervade: false,
        major_pervade: false,
        greater_pervade: false,

        lesser_venom: false,
        minor_venom: false,
        venom: false,
        major_venom: false,
        greater_venom: false,
    }
}

impl Default for SpellBook {
    fn default() -> SpellBook {
        SpellBook {
            lesser_anger: false,
            minor_anger: false,
            anger: false,
            major_anger: false,
            greater_anger: false,

            lesser_calm: false,
            minor_calm: false,
            calm: false,
            major_calm: false,
            greater_calm: false,

            lesser_clarify: false,
            minor_clarify: false,
            clarify: false,
            major_clarify: false,
            greater_clarify: false,

            lesser_confuse: false,
            minor_confuse: false,
            confuse: false,
            major_confuse: false,
            greater_confuse: false,

            lesser_cure: false,
            minor_cure: false,
            cure: false,
            major_cure: false,
            greater_cure: false,

            lesser_dampen: false,
            minor_dampen: false,
            dampen: false,
            major_dampen: false,
            greater_dampen: false,

            lesser_dry: false,
            minor_dry: false,
            dry: false,
            major_dry: false,
            greater_dry: false,

            fire_touch: true,
            fire_dart: false,
            fire_channel: false,
            fireball: false,
            meteor: false,
            explosion: false,

            lesser_focus: false,
            minor_focus: false,
            focus: false,
            major_focus: false,
            greater_focus: false,

            lesser_forget: false,
            minor_forget: false,
            forget: false,
            major_forget: false,
            greater_forget: false,

            lesser_hate: false,
            minor_hate: false,
            hate: false,
            major_hate: false,
            greater_hate: false,

            lesser_heal: false,
            minor_heal: false,
            heal: false,
            major_heal: false,
            greater_heal: false,

            lesser_kindness: false,
            minor_kindness: false,
            kindness: false,
            major_kindness: false,
            greater_kindness: false,

            lesser_mesmerise: false,
            minor_mesmerise: false,
            mesmerise: false,
            major_mesmerise: false,
            greater_mesmerise: false,

            lesser_pacify: false,
            minor_pacify: false,
            pacify: false,
            major_pacify: false,
            greater_pacify: false,

            lesser_pervade: false,
            minor_pervade: false,
            pervade: false,
            major_pervade: false,
            greater_pervade: false,

            lesser_poison: false,
            minor_poison: false,
            poison: false,
            major_poison: false,
            greater_poison: false,

            lesser_recover: false,
            minor_recover: false,
            recover: false,
            major_recover: false,
            greater_recover: false,

            lesser_reflection: false,
            minor_reflection: false,
            reflection: false,
            major_reflection: false,
            greater_reflection: false,

            lesser_remember: false,
            minor_remember: false,
            remember: false,
            major_remember: false,
            greater_remember: false,

            lesser_resurrect: false,
            minor_resurrect: false,
            resurrect: false,
            major_resurrect: false,
            greater_resurrect: false,

            lesser_root: false,
            minor_root: false,
            root: false,
            major_root: false,
            greater_root: false,

            lesser_serum: false,
            minor_serum: false,
            serum: false,
            major_serum: false,
            greater_serum: false,

            lesser_stun: false,
            minor_stun: false,
            stun: false,
            major_stun: false,
            greater_stun: false,

            lesser_venom: false,
            minor_venom: false,
            venom: false,
            major_venom: false,
            greater_venom: false,
        }
    } 
}

impl SpellBook {
    pub fn generate_creature_spellbook() -> SpellBook {
        SpellBook {
            lesser_anger: true,
            minor_anger: true,
            anger: true,
            major_anger: true,
            greater_anger: true,

            lesser_calm: true,
            minor_calm: true,
            calm: true,
            major_calm: true,
            greater_calm: true,

            lesser_clarify: true,
            minor_clarify: true,
            clarify: true,
            major_clarify: true,
            greater_clarify: true,

            lesser_confuse: true,
            minor_confuse: true,
            confuse: true,
            major_confuse: true,
            greater_confuse: true,

            lesser_cure: true,
            minor_cure: true,
            cure: true,
            major_cure: true,
            greater_cure: true,

            lesser_dampen: true,
            minor_dampen: true,
            dampen: true,
            major_dampen: true,
            greater_dampen: true,

            lesser_dry: true,
            minor_dry: true,
            dry: true,
            major_dry: true,
            greater_dry: true,

            fire_touch: true,
            fire_dart: true,
            fire_channel: true,
            fireball: true,
            meteor: true,
            explosion: true,

            lesser_focus: true,
            minor_focus: true,
            focus: true,
            major_focus: true,
            greater_focus: true,

            lesser_forget: true,
            minor_forget: true,
            forget: true,
            major_forget: true,
            greater_forget: true,

            lesser_hate: true,
            minor_hate: true,
            hate: true,
            major_hate: true,
            greater_hate: true,

            lesser_heal: true,
            minor_heal: true,
            heal: true,
            major_heal: true,
            greater_heal: true,

            lesser_kindness: true,
            minor_kindness: true,
            kindness: true,
            major_kindness: true,
            greater_kindness: true,

            lesser_mesmerise: true,
            minor_mesmerise: true,
            mesmerise: true,
            major_mesmerise: true,
            greater_mesmerise: true,

            lesser_pacify: true,
            minor_pacify: true,
            pacify: true,
            major_pacify: true,
            greater_pacify: true,

            lesser_poison: true,
            minor_poison: true,
            poison: true,
            major_poison: true,
            greater_poison: true,

            lesser_recover: true,
            minor_recover: true,
            recover: true,
            major_recover: true,
            greater_recover: true,

            lesser_reflection: true,
            minor_reflection: true,
            reflection: true,
            major_reflection: true,
            greater_reflection: true,

            lesser_remember: true,
            minor_remember: true,
            remember: true,
            major_remember: true,
            greater_remember: true,

            lesser_resurrect: true,
            minor_resurrect: true,
            resurrect: true,
            major_resurrect: true,
            greater_resurrect: true,

            lesser_root: true,
            minor_root: true,
            root: true,
            major_root: true,
            greater_root: true,

            lesser_serum: true,
            minor_serum: true,
            serum: true,
            major_serum: true,
            greater_serum: true,

            lesser_stun: true,
            minor_stun: true,
            stun: true,
            major_stun: true,
            greater_stun: true,

            lesser_pervade: true,
            minor_pervade: true,
            pervade: true,
            major_pervade: true,
            greater_pervade: true,

            lesser_venom: true,
            minor_venom: true,
            venom: true,
            major_venom: true,
            greater_venom: true,
        }
    }
}

impl SpellBook {
    pub fn get_lesser_anger(&self) -> bool {
        self.lesser_anger
    }
    pub fn get_minor_anger(&self) -> bool {
        self.minor_anger
    }
    pub fn get_anger(&self) -> bool {
        self.anger
    }
    pub fn get_major_anger(&self) -> bool {
        self.major_anger
    }
    pub fn get_greater_anger(&self) -> bool {
        self.greater_anger
    }


    pub fn get_lesser_calm(&self) -> bool {
        self.lesser_calm
    }
    pub fn get_minor_calm(&self) -> bool {
        self.minor_calm
    }
    pub fn get_calm(&self) -> bool {
        self.calm
    }
    pub fn get_major_calm(&self) -> bool {
        self.major_calm
    }
    pub fn get_greater_calm(&self) -> bool {
        self.greater_calm
    }


    pub fn get_lesser_clarify(&self) -> bool {
        self.lesser_clarify
    }
    pub fn get_minor_clarify(&self) -> bool {
        self.minor_clarify
    }
    pub fn get_clarify(&self) -> bool {
        self.clarify
    }
    pub fn get_major_clarify(&self) -> bool {
        self.major_clarify
    }
    pub fn get_greater_clarify(&self) -> bool {
        self.greater_clarify
    }


    pub fn get_lesser_confuse(&self) -> bool {
        self.lesser_confuse
    }
    pub fn get_minor_confuse(&self) -> bool {
        self.minor_confuse
    }
    pub fn get_confuse(&self) -> bool {
        self.confuse
    }
    pub fn get_major_confuse(&self) -> bool {
        self.major_confuse
    }
    pub fn get_greater_confuse(&self) -> bool {
        self.greater_confuse
    }


    pub fn get_lesser_cure(&self) -> bool {
        self.lesser_cure
    }
    pub fn get_minor_cure(&self) -> bool {
        self.minor_cure
    }
    pub fn get_cure(&self) -> bool {
        self.cure
    }
    pub fn get_major_cure(&self) -> bool {
        self.major_cure
    }
    pub fn get_greater_cure(&self) -> bool {
        self.greater_cure
    }


    pub fn get_lesser_dampen(&self) -> bool {
        self.lesser_dampen
    }
    pub fn get_minor_dampen(&self) -> bool {
        self.minor_dampen
    }
    pub fn get_dampen(&self) -> bool {
        self.dampen
    }
    pub fn get_major_dampen(&self) -> bool {
        self.major_dampen
    }
    pub fn get_greater_dampen(&self) -> bool {
        self.greater_dampen
    }


    pub fn get_lesser_dry(&self) -> bool {
        self.lesser_dry
    }
    pub fn get_minor_dry(&self) -> bool {
        self.minor_dry
    }
    pub fn get_dry(&self) -> bool {
        self.dry
    }
    pub fn get_major_dry(&self) -> bool {
        self.major_dry
    }
    pub fn get_greater_dry(&self) -> bool {
        self.greater_dry
    }


    pub fn get_fire_touch(&self) -> bool {
        self.fire_touch
    }
    pub fn get_fire_dart(&self) -> bool {
        self.fire_dart
    }
    pub fn get_fire_channel(&self) -> bool {
        self.fire_channel
    }
    pub fn get_fireball(&self) -> bool {
        self.fireball
    }
    pub fn get_meteor(&self) -> bool {
        self.meteor
    }
    pub fn get_explosion(&self) -> bool {
        self.explosion
    }


    pub fn get_lesser_focus(&self) -> bool {
        self.lesser_focus
    }
    pub fn get_minor_focus(&self) -> bool {
        self.minor_focus
    }
    pub fn get_focus(&self) -> bool {
        self.focus
    }
    pub fn get_major_focus(&self) -> bool {
        self.major_focus
    }
    pub fn get_greater_focus(&self) -> bool {
        self.greater_focus
    }


    pub fn get_lesser_forget(&self) -> bool {
        self.lesser_forget
    }
    pub fn get_minor_forget(&self) -> bool {
        self.minor_forget
    }
    pub fn get_forget(&self) -> bool {
        self.forget
    }
    pub fn get_major_forget(&self) -> bool {
        self.major_forget
    }
    pub fn get_greater_forget(&self) -> bool {
        self.greater_forget
    }


    pub fn get_lesser_hate(&self) -> bool {
        self.lesser_hate
    }
    pub fn get_minor_hate(&self) -> bool {
        self.minor_hate
    }
    pub fn get_hate(&self) -> bool {
        self.hate
    }
    pub fn get_major_hate(&self) -> bool {
        self.major_hate
    }
    pub fn get_greater_hate(&self) -> bool {
        self.greater_hate
    }


    pub fn get_lesser_heal(&self) -> bool {
        self.lesser_heal
    }
    pub fn get_minor_heal(&self) -> bool {
        self.minor_heal
    }
    pub fn get_heal(&self) -> bool {
        self.heal
    }
    pub fn get_major_heal(&self) -> bool {
        self.major_heal
    }
    pub fn get_greater_heal(&self) -> bool {
        self.greater_heal
    }


    pub fn get_lesser_kindness(&self) -> bool {
        self.lesser_kindness
    }
    pub fn get_minor_kindness(&self) -> bool {
        self.minor_kindness
    }
    pub fn get_kindness(&self) -> bool {
        self.kindness
    }
    pub fn get_major_kindness(&self) -> bool {
        self.major_kindness
    }
    pub fn get_greater_kindness(&self) -> bool {
        self.greater_kindness
    }


    pub fn get_lesser_mesmerise(&self) -> bool {
        self.lesser_mesmerise
    }
    pub fn get_minor_mesmerise(&self) -> bool {
        self.minor_mesmerise
    }
    pub fn get_mesmerise(&self) -> bool {
        self.mesmerise
    }
    pub fn get_major_mesmerise(&self) -> bool {
        self.major_mesmerise
    }
    pub fn get_greater_mesmerise(&self) -> bool {
        self.greater_mesmerise
    }


    pub fn get_lesser_pacify(&self) -> bool {
        self.lesser_pacify
    }
    pub fn get_minor_pacify(&self) -> bool {
        self.minor_pacify
    }
    pub fn get_pacify(&self) -> bool {
        self.pacify
    }
    pub fn get_major_pacify(&self) -> bool {
        self.major_pacify
    }
    pub fn get_greater_pacify(&self) -> bool {
        self.greater_pacify
    }


    pub fn get_lesser_pervade(&self) -> bool {
        self.lesser_pervade
    }
    pub fn get_minor_pervade(&self) -> bool {
        self.minor_pervade
    }
    pub fn get_pervade(&self) -> bool {
        self.pervade
    }
    pub fn get_major_pervade(&self) -> bool {
        self.major_pervade
    }
    pub fn get_greater_pervade(&self) -> bool {
        self.greater_pervade
    }


    pub fn get_lesser_poison(&self) -> bool {
        self.lesser_poison
    }
    pub fn get_minor_poison(&self) -> bool {
        self.minor_poison
    }
    pub fn get_poison(&self) -> bool {
        self.poison
    }
    pub fn get_major_poison(&self) -> bool {
        self.major_poison
    }
    pub fn get_greater_poison(&self) -> bool {
        self.greater_poison
    }


    pub fn get_lesser_recover(&self) -> bool {
        self.lesser_recover
    }
    pub fn get_minor_recover(&self) -> bool {
        self.minor_recover
    }
    pub fn get_recover(&self) -> bool {
        self.recover
    }
    pub fn get_major_recover(&self) -> bool {
        self.major_recover
    }
    pub fn get_greater_recover(&self) -> bool {
        self.greater_recover
    }


    pub fn get_lesser_reflection(&self) -> bool {
        self.lesser_reflection
    }
    pub fn get_minor_reflection(&self) -> bool {
        self.minor_reflection
    }
    pub fn get_reflection(&self) -> bool {
        self.reflection
    }
    pub fn get_major_reflection(&self) -> bool {
        self.major_reflection
    }
    pub fn get_greater_reflection(&self) -> bool {
        self.greater_reflection
    }


    pub fn get_lesser_remember(&self) -> bool {
        self.lesser_remember
    }
    pub fn get_minor_remember(&self) -> bool {
        self.minor_remember
    }
    pub fn get_remember(&self) -> bool {
        self.remember
    }
    pub fn get_major_remember(&self) -> bool {
        self.major_remember
    }
    pub fn get_greater_remember(&self) -> bool {
        self.greater_remember
    }


    pub fn get_lesser_resurrect(&self) -> bool {
        self.lesser_resurrect
    }
    pub fn get_minor_resurrect(&self) -> bool {
        self.minor_resurrect
    }
    pub fn get_resurrect(&self) -> bool {
        self.resurrect
    }
    pub fn get_major_resurrect(&self) -> bool {
        self.major_resurrect
    }
    pub fn get_greater_resurrect(&self) -> bool {
        self.greater_resurrect
    }


    pub fn get_lesser_root(&self) -> bool {
        self.lesser_root
    }
    pub fn get_minor_root(&self) -> bool {
        self.minor_root
    }
    pub fn get_root(&self) -> bool {
        self.root
    }
    pub fn get_major_root(&self) -> bool {
        self.major_root
    }
    pub fn get_greater_root(&self) -> bool {
        self.greater_root
    }


    pub fn get_lesser_serum(&self) -> bool {
        self.lesser_serum
    }
    pub fn get_minor_serum(&self) -> bool {
        self.minor_serum
    }
    pub fn get_serum(&self) -> bool {
        self.serum
    }
    pub fn get_major_serum(&self) -> bool {
        self.major_serum
    }
    pub fn get_greater_serum(&self) -> bool {
        self.greater_serum
    }


    pub fn get_lesser_stun(&self) -> bool {
        self.lesser_stun
    }
    pub fn get_minor_stun(&self) -> bool {
        self.minor_stun
    }
    pub fn get_stun(&self) -> bool {
        self.stun
    }
    pub fn get_major_stun(&self) -> bool {
        self.major_stun
    }
    pub fn get_greater_stun(&self) -> bool {
        self.greater_stun
    }


    pub fn get_lesser_venom(&self) -> bool {
        self.lesser_venom
    }
    pub fn get_minor_venom(&self) -> bool {
        self.minor_venom
    }
    pub fn get_venom(&self) -> bool {
        self.venom
    }
    pub fn get_major_venom(&self) -> bool {
        self.major_venom
    }
    pub fn get_greater_venom(&self) -> bool {
        self.greater_venom
    }
}

impl SpellBook {
    pub fn set_lesser_anger(& mut self) {
        self.lesser_anger = true
    }
    pub fn set_minor_anger(& mut self) {
        self.minor_anger = true
    }
    pub fn set_anger(& mut self) {
        self.anger = true
    }
    pub fn set_major_anger(& mut self) {
        self.major_anger = true
    }
    pub fn set_greater_anger(& mut self) {
        self.greater_anger = true
    }


    pub fn set_lesser_calm(& mut self) {
        self.lesser_calm = true
    }
    pub fn set_minor_calm(& mut self) {
        self.minor_calm = true
    }
    pub fn set_calm(& mut self) {
        self.calm = true
    }
    pub fn set_major_calm(& mut self) {
        self.major_calm = true
    }
    pub fn set_greater_calm(& mut self) {
        self.greater_calm = true
    }


    pub fn set_lesser_clarify(& mut self) {
        self.lesser_clarify = true
    }
    pub fn set_minor_clarify(& mut self) {
        self.minor_clarify = true
    }
    pub fn set_clarify(& mut self) {
        self.clarify = true
    }
    pub fn set_major_clarify(& mut self) {
        self.major_clarify = true
    }
    pub fn set_greater_clarify(& mut self) {
        self.greater_clarify = true
    }


    pub fn set_lesser_confuse(& mut self) {
        self.lesser_confuse = true
    }
    pub fn set_minor_confuse(& mut self) {
        self.minor_confuse = true
    }
    pub fn set_confuse(& mut self) {
        self.confuse = true
    }
    pub fn set_major_confuse(& mut self) {
        self.major_confuse = true
    }
    pub fn set_greater_confuse(& mut self) {
        self.greater_confuse = true
    }


    pub fn set_lesser_cure(& mut self) {
        self.lesser_cure = true
    }
    pub fn set_minor_cure(& mut self) {
        self.minor_cure = true
    }
    pub fn set_cure(& mut self) {
        self.cure = true
    }
    pub fn set_major_cure(& mut self) {
        self.major_cure = true
    }
    pub fn set_greater_cure(& mut self) {
        self.greater_cure = true
    }


    pub fn set_lesser_dampen(& mut self) {
        self.lesser_dampen = true
    }
    pub fn set_minor_dampen(& mut self) {
        self.minor_dampen = true
    }
    pub fn set_dampen(& mut self) {
        self.dampen = true
    }
    pub fn set_major_dampen(& mut self) {
        self.major_dampen = true
    }
    pub fn set_greater_dampen(& mut self) {
        self.greater_dampen = true
    }


    pub fn set_lesser_dry(& mut self) {
        self.lesser_dry = true
    }
    pub fn set_minor_dry(& mut self) {
        self.minor_dry = true
    }
    pub fn set_dry(& mut self) {
        self.dry = true
    }
    pub fn set_major_dry(& mut self) {
        self.major_dry = true
    }
    pub fn set_greater_dry(& mut self) {
        self.greater_dry = true
    }


    pub fn set_fire_touch(& mut self) {
        self.fire_touch = true
    }
    pub fn set_fire_dart(& mut self) {
        self.fire_dart = true
    }
    pub fn set_fire_channel(& mut self) {
        self.fire_channel = true
    }
    pub fn set_fireball(& mut self) {
        self.fireball = true
    }
    pub fn set_meteor(& mut self) {
        self.meteor = true
    }
    pub fn set_explosion(& mut self) {
        self.explosion = true
    }


    pub fn set_lesser_focus(& mut self) {
        self.lesser_focus = true
    }
    pub fn set_minor_focus(& mut self) {
        self.minor_focus = true
    }
    pub fn set_focus(& mut self) {
        self.focus = true
    }
    pub fn set_major_focus(& mut self) {
        self.major_focus = true
    }
    pub fn set_greater_focus(& mut self) {
        self.greater_focus = true
    }


    pub fn set_lesser_forget(& mut self) {
        self.lesser_forget = true
    }
    pub fn set_minor_forget(& mut self) {
        self.minor_forget = true
    }
    pub fn set_forget(& mut self) {
        self.forget = true
    }
    pub fn set_major_forget(& mut self) {
        self.major_forget = true
    }
    pub fn set_greater_forget(& mut self) {
        self.greater_forget = true
    }


    pub fn set_lesser_hate(& mut self) {
        self.lesser_hate = true
    }
    pub fn set_minor_hate(& mut self) {
        self.minor_hate = true
    }
    pub fn set_hate(& mut self) {
        self.hate = true
    }
    pub fn set_major_hate(& mut self) {
        self.major_hate = true
    }
    pub fn set_greater_hate(& mut self) {
        self.greater_hate = true
    }


    pub fn set_lesser_heal(& mut self) {
        self.lesser_heal = true
    }
    pub fn set_minor_heal(& mut self) {
        self.minor_heal = true
    }
    pub fn set_heal(& mut self) {
        self.heal = true
    }
    pub fn set_major_heal(& mut self) {
        self.major_heal = true
    }
    pub fn set_greater_heal(& mut self) {
        self.greater_heal = true
    }


    pub fn set_lesser_kindness(& mut self) {
        self.lesser_kindness = true
    }
    pub fn set_minor_kindness(& mut self) {
        self.minor_kindness = true
    }
    pub fn set_kindness(& mut self) {
        self.kindness = true
    }
    pub fn set_major_kindness(& mut self) {
        self.major_kindness = true
    }
    pub fn set_greater_kindness(& mut self) {
        self.greater_kindness = true
    }


    pub fn set_lesser_mesmerise(& mut self) {
        self.lesser_mesmerise = true
    }
    pub fn set_minor_mesmerise(& mut self) {
        self.minor_mesmerise = true
    }
    pub fn set_mesmerise(& mut self) {
        self.mesmerise = true
    }
    pub fn set_major_mesmerise(& mut self) {
        self.major_mesmerise = true
    }
    pub fn set_greater_mesmerise(& mut self) {
        self.greater_mesmerise = true
    }


    pub fn set_lesser_pacify(& mut self) {
        self.lesser_pacify = true
    }
    pub fn set_minor_pacify(& mut self) {
        self.minor_pacify = true
    }
    pub fn set_pacify(& mut self) {
        self.pacify = true
    }
    pub fn set_major_pacify(& mut self) {
        self.major_pacify = true
    }
    pub fn set_greater_pacify(& mut self) {
        self.greater_pacify = true
    }


    pub fn set_lesser_pervade(& mut self) {
        self.lesser_pervade = true
    }
    pub fn set_minor_pervade(& mut self) {
        self.minor_pervade = true
    }
    pub fn set_pervade(& mut self) {
        self.pervade = true
    }
    pub fn set_major_pervade(& mut self) {
        self.major_pervade = true
    }
    pub fn set_greater_pervade(& mut self) {
        self.greater_pervade = true
    }


    pub fn set_lesser_poison(& mut self) {
        self.lesser_poison = true
    }
    pub fn set_minor_poison(& mut self) {
        self.minor_poison = true
    }
    pub fn set_poison(& mut self) {
        self.poison = true
    }
    pub fn set_major_poison(& mut self) {
        self.major_poison = true
    }
    pub fn set_greater_poison(& mut self) {
        self.greater_poison = true
    }


    pub fn set_lesser_recover(& mut self) {
        self.lesser_recover = true
    }
    pub fn set_minor_recover(& mut self) {
        self.minor_recover = true
    }
    pub fn set_recover(& mut self) {
        self.recover = true
    }
    pub fn set_major_recover(& mut self) {
        self.major_recover = true
    }
    pub fn set_greater_recover(& mut self) {
        self.greater_recover = true
    }


    pub fn set_lesser_reflection(& mut self) {
        self.lesser_reflection = true
    }
    pub fn set_minor_reflection(& mut self) {
        self.minor_reflection = true
    }
    pub fn set_reflection(& mut self) {
        self.reflection = true
    }
    pub fn set_major_reflection(& mut self) {
        self.major_reflection = true
    }
    pub fn set_greater_reflection(& mut self) {
        self.greater_reflection = true
    }


    pub fn set_lesser_remember(& mut self) {
        self.lesser_remember = true
    }
    pub fn set_minor_remember(& mut self) {
        self.minor_remember = true
    }
    pub fn set_remember(& mut self) {
        self.remember = true
    }
    pub fn set_major_remember(& mut self) {
        self.major_remember = true
    }
    pub fn set_greater_remember(& mut self) {
        self.greater_remember = true
    }


    pub fn set_lesser_resurrect(& mut self) {
        self.lesser_resurrect = true
    }
    pub fn set_minor_resurrect(& mut self) {
        self.minor_resurrect = true
    }
    pub fn set_resurrect(& mut self) {
        self.resurrect = true
    }
    pub fn set_major_resurrect(& mut self) {
        self.major_resurrect = true
    }
    pub fn set_greater_resurrect(& mut self) {
        self.greater_resurrect = true
    }


    pub fn set_lesser_root(& mut self) {
        self.lesser_root = true
    }
    pub fn set_minor_root(& mut self) {
        self.minor_root = true
    }
    pub fn set_root(& mut self) {
        self.root = true
    }
    pub fn set_major_root(& mut self) {
        self.major_root = true
    }
    pub fn set_greater_root(& mut self) {
        self.greater_root = true
    }


    pub fn set_lesser_serum(& mut self) {
        self.lesser_serum = true
    }
    pub fn set_minor_serum(& mut self) {
        self.minor_serum = true
    }
    pub fn set_serum(& mut self) {
        self.serum = true
    }
    pub fn set_major_serum(& mut self) {
        self.major_serum = true
    }
    pub fn set_greater_serum(& mut self) {
        self.greater_serum = true
    }


    pub fn set_lesser_stun(& mut self) {
        self.lesser_stun = true
    }
    pub fn set_minor_stun(& mut self) {
        self.minor_stun = true
    }
    pub fn set_stun(& mut self) {
        self.stun = true
    }
    pub fn set_major_stun(& mut self) {
        self.major_stun = true
    }
    pub fn set_greater_stun(& mut self) {
        self.greater_stun = true
    }


    pub fn set_lesser_venom(& mut self) {
        self.lesser_venom = true
    }
    pub fn set_minor_venom(& mut self) {
        self.minor_venom = true
    }
    pub fn set_venom(& mut self) {
        self.venom = true
    }
    pub fn set_major_venom(& mut self) {
        self.major_venom = true
    }
    pub fn set_greater_venom(& mut self) {
        self.greater_venom = true
    }
}

impl SpellBook {
    pub fn spell_learnt(&self, action: Action) -> bool {
        
        match action {

            // Spells
            Action::LesserAnger => self.get_lesser_anger(),
            Action::MinorAnger => self.get_minor_anger(),
            Action::Anger => self.get_anger(),
            Action::MajorAnger => self.get_major_anger(),
            Action::GreaterAnger => self.get_greater_anger(),

            Action::LesserCalm => self.get_lesser_calm(),
            Action::MinorCalm => self.get_minor_calm(),
            Action::Calm => self.get_calm(),
            Action::MajorCalm => self.get_major_calm(),
            Action::GreaterCalm => self.get_greater_calm(),

            Action::LesserClarify => self.get_lesser_clarify(),
            Action::MinorClarify => self.get_minor_clarify(),
            Action::Clarify => self.get_clarify(),
            Action::MajorClarify => self.get_major_clarify(),
            Action::GreaterClarify => self.get_greater_clarify(),

            Action::LesserConfuse => self.get_lesser_confuse(),
            Action::MinorConfuse => self.get_minor_confuse(),
            Action::Confuse => self.get_confuse(),
            Action::MajorConfuse => self.get_major_confuse(),
            Action::GreaterConfuse => self.get_greater_confuse(),
            
            Action::LesserCure => self.get_lesser_cure(),
            Action::MinorCure => self.get_minor_cure(),
            Action::Cure => self.get_cure(),
            Action::MajorCure => self.get_major_cure(),
            Action::GreaterCure => self.get_greater_cure(),

            Action::LesserDampen => self.get_lesser_dampen(),
            Action::MinorDampen => self.get_minor_dampen(),
            Action::Dampen => self.get_dampen(),
            Action::MajorDampen => self.get_major_dampen(),
            Action::GreaterDampen => self.get_greater_dampen(),

            Action::LesserDry => self.get_lesser_dry(),
            Action::MinorDry => self.get_minor_dry(),
            Action::Dry => self.get_dry(),
            Action::MajorDry => self.get_major_dry(),
            Action::GreaterDry => self.get_greater_dry(),

            Action::FireTouch => self.get_fire_touch(),
            Action::FireDart => self.get_fire_dart(),
            Action::FireChannel => self.get_fire_channel(),
            Action::Fireball => self.get_fireball(),
            Action::Meteor => self.get_meteor(),
            Action::Explosion => self.get_explosion(),

            Action::LesserForget => self.get_lesser_forget(),
            Action::MinorForget => self.get_minor_forget(),
            Action::Forget => self.get_forget(),
            Action::MajorForget => self.get_major_forget(),
            Action::GreaterForget => self.get_greater_forget(),

            Action::LesserHeal => self.get_lesser_heal(),
            Action::MinorHeal => self.get_minor_heal(),
            Action::Heal => self.get_heal(),
            Action::MajorHeal => self.get_major_heal(),
            Action::GreaterHeal => self.get_greater_heal(),

            Action::LesserKindness => self.get_lesser_kindness(),
            Action::MinorKindness => self.get_minor_kindness(),
            Action::Kindness => self.get_kindness(),
            Action::MajorKindness => self.get_major_kindness(),
            Action::GreaterKindness => self.get_greater_kindness(),

            Action::LesserMesmerise => self.get_lesser_mesmerise(),
            Action::MinorMesmerise => self.get_minor_mesmerise(),
            Action::Mesmerise => self.get_mesmerise(),
            Action::MajorMesmerise => self.get_major_mesmerise(),
            Action::GreaterMesmerise => self.get_greater_mesmerise(),

            Action::LesserPacify => self.get_lesser_pacify(),
            Action::MinorPacify => self.get_minor_pacify(),
            Action::Pacify => self.get_pacify(),
            Action::MajorPacify => self.get_major_pacify(),
            Action::GreaterPacify => self.get_greater_pacify(),

            Action::LesserPoison => self.get_lesser_poison(),
            Action::MinorPoison => self.get_minor_poison(),
            Action::Poison => self.get_poison(),
            Action::MajorPoison => self.get_major_poison(),
            Action::GreaterPoison => self.get_greater_poison(),

            Action::LesserRecover => self.get_lesser_recover(),
            Action::MinorRecover => self.get_minor_recover(),
            Action::Recover => self.get_recover(),
            Action::MajorRecover => self.get_major_recover(),
            Action::GreaterRecover => self.get_greater_recover(),

            Action::LesserReflection => self.get_lesser_reflection(),
            Action::MinorReflection => self.get_minor_reflection(),
            Action::Reflection => self.get_reflection(),
            Action::MajorReflection => self.get_major_reflection(),
            Action::GreaterReflection => self.get_greater_reflection(),

            Action::LesserRemember => self.get_lesser_remember(),
            Action::MinorRemember => self.get_minor_remember(),
            Action::Remember => self.get_remember(),
            Action::MajorRemember => self.get_major_remember(),
            Action::GreaterRemember => self.get_greater_remember(),

            Action::LesserResurrect => self.get_lesser_resurrect(),
            Action::MinorResurrect => self.get_minor_resurrect(),
            Action::Resurrect => self.get_resurrect(),
            Action::MajorResurrect => self.get_major_resurrect(),
            Action::GreaterResurrect => self.get_greater_resurrect(),

            Action::LesserRoot => self.get_lesser_root(),
            Action::MinorRoot => self.get_minor_root(),
            Action::Root => self.get_root(),
            Action::MajorRoot => self.get_major_root(),
            Action::GreaterRoot => self.get_greater_root(),

            Action::LesserSerum => self.get_lesser_serum(),
            Action::MinorSerum => self.get_minor_serum(),
            Action::Serum => self.get_serum(),
            Action::MajorSerum => self.get_major_serum(),
            Action::GreaterSerum => self.get_greater_serum(),
            
            Action::LesserStun => self.get_lesser_stun(),
            Action::MinorStun => self.get_minor_stun(),
            Action::Stun => self.get_stun(),
            Action::MajorStun => self.get_major_stun(),
            Action::GreaterStun => self.get_greater_stun(),

            Action::LesserPervade => self.get_lesser_pervade(),
            Action::MinorPervade => self.get_minor_pervade(),
            Action::Pervade => self.get_pervade(),
            Action::MajorPervade => self.get_major_pervade(),
            Action::GreaterPervade => self.get_greater_pervade(),

            Action::LesserVenom => self.get_lesser_venom(),
            Action::MinorVenom => self.get_minor_venom(),
            Action::Venom => self.get_venom(),
            Action::MajorVenom => self.get_major_venom(),
            Action::GreaterVenom => self.get_greater_venom(),

            _ => false
        }
    }
}

impl SpellBook {
    pub fn spell_learnt_item_check(&self, item_name: &str) -> bool {

        match item_name {

            "Lesser Anger" => self.get_lesser_anger(),
            "Minor Anger" => self.get_minor_anger(),
            "Anger" => self.get_anger(),
            "Major Anger" => self.get_major_anger(),
            "Greater Anger" => self.get_greater_anger(),

            "Lesser Calm" => self.get_lesser_calm(),
            "Minor Calm" => self.get_minor_calm(),
            "Calm" => self.get_calm(),
            "Major Calm" => self.get_major_calm(),
            "Greater Calm" => self.get_greater_calm(),

            "Lesser Clarify" => self.get_lesser_clarify(),
            "Minor Clarify" => self.get_minor_clarify(),
            "Clarify" => self.get_clarify(),
            "Major Clarify" => self.get_major_clarify(),
            "Greater Clarify" => self.get_greater_clarify(),
            
            "Lesser Confuse" => self.get_lesser_confuse(),
            "Minor Confuse" => self.get_minor_confuse(),
            "Confuse" => self.get_confuse(),
            "Major Confuse" => self.get_major_confuse(),
            "Greater Confuse" => self.get_greater_confuse(),
            
            "Lesser Cure" => self.get_lesser_cure(),
            "Minor Cure" => self.get_minor_cure(),
            "Cure" => self.get_cure(),
            "Major Cure" => self.get_major_cure(),
            "Greater Cure" => self.get_greater_cure(),

            "Lesser Dampen" => self.get_lesser_dampen(),
            "Minor Dampen" => self.get_minor_dampen(),
            "Dampen" => self.get_dampen(),
            "Major Dampen" => self.get_major_dampen(),
            "Greater Dampen" => self.get_greater_dampen(),

            "Lesser Dry" => self.get_lesser_dry(),
            "Minor Dry" => self.get_minor_dry(),
            "Dry" => self.get_dry(),
            "Major Dry" => self.get_major_dry(),
            "Greater Dry" => self.get_greater_dry(),

            "Fire Touch" => self.get_fire_touch(),
            "Fire Dart" => self.get_fire_dart(),
            "Fire Channel" => self.get_fire_channel(),
            "Fireball" => self.get_fireball(),
            "Meteor" => self.get_meteor(),
            "Explosion" => self.get_explosion(),

            "Lesser Focus" => self.get_lesser_focus(),
            "Minor Focus" => self.get_minor_focus(),
            "Focus" => self.get_focus(),
            "Major Focus" => self.get_major_focus(),
            "Greater Focus" => self.get_greater_focus(),

            "Lesser Forget" => self.get_lesser_forget(),
            "Minor Forget" => self.get_minor_forget(),
            "Forget" => self.get_forget(),
            "Major Forget" => self.get_major_forget(),
            "Greater Forget" => self.get_greater_forget(),

            "Lesser Hate" => self.get_lesser_hate(),
            "Minor Hate" => self.get_minor_hate(),
            "Hate" => self.get_hate(),
            "Major Hate" => self.get_major_hate(),
            "Greater Hate" => self.get_greater_hate(),

            "Lesser Heal" => self.get_lesser_heal(),
            "Minor Heal" => self.get_minor_heal(),
            "Heal" => self.get_heal(),
            "Major Heal" => self.get_major_heal(),
            "Greater Heal" => self.get_greater_heal(),

            "Lesser Kindness" => self.get_lesser_kindness(),
            "Minor Kindness" => self.get_minor_kindness(),
            "Kindness" => self.get_kindness(),
            "Major Kindness" => self.get_major_kindness(),
            "Greater Kindness" => self.get_greater_kindness(),

            "Lesser Mesmerise" => self.get_lesser_mesmerise(),
            "Minor Mesmerise" => self.get_minor_mesmerise(),
            "Mesmerise" => self.get_mesmerise(),
            "Major Mesmerise" => self.get_major_mesmerise(),
            "Greater Mesmerise" => self.get_greater_mesmerise(),
            
            "Lesser Pacify" => self.get_lesser_pacify(),
            "Minor Pacify" => self.get_minor_pacify(),
            "Pacify" => self.get_pacify(),
            "Major Pacify" => self.get_major_pacify(),
            "Greater Pacify" => self.get_greater_pacify(),

            "Lesser Pervade" => self.get_lesser_pervade(),
            "Minor Pervade" => self.get_minor_pervade(),
            "Pervade" => self.get_pervade(),
            "Major Pervade" => self.get_major_pervade(),
            "Greater Pervade" => self.get_greater_pervade(),

            "Lesser Poison" => self.get_lesser_poison(),
            "Minor Poison" => self.get_minor_poison(),
            "Poison" => self.get_poison(),
            "Major Poison" => self.get_major_poison(),
            "Greater Poison" => self.get_greater_poison(),
            
            "Lesser Recover" => self.get_lesser_recover(),
            "Minor Recover" => self.get_minor_recover(),
            "Recover" => self.get_recover(),
            "Major Recover" => self.get_major_recover(),
            "Greater Recover" => self.get_greater_recover(),

            "Lesser Reflection" => self.get_lesser_reflection(),
            "Minor Reflection" => self.get_minor_reflection(),
            "Reflection" => self.get_reflection(),
            "Major Reflection" => self.get_major_reflection(),
            "Greater Reflection" => self.get_greater_reflection(),

            "Lesser Remember" => self.get_lesser_remember(),
            "Minor Remember" => self.get_minor_remember(),
            "Remember" => self.get_remember(),
            "Major Remember" => self.get_major_remember(),
            "Greater Remember" => self.get_greater_remember(),
            
            "Lesser Resurrect" => self.get_lesser_resurrect(),
            "Minor Resurrect" => self.get_minor_resurrect(),
            "Resurrect" => self.get_resurrect(),
            "Major Resurrect" => self.get_major_resurrect(),
            "Greater Resurrect" => self.get_greater_resurrect(),

            "Lesser Root" => self.get_lesser_root(),
            "Minor Root" => self.get_minor_root(),
            "Root" => self.get_root(),
            "Major Root" => self.get_major_root(),
            "Greater Root" => self.get_greater_root(),
            
            "Lesser Serum" => self.get_lesser_serum(),
            "Minor Serum" => self.get_minor_serum(),
            "Serum" => self.get_serum(),
            "Major Serum" => self.get_major_serum(),           
            "Greater Serum" => self.get_greater_serum(),

            "Lesser Stun" => self.get_lesser_stun(),
            "Minor Stun" => self.get_minor_stun(),
            "Stun" => self.get_stun(),
            "Major Stun" => self.get_major_stun(),           
            "Greater Stun" => self.get_greater_stun(),

            "Lesser Venom" => self.get_lesser_venom(),
            "Minor Venom" => self.get_minor_venom(),
            "Venom" => self.get_venom(),
            "Major Venom" => self.get_major_venom(),           
            "Greater Venom" => self.get_greater_venom(),

            _ => {
                println!("Spell not found in spellbook.rs/spell_learnt_item_check");
                return true
            }
        }
    }
}


#[derive(Clone)]
pub enum SpellType {
    Anger,
    Calm,
    Clarify,
    _Confuse,
    Cure,
    Dampen,
    Dry,
    Fire,
    Focus,
    Forget,
    Hate,
    Heal,
    Kindness,
    Mesmerise,
    Mobility,
    Pacify,
    Poison,
    Recover,
    Reflection,
    Remember,
    _Resurrect,
    _Root,
    Serum,
    Stun,
    Pervade,
    Venom,
}

pub fn get_spell_level_from_spell_type(spell_type: SpellType, creature_level: &u8) -> Action {

    match spell_type {
        SpellType::Anger => match creature_level {
            1..=10 => Action::LesserAnger,
            11..=20 => Action::MinorAnger,
            21..=30 => Action::Anger,
            31..=40 => Action::MajorAnger,
            _ => Action::GreaterAnger,
        },
        SpellType::Calm => match creature_level {
            1..=10 => Action::LesserCalm,
            11..=20 => Action::MinorCalm,
            21..=30 => Action::Calm,
            31..=40 => Action::MajorCalm,
            _ => Action::GreaterCalm,
        },
        SpellType::Clarify => match creature_level {
            1..=10 => Action::LesserClarify,
            11..=20 => Action::MinorClarify,
            21..=30 => Action::Clarify,
            31..=40 => Action::MajorClarify,
            _ => Action::GreaterClarify,
        },
        SpellType::_Confuse => match creature_level {
            1..=10 => Action::LesserConfuse,
            11..=20 => Action::MinorConfuse,
            21..=30 => Action::Confuse,
            31..=40 => Action::MajorConfuse,
            _ => Action::GreaterConfuse,
        },
        SpellType::Cure => match creature_level {
            1..=10 => Action::LesserCure,
            11..=20 => Action::MinorCure,
            21..=30 => Action::Cure,
            31..=40 => Action::MajorCure,
            _ => Action::GreaterCure,
        },
        SpellType::Dampen => match creature_level {
            1..=10 => Action::LesserDampen,
            11..=20 => Action::MinorDampen,
            21..=30 => Action::Dampen,
            31..=40 => Action::MajorDampen,
            _ => Action::GreaterDampen,
        },
        SpellType::Dry => match creature_level {
            1..=10 => Action::LesserDry,
            11..=20 => Action::MinorDry,
            21..=30 => Action::Dry,
            31..=40 => Action::MajorDry,
            _ => Action::GreaterDry,
        },
        SpellType::Fire => match creature_level {
            1..=7 => Action::FireTouch,
            8..=13 => Action::FireDart,
            14..=20 => Action::FireChannel,
            21..=30 => Action::Fireball,
            31..=40 => Action::Meteor,
            _ => Action::Explosion,
        },
        SpellType::Focus => match creature_level {
            1..=10 => Action::LesserFocus,
            11..=20 => Action::MinorFocus,
            21..=30 => Action::Focus,
            31..=40 => Action::MajorFocus,
            _ => Action::GreaterFocus,
        },
        SpellType::Forget => match creature_level {
            1..=10 => Action::LesserForget,
            11..=20 => Action::MinorForget,
            21..=30 => Action::Forget,
            31..=40 => Action::MajorForget,
            _ => Action::GreaterForget,
        },
        SpellType::Hate => match creature_level {
            1..=10 => Action::LesserHate,
            11..=20 => Action::MinorHate,
            21..=30 => Action::Hate,
            31..=40 => Action::MajorHate,
            _ => Action::GreaterHate,
        },
        SpellType::Heal => match creature_level {
            1..=10 => Action::LesserHeal,
            11..=20 => Action::MinorHeal,
            21..=30 => Action::Heal,
            31..=40 => Action::MajorHeal,
            _ => Action::GreaterHeal,
        },
        SpellType::Kindness => match creature_level {
            1..=10 => Action::LesserKindness,
            11..=20 => Action::MinorKindness,
            21..=30 => Action::Kindness,
            31..=40 => Action::MajorKindness,
            _ => Action::GreaterKindness,
        },
        SpellType::Mesmerise => match creature_level {
            1..=10 => Action::LesserMesmerise,
            11..=20 => Action::MinorMesmerise,
            21..=30 => Action::Mesmerise,
            31..=40 => Action::MajorMesmerise,
            _ => Action::GreaterMesmerise,
        },
        SpellType::Mobility => match creature_level {
            1..=10 => Action::LesserMobility,
            11..=20 => Action::MinorMobility,
            21..=30 => Action::Mobility,
            31..=40 => Action::MajorMobility,
            _ => Action::GreaterMobility,
        },
        SpellType::Pacify => match creature_level {
            1..=10 => Action::LesserPacify,
            11..=20 => Action::MinorPacify,
            21..=30 => Action::Pacify,
            31..=40 => Action::MajorPacify,
            _ => Action::GreaterPacify,
        },
        SpellType::Poison => match creature_level {
            1..=10 => Action::LesserPoison,
            11..=20 => Action::MinorPoison,
            21..=30 => Action::Poison,
            31..=40 => Action::MajorPoison,
            _ => Action::GreaterPoison,
        },
        SpellType::Recover => match creature_level {
            1..=10 => Action::LesserRecover,
            11..=20 => Action::MinorRecover,
            21..=30 => Action::Recover,
            31..=40 => Action::MajorRecover,
            _ => Action::GreaterRecover,
        },
        SpellType::Reflection => match creature_level {
            1..=10 => Action::LesserReflection,
            11..=20 => Action::MinorReflection,
            21..=30 => Action::Reflection,
            31..=40 => Action::MajorReflection,
            _ => Action::GreaterReflection,
        },
        SpellType::Remember => match creature_level {
            1..=10 => Action::LesserRemember,
            11..=20 => Action::MinorRemember,
            21..=30 => Action::Remember,
            31..=40 => Action::MajorRemember,
            _ => Action::GreaterRemember,
        },
        SpellType::_Resurrect => match creature_level {
            1..=10 => Action::LesserResurrect,
            11..=20 => Action::MinorResurrect,
            21..=30 => Action::Resurrect,
            31..=40 => Action::MajorResurrect,
            _ => Action::GreaterResurrect,
        },
        SpellType::_Root => match creature_level {
            1..=10 => Action::LesserRoot,
            11..=20 => Action::MinorRoot,
            21..=30 => Action::Root,
            31..=40 => Action::MajorRoot,
            _ => Action::GreaterRoot,
        },
        SpellType::Serum => match creature_level {
            1..=10 => Action::LesserSerum,
            11..=20 => Action::MinorSerum,
            21..=30 => Action::Serum,
            31..=40 => Action::MajorSerum,
            _ => Action::GreaterSerum,
        },
        SpellType::Stun => match creature_level {
            1..=10 => Action::LesserStun,
            11..=20 => Action::MinorStun,
            21..=30 => Action::Stun,
            31..=40 => Action::MajorStun,
            _ => Action::GreaterStun,
        },
        SpellType::Pervade => match creature_level {
            1..=10 => Action::LesserPervade,
            11..=20 => Action::MinorPervade,
            21..=30 => Action::Pervade,
            31..=40 => Action::MajorPervade,
            _ => Action::GreaterPervade,
        },
        SpellType::Venom => match creature_level {
            1..=10 => Action::LesserVenom,
            11..=20 => Action::MinorVenom,
            21..=30 => Action::Venom,
            31..=40 => Action::MajorVenom,
            _ => Action::GreaterVenom,
        },
    }
}
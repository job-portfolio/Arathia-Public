use crate::Action;

use serde::{Serialize, Deserialize};
use std::fs::File;
use std::path::Path;

#[derive(Serialize,Deserialize, Clone)]
pub struct Hotbar {
    pub slot_1: Action,
    pub slot_2: Action,
    pub slot_3: Action,
    pub slot_4: Action,
    pub slot_5: Action,
    pub slot_6: Action,
    pub slot_7: Action,
    pub slot_8: Action,
    pub slot_9: Action,
    pub slot_10: Action,
    pub slot_11: Action,
    pub slot_12: Action,
    pub slot_13: Action,
    pub slot_14: Action,
    pub slot_15: Action,
    pub slot_16: Action,
    pub slot_17: Action,
    pub slot_18: Action,
    pub slot_19: Action,
    pub slot_20: Action,
    pub slot_21: Action,
    pub slot_22: Action,
    pub slot_23: Action,
    pub slot_24: Action,
    pub slot_25: Action,
    pub slot_26: Action,
    pub slot_27: Action,
    pub slot_28: Action,
    pub slot_29: Action,
    pub slot_30: Action,
}

pub fn load_new_hotbar_configuration() -> Hotbar {

    let hotbar = Hotbar {

        slot_1: Action::FireTouch,
        slot_2: Action::FireDart,
        slot_3: Action::FireChannel,
        slot_4: Action::Fireball,
        slot_5: Action::Meteor,
        slot_6: Action::LesserPoison,
        slot_7: Action::MinorPoison,
        slot_8: Action::Poison,
        slot_9: Action::MajorPoison,
        slot_10: Action::GreaterPoison,
        slot_11: Action::LesserStun,
        slot_12: Action::MinorStun,
        slot_13: Action::Stun,
        slot_14: Action::MajorStun,
        slot_15: Action::GreaterStun,
        slot_16: Action::LesserHeal,
        slot_17: Action::MinorHeal,
        slot_18: Action::Heal,
        slot_19: Action::MajorHeal,
        slot_20: Action::GreaterHeal,
        slot_21: Action::LesserReflection,
        slot_22: Action::MinorReflection,
        slot_23: Action::Reflection,
        slot_24: Action::MajorReflection,
        slot_25: Action::GreaterReflection,
        slot_26: Action::LesserCure,
        slot_27: Action::MinorCure,
        slot_28: Action::Cure,
        slot_29: Action::MajorCure,
        slot_30: Action::GreaterCure,
    };

    save_hotbar_configuration(hotbar.clone());

    hotbar
}

pub fn save_hotbar_configuration(hotbar_conf: Hotbar){
    
    let filepath = "/Users/silent/Documents/Github/Arathia/Arathia/assets/save/hotbar-conf.json";
    ::serde_json::to_writer(&File::create(filepath).unwrap(), &hotbar_conf).unwrap();
}

pub fn load_saved_hotbar_configuration(file_path: &str) -> Hotbar {
    let json_file_path = Path::new(file_path);
    let file = File::open(json_file_path).expect("Unable to open hotbar-conf, file was not found");
    let result = serde_json::from_reader(file);

    match result {
        Ok(conf) => conf,
        Err(e) => {
            println!("load_saved_hotbar_configuration was unable to open {}, so load_new_hotbar_configuration() was passed. |traceback| {}", file_path, e);
            load_new_hotbar_configuration()
        }
    }
}


pub fn set_new_action_to_hotbar(hotbar_index: u32, action: Action) {

    let mut hotbar_conf = load_saved_hotbar_configuration("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/hotbar-conf.json");

    match hotbar_index {
        1 => hotbar_conf.slot_1 = action,
        2 => hotbar_conf.slot_2 = action,
        3 => hotbar_conf.slot_3 = action,
        4 => hotbar_conf.slot_4 = action,
        5 => hotbar_conf.slot_5 = action,
        6 => hotbar_conf.slot_6 = action,
        7 => hotbar_conf.slot_7 = action,
        8 => hotbar_conf.slot_8 = action,
        9 => hotbar_conf.slot_9 = action,
        10 => hotbar_conf.slot_10 = action,
        11 => hotbar_conf.slot_11 = action,
        12 => hotbar_conf.slot_12 = action,
        13 => hotbar_conf.slot_13 = action,
        14 => hotbar_conf.slot_14 = action,
        15 => hotbar_conf.slot_15 = action,
        16 => hotbar_conf.slot_16 = action,
        17 => hotbar_conf.slot_17 = action,
        18 => hotbar_conf.slot_18 = action,
        19 => hotbar_conf.slot_19 = action,
        20 => hotbar_conf.slot_20 = action,
        21 => hotbar_conf.slot_21 = action,
        22 => hotbar_conf.slot_22 = action,
        23 => hotbar_conf.slot_23 = action,
        24 => hotbar_conf.slot_24 = action,
        25 => hotbar_conf.slot_25 = action,
        26 => hotbar_conf.slot_26 = action,
        27 => hotbar_conf.slot_27 = action,
        28 => hotbar_conf.slot_28 = action,
        29 => hotbar_conf.slot_29 = action,
        30 => hotbar_conf.slot_30 = action,
        _ => {},
    }

    save_hotbar_configuration(hotbar_conf);
}
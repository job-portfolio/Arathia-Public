
use serde::{Serialize, Deserialize};
use std::fs::File;

#[derive(Serialize, Deserialize)]
pub struct SummonsBook {
    enemy001: bool,
    enemy002: bool,
    enemy003: bool,
    enemy004: bool,
    enemy005: bool,
    enemy006: bool,
    enemy007: bool,
    enemy008: bool,
}

impl SummonsBook {
    pub fn save_summonsbook(&self) {
        let filepath = "/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Summons-Book.json";
        ::serde_json::to_writer(&File::create(filepath).unwrap(), self).unwrap();
    }
}


// function used to create a static variable in main.rs
pub const fn _new_summonsbook() -> SummonsBook {
    SummonsBook {
        enemy001: true,
        enemy002: false,
        enemy003: false,
        enemy004: false,
        enemy005: false,
        enemy006: false,
        enemy007: false,
        enemy008: false,
    }
}

impl Default for SummonsBook {
    fn default() -> SummonsBook {
        SummonsBook {
            enemy001: true,
            enemy002: false,
            enemy003: false,
            enemy004: false,
            enemy005: false,
            enemy006: false,
            enemy007: false,
            enemy008: false,
        }
    }
}

impl SummonsBook {
    pub fn get_enemy001(&self) -> bool {
        self.enemy001
    }
    pub fn get_enemy002(&self) -> bool {
        self.enemy002
    }
    pub fn get_enemy003(&self) -> bool {
        self.enemy003
    }
    pub fn get_enemy004(&self) -> bool {
        self.enemy004
    }
    pub fn get_enemy005(&self) -> bool {
        self.enemy005
    }
    pub fn get_enemy006(&self) -> bool {
        self.enemy006
    }
    pub fn get_enemy007(&self) -> bool {
        self.enemy007
    }
    pub fn get_enemy008(&self) -> bool {
        self.enemy008
    }
}

impl SummonsBook {
    pub fn set_enemy001(& mut self) {
        self.enemy001 = true
    }
    pub fn set_enemy002(& mut self) {
        self.enemy002 = true
    }
    pub fn set_enemy003(& mut self) {
        self.enemy003 = true
    }
    pub fn set_enemy004(& mut self) {
        self.enemy004 = true
    }
    pub fn set_enemy005(& mut self) {
        self.enemy005 = true
    }
    pub fn set_enemy006(& mut self) {
        self.enemy006 = true
    }
    pub fn set_enemy007(& mut self) {
        self.enemy007 = true
    }
    pub fn set_enemy008(& mut self) {
        self.enemy008 = true
    }
}


impl SummonsBook {
    pub fn summon_learnt_item_check(&self, item_name: &str) -> bool {

        match item_name {
            "001" => self.get_enemy001(),
            "002" => self.get_enemy002(),
            "003" => self.get_enemy003(),
            "004" => self.get_enemy004(),
            "005" => self.get_enemy005(),
            "006" => self.get_enemy006(),
            "007" => self.get_enemy007(),
            "008" => self.get_enemy008(),

            _ => {
                println!("Summon not found in summons.rs/summon_learnt_item_check");
                return true
            }
        }
    }
}
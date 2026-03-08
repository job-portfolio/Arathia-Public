
use std::path::Path;
use std::fs::File;
use std::collections::HashMap;

use crate::character::Player;
use crate::Action;
use crate::items::Item;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::spellbook::SpellBook;
use crate::runebook::RuneBook;
use crate::summons::SummonsBook;
use crate::ui::rewards::rewards_logic::Experience;
use crate::load;
use crate::constants::keyboard;
use crate::constants::keyboard::LocalKeyCode;
use crate::constants::hotbar;
use crate::constants::hotbar::Hotbar;

use crate::ui::battle::windows::player_sprites::CharacterType;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;

use crate::PLAYER_ONE_SPELLBOOK;
use crate::PLAYER_TWO_SPELLBOOK;
use crate::PLAYER_THREE_SPELLBOOK;

use crate::PLAYER_ONE_RUNEBOOK;
use crate::PLAYER_TWO_RUNEBOOK;
use crate::PLAYER_THREE_RUNEBOOK;



// -----------------------------
// Loaders: Load new files

pub fn load_new_game() {

    unsafe {
        PLAYER_ONE.name = String::from("Player-1");
        PLAYER_TWO.name = String::from("Player-2");
        PLAYER_THREE.name = String::from("Player-3");

        PLAYER_ONE.character_type = CharacterType::Player1;
        PLAYER_TWO.character_type = CharacterType::Player2;
        PLAYER_THREE.character_type = CharacterType::Player3;

        PLAYER_ONE.recalculate_stats();
        PLAYER_TWO.recalculate_stats();
        PLAYER_THREE.recalculate_stats();

        PLAYER_ONE.save_player(PLAYER_ONE.name.as_str());
        PLAYER_TWO.save_player(PLAYER_TWO.name.as_str());
        PLAYER_THREE.save_player(PLAYER_THREE.name.as_str());

        PLAYER_ONE_RUNEBOOK.set_lesser_heavy_blow();
        PLAYER_TWO_SPELLBOOK.set_fire_touch();
        PLAYER_THREE_SPELLBOOK.set_lesser_poison();

        PLAYER_ONE_SPELLBOOK.save_spellbook(PLAYER_ONE.name.as_str());
        PLAYER_TWO_SPELLBOOK.save_spellbook(PLAYER_TWO.name.as_str());
        PLAYER_THREE_SPELLBOOK.save_spellbook(PLAYER_THREE.name.as_str());

        PLAYER_ONE_RUNEBOOK.save_runebook(PLAYER_ONE.name.as_str());
        PLAYER_TWO_RUNEBOOK.save_runebook(PLAYER_TWO.name.as_str());
        PLAYER_THREE_RUNEBOOK.save_runebook(PLAYER_THREE.name.as_str());
    }

    let inventory: Inventory = load::_load_new_inventory();
    let summonsbook: SummonsBook = load::_load_new_summonsbook();

    inventory.save_inventory();
    summonsbook.save_summonsbook();

    let keyboard_conf: HashMap<LocalKeyCode, Action> = keyboard::load_new_keyboard_configuration();
    let hotbar_conf: Hotbar = hotbar::load_new_hotbar_configuration();

    keyboard::save_keyboard_configuration(keyboard_conf);
    hotbar::save_hotbar_configuration(hotbar_conf);

}



pub fn _load_new_player(player_name: &str) -> Player {
   
    let mut player = Player::default();
    
    player.name = player_name.to_string();

    player
}

pub fn _load_new_inventory() -> Inventory {
    Inventory::default()
}

pub fn _load_new_spellbook() -> SpellBook {
    SpellBook::default()
}

pub fn _load_new_summonsbook() -> SummonsBook {
    SummonsBook::default()
}

pub fn _load_new_runebook() -> RuneBook {
    RuneBook::default()
}


// -----------------------------
// Loaders: Load pre-made files

pub fn load_creature_spellbook() -> SpellBook {
    SpellBook::generate_creature_spellbook()
}

pub fn load_creature_runebook() -> RuneBook {
    RuneBook::generate_creature_runebook()
}



// -----------------------------
// Loaders: Load saved files

pub fn load_saved_game() {
    unsafe {
        PLAYER_ONE = load::load_saved_player("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Player-1.json");
        PLAYER_TWO = load::load_saved_player("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Player-2.json");
        PLAYER_THREE = load::load_saved_player("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Player-3.json");

        PLAYER_ONE_SPELLBOOK = load::_load_saved_spellbook("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Spell-Book-Player-1.json");
        PLAYER_TWO_SPELLBOOK = load::_load_saved_spellbook("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Spell-Book-Player-2.json");
        PLAYER_THREE_SPELLBOOK = load::_load_saved_spellbook("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Spell-Book-Player-3.json");

        PLAYER_ONE_RUNEBOOK = load::_load_saved_runebook("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Rune-Book-Player-1.json");
        PLAYER_TWO_RUNEBOOK = load::_load_saved_runebook("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Rune-Book-Player-2.json");
        PLAYER_THREE_RUNEBOOK = load::_load_saved_runebook("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Rune-Book-Player-3.json");
    }

    let _inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");
    let _summonsbook: SummonsBook = load::load_saved_summonsbook("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Summons-Book.json");

    let _keyboard_conf: HashMap<LocalKeyCode, Action> = keyboard::load_saved_keyboard_configuration("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/keyboard-conf.json");
    let _hotbar_conf: Hotbar = hotbar::load_saved_hotbar_configuration("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/hotbar-conf.json");
}

pub fn load_saved_player(file_path: &str) -> Player {
    let json_file_path = Path::new(file_path);
    let file = File::open(json_file_path).expect("Unable to open Player json, file was not found");
    let result = serde_json::from_reader(file);

    match result {
        Ok(player) => player,
        Err(e) => {
            println!("load_saved_player was unable to open {}, so Player::default() was passed. |traceback| {}", file_path, e);
            Player::default()
        }
    }
}

pub fn load_saved_inventory(file_path: &str) -> Inventory {
    let json_file_path = Path::new(file_path);
    let file = File::open(json_file_path).expect("Unable to open Inventory json, file was not found");
    let result = serde_json::from_reader(file);

    match result {
        Ok(inventory) => inventory,
        Err(e) => {
            println!("load_saved_inventory was unable to open {}, so Inventory::new() was passed. |traceback| {}", file_path, e);
            Inventory::default()
        }
    }
}


pub fn _load_saved_spellbook(file_path: &str) -> SpellBook {
    let json_file_path = Path::new(file_path);
    let file = File::open(json_file_path).expect("Unable to open SpellBook json, file was not found");
    let result = serde_json::from_reader(file);

    match result {
        Ok(spellbook) => spellbook,
        Err(e) => {
            println!("load_saved_spellbook was unable to open {}, so SpellBook::default() was passed. |traceback| {}", file_path, e);
            SpellBook::default()
        }
    }
}

pub fn _load_saved_runebook(file_path: &str) -> RuneBook {
    let json_file_path = Path::new(file_path);
    let file = File::open(json_file_path).expect("Unable to open RuneBook json, file was not found");
    let result = serde_json::from_reader(file);

    match result {
        Ok(runebook) => runebook,
        Err(e) => {
            println!("load_saved_runebook was unable to open {}, so RuneBook::default() was passed. |traceback| {}", file_path, e);
            RuneBook::default()
        }
    }
}

pub fn load_saved_summonsbook(file_path: &str) -> SummonsBook {
    let json_file_path = Path::new(file_path);
    let file = File::open(json_file_path).expect("Unable to open SummonBook json, file was not found");
    let result = serde_json::from_reader(file);

    match result {
        Ok(summonsbook) => summonsbook,
        Err(e) => {
            println!("load_saved_summonsbook was unable to open {}, so SummonsBook::default() was passed. |traceback| {}", file_path, e);
            SummonsBook::default()
        }
    }
}
// -----------------------------



pub fn load_item(file_path: &str) -> Item {
    // println!("FILEPATH: {}", file_path);
    let json_file_path = Path::new(file_path);
    
    let file = File::open(json_file_path).expect("Unable to open Item json, file was not found");
    let result = serde_json::from_reader(file);

    match result {
        Ok(item) => item,
        Err(e) => {
            println!("load_item was unable to open {}, so Item::empty_item() was passed. |traceback| {}", file_path, e);
            Item::empty_item()
        }
    }
}


pub fn load_state_experience(file_path: &str) -> Experience {
    let json_file_path = Path::new(file_path);
    let file = File::open(json_file_path).expect("Unable to open Experience json, file was not found");
    let result = serde_json::from_reader(file);

    match result {
        Ok(experience) => experience,
        Err(e) => {
            println!("load_state_experience was unable to open {}, so Experience::default() was passed. |traceback| {}", file_path, e);
            Experience::default()
        }
    }
}

pub fn load_drops(file_path: &str) -> Inventory {
    let json_file_path = Path::new(file_path);
    let file = File::open(json_file_path).expect("Unable to open Drops json, file was not found");
    let result = serde_json::from_reader(file);

    match result {
        Ok(drops) => drops,
        Err(e) => {
            println!("load_drops was unable to open {}, so Inventory::default() was passed. |traceback| {}", file_path, e);
            Inventory::default()
        }
    }
}
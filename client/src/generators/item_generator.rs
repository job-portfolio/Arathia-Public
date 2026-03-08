use std::fs::File;

use crate::constants::item::OldItem;
use crate::items::Item;
use crate::constants::item;

pub fn _save_item(item: &Item, file_path: &str) {
    // let filepath = "/Users/silent/Documents/Github/Arathia/Arathia/assets/save/".to_owned() + file_name + ".json";
    ::serde_json::to_writer(&File::create(file_path).unwrap(), item).unwrap();
}

pub fn _update_items(item_store: Vec<OldItem>) {
    
    for item in item_store {

        let file_path = item::_get_file_path(item.clone());

        let (item_type, slot_type) = item::_get_slot_item_type(item.clone());

        let new_item = Item {
            name: item.name,
            symbol: item.symbol,
            description: item.description,
            image: item.image,
            
            slot: slot_type,
            item_type: item_type,
            quantity: item.quantity,
            
            level: item.level,
            experience: item.experience,
            proc: item.proc,
    
            // battle stats
            physical_attack: item.physical_attack,
            physical_defence: item.physical_defence,
            magical_attack: item.magical_attack,
            magical_defence: item.magical_defence,
    
            // base stats
            health: item.health,
            mana: item.mana,
            stamina: item.stamina,
        
            // recovery stats
            vitality: item.vitality,
            wisdom: item.wisdom,
            endurance: item.endurance,
        
            // hit chance stats
            accuracy: item.accuracy,
            magery: item.magery,
        
            // miss chance stats
            evasion: item.evasion,
            resist: item.resist,
            
            // skills
            blacksmithing: item.blacksmithing,
            alchemy: item.alchemy,
            spellcrafting: item.spellcrafting,
            runecarving: item.runecarving,
    
            turns: item.turns,
        };

        _save_item(&new_item, file_path.as_str());
    }
}
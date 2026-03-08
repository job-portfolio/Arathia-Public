use serde::{Serialize, Deserialize};
use colored::Colorize;
use rand::Rng;
use bevy::prelude::Component;

use crate::character::Player;


#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq, Hash)]
pub enum Equipment {
    Item {item: Item},
    None,
}

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq, Hash)]
pub enum SlotType {
    LeftHand,
    RightHand,
    Head,
    Chest,
    Hands,
    Legs,
    Feet,
    // Ring,
    Finger,
    // Necklace,
    Neck,
    Belt,
    // Trinket,
    Accessory,
    Unequippable
}

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq, Hash)]
pub enum ItemType {
    Weapon,
    Armour,
    Offhand,
    Scroll,
    Rune,
    Tablet,
    Potion,
    Resource,
    Unspecified
}


#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, Hash, Component)]
pub struct Item {
    pub name: String,
    pub symbol: String,
    pub description: String,
    pub image: String,

    pub slot: SlotType,
    pub item_type: ItemType,
    pub quantity: u32,
    
    pub level: u8,
    pub experience: u32,
    pub proc: String,

    // battle stats
    pub physical_attack: u32,
    pub physical_defence: u32,
    pub magical_attack: u32,
    pub magical_defence: u32,

    // base stats
    pub health: u32,
    pub mana: u32,
    pub stamina: u32,

    // recovery stats
    pub vitality: u32,
    pub wisdom: u32,
    pub endurance: u32,

    // hit chance stats
    pub accuracy: u16,
    pub magery: u16,

    // miss chance stats
    pub evasion: u16,
    pub resist: u16,
    
    // Skills - these have levels
    pub blacksmithing: u16,
    pub alchemy: u16,
    pub spellcrafting: u16,
    pub runecarving: u16,

    pub turns: u8,
}

pub fn convert_item_slot_to_string(item: &Item) -> String {

    match item.slot {
        SlotType::LeftHand => "left_hand".to_string(),
        SlotType::RightHand => "right_hand".to_string(),
        SlotType::Head => "head".to_string(),
        SlotType::Chest => "chest".to_string(),
        SlotType::Hands => "hands".to_string(),
        SlotType::Legs => "legs".to_string(),
        SlotType::Feet => "feet".to_string(),
        SlotType::Finger => "ring".to_string(),
        SlotType::Neck => "necklace".to_string(),
        SlotType::Belt => "belt".to_string(),
        SlotType::Accessory => "trinket".to_string(),
        SlotType::Unequippable => "unequippable".to_string()
    }
}

impl Item {

    pub fn equip_item_ui(&self, mut player: &mut Player) {

        // ensure only weapons, armour and offhand items can be equipped
        if self.slot == SlotType::Unequippable {
            // NOTIFY THE USER: "The selected item is not equippable."
            println!("The selected item is not equippable.");
            return
        }

        println!("{} equipped {} to {:?}", player.name.purple(), self.name.purple(), convert_item_slot_to_string(&self).purple());

        let item_slot: SlotType = self.slot.clone();

        match item_slot {
            SlotType::LeftHand => {
                player.left_hand = Equipment::Item {item: self.clone()};
            }
            SlotType::RightHand => {
                player.right_hand = Equipment::Item {item: self.clone()};
            }
            SlotType::Head => {
                player.head = Equipment::Item {item: self.clone()};
            }
            SlotType::Chest => {
                player.chest = Equipment::Item {item: self.clone()};
            }
            SlotType::Hands => {
                player.hands = Equipment::Item {item: self.clone()};
            }
            SlotType::Legs => {
                player.legs = Equipment::Item {item: self.clone()};
            }
            SlotType::Feet => {
                player.feet = Equipment::Item {item: self.clone()};
            }
            SlotType::Finger => {
                player.ring = Equipment::Item {item: self.clone()};
            }
            SlotType::Neck => {
                player.necklace = Equipment::Item {item: self.clone()};
            }
            SlotType::Belt => {
                player.belt = Equipment::Item {item: self.clone()};
            }
            SlotType::Accessory => {
                player.trinket = Equipment::Item {item: self.clone()};
            }
            _ => ()
        }
        player.recalculate_stats();

        player.save_player(player.name.as_str());

        // let item_slot = self.slot.as_str();

        // println!("{} equipped {} to {}", player.name.purple(), self.name.purple(), item_slot.purple());

        // match item_slot {
        //     "left_hand" => {
        //         player.left_hand = Equipment::Item {item: self.clone()};
        //     }
        //     "right_hand" => {
        //         player.right_hand = Equipment::Item {item: self.clone()};
        //     }
        //     "head" => {
        //         player.head = Equipment::Item {item: self.clone()};
        //     }
        //     "chest" => {
        //         player.chest = Equipment::Item {item: self.clone()};
        //     }
        //     "hands" => {
        //         player.hands = Equipment::Item {item: self.clone()};
        //     }
        //     "legs" => {
        //         player.legs = Equipment::Item {item: self.clone()};
        //     }
        //     "feet" => {
        //         player.feet = Equipment::Item {item: self.clone()};
        //     }
        //     "ring" => {
        //         player.ring = Equipment::Item {item: self.clone()};
        //     }
        //     "necklace" => {
        //         player.necklace = Equipment::Item {item: self.clone()};
        //     }
        //     "belt" => {
        //         player.belt = Equipment::Item {item: self.clone()};
        //     }
        //     "trinket" => {
        //         player.trinket = Equipment::Item {item: self.clone()};
        //     }
        //     _ => ()
        // }
        // player.recalculate_stats();

        // player.save_player(player.name.as_str());
          
    }
}

impl Item {
    pub fn empty_item() -> Item {
        Item {
            name: String::from("Empty"),
            symbol: String::from(""),
            description: String::from(""),
            image: String::from(""),
            
            slot: SlotType::Unequippable,
            item_type: ItemType::Unspecified,
            quantity: 0,
            
            level: 0,
            experience: 0,
            proc: String::from(""),

            // battle stats
            physical_attack: 0,
            physical_defence: 0,
            magical_attack: 0,
            magical_defence: 0,

            // base stats
            health: 0,
            mana: 0,
            stamina: 0,
        
            // recovery stats
            vitality: 0,
            wisdom: 0,
            endurance: 0,
        
            // hit chance stats
            accuracy: 0,
            magery: 0,
        
            // miss chance stats
            evasion: 0,
            resist: 0,
            
            // skills
            blacksmithing: 0,
            alchemy: 0,
            spellcrafting: 0,
            runecarving: 0,

            turns: 0,
        }
    }
}

pub fn stat_modification(mut item: Item) -> Item {

    item.health -= rand::thread_rng().gen_range(0..=item.health);
    item.mana -= rand::thread_rng().gen_range(0..=item.mana);
    item.stamina -= rand::thread_rng().gen_range(0..=item.stamina);

    item.physical_attack -= rand::thread_rng().gen_range(0..=item.physical_attack);
    item.physical_defence -= rand::thread_rng().gen_range(0..=item.physical_defence);
    item.magical_attack -= rand::thread_rng().gen_range(0..=item.magical_attack);
    item.magical_defence -= rand::thread_rng().gen_range(0..=item.magical_defence);
    item.resist -= rand::thread_rng().gen_range(0..=item.resist);

    item.vitality -= rand::thread_rng().gen_range(0..=item.vitality);
    item.wisdom -= rand::thread_rng().gen_range(0..=item.wisdom);
    item.endurance -= rand::thread_rng().gen_range(0..=item.endurance);

    item.accuracy -= rand::thread_rng().gen_range(0..=item.accuracy);
    item.magery -= rand::thread_rng().gen_range(0..=item.magery);
    item.evasion -= rand::thread_rng().gen_range(0..=item.evasion);
    
    item.blacksmithing -= rand::thread_rng().gen_range(0..=item.blacksmithing);
    item.alchemy -= rand::thread_rng().gen_range(0..=item.alchemy);
    item.spellcrafting -= rand::thread_rng().gen_range(0..=item.spellcrafting);
    item.runecarving -= rand::thread_rng().gen_range(0..=item.runecarving);

    item
}

pub fn get_item_tier(item: &Item) -> u32 {
    
    match item.name.as_str() {

        // sword
        "Wooden Sword" => 1,
        "Bronze Sword" => 2,
        "Iron Sword" => 3,
        "Gold Sword" => 4,
        "Dragonscale Sword" => 5,

        // staff
        "Wooden Staff" => 1,
        "Bronze Staff" => 2,
        "Iron Staff" => 3,
        "Gold Staff" => 4,
        "Dragonscale Staff" => 5,
        
        // shields
        "Wooden Shield" => 1,
        "Bronze Shield" => 2,
        "Iron Shield" => 3,
        "Gold Shield" => 4,
        "Dragonscale Shield" => 5,

        // axes
        "Wooden Axe" => 1,
        "Bronze Axe" => 2,
        "Iron Axe" => 3,
        "Gold Axe" => 4,
        "Dragonscale Axe" => 5,

        // totems
        "Wooden Totem" => 1,
        "Bronze Totem" => 2,
        "Iron Totem" => 3,
        "Gold Totem" => 4,
        "Dragonscale Totem" => 5,
        
        // warrior armour
        "Ripped Belt" => 1,
        "Ripped Gloves" => 1,
        "Ripped Helmet" => 1,
        "Ripped Leggings" => 1,
        "Ripped Necklace" => 1,
        "Ripped Ring" => 1,
        "Ripped Boots" => 1,
        "Ripped Trinket" => 1,
        "Ripped Tunic" => 1,
        
        "Leather Belt" => 2,
        "Leather Gloves" => 2,
        "Leather Helmet" => 2,
        "Leather Leggings" => 2,
        "Leather Necklace" => 2,
        "Leather Ring" => 2,
        "Leather Boots" => 2,
        "Leather Trinket" => 2,
        "Leather Tunic" => 2,
        
        "Chainmail Belt" => 3,
        "Chainmail Gloves" => 3,
        "Chainmail Helmet" => 3,
        "Chainmail Leggings" => 3,
        "Chainmail Necklace" => 3,
        "Chainmail Ring" => 3,
        "Chainmail Boots" => 3,
        "Chainmail Trinket" => 3,
        "Chainmail Tunic" => 3,
        
        "Plate Belt" => 4,
        "Plate Gloves" => 4,
        "Plate Helmet" => 4,
        "Plate Leggings" => 4,
        "Plate Necklace" => 4,
        "Plate Ring" => 4,
        "Plate Boots" => 4,
        "Plate Trinket" => 4,
        "Plate Tunic" => 4,
        
        "Dragonscale Belt" => 5,
        "Dragonscale Gloves" => 5,
        "Dragonscale Helmet" => 5,
        "Dragonscale Leggings" => 5,
        "Dragonscale Necklace" => 5,
        "Dragonscale Ring" => 5,
        "Dragonscale Boots" => 5,
        "Dragonscale Trinket" => 5,
        "Dragonscale Tunic" => 5,

        // caster armour
        "Cloth Belt" => 1,
        "Cloth Gloves" => 1,
        "Cloth Helmet" => 1,
        "Cloth Leggings" => 1,
        "Cloth Necklace" => 1,
        "Cloth Ring" => 1,
        "Cloth Boots" => 1,
        "Cloth Trinket" => 1,
        "Cloth Tunic" => 1,
        
        "Satin Belt" => 2,
        "Satin Gloves" => 2,
        "Satin Helmet" => 2,
        "Satin Leggings" => 2,
        "Satin Necklace" => 2,
        "Satin Ring" => 2,
        "Satin Boots" => 2,
        "Satin Trinket" => 2,
        "Satin Tunic" => 2,
        
        "Silk Belt" => 3,
        "Silk Gloves" => 3,
        "Silk Helmet" => 3,
        "Silk Leggings" => 3,
        "Silk Necklace" => 3,
        "Silk Ring" => 3,
        "Silk Boots" => 3,
        "Silk Trinket" => 3,
        "Silk Tunic" => 3,
        
        "Feather Belt" => 4,
        "Feather Gloves" => 4,
        "Feather Helmet" => 4,
        "Feather Leggings" => 4,
        "Feather Necklace" => 4,
        "Feather Ring" => 4,
        "Feather Boots" => 4,
        "Feather Trinket" => 4,
        "Feather Tunic" => 4,
        
        "Dragonskin Belt" => 5,
        "Dragonskin Gloves" => 5,
        "Dragonskin Helmet" => 5,
        "Dragonskin Leggings" => 5,
        "Dragonskin Necklace" => 5,
        "Dragonskin Ring" => 5,
        "Dragonskin Boots" => 5,
        "Dragonskin Trinket" => 5,
        "Dragonskin Tunic" => 5,

        _ => {
            println!("No Tier has been set for the item in items.rs/get_item_tier()");
            0
        }
    }
}
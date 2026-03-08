use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::fs::File;

use crate::items::Item;
use crate::items::ItemType;
use crate::ui::crafting::crafting_logic::CraftingRequirements;
use crate::ui::rewards::rewards_logic::Reward;
use crate::character::Player;


#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Resources {
    cloth: u32,
    silk: u32,
    wood: u32,
    leather: u32,
    bronze: u32,
    iron: u32,
    gold: u32,
    dragonscale: u32,

    amethyst: u32,
    jasper: u32,
    lapis_lazuli: u32,
    obsidian: u32,
    peridot: u32,
    quartz: u32,
    sapphire: u32,
    tigers_eye: u32,

    bayleaf: u32,
    chickweed: u32,
    mugwort: u32,
    sage: u32,
    senna: u32,
    thistle: u32,
    willow: u32,
    yarrow: u32,

    aquatic: u32,
    beast: u32,
    dark: u32,
    demon: u32,
    dragon: u32,
    elemental: u32,
    humanoid: u32,
    undead: u32
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Potions {
    lesser_damage: u32,
    minor_damage: u32,
    damage: u32,
    major_damage: u32,
    greater_damage: u32,

    lesser_defence: u32,
    minor_defence: u32,
    defence: u32,
    major_defence: u32,
    greater_defence: u32,

    lesser_health: u32,
    minor_health: u32,
    health: u32,
    major_health: u32,
    greater_health: u32,

    lesser_magic_defence: u32,
    minor_magic_defence: u32,
    magic_defence: u32,
    major_magic_defence: u32,
    greater_magic_defence: u32,

    lesser_mana: u32,
    minor_mana: u32,
    mana: u32,
    major_mana: u32,
    greater_mana: u32,

    lesser_stamina: u32,
    minor_stamina: u32,
    stamina: u32,
    major_stamina: u32,
    greater_stamina: u32,
}


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Inventory {
    pub inventory: HashMap<u32,Item>,
    resources: Resources,
    potions: Potions,
    coin: u32
}


// // function used to create a static variable in main.rs
// pub const fn _new_inventory() -> Inventory {

//     Inventory {
//         inventory: HashMap::new(),
//         resources: Resources {
//             cloth: 100,
//             silk: 100,
//             wood: 100,
//             leather: 100,
//             bronze: 100,
//             iron: 100,
//             gold: 100,
//             dragonscale: 100,

//             amethyst: 100,
//             jasper: 100,
//             lapis_lazuli: 100,
//             obsidian: 100,
//             peridot: 100,
//             quartz: 100,
//             sapphire: 100,
//             tigers_eye: 100,

//             bayleaf: 100,
//             chickweed: 100,
//             mugwort: 100,
//             sage: 100,
//             senna: 100,
//             thistle: 100,
//             willow: 100,
//             yarrow: 100,

//             aquatic: 100,
//             beast: 100,
//             dark: 100,
//             demon: 100,
//             dragon: 100,
//             elemental: 100,
//             humanoid: 100,
//             undead: 100
//         },
//         potions: Potions {
//             lesser_damage: 0,
//             minor_damage: 0,
//             damage: 0,
//             major_damage: 0,
//             greater_damage: 0,
        
//             lesser_defence: 0,
//             minor_defence: 0,
//             defence: 0,
//             major_defence: 0,
//             greater_defence: 0,
        
//             lesser_health: 0,
//             minor_health: 0,
//             health: 0,
//             major_health: 0,
//             greater_health: 0,
        
//             lesser_magic_defence: 0,
//             minor_magic_defence: 0,
//             magic_defence: 0,
//             major_magic_defence: 0,
//             greater_magic_defence: 0,
        
//             lesser_mana: 0,
//             minor_mana: 0,
//             mana: 0,
//             major_mana: 0,
//             greater_mana: 0,
        
//             lesser_stamina: 0,
//             minor_stamina: 0,
//             stamina: 0,
//             major_stamina: 0,
//             greater_stamina: 0,
//         },
//         coin: 0,
//     }
// }

impl Default for Inventory {

    fn default() -> Inventory {
        Inventory {
            inventory: HashMap::new(),
            resources: Resources {
                cloth: 99,
                silk: 99,
                wood: 99,
                leather: 99,
                bronze: 99,
                iron: 99,
                gold: 99,
                dragonscale: 99,

                amethyst: 99,
                jasper: 99,
                lapis_lazuli: 99,
                obsidian: 99,
                peridot: 99,
                quartz: 99,
                sapphire: 99,
                tigers_eye: 99,

                bayleaf: 99,
                chickweed: 99,
                mugwort: 99,
                sage: 99,
                senna: 99,
                thistle: 99,
                willow: 99,
                yarrow: 99,

                aquatic: 99,
                beast: 99,
                dark: 99,
                demon: 99,
                dragon: 99,
                elemental: 99,
                humanoid: 99,
                undead: 99
            },
            potions: Potions {
                lesser_damage: 0,
                minor_damage: 0,
                damage: 0,
                major_damage: 0,
                greater_damage: 0,
            
                lesser_defence: 0,
                minor_defence: 0,
                defence: 0,
                major_defence: 0,
                greater_defence: 0,
            
                lesser_health: 0,
                minor_health: 0,
                health: 0,
                major_health: 0,
                greater_health: 0,
            
                lesser_magic_defence: 0,
                minor_magic_defence: 0,
                magic_defence: 0,
                major_magic_defence: 0,
                greater_magic_defence: 0,
            
                lesser_mana: 0,
                minor_mana: 0,
                mana: 0,
                major_mana: 0,
                greater_mana: 0,
            
                lesser_stamina: 0,
                minor_stamina: 0,
                stamina: 0,
                major_stamina: 0,
                greater_stamina: 0,
            },
            coin: 99,
        }
    }
}

impl Inventory {
    pub fn save_inventory(&self) {
        let filepath = "/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json";
        ::serde_json::to_writer(&File::create(filepath).unwrap(), self).unwrap();
    }
    pub fn _save_inventory_using_filename(&self, file_name: &str) {
        let filepath = "/Users/silent/Documents/Github/Arathia/Arathia/assets/save/".to_owned() + file_name + ".json";
        ::serde_json::to_writer(&File::create(filepath).unwrap(), self).unwrap();
    }
    pub fn save_drops(&self) {
        let filepath = "/Users/silent/Documents/Github/Arathia/Arathia/client/state/drops-state.json";
        ::serde_json::to_writer(&File::create(filepath).unwrap(), self).unwrap();
    }
}


impl Inventory {
    // materials
    pub fn get_cloth(&self) -> u32 {
        self.resources.cloth
    }
    pub fn get_silk(&self) -> u32 {
        self.resources.silk
    }
    pub fn get_wood(&self) -> u32 {
        self.resources.wood
    }
    pub fn get_leather(&self) -> u32 {
        self.resources.leather
    }
    pub fn get_bronze(&self) -> u32 {
        self.resources.bronze
    }
    pub fn get_iron(&self) -> u32 {
        self.resources.iron
    }
    pub fn get_gold(&self) -> u32 {
        self.resources.gold
    }
    pub fn get_dragonscale(&self) -> u32 {
        self.resources.dragonscale
    }

    // crystals
    pub fn get_amethyst(&self) -> u32 {
        self.resources.amethyst
    }
    pub fn get_jasper(&self) -> u32 {
        self.resources.jasper
    }
    pub fn get_lapis_lazuli(&self) -> u32 {
        self.resources.lapis_lazuli
    }
    pub fn get_obsidian(&self) -> u32 {
        self.resources.obsidian
    }
    pub fn get_peridot(&self) -> u32 {
        self.resources.peridot
    }
    pub fn get_quartz(&self) -> u32 {
        self.resources.quartz
    }
    pub fn get_sapphire(&self) -> u32 {
        self.resources.sapphire
    }
    pub fn get_tigers_eye(&self) -> u32 {
        self.resources.tigers_eye
    }

    // reagents
    pub fn get_bayleaf(&self) -> u32 {
        self.resources.bayleaf
    }
    pub fn get_chickweed(&self) -> u32 {
        self.resources.chickweed
    }
    pub fn get_mugwort(&self) -> u32 {
        self.resources.mugwort
    }
    pub fn get_sage(&self) -> u32 {
        self.resources.sage
    }
    pub fn get_senna(&self) -> u32 {
        self.resources.senna
    }
    pub fn get_thistle(&self) -> u32 {
        self.resources.thistle
    }
    pub fn get_willow(&self) -> u32 {
        self.resources.willow
    }
    pub fn get_yarrow(&self) -> u32 {
        self.resources.yarrow
    }

    // souls
    pub fn get_undead(&self) -> u32 {
        self.resources.undead
    }
    pub fn get_beast(&self) -> u32 {
        self.resources.beast
    }
    pub fn get_humanoid(&self) -> u32 {
        self.resources.humanoid
    }
    pub fn get_elemental(&self) -> u32 {
        self.resources.elemental
    }
    pub fn get_aquatic(&self) -> u32 {
        self.resources.aquatic
    }
    pub fn get_demon(&self) -> u32 {
        self.resources.demon
    }
    pub fn get_dark(&self) -> u32 {
        self.resources.dark
    }
    pub fn get_dragon(&self) -> u32 {
        self.resources.dragon
    }
}

impl Inventory {    
    
    // get potions
    pub fn _get_lesser_damage(&self) -> u32 {
        self.potions.lesser_damage
    }
    pub fn _get_minor_damage(&self) -> u32 {
        self.potions.minor_damage
    }
    pub fn _get_damage(&self) -> u32 {
        self.potions.damage
    }
    pub fn _get_major_damage(&self) -> u32 {
        self.potions.major_damage
    }
    pub fn _get_greater_damage(&self) -> u32 {
        self.potions.greater_damage
    }


    pub fn _get_lesser_defence(&self) -> u32 {
        self.potions.lesser_defence
    }
    pub fn _get_minor_defence(&self) -> u32 {
        self.potions.minor_defence
    }
    pub fn _get_defence(&self) -> u32 {
        self.potions.defence
    }
    pub fn _get_major_defence(&self) -> u32 {
        self.potions.major_defence
    }
    pub fn _get_greater_defence(&self) -> u32 {
        self.potions.greater_defence
    }


    pub fn _get_lesser_health(&self) -> u32 {
        self.potions.lesser_health
    }
    pub fn _get_minor_health(&self) -> u32 {
        self.potions.minor_health
    }
    pub fn _get_health(&self) -> u32 {
        self.potions.health
    }
    pub fn _get_major_health(&self) -> u32 {
        self.potions.major_health
    }
    pub fn _get_greater_health(&self) -> u32 {
        self.potions.greater_health
    }


    pub fn _get_lesser_magic_defence(&self) -> u32 {
        self.potions.lesser_magic_defence
    }
    pub fn _get_minor_magic_defence(&self) -> u32 {
        self.potions.minor_magic_defence
    }
    pub fn _get_magic_defence(&self) -> u32 {
        self.potions.magic_defence
    }
    pub fn _get_major_magic_defence(&self) -> u32 {
        self.potions.major_magic_defence
    }
    pub fn _get_greater_magic_defence(&self) -> u32 {
        self.potions.greater_magic_defence
    }


    pub fn _get_lesser_mana(&self) -> u32 {
        self.potions.lesser_mana
    }
    pub fn _get_minor_mana(&self) -> u32 {
        self.potions.minor_mana
    }
    pub fn _get_mana(&self) -> u32 {
        self.potions.mana
    }
    pub fn _get_major_mana(&self) -> u32 {
        self.potions.major_mana
    }
    pub fn _get_greater_mana(&self) -> u32 {
        self.potions.greater_mana
    }


    pub fn _get_lesser_stamina(&self) -> u32 {
        self.potions.lesser_stamina
    }
    pub fn _get_minor_stamina(&self) -> u32 {
        self.potions.minor_stamina
    }
    pub fn _get_stamina(&self) -> u32 {
        self.potions.stamina
    }
    pub fn _get_major_stamina(&self) -> u32 {
        self.potions.major_stamina
    }
    pub fn _get_greater_stamina(&self) -> u32 {
        self.potions.greater_stamina
    }
}

impl Inventory {
    // materials
    pub fn set_cloth(& mut self, value: u32) {
        self.resources.cloth = value
    }
    pub fn set_silk(& mut self, value: u32) {
        self.resources.silk = value
    }
    pub fn set_wood(& mut self, value: u32) {
        self.resources.wood = value
    }
    pub fn set_leather(& mut self, value: u32) {
        self.resources.leather = value
    }
    pub fn set_bronze(& mut self, value: u32) {
        self.resources.bronze = value
    }
    pub fn set_iron(& mut self, value: u32) {
        self.resources.iron = value
    }
    pub fn set_gold(& mut self, value: u32) {
        self.resources.gold = value
    }
    pub fn set_dragonscale(& mut self, value: u32) {
        self.resources.dragonscale = value
    }

    // crystals
    pub fn set_amethyst(& mut self, value: u32) {
        self.resources.amethyst = value
    }
    pub fn set_jasper(& mut self, value: u32) {
        self.resources.jasper = value
    }
    pub fn set_lapis_lazuli(& mut self, value: u32) {
        self.resources.lapis_lazuli = value
    }
    pub fn set_obsidian(& mut self, value: u32) {
        self.resources.obsidian = value
    }
    pub fn set_peridot(& mut self, value: u32) {
        self.resources.peridot = value
    }
    pub fn set_quartz(& mut self, value: u32) {
        self.resources.quartz = value
    }
    pub fn set_sapphire(& mut self, value: u32) {
        self.resources.sapphire = value
    }
    pub fn set_tigers_eye(& mut self, value: u32) {
        self.resources.tigers_eye = value
    }

    // reagents
    pub fn set_bayleaf(& mut self, value: u32) {
        self.resources.bayleaf = value
    }
    pub fn set_chickweed(& mut self, value: u32) {
        self.resources.chickweed = value
    }
    pub fn set_mugwort(& mut self, value: u32) {
        self.resources.mugwort = value
    }
    pub fn set_sage(& mut self, value: u32) {
        self.resources.sage = value
    }
    pub fn set_senna(& mut self, value: u32) {
        self.resources.senna = value
    }
    pub fn set_thistle(& mut self, value: u32) {
        self.resources.thistle = value
    }
    pub fn set_willow(& mut self, value: u32) {
        self.resources.willow = value
    }
    pub fn set_yarrow(& mut self, value: u32) {
        self.resources.yarrow = value
    }

    // souls
    pub fn set_undead(& mut self, value: u32) {
        self.resources.undead = value
    }
    pub fn set_beast(& mut self, value: u32) {
        self.resources.beast = value
    }
    pub fn set_humanoid(& mut self, value: u32) {
        self.resources.humanoid = value
    }
    pub fn set_elemental(& mut self, value: u32) {
        self.resources.elemental = value
    }
    pub fn set_aquatic(& mut self, value: u32) {
        self.resources.aquatic = value
    }
    pub fn set_demon(& mut self, value: u32) {
        self.resources.demon = value
    }
    pub fn set_dark(& mut self, value: u32) {
        self.resources.dark = value
    }
    pub fn set_dragon(& mut self, value: u32) {
        self.resources.dragon = value
    }
}
    

impl Inventory {

    pub fn get_weapons_and_armour(&self) -> Inventory {
        
        let mut inventory = Inventory::default();

        // let mut new_index: u32 = 1;

        for element in self.inventory.iter() {

            let (index, item) = element;
            
            // let index = index.clone();
            let item = item.clone();

            if item.item_type == ItemType::Weapon || item.item_type == ItemType::Armour || item.item_type == ItemType::Offhand {
                inventory.inventory.insert(*index, item);
            }
            // if item.slot == "right_hand"
            //     || item.slot == "left_hand"
            //     || item.slot == "belt"
            //     || item.slot == "hands"
            //     || item.slot == "head"
            //     || item.slot == "legs"
            //     || item.slot == "necklace"
            //     || item.slot == "feet"
            //     || item.slot == "left_hand"
            //     || item.slot == "trinket"
            //     || item.slot == "chest"
            //     || item.slot == "hands"
            // {
            //     inventory.inventory.insert(*index, item);
            //     // new_index += 1;
            // }
        }
        inventory
    }

    pub fn get_scrolls(&self) -> Inventory {
        
        let mut inventory = Inventory::default();

        for element in self.inventory.iter() {

            let (index, item) = element;
            
            let item = item.clone();

            if item.item_type == ItemType::Scroll || item.item_type == ItemType::Rune {
                inventory.inventory.insert(*index, item);
            }
        }
        
        inventory
    }

    pub fn get_item(&self, inventory_number: u32) -> Option<&Item> {
        self.inventory.get(&inventory_number) 
    }

    pub fn get_item_with_safety(&self, inventory_number: u32) -> Item {
        match self.inventory.get(&inventory_number) {
            Some(item) => return item.clone(),
            None => return Item::empty_item(),
        };
    }

    pub fn remove_item(& mut self, inventory_number: u32) {
        self.inventory.remove(&inventory_number);
        self.save_inventory();
    }

    pub fn insert_item(& mut self, item: Item) {
        if self.inventory.keys().len() == 9999 {
            println!("No more items can be added because your inventory is full.");
            // return false
        } else {
            for index in 1..=10000 {
                if !self.inventory.contains_key(&index) {
                    println!("{:?} has been added to your inventory.", item.name);
                    
                    self.inventory.insert(index, item);
                    break;
                }
            }
        }
        self.save_inventory();
    }

    pub fn insert_item_at_index(& mut self, index: u32, item: Item) {

        self.inventory.insert(index, item);
    }

    /// checks if item exists. Returns true if item exists and false if it doesn't. Also returns the index number of the time.
    pub fn check_item_exists(&self, item_name: &str) -> (bool, u32) {
        
        let mut exists = false;
        let mut index = 0;

        for (k, v) in &self.inventory {
            if v.name == item_name {
                exists = true;
                index = *k;
            }
        }

        (exists, index)
    }
}


impl Inventory {

    pub fn consume_resources(& mut self, required: CraftingRequirements) {

        let invent = self.clone();

        self.set_cloth( invent.get_cloth() - required.cloth );
        self.set_silk( invent.get_silk() - required.silk );
        self.set_wood( invent.get_wood() - required.wood );
        self.set_leather( invent.get_leather() - required.leather );
        self.set_bronze( invent.get_bronze() - required.bronze );
        self.set_iron( invent.get_iron() - required.iron );
        self.set_gold( invent.get_gold() - required.gold );
        self.set_dragonscale( invent.get_dragonscale() - required.dragonscale );

        self.set_amethyst( invent.get_amethyst() - required.amethyst );
        self.set_jasper( invent.get_jasper() - required.jasper );
        self.set_lapis_lazuli( invent.get_lapis_lazuli() - required.lapis_lazuli );
        self.set_obsidian( invent.get_obsidian() - required.obsidian );
        self.set_peridot( invent.get_peridot() - required.peridot );
        self.set_quartz( invent.get_quartz() - required.quartz );
        self.set_sapphire( invent.get_sapphire() - required.sapphire );
        self.set_tigers_eye( invent.get_tigers_eye() - required.tigers_eye );

        self.set_bayleaf( invent.get_bayleaf() - required.bayleaf );
        self.set_chickweed( invent.get_chickweed() - required.chickweed );
        self.set_mugwort( invent.get_mugwort() - required.mugwort );
        self.set_sage( invent.get_sage() - required.sage );
        self.set_senna( invent.get_senna() - required.senna );
        self.set_thistle( invent.get_thistle() - required.thistle );
        self.set_willow( invent.get_willow() - required.willow );
        self.set_yarrow( invent.get_yarrow() - required.yarrow );

        self.set_undead( invent.get_undead() - required.undead );
        self.set_beast( invent.get_beast() - required.beast );
        self.set_humanoid( invent.get_humanoid() - required.humanoid );
        self.set_elemental( invent.get_elemental() - required.elemental );
        self.set_aquatic( invent.get_aquatic() - required.aquatic );
        self.set_demon( invent.get_demon() - required.demon );
        self.set_dark( invent.get_dark() - required.dark );
        self.set_dragon( invent.get_dragon() - required.dragon );

        self.save_inventory();

    }
    pub fn subtract_resources(& mut self, item_name: &str, quantity: u32) {

        match item_name {
            "Cloth" => self.set_cloth( self.get_cloth() - quantity),
            "Silk" => self.set_silk( self.get_silk() - quantity),
            "Wood" => self.set_wood( self.get_wood() - quantity),
            "Leather" => self.set_leather( self.get_leather() - quantity),
            "Bronze" => self.set_bronze( self.get_bronze() - quantity),
            "Iron" => self.set_iron( self.get_iron() - quantity),
            "Gold" => self.set_gold( self.get_gold() - quantity),
            "Dragonscale" => self.set_dragonscale( self.get_dragonscale() - quantity),

            "Amethyst" => self.set_amethyst( self.get_amethyst() - quantity),
            "Jasper" => self.set_jasper( self.get_jasper() - quantity),
            "Lapis Lazuli" => self.set_lapis_lazuli( self.get_lapis_lazuli() - quantity),
            "Obsidian" => self.set_obsidian( self.get_obsidian() - quantity),
            "Peridot" => self.set_peridot( self.get_peridot() - quantity),
            "Quartz" => self.set_quartz( self.get_quartz() - quantity),
            "Sapphire" => self.set_sapphire( self.get_sapphire() - quantity),
            "Tigers Eye" => self.set_tigers_eye( self.get_tigers_eye() - quantity),

            "Bayleaf" => self.set_bayleaf( self.get_bayleaf() - quantity),
            "Chickweed" => self.set_chickweed( self.get_chickweed() - quantity),
            "Mugwort" => self.set_mugwort( self.get_mugwort() - quantity),
            "Sage" => self.set_sage( self.get_sage() - quantity),
            "Senna" => self.set_senna( self.get_senna() - quantity),
            "Thistle" => self.set_thistle( self.get_thistle() - quantity),
            "Willow" => self.set_willow( self.get_willow() - quantity),
            "Yarrow" => self.set_yarrow( self.get_yarrow() - quantity),

            "Undead Soul" => self.set_undead( self.get_undead() - quantity),
            "Beast Soul" => self.set_beast( self.get_beast() - quantity),
            "Humanoid Soul" => self.set_humanoid( self.get_humanoid() - quantity),
            "Elemental Soul" => self.set_elemental( self.get_elemental() - quantity),
            "Aquatic Soul" => self.set_aquatic( self.get_aquatic() - quantity),
            "Demon Soul" => self.set_demon( self.get_demon() - quantity),
            "dark" => self.set_dark( self.get_dark() - quantity),
            "Dragon Soul" => self.set_dragon( self.get_dragon() - quantity),

            _ => {}
        }
    }

    pub fn add_resources(& mut self, item_name: &str, quantity: u32) {

        match item_name {
            "Cloth" => self.set_cloth( self.get_cloth() + quantity),
            "Silk" => self.set_silk( self.get_silk() + quantity),
            "Wood" => self.set_wood( self.get_wood() + quantity),
            "Leather" => self.set_leather( self.get_leather() + quantity),
            "Bronze" => self.set_bronze( self.get_bronze() + quantity),
            "Iron" => self.set_iron( self.get_iron() + quantity),
            "Gold" => self.set_gold( self.get_gold() + quantity),
            "Dragonscale" => self.set_dragonscale( self.get_dragonscale() + quantity),

            "Amethyst" => self.set_amethyst( self.get_amethyst() + quantity),
            "Jasper" => self.set_jasper( self.get_jasper() + quantity),
            "Lapis Lazuli" => self.set_lapis_lazuli( self.get_lapis_lazuli() + quantity),
            "Obsidian" => self.set_obsidian( self.get_obsidian() + quantity),
            "Peridot" => self.set_peridot( self.get_peridot() + quantity),
            "Quartz" => self.set_quartz( self.get_quartz() + quantity),
            "Sapphire" => self.set_sapphire( self.get_sapphire() + quantity),
            "Tigers Eye" => self.set_tigers_eye( self.get_tigers_eye() + quantity),

            "Bayleaf" => self.set_bayleaf( self.get_bayleaf() + quantity),
            "Chickweed" => self.set_chickweed( self.get_chickweed() + quantity),
            "Mugwort" => self.set_mugwort( self.get_mugwort() + quantity),
            "Sage" => self.set_sage( self.get_sage() + quantity),
            "Senna" => self.set_senna( self.get_senna() + quantity),
            "Thistle" => self.set_thistle( self.get_thistle() + quantity),
            "Willow" => self.set_willow( self.get_willow() + quantity),
            "Yarrow" => self.set_yarrow( self.get_yarrow() + quantity),

            "Undead Soul" => self.set_undead( self.get_undead() + quantity),
            "Beast Soul" => self.set_beast( self.get_beast() + quantity),
            "Humanoid Soul" => self.set_humanoid( self.get_humanoid() + quantity),
            "Elemental Soul" => self.set_elemental( self.get_elemental() + quantity),
            "Aquatic Soul" => self.set_aquatic( self.get_aquatic() + quantity),
            "Demon Soul" => self.set_demon( self.get_demon() + quantity),
            "dark" => self.set_dark( self.get_dark() + quantity),
            "Dragon Soul" => self.set_dragon( self.get_dragon() + quantity),

            _ => {}
        }
    }

    pub fn get_quantity_of_resource_in_stock(& mut self, item_name: &str) -> u32 {

        match item_name {

            "Cloth" => self.get_cloth(),         
            "Silk" => self.get_silk(),          
            "Wood" => self.get_wood(),          
            "Leather" => self.get_leather(),       
            "Bronze" => self.get_bronze(),        
            "Iron" => self.get_iron(),          
            "Gold" => self.get_gold(),          
            "Dragonscale" => self.get_dragonscale(),   

            "Amethyst" => self.get_amethyst(),      
            "Jasper" => self.get_jasper(),       
            "Lapis Lazuli" => self.get_lapis_lazuli(), 
            "Obsidian" => self.get_obsidian(),     
            "Peridot" => self.get_peridot(),      
            "Quartz" => self.get_quartz(),       
            "Sapphire" => self.get_sapphire(),     
            "Tigers Eye" => self.get_tigers_eye(),   

            "Bayleaf" => self.get_bayleaf(),      
            "Chickweed" => self.get_chickweed(),    
            "Mugwort" => self.get_mugwort(),      
            "Sage" => self.get_sage(),         
            "Senna" => self.get_senna(),        
            "Thistle" => self.get_thistle(),      
            "Willow" => self.get_willow(),       
            "Yarrow" => self.get_yarrow(),       

            "Undead Soul" => self.get_undead(),        
            "Beast Soul" => self.get_beast(),         
            "Humanoid Soul" => self.get_humanoid(),        
            "Elemental Soul" => self.get_elemental(),       
            "Aquatic Soul" => self.get_aquatic(),       
            "Demon  Soul" => self.get_demon(),          
            "dark" => self.get_dark(),        
            "Dragon Soul" => self.get_dragon(),  

            _ => 0
        }
    }

    pub fn check_sufficient_resources(&self, crafting_requirements: CraftingRequirements) -> bool {

        // resources in stock
        let cloth_stock = self.resources.cloth;
        let silk_stock = self.resources.silk;
        let wood_stock = self.resources.wood;
        let leather_stock = self.resources.leather;
        let bronze_stock = self.resources.bronze;
        let iron_stock = self.resources.iron;
        let gold_stock = self.resources.gold;
        let dragonscale_stock = self.resources.dragonscale;
        
        let amethyst_stock = self.resources.amethyst;
        let jasper_stock = self.resources.jasper;
        let lapis_lazuli_stock = self.resources.lapis_lazuli;
        let obsidian_stock = self.resources.obsidian;
        let peridot_stock = self.resources.peridot;
        let quartz_stock = self.resources.quartz;
        let sapphire_stock = self.resources.sapphire;
        let tigers_eye_stock = self.resources.tigers_eye;

        let bayleaf_stock = self.resources.bayleaf;
        let chickweed_stock = self.resources.chickweed;
        let mugwort_stock = self.resources.mugwort;
        let sage_stock = self.resources.sage;
        let senna_stock = self.resources.senna;
        let thistle_stock = self.resources.thistle;
        let willow_stock = self.resources.willow;
        let yarrow_stock = self.resources.yarrow;
        
        let undead_stock = self.resources.undead;
        let beast_stock = self.resources.beast;
        let humanoid_stock = self.resources.humanoid;
        let elemental_stock = self.resources.elemental;
        let aquatic_stock = self.resources.aquatic;
        let demon_stock = self.resources.demon;
        let dark_stock = self.resources.dark;
        let dragon_stock = self.resources.dragon;
        
        // resources required to craft item
        let cloth_required = crafting_requirements.get_cloth();
        let silk_required = crafting_requirements.get_silk();
        let wood_required = crafting_requirements.get_wood();
        let leather_required = crafting_requirements.get_leather();
        let bronze_required = crafting_requirements.get_bronze();
        let iron_required = crafting_requirements.get_iron();
        let gold_required = crafting_requirements.get_gold();
        let dragonscale_required = crafting_requirements.get_dragonscale();

        let amethyst_required = crafting_requirements.get_amethyst();
        let jasper_required = crafting_requirements.get_jasper();
        let lapis_lazuli_required = crafting_requirements.get_lapis_lazuli();
        let obsidian_required = crafting_requirements.get_obsidian();
        let peridot_required = crafting_requirements.get_peridot();
        let quartz_required = crafting_requirements.get_quartz();
        let sapphire_required = crafting_requirements.get_sapphire();
        let tigers_eye_required = crafting_requirements.get_tigers_eye();
        
        let bayleaf_required = crafting_requirements.get_bayleaf();
        let chickweed_required = crafting_requirements.get_chickweed();
        let mugwort_required = crafting_requirements.get_mugwort();
        let sage_required = crafting_requirements.get_sage();
        let senna_required = crafting_requirements.get_senna();
        let thistle_required = crafting_requirements.get_thistle();
        let willow_required = crafting_requirements.get_willow();
        let yarrow_required = crafting_requirements.get_yarrow();

        let undead_required = crafting_requirements.get_undead();
        let beast_required = crafting_requirements.get_beast();
        let humanoid_required = crafting_requirements.get_humanoid();
        let elemental_required = crafting_requirements.get_elemental();
        let aquatic_required = crafting_requirements.get_aquatic();
        let demon_required = crafting_requirements.get_demon();
        let dark_required = crafting_requirements.get_dark();
        let dragon_required = crafting_requirements.get_dragon();

        // check for sufficient resources
        let mut sufficent_resources = true;

        // materials
        if cloth_required > cloth_stock {
            println!("Insufficient cloth: you own {} cloth and {} is required.", cloth_stock, cloth_required);
            sufficent_resources = false;
        }
        if silk_required > silk_stock {
            println!("Insufficient silk: you own {} silk and {} is required.", silk_stock, silk_required);
            sufficent_resources = false;
        }
        if wood_required > wood_stock {
            println!("Insufficient wood: you own {} wood and {} is required.", wood_stock, wood_required);
            sufficent_resources = false;
        }
        if leather_required > leather_stock {
            println!("Insufficient leather: you own {} leather and {} is required.", leather_stock, leather_required);
            sufficent_resources = false;
        }
        if bronze_required > bronze_stock {
            println!("Insufficient bronze: you own {} bronze and {} is required.", bronze_stock, bronze_required);
            sufficent_resources = false;
        }
        if iron_required > iron_stock {
            println!("Insufficient iron: you own {} iron and {} is required.", iron_stock, iron_required);
            sufficent_resources = false;
        }
        if gold_required > gold_stock {
            println!("Insufficient gold: you own {} gold and {} is required.", gold_stock, gold_required);
            sufficent_resources = false;
        }
        if dragonscale_required > dragonscale_stock {
            println!("Insufficient dragonscale: you own {} dragonscale and {} is required.", dragonscale_stock, dragonscale_required);
            sufficent_resources = false;
        }


        // crystals
        if amethyst_required > amethyst_stock {
            println!("Insufficient amethyst: you own {} amethyst and {} is required.", amethyst_stock, amethyst_required);
            sufficent_resources = false;
        }
        if jasper_required > jasper_stock {
            println!("Insufficient jasper: you own {} jasper and {} is required.", jasper_stock, jasper_required);
            sufficent_resources = false;
        }
        if lapis_lazuli_required > lapis_lazuli_stock {
            println!("Insufficient lapis lazuli: you own {} lapis lazuli and {} is required.", lapis_lazuli_stock, lapis_lazuli_required);
            sufficent_resources = false;
        }
        if obsidian_required > obsidian_stock {
            println!("Insufficient obsidian: you own {} obsidian and {} is required.", obsidian_stock, obsidian_required);
            sufficent_resources = false;
        }
        if peridot_required > peridot_stock {
            println!("Insufficient peridot: you own {} peridot and {} is required.", peridot_stock, peridot_required);
            sufficent_resources = false;
        }
        if quartz_required > quartz_stock {
            println!("Insufficient quartz: you own {} quartz and {} is required.", quartz_stock, quartz_required);
            sufficent_resources = false;
        }
        if sapphire_required > sapphire_stock {
            println!("Insufficient sapphire: you own {} sapphire and {} is required.", sapphire_stock, sapphire_required);
            sufficent_resources = false;
        }
        if tigers_eye_required > tigers_eye_stock {
            println!("Insufficient tigers eye: you own {} tigers eye and {} is required.", tigers_eye_stock, tigers_eye_required);
            sufficent_resources = false;
        }


        // reagents
        if bayleaf_required > bayleaf_stock {
            println!("Insufficient bayleaf: you own {} bayleaf and {} is required.", bayleaf_stock, bayleaf_required);
            sufficent_resources = false;
        }
        if chickweed_required > chickweed_stock {
            println!("Insufficient chickweed: you own {} chickweed and {} is required.", chickweed_stock, chickweed_required);
            sufficent_resources = false;
        }
        if mugwort_required > mugwort_stock {
            println!("Insufficient mugwort: you own {} mugwort and {} is required.", mugwort_stock, mugwort_required);
            sufficent_resources = false;
        }
        if sage_required > sage_stock {
            println!("Insufficient sage: you own {} sage and {} is required.", sage_stock, sage_required);
            sufficent_resources = false;
        }
        if senna_required > senna_stock {
            println!("Insufficient senna: you own {} senna and {} is required.", senna_stock, senna_required);
            sufficent_resources = false;
        }
        if thistle_required > thistle_stock {
            println!("Insufficient thistle: you own {} thistle and {} is required.", thistle_stock, thistle_required);
            sufficent_resources = false;
        }
        if willow_required > willow_stock {
            println!("Insufficient willow: you own {} willow and {} is required.", willow_stock, willow_required);
            sufficent_resources = false;
        }
        if yarrow_required > yarrow_stock {
            println!("Insufficient yarrow: you own {} yarrow and {} is required.", yarrow_stock, yarrow_required);
            sufficent_resources = false;
        }


        // souls
        if undead_required > undead_stock {
            println!("Insufficient undead souls: you own {} undead and {} is required.", undead_stock, undead_required);
            sufficent_resources = false;
        }
        if beast_required > beast_stock {
            println!("Insufficient beast souls: you own {} beast and {} is required.", beast_stock, beast_required);
            sufficent_resources = false;
        }
        if humanoid_required > humanoid_stock {
            println!("Insufficient humanoid souls: you own {} humanoid and {} is required.", humanoid_stock, humanoid_required);
            sufficent_resources = false;
        }
        if elemental_required > elemental_stock {
            println!("Insufficient elemental souls: you own {} elemental and {} is required.", elemental_stock, elemental_required);
            sufficent_resources = false;
        }
        if aquatic_required > aquatic_stock {
            println!("Insufficient aquatic souls: you own {} aquatic and {} is required.", aquatic_stock, aquatic_required);
            sufficent_resources = false;
        }
        if demon_required > demon_stock {
            println!("Insufficient red: you own {} red and {} is required.", demon_stock, demon_required);
            sufficent_resources = false;
        }
        if dark_required > dark_stock {
            println!("Insufficient dark souls: you own {} dark and {} is required.", dark_stock, dark_required);
            sufficent_resources = false;
        }
        if dragon_required > dragon_stock {
            println!("Insufficient dragon souls: you own {} dragon and {} is required.", dragon_stock, dragon_required);
            sufficent_resources = false;
        }


        if sufficent_resources {
            return true
        } else {
            return false
        }
    }
}


impl Inventory {
    pub fn get_coins(& self) -> u32 {
        self.coin.clone()
    }
    pub fn add_coins(& mut self, value: u32){
        self.coin += value
    }
    pub fn subtract_coins(& mut self, value: u32) {
        self.coin -= value;
    }
    pub fn check_sufficient_coins(&self, price: u32) -> bool {
        
        if price > self.coin {
            println!("Insufficient coins. You possess {} coins and require {} coins for purchase", self.coin, price);
            return false
        } else {
            return true
        }
    }
}


pub fn distribute_reward(mut inventory: std::sync::MutexGuard<Inventory>, reward: Reward ) {
        
    inventory.coin += reward.get_coin();

    if reward.get_item() != Item::empty_item() {
        inventory.insert_item(reward.get_item());
    }

    inventory.resources.cloth += reward.get_cloth();
    inventory.resources.silk += reward.get_silk();
    inventory.resources.wood += reward.get_wood();
    inventory.resources.leather += reward.get_leather();
    inventory.resources.bronze += reward.get_bronze();
    inventory.resources.iron += reward.get_iron();
    inventory.resources.gold += reward.get_gold();
    inventory.resources.dragonscale += reward.get_dragonscale();

    inventory.resources.amethyst += reward.get_amethyst();
    inventory.resources.jasper += reward.get_jasper();
    inventory.resources.lapis_lazuli += reward.get_lapis_lazuli();
    inventory.resources.obsidian += reward.get_obsidian();
    inventory.resources.peridot += reward.get_peridot();
    inventory.resources.quartz += reward.get_quartz();
    inventory.resources.sapphire += reward.get_sapphire();
    inventory.resources.tigers_eye += reward.get_tigers_eye();

    inventory.resources.bayleaf += reward.get_bayleaf();
    inventory.resources.chickweed += reward.get_chickweed();
    inventory.resources.mugwort += reward.get_mugwort();
    inventory.resources.sage += reward.get_sage();
    inventory.resources.senna += reward.get_senna();
    inventory.resources.thistle += reward.get_thistle();
    inventory.resources.willow += reward.get_willow();
    inventory.resources.yarrow += reward.get_yarrow();

    inventory.resources.undead += reward.get_undead();
    inventory.resources.beast += reward.get_beast();
    inventory.resources.humanoid += reward.get_humanoid();
    inventory.resources.elemental += reward.get_elemental();
    inventory.resources.aquatic += reward.get_aquatic();
    inventory.resources.demon += reward.get_demon();
    inventory.resources.dark += reward.get_dark();
    inventory.resources.dragon += reward.get_dragon();

    inventory.save_inventory();
}

pub fn distribute_reward_non_mutex(mut inventory: Inventory, reward: Reward ) {
        
    inventory.coin += reward.get_coin();

    if reward.get_item() != Item::empty_item() {
        inventory.insert_item(reward.get_item());
    }

    inventory.resources.cloth += reward.get_cloth();
    inventory.resources.silk += reward.get_silk();
    inventory.resources.wood += reward.get_wood();
    inventory.resources.leather += reward.get_leather();
    inventory.resources.bronze += reward.get_bronze();
    inventory.resources.iron += reward.get_iron();
    inventory.resources.gold += reward.get_gold();
    inventory.resources.dragonscale += reward.get_dragonscale();

    inventory.resources.amethyst += reward.get_amethyst();
    inventory.resources.jasper += reward.get_jasper();
    inventory.resources.lapis_lazuli += reward.get_lapis_lazuli();
    inventory.resources.obsidian += reward.get_obsidian();
    inventory.resources.peridot += reward.get_peridot();
    inventory.resources.quartz += reward.get_quartz();
    inventory.resources.sapphire += reward.get_sapphire();
    inventory.resources.tigers_eye += reward.get_tigers_eye();

    inventory.resources.bayleaf += reward.get_bayleaf();
    inventory.resources.chickweed += reward.get_chickweed();
    inventory.resources.mugwort += reward.get_mugwort();
    inventory.resources.sage += reward.get_sage();
    inventory.resources.senna += reward.get_senna();
    inventory.resources.thistle += reward.get_thistle();
    inventory.resources.willow += reward.get_willow();
    inventory.resources.yarrow += reward.get_yarrow();

    inventory.resources.undead += reward.get_undead();
    inventory.resources.beast += reward.get_beast();
    inventory.resources.humanoid += reward.get_humanoid();
    inventory.resources.elemental += reward.get_elemental();
    inventory.resources.aquatic += reward.get_aquatic();
    inventory.resources.demon += reward.get_demon();
    inventory.resources.dark += reward.get_dark();
    inventory.resources.dragon += reward.get_dragon();

    inventory.save_drops();
    println!("Stored Drop Reward")
}

impl Inventory {
    pub fn _insert_potion(& mut self, item: Item, quantity: u32) {

        match item.name.as_str() {
            "Lesser Damage" => self.potions.lesser_damage += quantity,
            "Minor Damage" => self.potions.minor_damage += quantity,
            "Damage" => self.potions.damage += quantity,
            "Major Damage" => self.potions.major_damage += quantity,
            "Greater Damage" => self.potions.greater_damage += quantity,

            "Lesser Defence" => self.potions.lesser_defence += quantity,
            "Minor Defence" => self.potions.minor_defence += quantity,
            "Defence" => self.potions.defence += quantity,
            "Major Defence" => self.potions.major_defence += quantity,
            "Greater Defence" => self.potions.greater_defence += quantity,

            "Lesser Health" => self.potions.lesser_health += quantity,
            "Minor Health" => self.potions.minor_health += quantity,
            "Health" => self.potions.health += quantity,
            "Major Health" => self.potions.major_health += quantity,
            "Greater Health" => self.potions.greater_health += quantity,

            "Lesser Magic Defence" => self.potions.lesser_magic_defence += quantity,
            "Minor Magic Defence" => self.potions.minor_magic_defence += quantity,
            "Magic Defence" => self.potions.magic_defence += quantity,
            "Major Magic Defence" => self.potions.major_magic_defence += quantity,
            "Greater Magic Defence" => self.potions.greater_magic_defence += quantity,

            "Lesser Mana" => self.potions.lesser_mana += quantity,
            "Minor Mana" => self.potions.minor_mana += quantity,
            "Mana" => self.potions.mana += quantity,
            "Major Mana" => self.potions.major_mana += quantity,
            "Greater Mana" => self.potions.greater_mana += quantity,

            "Lesser Stamina" => self.potions.lesser_stamina += quantity,
            "Minor Stamina" => self.potions.minor_stamina += quantity,
            "Stamina" => self.potions.stamina += quantity,
            "Major Stamina" => self.potions.major_stamina += quantity,
            "Greater Stamina" => self.potions.greater_stamina += quantity,

            _ => {}
        }
    }
    pub fn _use_damage_potion(& mut self, mut player: std::sync::MutexGuard<Player>, potion_level: u32) {

        let potion_name = match potion_level {
            1 => "Lesser Damage",
            2 => "Minor Damage",
            3 => "Damage",
            4 => "Major Damage",
            5 => "Greater Damage",
            _ => "",
        };

        // check potion exists and remove 1 quantity from inventory
        let applied_potion = match potion_level {
            1 => if self.potions.lesser_damage != 0 {
                self.potions.lesser_damage -= 1;
                player.enhanced_stats.physical_attack += 3;
                player.enhanced_stats.magical_attack += 3;
                true
            } else {false},
            2 => if self.potions.minor_damage != 0 {
                self.potions.minor_damage -= 1;
                player.enhanced_stats.physical_attack += 9;
                player.enhanced_stats.magical_attack += 9;
                true
            } else {false},
            3 => if self.potions.damage != 0 {
                self.potions.damage -= 1;
                player.enhanced_stats.physical_attack += 27;
                player.enhanced_stats.magical_attack += 27;
                true
            } else {false},
            4 => if self.potions.major_damage != 0 {
                self.potions.major_damage -= 1;
                player.enhanced_stats.physical_attack += 81;
                player.enhanced_stats.magical_attack += 81;
                true
            } else {false},
            5 => if self.potions.greater_damage != 0 {
                self.potions.greater_damage -= 1;
                player.enhanced_stats.physical_attack += 243;
                player.enhanced_stats.magical_attack += 243;
                true
            } else {false},
            _ => false,
        };

        if applied_potion {
            println!("{} used {}", player.name, potion_name);
        } else {
            println!("You do not have any {} potions", potion_name);
        }
    }
    pub fn _use_defence_potion(& mut self, mut player: std::sync::MutexGuard<Player>, potion_level: u32) {
        
        let potion_name = match potion_level {
            1 => "Lesser Defence",
            2 => "Minor Defence",
            3 => "Defence",
            4 => "Major Defence",
            5 => "Greater Defence",
            _ => "",
        };

        // check potion exists and remove 1 quantity from inventory
        let applied_potion = match potion_level {
            1 => if self.potions.lesser_defence != 0 {
                self.potions.lesser_defence -= 1;
                player.enhanced_stats.physical_defence += 3;
                true
            } else {false},
            2 => if self.potions.minor_defence != 0 {
                self.potions.minor_defence -= 1;
                player.enhanced_stats.physical_defence += 9;
                true
            } else {false},
            3 => if self.potions.defence != 0 {
                self.potions.defence -= 1;
                player.enhanced_stats.physical_defence += 27;
                true
            } else {false},
            4 => if self.potions.major_defence != 0 {
                self.potions.major_defence -= 1;
                player.enhanced_stats.physical_defence += 81;
                true
            } else {false},
            5 => if self.potions.greater_defence != 0 {
                self.potions.greater_defence -= 1;
                player.enhanced_stats.physical_defence += 243;
                true
            } else {false},
            _ => false,
        };

        if applied_potion {
            println!("{} used {}", player.name, potion_name);
        } else {
            println!("You do not have any {} potions", potion_name);
        }
    }
    pub fn _use_magic_defence_potion(& mut self, mut player: std::sync::MutexGuard<Player>, potion_level: u32) {
        
        let potion_name = match potion_level {
            1 => "Lesser Magic Defence",
            2 => "Minor Magic Defence",
            3 => "Defence",
            4 => "Major Magic Defence",
            5 => "Greater Magic Defence",
            _ => "",
        };

        // check potion exists and remove 1 quantity from inventory
        let applied_potion = match potion_level {
            1 => if self.potions.lesser_defence != 0 {
                self.potions.lesser_defence -= 1;
                player.enhanced_stats.magical_defence += 3;
                true
            } else {false},
            2 => if self.potions.minor_defence != 0 {
                self.potions.minor_defence -= 1;
                player.enhanced_stats.magical_defence += 9;
                true
            } else {false},
            3 => if self.potions.defence != 0 {
                self.potions.defence -= 1;
                player.enhanced_stats.magical_defence += 27;
                true
            } else {false},
            4 => if self.potions.major_defence != 0 {
                self.potions.major_defence -= 1;
                player.enhanced_stats.magical_defence += 81;
                true
            } else {false},
            5 => if self.potions.greater_defence != 0 {
                self.potions.greater_defence -= 1;
                player.enhanced_stats.magical_defence += 243;
                true
            } else {false},
            _ => false,
        };

        if applied_potion {
            println!("{} used {}", player.name, potion_name);
        } else {
            println!("You do not have any {} potions", potion_name);
        }
    }
    pub fn _use_health_potion(& mut self, mut player: std::sync::MutexGuard<Player>, potion_level: u32) {

        let potion_name = match potion_level {
            1 => "Lesser Health",
            2 => "Minor Health",
            3 => "Health",
            4 => "Major Health",
            5 => "Greater Health",
            _ => "",
        };

        // check potion exists and remove 1 quantity from inventory
        let applied_potion = match potion_level {
            1 => if self.potions.lesser_health != 0 {
                self.potions.lesser_health -= 1;
                player.heal(6);
                true
            } else {false},
            2 => if self.potions.minor_health != 0 {
                self.potions.minor_health -= 1;
                player.heal(24);
                true
            } else {false},
            3 => if self.potions.health != 0 {
                self.potions.health -= 1;
                player.heal(96);
                true
            } else {false},
            4 => if self.potions.major_health != 0 {
                self.potions.major_health -= 1;
                player.heal(384);
                true
            } else {false},
            5 => if self.potions.greater_health != 0 {
                self.potions.greater_health -= 1;
                player.heal(1536);
                true
            } else {false},
            _ => false,
        };

        if applied_potion {
            println!("{} used {}", player.name, potion_name);
        } else {
            println!("You do not have any {} potions", potion_name);
        }
    }
    pub fn _use_mana_potion(& mut self, mut player: std::sync::MutexGuard<Player>, potion_level: u32) {

        let potion_name = match potion_level {
            1 => "Lesser Mana",
            2 => "Minor Mana",
            3 => "Mana",
            4 => "Major Mana",
            5 => "Greater Mana",
            _ => "",
        };

        // check potion exists and remove 1 quantity from inventory
        let applied_potion = match potion_level {
            1 => if self.potions.lesser_mana != 0 {
                self.potions.lesser_mana -= 1;
                player.meditate(6);
                true
            } else {false},
            2 => if self.potions.minor_mana != 0 {
                self.potions.minor_mana -= 1;
                player.meditate(24);
                true
            } else {false},
            3 => if self.potions.mana != 0 {
                self.potions.mana -= 1;
                player.meditate(96);
                true
            } else {false},
            4 => if self.potions.major_mana != 0 {
                self.potions.major_mana -= 1;
                player.meditate(384);
                true
            } else {false},
            5 => if self.potions.greater_mana != 0 {
                self.potions.greater_mana -= 1;
                player.meditate(1536);
                true
            } else {false},
            _ => false,
        };

        if applied_potion {
            println!("{} used {}", player.name, potion_name);
        } else {
            println!("You do not have any {} potions", potion_name);
        }
        
    }
    pub fn _use_stamina_potion(& mut self, mut player: std::sync::MutexGuard<Player>, potion_level: u32) {

        let potion_name = match potion_level {
            1 => "Lesser Stamina",
            2 => "Minor Stamina",
            3 => "Stamina",
            4 => "Major Stamina",
            5 => "Greater Stamina",
            _ => "",
        };

        // check potion exists and remove 1 quantity from inventory
        let applied_potion = match potion_level {
            1 => if self.potions.lesser_stamina != 0 {
                self.potions.lesser_stamina -= 1;
                player.rest(6);
                true
            } else {false},
            2 => if self.potions.minor_stamina != 0 {
                self.potions.minor_stamina -= 1;
                player.rest(24);
                true
            } else {false},
            3 => if self.potions.stamina != 0 {
                self.potions.stamina -= 1;
                player.rest(96);
                true
            } else {false},
            4 => if self.potions.major_stamina != 0 {
                self.potions.major_stamina -= 1;
                player.rest(384);
                true
            } else {false},
            5 => if self.potions.greater_stamina != 0 {
                self.potions.greater_stamina -= 1;
                player.rest(1536);
                true
            } else {false},
            _ => false,
        };

        if applied_potion {
            println!("{} used {}", player.name, potion_name);
        } else {
            println!("You do not have any {} potions", potion_name);
        }
        
    }
}



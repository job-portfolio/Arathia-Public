
use rand::Rng;
use std::fs::File;
use serde::{Serialize, Deserialize};

use crate::generators::creature_generator::SoulType;
use crate::items::Item;
use crate::items;
use crate::constants::drops;
use crate::character::Player;


#[derive(Serialize, Deserialize)]
pub struct Experience {
    value: u32
}

impl Default for Experience {
    fn default() -> Experience {
        Experience {
            value: 0
        }
    }
}

impl Experience {
    pub fn save_experience(&self) {
        let filepath = "/Users/silent/Documents/Github/Arathia/Arathia/client/state/experience-state.json";
        ::serde_json::to_writer(&File::create(filepath).unwrap(), self).unwrap();
    }
}

impl Experience {
    pub fn set_experience(&mut self, value: u32) {
        self.value += value;
    }
}

impl Experience {
    pub fn get_experience(&self) -> u32 {
        self.value
    }
}


#[derive(Clone)]
pub struct Reward {
    coin: u32,

    item: Item,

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

    undead: u32,
    beast: u32,
    humanoid: u32,
    elemental: u32,
    aquatic: u32,
    demon: u32,
    dark: u32,
    dragon: u32
}

impl Default for Reward {
    fn default() -> Reward {
        Reward {
            coin: 0,

            item: Item::empty_item(),

            cloth: 0,
            silk: 0,
            wood: 0,
            leather: 0,
            bronze: 0,
            iron: 0,
            gold: 0,
            dragonscale: 0,

            amethyst: 0,
            jasper: 0,
            lapis_lazuli: 0,
            obsidian: 0,
            peridot: 0,
            quartz: 0,
            sapphire: 0,
            tigers_eye: 0,

            bayleaf: 0,
            chickweed: 0,
            mugwort: 0,
            sage: 0,
            senna: 0,
            thistle: 0,
            willow: 0,
            yarrow: 0,

            undead: 0,
            beast: 0,
            humanoid: 0,
            elemental: 0,
            aquatic: 0,
            demon: 0,
            dark: 0,
            dragon: 0
        }
    }
}

impl Reward {

    // coins
    pub fn get_coin(&self) -> u32 {
        self.coin
    }

    // item
    pub fn get_item(&self) -> Item {
        self.item.clone()
    }

    // materials
    pub fn get_cloth(&self) -> u32 {
        self.cloth
    }
    pub fn get_silk(&self) -> u32 {
        self.silk
    }
    pub fn get_wood(&self) -> u32 {
        self.wood
    }
    pub fn get_leather(&self) -> u32 {
        self.leather
    }
    pub fn get_bronze(&self) -> u32 {
        self.bronze
    }
    pub fn get_iron(&self) -> u32 {
        self.iron
    }
    pub fn get_gold(&self) -> u32 {
        self.gold
    }
    pub fn get_dragonscale(&self) -> u32 {
        self.dragonscale
    }

    // crystals
    pub fn get_amethyst(&self) -> u32 {
        self.amethyst
    }
    pub fn get_jasper(&self) -> u32 {
        self.jasper
    }
    pub fn get_lapis_lazuli(&self) -> u32 {
        self.lapis_lazuli
    }
    pub fn get_obsidian(&self) -> u32 {
        self.obsidian
    }
    pub fn get_peridot(&self) -> u32 {
        self.peridot
    }
    pub fn get_quartz(&self) -> u32 {
        self.quartz
    }
    pub fn get_sapphire(&self) -> u32 {
        self.sapphire
    }
    pub fn get_tigers_eye(&self) -> u32 {
        self.tigers_eye
    }

    // reagents
    pub fn get_bayleaf(&self) -> u32 {
        self.bayleaf
    }
    pub fn get_chickweed(&self) -> u32 {
        self.chickweed
    }
    pub fn get_mugwort(&self) -> u32 {
        self.mugwort
    }
    pub fn get_sage(&self) -> u32 {
        self.sage
    }
    pub fn get_senna(&self) -> u32 {
        self.senna
    }
    pub fn get_thistle(&self) -> u32 {
        self.thistle
    }
    pub fn get_willow(&self) -> u32 {
        self.willow
    }
    pub fn get_yarrow(&self) -> u32 {
        self.yarrow
    }

    // souls
    pub fn get_undead(&self) -> u32 {
        self.undead
    }
    pub fn get_beast(&self) -> u32 {
        self.beast
    }
    pub fn get_humanoid(&self) -> u32 {
        self.humanoid
    }
    pub fn get_elemental(&self) -> u32 {
        self.elemental
    }
    pub fn get_aquatic(&self) -> u32 {
        self.aquatic
    }
    pub fn get_demon(&self) -> u32 {
        self.demon
    }
    pub fn get_dark(&self) -> u32 {
        self.dark
    }
    pub fn get_dragon(&self) -> u32 {
        self.dragon
    }
}

// pub fn determine_reward(creature_name: &str) -> Reward {
pub fn determine_reward(creature: Player) -> Reward {

    let coin = rand::thread_rng().gen_range(1..=3);

    let base_item = drops::get_item_drop(creature.clone());
    let item = items::stat_modification( base_item );

    let cloth = rand::thread_rng().gen_range(0..=1);
    let silk = rand::thread_rng().gen_range(0..=1);
    let wood = rand::thread_rng().gen_range(0..=1);
    let leather = rand::thread_rng().gen_range(0..=1);
    let bronze = rand::thread_rng().gen_range(0..=1);
    let iron = rand::thread_rng().gen_range(0..=1);
    let gold = rand::thread_rng().gen_range(0..=1);
    let dragonscale = rand::thread_rng().gen_range(0..=1);

    let amethyst = rand::thread_rng().gen_range(0..=1);
    let jasper = rand::thread_rng().gen_range(0..=1);
    let lapis_lazuli = rand::thread_rng().gen_range(0..=1);
    let obsidian = rand::thread_rng().gen_range(0..=1);
    let peridot = rand::thread_rng().gen_range(0..=1);
    let quartz = rand::thread_rng().gen_range(0..=1);
    let sapphire = rand::thread_rng().gen_range(0..=1);
    let tigers_eye = rand::thread_rng().gen_range(0..=1);

    let bayleaf = rand::thread_rng().gen_range(0..=1);
    let chickweed = rand::thread_rng().gen_range(0..=1);
    let mugwort = rand::thread_rng().gen_range(0..=1);
    let sage = rand::thread_rng().gen_range(0..=1);
    let senna = rand::thread_rng().gen_range(0..=1);
    let thistle = rand::thread_rng().gen_range(0..=1);
    let willow = rand::thread_rng().gen_range(0..=1);
    let yarrow = rand::thread_rng().gen_range(0..=1);

    let mut reward = match creature.level {
        1..=7 => Reward {
            coin,
            item,
            cloth, wood, 
            senna, willow, chickweed,
            amethyst, peridot, tigers_eye,
            ..Default::default()},
        8..=14 => Reward {
            coin,
            item,
            cloth, wood, leather, 
            yarrow, sage, mugwort,
            jasper, obsidian, sapphire,
            ..Default::default()},
        15..=21 => Reward {
            coin,
            item,
            wood, leather, silk, 
            bayleaf, willow, thistle,
            lapis_lazuli, peridot, quartz,
            ..Default::default()},
        22..=28 => Reward {
            coin,
            item,
            wood, leather, silk, bronze, 
            senna, sage, chickweed,
            amethyst, obsidian, tigers_eye,
            ..Default::default()},
        29..=35 => Reward {
            coin,
            item,
            wood, leather, silk, bronze, iron, 
            senna, yarrow, mugwort, chickweed,
            amethyst, jasper, sapphire, tigers_eye,
            ..Default::default()},
        36..=42 => Reward {
            coin,
            item,
            wood, leather, silk, bronze, iron, gold, 
            senna, yarrow, bayleaf, thistle, mugwort, chickweed,
            amethyst, jasper, lapis_lazuli, sapphire, quartz, tigers_eye,
            ..Default::default()},
        43..=49 => Reward {
            coin,
            item,
            wood, leather, silk, bronze, iron, gold, 
            senna, yarrow, bayleaf, sage, willow, thistle, mugwort, chickweed,
            amethyst, jasper, lapis_lazuli, obsidian, peridot, quartz, sapphire, tigers_eye,
            ..Default::default()},
        _ => Reward {
            coin,
            item,
            wood, leather, silk, bronze, iron, gold, dragonscale, 
            senna, yarrow, bayleaf, sage, willow, thistle, mugwort, chickweed,
            amethyst, jasper, lapis_lazuli, obsidian, peridot, quartz, sapphire, tigers_eye,
            ..Default::default()},
    };

    match creature.soul {
        SoulType::Aquatic => reward.aquatic = 1,
        SoulType::Beast => reward.beast = 1,
        SoulType::Dark => reward.dark = 1,
        SoulType::Demon => reward.demon = 1,
        SoulType::Dragon => reward.dragon = 1,
        SoulType::Elemental => reward.elemental = 1,
        SoulType::Humanoid => reward.humanoid = 1,
        SoulType::Undead => reward.undead = 1
    }

    reward
}
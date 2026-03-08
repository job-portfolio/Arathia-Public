
use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use rand::Rng;

use crate::character::Stats;
use crate::character::Player;
use crate::character::Speciality;
use crate::Action;
use crate::items::Equipment;
use crate::load;
use crate::generators::creature_generator;

use crate::ui::battle::windows::player_sprites::CharacterType;


// #[derive(Serialize, Deserialize, Clone, Debug)]
#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq, Hash)]
pub enum SoulType {
    Aquatic,
    Beast,
    Dark,
    Demon,
    Dragon,
    Elemental,
    Humanoid,
    Undead
}

pub fn convert_soul_type_to_string(soul_type: SoulType) -> String {

    match soul_type {
        SoulType::Aquatic => "aquatic".to_string(),
        SoulType::Beast => "beast".to_string(),
        SoulType::Dark => "dark".to_string(),
        SoulType::Demon => "demon".to_string(),
        SoulType::Dragon => "dragon".to_string(),
        SoulType::Elemental => "elemental".to_string(),
        SoulType::Humanoid => "humanoid".to_string(),
        SoulType::Undead => "undead".to_string()
    }
}

// pub fn convert_string_to_soul_type(creature_slot: String) -> SoulType {

//     match creature_slot.as_str() {
//         "aquatic" => SoulType::Aquatic,
//         "beast" => SoulType::Beast,
//         "dark" => SoulType::Dark,
//         "demon" => SoulType::Demon,
//         "dragon" => SoulType::Dragon,
//         "elemental" => SoulType::Elemental,
//         "humanoid" => SoulType::Humanoid,
//         "undead" => SoulType::Undead,
//         _ => {
//             println!("convert_string_to_soul_type() was unable to match creature slot so SoulType::Aquatic was passed");
//             SoulType::Aquatic
//         }
//     }
// }

pub fn _generate_creatures(creatures: HashMap<&'static str,SoulType>) {

    for creature in creatures {

        let (creature_name, soul_type) = creature;

        // let soul_name: String = convert_soul_type_to_string(soul_type);

        let stats: Stats = _generate_base_stats();

        let new_creature = Player {

            name: creature_name.to_string(),
            symbol: "PLAYER".to_string(),
            description: "Arathia NFT".to_string(),
            image: String::new(),
            
            level: 1,
            experience: _calculate_experience(stats.clone()),
            // slot: soul_name.clone(),
            soul: soul_type.clone(),
            special: Speciality::Normal,

            base_stats: stats.clone(),
            enhanced_stats: stats.clone(),

            action: Action::None,

            // base stats
            max_health: stats.health.clone(),
            max_mana: stats.mana.clone(),
            max_stamina: stats.stamina.clone(),

            // trackers - battle
            magical_damage: 0,
            magical_hits: 0,
            physical_damage: 0,
            physical_hits: 0,
            healed_damage: 0,
            healed_hits: 0,
            absorbed_damage: 0,

            // trackers - crafting
            blacksmithing_count: 0,
            alchemy_count: 0,
            spellcrafting_count: 0,
            runecarving_count: 0,

            // effects
            root: (Action::None, 0, 0, 0),
            stun: (Action::None, 0, 0, 0),
            mesmerise: (Action::None, 0, 0, 0),
            
            reflection: (Action::None, 0, 0, 0),

            dampen: (Action::None, 0, 0, 0),
            anger: (Action::None, 0, 0, 0),
            serum: (Action::None, 0, 0, 0),
            hate: (Action::None, 0, 0, 0),
            forget: (Action::None, 0, 0, 0),
            confuse: (Action::None, 0, 0, 0),

            poison: (Action::None, 0, 0),
            recover: (Action::None, 0, 0),

            crush: (Action::None, 0, 0, 0),
            interrupt: (Action::None, 0, 0, 0),
            fury: (Action::None, 0, 0, 0, 0),
            protect: (Action::None, 0, CharacterType::None, 0),

            bleed: (Action::None, 0, 0),
            exhaust: (Action::None, 0, 0),
            mana_drain: (Action::None, 0, 0),

            flurry: 0,
            heavy_blow: 0,
            resurrect: 0,

            // potions
            damage_potion: (Action::None, 0, 0, 0),       
            defence_potion: (Action::None, 0, 0, 0),      
            magic_defence_potion: (Action::None, 0, 0, 0),

            // equipment
            left_hand: Equipment::None,
            right_hand: Equipment::None,
            head: Equipment::None,
            chest: Equipment::None,
            hands: Equipment::None,
            legs: Equipment::None,
            feet: Equipment::None,
            ring: Equipment::None,
            necklace: Equipment::None,
            belt: Equipment::None,
            trinket: Equipment::None,

            // character type
            character_type: CharacterType::None
        };

        let creature_soul = creature_generator::convert_soul_type_to_string(soul_type);
        let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + creature_soul.as_str() + "/" + creature_name + ".json";

        // let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + soul_name.as_str() + "/" + creature_name + ".json";
        
        new_creature._save_generated_creature(file_path)
    }
}

fn _calculate_experience(stats: Stats) -> u32 {

    // main stats
    let health: u32 = stats.health /15;
    let mana: u32 = stats.mana /15;
    let stamina: u32 = stats.stamina /15;

    let strength: u16 = stats.strength /5;
    let intellect: u16 = stats.intellect /5;
    let dexterity: u16 = stats.dexterity /5;

    // battle stats
    let physical_attack: u32 = stats.physical_attack /2;
    let physical_defence: u32 = stats.physical_defence /2;
    let magical_attack: u32 = stats.magical_attack /2;
    let magical_defence: u32 = stats.magical_defence /2;
    let speed: u32 = stats.speed /50;
    let critical: u16 = stats.critical /50;

    // recovery stats
    let vitality: u32 = stats.vitality /1;
    let wisdom: u32 = stats.wisdom /1;
    let endurance: u32 = stats.endurance /1;

    // hit chance stats
    let accuracy: u16 = stats.accuracy /50;
    let magery: u16 = stats.magery /50;

    // miss chance stats
    let evasion: u16 = stats.evasion /50;
    let resist: u16 = stats.resist /50;

    // TOTAL
    let experience: u32 = health 
        + mana 
        + stamina 
        + strength as u32
        + intellect as u32
        + dexterity as u32

        // battle stats
        + physical_attack
        + physical_defence
        + magical_attack
        + magical_defence
        + speed
        + critical as u32

        // recovery stats
        + vitality
        + wisdom
        + endurance

        // hit chance stats
        + accuracy as u32
        + magery as u32

        // miss chance stats
        + evasion as u32
        + resist as u32
    ;

    experience
}

fn _generate_base_stats() -> Stats {

    Stats {

        // main stats
        health: rand::thread_rng().gen_range(15..=60),
        mana: rand::thread_rng().gen_range(15..=60),
        stamina: rand::thread_rng().gen_range(15..=60),

        strength: rand::thread_rng().gen_range(5..=20),
        intellect: rand::thread_rng().gen_range(5..=20),
        dexterity: rand::thread_rng().gen_range(5..=20),

        // battle stats
        physical_attack: rand::thread_rng().gen_range(1..=4),
        physical_defence: rand::thread_rng().gen_range(1..=4),
        magical_attack: rand::thread_rng().gen_range(1..=4),
        magical_defence: rand::thread_rng().gen_range(1..=4),
        speed: rand::thread_rng().gen_range(1..=4),
        critical: rand::thread_rng().gen_range(50..=200),

        // recovery stats
        vitality: rand::thread_rng().gen_range(1..=4),
        wisdom: rand::thread_rng().gen_range(1..=4),
        endurance: rand::thread_rng().gen_range(1..=4),

        // hit chance stats
        accuracy: rand::thread_rng().gen_range(50..=200),
        magery: rand::thread_rng().gen_range(50..=200),

        // miss chance stats
        evasion: rand::thread_rng().gen_range(50..=200),
        resist: rand::thread_rng().gen_range(50..=200),

        // non-battle stats
        blacksmithing: 0,
        alchemy: 0,
        spellcrafting: 0,
        runecarving: 0
    }
}

pub fn _get_creature_list() -> HashMap<&'static str,SoulType> {
    
    HashMap::from([

        // Aquatic
        ("Archer_1", SoulType::Aquatic),
        ("Archer_2", SoulType::Aquatic),
        ("Archer_3", SoulType::Aquatic),
        ("Elf Archer_1", SoulType::Aquatic),
        ("Elf Archer_2", SoulType::Aquatic),
        ("Elf Archer_3", SoulType::Aquatic),
        ("Evil Bald Guy", SoulType::Aquatic),
        ("Frontier Defender Spartan Knight", SoulType::Aquatic),
        ("Greek Warrior", SoulType::Aquatic),
        ("Monk Guy", SoulType::Aquatic),
        ("Old Guy", SoulType::Aquatic),
        ("Spartan Knight with Spear", SoulType::Aquatic),

        // Beast
        ("Gnoll_1", SoulType::Beast),
        ("Gnoll_2", SoulType::Beast),
        ("Gnoll_3", SoulType::Beast),
        ("Goblin", SoulType::Beast),
        ("Goblin_1", SoulType::Beast),
        ("Goblin_2", SoulType::Beast),
        ("Goblin_3", SoulType::Beast),
        ("Heavy Armored Defender Knight", SoulType::Beast),
        ("Medieval Masked Guy", SoulType::Beast),
        ("Ogre", SoulType::Beast),
        ("Orc", SoulType::Beast),
        ("Persian Warrior", SoulType::Beast),
        ("Shamans_1", SoulType::Beast),
        ("Shamans_2", SoulType::Beast),
        ("Shamans_3", SoulType::Beast),

        // Dark
        ("Assassin Guy", SoulType::Dark),
        ("Black Ninja", SoulType::Dark),
        ("Dark_Elves_1", SoulType::Dark),
        ("Dark_Elves_2", SoulType::Dark),
        ("Dark_Elves_3", SoulType::Dark),
        ("Medieval King", SoulType::Dark),
        ("Medieval Sergeant", SoulType::Dark),
        ("Pirate", SoulType::Dark),
        ("Pumpkin Head Guy", SoulType::Dark),
        ("Rouge", SoulType::Dark),
        ("Skull Knight", SoulType::Dark),
        ("Thief", SoulType::Dark),
        ("Vampire", SoulType::Dark),
        ("Very Heavy Armored Frontier Defender", SoulType::Dark),
        ("White Ninja", SoulType::Dark),

        // Demon
        ("Anubis", SoulType::Demon),
        ("Demon Archer_1", SoulType::Demon),
        ("Demon Archer_2", SoulType::Demon),
        ("Demon Archer_3", SoulType::Demon),
        ("Egyptian Mummy", SoulType::Demon),
        ("Egyptian Sentry", SoulType::Demon),
        ("Magician_1", SoulType::Demon),
        ("Magician_2", SoulType::Demon),
        ("Magician_3", SoulType::Demon),
        ("Medieval Knight", SoulType::Demon),
        ("Reaper_Man_1", SoulType::Demon),
        ("Reaper_Man_2", SoulType::Demon),
        ("Reaper_Man_3", SoulType::Demon),
        ("Templar Knight", SoulType::Demon),
        ("White Armored Knight", SoulType::Demon),

        // Dragon
        ("Death_Knight", SoulType::Dragon),
        ("Demons_of_Darkness_1", SoulType::Dragon),
        ("Demons_of_Darkness_2", SoulType::Dragon),
        ("Demons_of_Darkness_3", SoulType::Dragon),
        ("Devil", SoulType::Dragon),
        ("Fallen_Angels_1", SoulType::Dragon),
        ("Fallen_Angels_2", SoulType::Dragon),
        ("Fallen_Angels_3", SoulType::Dragon),
        ("Golem_1", SoulType::Dragon),
        ("Golem_2", SoulType::Dragon),
        ("Golem_3", SoulType::Dragon),
        ("Hell_Knight", SoulType::Dragon),
        ("Skeleton", SoulType::Dragon),
        ("Succubus", SoulType::Dragon),
        ("Zombie", SoulType::Dragon),

        // Elemental
        ("Black Wizard", SoulType::Elemental),
        ("Devil Masked Guy", SoulType::Elemental),
        ("Inca Tribe", SoulType::Elemental),
        ("Indian Tribe Knight", SoulType::Elemental),
        ("Elemental_Magician_1", SoulType::Elemental),
        ("Elemental_Magician_2", SoulType::Elemental),
        ("Elemental_Magician_3", SoulType::Elemental),
        ("Mayan Tribe Knight", SoulType::Elemental),
        ("Medieval Hooded Girl", SoulType::Elemental),
        ("Satyr_1", SoulType::Elemental),
        ("Satyr_2", SoulType::Elemental),
        ("Satyr_3", SoulType::Elemental),

        // Humanoid
        ("Blacksmith Guy", SoulType::Humanoid),
        ("Chibi Prisoner Guy", SoulType::Humanoid),
        ("Gnome_1", SoulType::Humanoid),
        ("Gnome_2", SoulType::Humanoid),
        ("Gnome_3", SoulType::Humanoid),
        ("Knight_1", SoulType::Humanoid),
        ("Knight_2", SoulType::Humanoid),
        ("Knight_3", SoulType::Humanoid),
        ("Medieval Commander", SoulType::Humanoid),
        ("Medieval Thug", SoulType::Humanoid),
        ("Medieval Warrior", SoulType::Humanoid),
        ("Medieval Warrior Girl", SoulType::Humanoid),
        ("Romanian Settler", SoulType::Humanoid),

        // Undead
        ("Archer Guy", SoulType::Undead),
        ("Barbarian Warrior", SoulType::Undead),
        ("Ghoul", SoulType::Undead),
        ("Lich", SoulType::Undead),
        ("Undead_Magician_1", SoulType::Undead),
        ("Undead_Magician_2", SoulType::Undead),
        ("Undead_Magician_3", SoulType::Undead),
        ("Medieval Mage", SoulType::Undead),
        ("Mummy", SoulType::Undead),
        ("Skeleton_1", SoulType::Undead),
        ("Skeleton_2", SoulType::Undead),
        ("Skeleton_3", SoulType::Undead),
        ("Undead Archer_1", SoulType::Undead),
        ("Undead Archer_2", SoulType::Undead),
        ("Undead Archer_3", SoulType::Undead)
    ])
}

pub fn _get_player_list() -> HashMap<&'static str, &'static str> {
    
    HashMap::from([

        // Aquatic
        ("Priest_1", "healer"),
        ("Priest_2", "healer"),
        ("Priest_3", "healer"),
        ("Elementals_1", "mage"),
        ("Elementals_2", "mage"),
        ("Elementals_3", "mage"),
        ("Paladin_1", "warrior"),
        ("Paladin_2", "warrior"),
        ("Paladin_3", "warrior"),
    ])
}

// pub fn _get_creature_list_modified() -> HashMap<&'static str,SoulType> {
    
//     HashMap::from([

//         // Demon
//         ("Magician_1", SoulType::Demon),
//         ("Magician_2", SoulType::Demon),
//         ("Magician_3", SoulType::Demon),
//     ])
// }


// pub fn get_creature_name_list() -> Vec<&'static str> {
//     vec![
//         // Aquatic
//         "Archer",            // previously "Archer_1",
//         "Hunter",            // previously "Archer_2",
//         "Ranger",            // previously "Archer_3",
//         "Elf Archer",        // "Elf Archer_1",
//         "Elf Hunter",        // "Elf Archer_2",
//         "Elf Ranger",        // "Elf Archer_3",
//         "Evil Monk",         // "Evil Bald Guy",
//         "Frontier Knight",   // "Frontier Defender Spartan Knight",
//         "Greek Protector",   // "Greek Warrior",
//         "Monk Guy",
//         "Elder",             // "Old Guy",
//         "Spartan",           // "Spartan Knight with Spear",

//         // Beast
//         "Gnoll",             // "Gnoll_1",
//         "Gnoll Guard",       // "Gnoll_2",
//         "Gnoll Spy",         // "Gnoll_3",
//         "Goblin",
//         "Goblin Hero",       // "Goblin_1",
//         "Lurker",            // "Goblin_2",
//         "Evil Goblin",       // "Goblin_3",
//         "Defender",          // "Heavy Armored Defender Knight",
//         "Masked Guard",      // "Medieval Masked Guy",
//         "Ogre",
//         "Orc",
//         "Persian Trapper",   // "Persian Warrior",
//         "Shaman",            // "Shamans_1",
//         "Witcher",           // "Shamans_2",
//         "Voodoo Priest",     // "Shamans_3",

//         // Dark
//         "Assassin",          // "Assassin Guy",
//         "Black Ninja",
//         "Dark Elf",          // "Dark_Elves_1",
//         "Night Elf",         // "Dark_Elves_2",
//         "Shadow Elf",        // "Dark_Elves_3",
//         "King",              // "Medieval King",
//         "Sergeant",          // "Medieval Sergeant",
//         "Pirate",
//         "Pumper",            // "Pumpkin Head Guy",
//         "Rouge",
//         "Skull",             // "Skull Knight",
//         "Thief",
//         "Vampire",
//         "Guardsman",         // "Very Heavy Armored Frontier Defender",
//         "White Ninja",

//         // Demon
//         "Anubis",
//         "Demon Archer",      // "Demon Archer_1",
//         "Demon Hunter",      // "Demon Archer_2",
//         "Demon Ranger",      // "Demon Archer_3",
//         "Egyptian Mummy",
//         "Egyptian Sentry",
//         "Magician",          // "Magician_1",
//         "Conjurer",          // "Magician_2",
//         "Summoner",          // "Magician_3",
//         "Medieval Knight",
//         "Reaper",            // "Reaper_Man_1",
//         "Tomber",            // "Reaper_Man_2",
//         "Graver",            // "Reaper_Man_3",
//         "Templar Knight",
//         "White Knight",      // "White Armored Knight",

//         // Dragon
//         "Death Knight",
//         "Slayer",            // "Demons_of_Darkness_1",
//         "Crypt Master",      // "Demons_of_Darkness_2",
//         "Soul Weaver",       // "Demons_of_Darkness_3",
//         "Devil",
//         "Fallen Angel",      // "Fallen_Angels_1",
//         "Dragoon",           // "Fallen_Angels_2",
//         "Dragonslayer",      // "Fallen_Angels_3",
//         "Golem",             // "Golem_1",
//         "Golem Watchman",    // "Golem_2",
//         "Golem Seeker",      // "Golem_3",
//         "Hell Knight",       // "Hell_Knight",
//         "Skeleton",
//         "Succubus",
//         "Zombie",

//         // Elemental
//         "Black Wizard",
//         "Masked Devil",      // "Devil Masked Guy",
//         "Inca Tribesman",    // "Inca Tribe",
//         "Indian Tribesman",  // "Indian Tribe Knight",
//         "Worshipper",        // "Magician_1",
//         "Descendant",        // "Magician_2",
//         "Warlock",           // "Magician_3",
//         "Mayan Tribesman",   // "Mayan Tribe Knight",
//         "Hooded Girl",       // "Medieval Hooded Girl",
//         "Satyr",             // "Satyr_1",
//         "Satyr Changling",   // "Satyr_2",
//         "Satyr Aggressor",   // "Satyr_3",

//         // Humanoid
//         "Blacksmith",        // "Blacksmith Guy",
//         "Prisoner",          // "Chibi Prisoner Guy",
//         "Gnome",             // "Gnome_1",
//         "Gnome Leader",      // "Gnome_2",
//         "Gnome Trainer",     // "Gnome_3",
//         "Knight",            // "Knight_1",
//         "Fighter",           // "Knight_2",
//         "Champion",          // "Knight_3",
//         "Commander",         // "Medieval Commander",
//         "Thug",              // "Medieval Thug",
//         "Berserker",         // "Medieval Warrior",
//         "Huntress",          // "Medieval Warrior Girl",
//         "Settler",           // "Romanian Settler",

//         // Undead
//         "Undead Archer",     // "Archer Guy",
//         "Barbarian",         // "Barbarian Warrior",
//         "Ghoul",
//         "Lich",
//         "Undead Magician",   // "Magician_1",
//         "Undead Conjurer",   // "Magician_2",
//         "Undead Summoner",   // "Magician_3",
//         "Undead Priest",     // "Medieval Mage",
//         "Undead Mummy",      // "Mummy",
//         "Skeleton",          // "Skeleton_1",
//         "Brittle Bone",      // "Skeleton_2",
//         "Skeledon",          // "Skeleton_3",
//         "Undead Archer",     // "Undead Archer_1",
//         "Undead Hunter",     // "Undead Archer_2",
//         "Undead Ranger"      // "Undead Archer_3"
//     ]
// }

pub fn get_creature_name_list() -> Vec<&'static str> {
    vec![
        // Aquatic
        "Archer_1",
        "Archer_2",
        "Archer_3",
        "Elf Archer_1",
        "Elf Archer_2",
        "Elf Archer_3",
        "Evil Bald Guy",
        "Frontier Defender Spartan Knight",
        "Greek Warrior",
        "Monk Guy",
        "Old Guy",
        "Spartan Knight with Spear",

        // Beast
        "Gnoll_1",
        "Gnoll_2",
        "Gnoll_3",
        "Goblin",
        "Goblin_1",
        "Goblin_2",
        "Goblin_3",
        "Heavy Armored Defender Knight",
        "Medieval Masked Guy",
        "Ogre",
        "Orc",
        "Persian Warrior",
        "Shamans_1",
        "Shamans_2",
        "Shamans_3",

        // Dark
        "Assassin Guy",
        "Black Ninja",
        "Dark_Elves_1",
        "Dark_Elves_2",
        "Dark_Elves_3",
        "Medieval King",
        "Medieval Sergeant",
        "Pirate",
        "Pumpkin Head Guy",
        "Rouge",
        "Skull Knight",
        "Thief",
        "Vampire",
        "Very Heavy Armored Frontier Defender",
        "White Ninja",

        // Demon
        "Anubis",
        "Demon Archer_1",
        "Demon Archer_2",
        "Demon Archer_3",
        "Egyptian Mummy",
        "Egyptian Sentry",
        "Magician_1",
        "Magician_2",
        "Magician_3",
        "Medieval Knight",
        "Reaper_Man_1",
        "Reaper_Man_2",
        "Reaper_Man_3",
        "Templar Knight",
        "White Armored Knight",

        // Dragon
        "Death_Knight",
        "Demons_of_Darkness_1",
        "Demons_of_Darkness_2",
        "Demons_of_Darkness_3",
        "Devil",
        "Fallen_Angels_1",
        "Fallen_Angels_2",
        "Fallen_Angels_3",
        "Golem_1",
        "Golem_2",
        "Golem_3",
        "Hell_Knight",
        "Skeleton",
        "Succubus",
        "Zombie",

        // Elemental
        "Black Wizard",
        "Devil Masked Guy",
        "Inca Tribe",
        "Indian Tribe Knight",
        "Elemental_Magician_1",
        "Elemental_Magician_2",
        "Elemental_Magician_3",
        "Mayan Tribe Knight",
        "Medieval Hooded Girl",
        "Satyr_1",
        "Satyr_2",
        "Satyr_3",

        // Humanoid
        "Blacksmith Guy",
        "Chibi Prisoner Guy",
        "Gnome_1",
        "Gnome_2",
        "Gnome_3",
        "Knight_1",
        "Knight_2",
        "Knight_3",
        "Medieval Commander",
        "Medieval Thug",
        "Medieval Warrior",
        "Medieval Warrior Girl",
        "Romanian Settler",

        // Undead
        "Archer Guy",
        "Barbarian Warrior",
        "Ghoul",
        "Lich",
        "Undead_Magician_1",
        "Undead_Magician_2",
        "Undead_Magician_3",
        "Medieval Mage",
        "Mummy",
        "Skeleton_1",
        "Skeleton_2",
        "Skeleton_3",
        "Undead Archer_1",
        "Undead Archer_2",
        "Undead Archer_3"
    ]
}

// function changes the player.name into an improved version. The new name is used for:
//      1. the creature name label above creature sprite in the battle window
//      2. the creature name in the battlefeed.
pub fn create_user_friendly_creature_name(name: String) -> String {

    let converted_name = match name.as_str() {

        // Aquatic
        "Archer_1" => "Archer",            
        "Archer_1 Warrior" => "Archer Warrior",
        "Archer_1 Wizard" => "Archer Wizard",
        "Archer_1 Warlord" => "Archer Warlord",

        "Archer_2" => "Hunter",            
        "Archer_2 Warrior" => "Hunter Warrior",
        "Archer_2 Wizard" => "Hunter Wizard",
        "Archer_2 Warlord" => "Hunter Warlord",

        "Archer_3" => "Ranger",            
        "Archer_3 Warrior" => "Ranger Warrior",
        "Archer_3 Wizard" => "Ranger Wizard",
        "Archer_3 Warlord" => "Ranger Warlord",

        "Elf Archer_1" => "Elf Archer",        
        "Elf Archer_1 Warrior" => "Elf Archer Warrior",
        "Elf Archer_1 Wizard" => "Elf Archer Wizard",
        "Elf Archer_1 Warlord" => "Elf Archer Warlord",

        "Elf Archer_2" => "Elf Hunter",        
        "Elf Archer_2 Warrior" => "Elf Hunter Warrior",
        "Elf Archer_2 Wizard" => "Elf Hunter Wizard",
        "Elf Archer_2 Warlord" => "Elf Hunter Warlord",

        "Elf Archer_3" => "Elf Ranger",        
        "Elf Archer_3 Warrior" => "Elf Ranger Warrior",
        "Elf Archer_3 Wizard" => "Elf Ranger Wizard",
        "Elf Archer_3 Warlord" => "Elf Ranger Warlord",

        "Evil Bald Guy" => "Evil Monk",         
        "Evil Bald Guy Warrior" => "Evil Monk Warrior",
        "Evil Bald Guy Wizard" => "Evil Monk Wizard",
        "Evil Bald Guy Warlord" => "Evil Monk Warlord",

        "Frontier Defender Spartan Knight" => "Frontier Knight",   
        "Frontier Defender Spartan Knight Warrior" => "Frontier Knight Warrior",
        "Frontier Defender Spartan Knight Wizard" => "Frontier Knight Wizard",
        "Frontier Defender Spartan Knight Warlord" => "Frontier Knight Warlord",

        "Greek Warrior" => "Greek Protector",   
        "Greek Warrior Warrior" => "Greek Protector Warrior",
        "Greek Warrior Wizard" => "Greek Protector Wizard",
        "Greek Warrior Warlord" => "Greek Protector Warlord",

        "Monk Guy" => "Monk",
        "Monk Guy Warrior" => "Monk Warrior",
        "Monk Guy Wizard" => "Monk Wizard",
        "Monk Guy Warlord" => "Monk Warlord",

        "Old Guy" => "Elder",             
        "Old Guy Warrior" => "Elder Warrior",
        "Old Guy Wizard" => "Elder Wizard",
        "Old Guy Warlord" => "Elder Warlord",

        "Spartan Knight with Spear" => "Spartan",           
        "Spartan Knight with Spear Warrior" => "Spartan Warrior",
        "Spartan Knight with Spear Wizard" => "Spartan Wizard",
        "Spartan Knight with Spear Warlord" => "Spartan Warlord",


        // Beast
        "Gnoll_1" => "Gnoll",             
        "Gnoll_1 Warrior" => "Gnoll Warrior",
        "Gnoll_1 Wizard" => "Gnoll Wizard",
        "Gnoll_1 Warlord" => "Gnoll Warlord",

        "Gnoll_2" => "Gnoll Guard",       
        "Gnoll_2 Warrior" => "Gnoll Guard Warrior",
        "Gnoll_2 Wizard" => "Gnoll Guard Wizard",
        "Gnoll_2 Warlord" => "Gnoll Guard Warlord",

        "Gnoll_3" => "Gnoll Spy",         
        "Gnoll_3 Warrior" => "Gnoll Spy Warrior",
        "Gnoll_3 Wizard" => "Gnoll Spy Wizard",
        "Gnoll_3 Warlord" => "Gnoll Spy Warlord",

        "Goblin" => "Goblin",
        "Goblin Warrior" => "Goblin Warrior",
        "Goblin Wizard" => "Goblin Wizard",
        "Goblin Warlord" => "Goblin Warlord",

        "Goblin_1" => "Goblin Hero",       
        "Goblin_1 Warrior" => "Goblin Hero Warrior",
        "Goblin_1 Wizard" => "Goblin Hero Wizard",
        "Goblin_1 Warlord" => "Goblin Hero Warlord",

        "Goblin_2" => "Lurker",            
        "Goblin_2 Warrior" => "Lurker Warrior",
        "Goblin_2 Wizard" => "Lurker Wizard",
        "Goblin_2 Warlord" => "Lurker Warlord",

        "Goblin_3" => "Evil Goblin",       
        "Goblin_3 Warrior" => "Evil Goblin Warrior",
        "Goblin_3 Wizard" => "Evil Goblin Wizard",
        "Goblin_3 Warlord" => "Evil Goblin Warlord",

        "Heavy Armored Defender Knight" => "Defender",          
        "Heavy Armored Defender Knight Warrior" => "Defender Warrior",
        "Heavy Armored Defender Knight Wizard" => "Defender Wizard",
        "Heavy Armored Defender Knight Warlord" => "Defender Warlord",

        "Medieval Masked Guy" => "Masked Guard",      
        "Medieval Masked Guy Warrior" => "Masked Guard Warrior",
        "Medieval Masked Guy Wizard" => "Masked Guard Wizard",
        "Medieval Masked Guy Warlord" => "Masked Guard Warlord",

        "Ogre" => "Ogre",
        "Ogre Warrior" => "Ogre Warrior",
        "Ogre Wizard" => "Ogre Wizard",
        "Ogre Warlord" => "Ogre Warlord",

        "Orc" => "Orc",
        "Orc Warrior" => "Orc Warrior",
        "Orc Wizard" => "Orc Wizard",
        "Orc Warlord" => "Orc Warlord",

        "Persian Warrior" => "Persian Trapper",   
        "Persian Warrior Warrior" => "Persian Trapper Warrior",
        "Persian Warrior Wizard" => "Persian Trapper Wizard",
        "Persian Warrior Warlord" => "Persian Trapper Warlord",

        "Shamans_1" => "Shaman",            
        "Shamans_1 Warrior" => "Shaman Warrior",
        "Shamans_1 Wizard" => "Shaman Wizard",
        "Shamans_1 Warlord" => "Shaman Warlord",

        "Shamans_2" => "Witcher",           
        "Shamans_2 Warrior" => "Witcher Warrior",
        "Shamans_2 Wizard" => "Witcher Wizard",
        "Shamans_2 Warlord" => "Witcher Warlord",

        "Shamans_3" => "Voodoo Priest",     
        "Shamans_3 Warrior" => "Voodoo Priest Warrior",
        "Shamans_3 Wizard" => "Voodoo Priest Wizard",
        "Shamans_3 Warlord" => "Voodoo Priest Warlord",


        // Dark
        "Assassin Guy" => "Assassin",          
        "Assassin Guy Warrior" => "Assassin Warrior",
        "Assassin Guy Wizard" => "Assassin Wizard",
        "Assassin Guy Warlord" => "Assassin Warlord",

        "Black Ninja" => "Black Ninja",
        "Black Ninja Warrior" => "Black Ninja Warrior",
        "Black Ninja Wizard" => "Black Ninja Wizard",
        "Black Ninja Warlord" => "Black Ninja Warlord",

        "Dark_Elves_1" => "Dark Elf",          
        "Dark_Elves_1 Warrior" => "Dark Elf Warrior",
        "Dark_Elves_1 Wizard" => "Dark Elf Wizard",
        "Dark_Elves_1 Warlord" => "Dark Elf Warlord",

        "Dark_Elves_2" => "Night Elf",         
        "Dark_Elves_2 Warrior" => "Night Elf Warrior",
        "Dark_Elves_2 Wizard" => "Night Elf Wizard",
        "Dark_Elves_2 Warlord" => "Night Elf Warlord",

        "Dark_Elves_3" => "Shadow Elf",        
        "Dark_Elves_3 Warrior" => "Shadow Elf Warrior",
        "Dark_Elves_3 Wizard" => "Shadow Elf Wizard",
        "Dark_Elves_3 Warlord" => "Shadow Elf Warlord",

        "Medieval King" => "King",              
        "Medieval King Warrior" => "King Warrior",
        "Medieval King Wizard" => "King Wizard",
        "Medieval King Warlord" => "King Warlord",

        "Medieval Sergeant" => "Sergeant",          
        "Medieval Sergeant Warrior" => "Sergeant Warrior",
        "Medieval Sergeant Wizard" => "Sergeant Wizard",
        "Medieval Sergeant Warlord" => "Sergeant Warlord",

        "Pirate" => "Pirate",
        "Pirate Warrior" => "Pirate Warrior",
        "Pirate Wizard" => "Pirate Wizard",
        "Pirate Warlord" => "Pirate Warlord",

        "Pumpkin Head Guy" => "Pumper",            
        "Pumpkin Head Guy Warrior" => "Pumper Warrior",
        "Pumpkin Head Guy Wizard" => "Pumper Wizard",
        "Pumpkin Head Guy Warlord" => "Pumper Warlord",

        "Rouge" => "Rouge",
        "Rouge Warrior" => "Rouge Warrior",
        "Rouge Wizard" => "Rouge Wizard",
        "Rouge Warlord" => "Rouge Warlord",

        "Skull Knight" => "Skull",             
        "Skull Knight Warrior" => "Skull Warrior",
        "Skull Knight Wizard" => "Skull Wizard",
        "Skull Knight Warlord" => "Skull Warlord",

        "Thief" => "Thief",
        "Thief Warrior" => "Thief Warrior",
        "Thief Wizard" => "Thief Wizard",
        "Thief Warlord" => "Thief Warlord",

        "Vampire" => "Vampire",
        "Vampire Warrior" => "Vampire Warrior",
        "Vampire Wizard" => "Vampire Wizard",
        "Vampire Warlord" => "Vampire Warlord",

        "Very Heavy Armored Frontier Defender" => "Guardsman",         
        "Very Heavy Armored Frontier Defender Warrior" => "Guardsman Warrior",
        "Very Heavy Armored Frontier Defender Wizard" => "Guardsman Wizard",
        "Very Heavy Armored Frontier Defender Warlord" => "Guardsman Warlord",

        "White Ninja" => "White Ninja",
        "White Ninja Warrior" => "White Ninja Warrior",
        "White Ninja Wizard" => "White Ninja Wizard",
        "White Ninja Warlord" => "White Ninja Warlord",


        // Demon
        "Anubis" => "Anubis",
        "Anubis Warrior" => "Anubis Warrior",
        "Anubis Wizard" => "Anubis Wizard",
        "Anubis Warlord" => "Anubis Warlord",

        "Demon Archer_1" => "Demon Archer",      
        "Demon Archer_1 Warrior" => "Demon Archer Warrior",
        "Demon Archer_1 Wizard" => "Demon Archer Wizard",
        "Demon Archer_1 Warlord" => "Demon Archer Warlord",

        "Demon Archer_2" => "Demon Hunter",      
        "Demon Archer_2 Warrior" => "Demon Hunter Warrior",
        "Demon Archer_2 Wizard" => "Demon Hunter Wizard",
        "Demon Archer_2 Warlord" => "Demon Hunter Warlord",

        "Demon Archer_3" => "Demon Ranger",      
        "Demon Archer_3 Warrior" => "Demon Ranger Warrior",
        "Demon Archer_3 Wizard" => "Demon Ranger Wizard",
        "Demon Archer_3 Warlord" => "Demon Ranger Warlord",

        "Egyptian Mummy" => "Egyptian Mummy",
        "Egyptian Mummy Warrior" => "Egyptian Mummy Warrior",
        "Egyptian Mummy Wizard" => "Egyptian Mummy Wizard",
        "Egyptian Mummy Warlord" => "Egyptian Mummy Warlord",

        "Egyptian Sentry" => "Egyptian Sentry",
        "Egyptian Sentry Warrior" => "Egyptian Sentry Warrior",
        "Egyptian Sentry Wizard" => "Egyptian Sentry Wizard",
        "Egyptian Sentry Warlord" => "Egyptian Sentry Warlord",

        "Magician_1" => "Magician",          
        "Magician_1 Warrior" => "Magician Warrior",
        "Magician_1 Wizard" => "Magician Wizard",
        "Magician_1 Warlord" => "Magician Warlord",

        "Magician_2" => "Conjurer",          
        "Magician_2 Warrior" => "Conjurer Warrior",
        "Magician_2 Wizard" => "Conjurer Wizard",
        "Magician_2 Warlord" => "Conjurer Warlord",

        "Magician_3" => "Summoner",          
        "Magician_3 Warrior" => "Summoner Warrior",
        "Magician_3 Wizard" => "Summoner Wizard",
        "Magician_3 Warlord" => "Summoner Warlord",

        "Medieval Knight" => "Medieval Knight",
        "Medieval Knight Warrior" => "Medieval Knight Warrior",
        "Medieval Knight Wizard" => "Medieval Knight Wizard",
        "Medieval Knight Warlord" => "Medieval Knight Warlord",

        "Reaper_Man_1" => "Reaper",            
        "Reaper_Man_1 Warrior" => "Reaper Warrior",
        "Reaper_Man_1 Wizard" => "Reaper Wizard",
        "Reaper_Man_1 Warlord" => "Reaper Warlord",

        "Reaper_Man_2" => "Tomber",            
        "Reaper_Man_2 Warrior" => "Tomber Warrior",
        "Reaper_Man_2 Wizard" => "Tomber Wizard",
        "Reaper_Man_2 Warlord" => "Tomber Warlord",

        "Reaper_Man_3" => "Graver",            
        "Reaper_Man_3 Warrior" => "Graver Warrior",
        "Reaper_Man_3 Wizard" => "Graver Wizard",
        "Reaper_Man_3 Warlord" => "Graver Warlord",

        "Templar Knight" => "Templar Knight",
        "Templar Knight Warrior" => "Templar Knight Warrior",
        "Templar Knight Wizard" => "Templar Knight Wizard",
        "Templar Knight Warlord" => "Templar Knight Warlord",

        "White Armored Knight" => "White Knight",      
        "White Armored Knight Warrior" => "White Knight Warrior",
        "White Armored Knight Wizard" => "White Knight Wizard",
        "White Armored Knight Warlord" => "White Knight Warlord",


        // Dragon
        "Death_Knight" => "Death Knight",
        "Death_Knight Warrior" => "Death Knight Warrior",
        "Death_Knight Wizard" => "Death Knight Wizard",
        "Death_Knight Warlord" => "Death Knight Warlord",

        "Demons_of_Darkness_1" => "Slayer",            
        "Demons_of_Darkness_1 Warrior" => "Slayer Warrior",
        "Demons_of_Darkness_1 Wizard" => "Slayer Wizard",
        "Demons_of_Darkness_1 Warlord" => "Slayer Warlord",

        "Demons_of_Darkness_2" => "Crypt Master",      
        "Demons_of_Darkness_2 Warrior" => "Crypt Master Warrior",
        "Demons_of_Darkness_2 Wizard" => "Crypt Master Wizard",
        "Demons_of_Darkness_2 Warlord" => "Crypt Master Warlord",

        "Demons_of_Darkness_3" => "Soul Weaver",       
        "Demons_of_Darkness_3 Warrior" => "Soul Weaver Warrior",
        "Demons_of_Darkness_3 Wizard" => "Soul Weaver Wizard",
        "Demons_of_Darkness_3 Warlord" => "Soul Weaver Warlord",

        "Devil" => "Devil",
        "Devil Warrior" => "Devil Warrior",
        "Devil Wizard" => "Devil Wizard",
        "Devil Warlord" => "Devil Warlord",

        "Fallen_Angels_1" => "Fallen Angel",      
        "Fallen_Angels_1 Warrior" => "Fallen Angel Warrior",
        "Fallen_Angels_1 Wizard" => "Fallen Angel Wizard",
        "Fallen_Angels_1 Warlord" => "Fallen Angel Warlord",

        "Fallen_Angels_2" => "Dragoon",           
        "Fallen_Angels_2 Warrior" => "Dragoon Warrior",
        "Fallen_Angels_2 Wizard" => "Dragoon Wizard",
        "Fallen_Angels_2 Warlord" => "Dragoon Warlord",

        "Fallen_Angels_3" => "Dragonslayer",      
        "Fallen_Angels_3 Warrior" => "Dragonslayer Warrior",
        "Fallen_Angels_3 Wizard" => "Dragonslayer Wizard",
        "Fallen_Angels_3 Warlord" => "Dragonslayer Warlord",

        "Golem_1" => "Golem",             
        "Golem_1 Warrior" => "Golem Warrior",
        "Golem_1 Wizard" => "Golem Wizard",
        "Golem_1 Warlord" => "Golem Warlord",

        "Golem_2" => "Golem Watchman",    
        "Golem_2 Warrior" => "Golem Watchman Warrior",
        "Golem_2 Wizard" => "Golem Watchman Wizard",
        "Golem_2 Warlord" => "Golem Watchman Warlord",

        "Golem_3" => "Golem Seeker",      
        "Golem_3 Warrior" => "Golem Seeker Warrior",
        "Golem_3 Wizard" => "Golem Seeker Wizard",
        "Golem_3 Warlord" => "Golem Seeker Warlord",

        "Hell_Knight" => "Hell Knight",       
        "Hell_Knight Warrior" => "Hell Knight Warrior",
        "Hell_Knight Wizard" => "Hell Knight Wizard",
        "Hell_Knight Warlord" => "Hell Knight Warlord",

        "Skeleton" => "Skeleton",
        "Skeleton Warrior" => "Skeleton Warrior",
        "Skeleton Wizard" => "Skeleton Wizard",
        "Skeleton Warlord" => "Skeleton Warlord",

        "Succubus" => "Succubus",
        "Succubus Warrior" => "Succubus Warrior",
        "Succubus Wizard" => "Succubus Wizard",
        "Succubus Warlord" => "Succubus Warlord",

        "Zombie" => "Zombie",
        "Zombie Warrior" => "Zombie Warrior",
        "Zombie Wizard" => "Zombie Wizard",
        "Zombie Warlord" => "Zombie Warlord",


        // Elemental
        "Black Wizard" => "Black Wizard",
        "Black Wizard Warrior" => "Black Wizard Warrior",
        "Black Wizard Wizard" => "Black Wizard Wizard",
        "Black Wizard Warlord" => "Black Wizard Warlord",

        "Devil Masked Guy" => "Masked Devil", 
        "Devil Masked Guy Warrior" => "Masked Devil Warrior",
        "Devil Masked Guy Wizard" => "Masked Devil Wizard",
        "Devil Masked Guy Warlord" => "Masked Devil Warlord",

        "Elemental_Magician_1" => "Worshipper",        
        "Elemental_Magician_1 Warrior" => "Worshipper Warrior",
        "Elemental_Magician_1 Wizard" => "Worshipper Wizard",
        "Elemental_Magician_1 Warlord" => "Worshipper Warlord",

        "Elemental_Magician_2" => "Descendant",        
        "Elemental_Magician_2 Warrior" => "Descendant Warrior",
        "Elemental_Magician_2 Wizard" => "Descendant Wizard",
        "Elemental_Magician_2 Warlord" => "Descendant Warlord",

        "Elemental_Magician_3" => "Warlock",      
        "Elemental_Magician_3 Warrior" => "Warlock Warrior",
        "Elemental_Magician_3 Wizard" => "Warlock Wizard",
        "Elemental_Magician_3 Warlord" => "Warlock Warlord",

        "Inca Tribe" => "Inca Tribesman",    
        "Inca Tribe Warrior" => "Inca Tribesman Warrior",
        "Inca Tribe Wizard" => "Inca Tribesman Wizard",
        "Inca Tribe Warlord" => "Inca Tribesman Warlord",

        "Indian Tribe Knight" => "Indian Tribesman",            
        "Indian Tribe Knight Warrior" => "Indian Tribesman Warrior",
        "Indian Tribe Knight Wizard" => "Indian Tribesman Wizard",
        "Indian Tribe Knight Warlord" => "Indian Tribesman Warlord",

        "Mayan Tribe Knight" => "Mayan Tribesman",   
        "Mayan Tribe Knight Warrior" => "Mayan Tribesman Warrior",
        "Mayan Tribe Knight Wizard" => "Mayan Tribesman Wizard",
        "Mayan Tribe Knight Warlord" => "Mayan Tribesman Warlord",

        "Medieval Hooded Girl" => "Hooded Girl",       
        "Medieval Hooded Girl Warrior" => "Hooded Girl Warrior",
        "Medieval Hooded Girl Wizard" => "Hooded Girl Wizard",
        "Medieval Hooded Girl Warlord" => "Hooded Girl Warlord",

        "Satyr_1" => "Satyr",             
        "Satyr_1 Warrior" => "Satyr Warrior",
        "Satyr_1 Wizard" => "Satyr Wizard",
        "Satyr_1 Warlord" => "Satyr Warlord",

        "Satyr_2" => "Satyr Changling",   
        "Satyr_2 Warrior" => "Satyr Changling Warrior",
        "Satyr_2 Wizard" => "Satyr Changling Wizard",
        "Satyr_2 Warlord" => "Satyr Changling Warlord",

        "Satyr_3" => "Satyr Aggressor",   
        "Satyr_3 Warrior" => "Satyr Aggressor Warrior",
        "Satyr_3 Wizard" => "Satyr Aggressor Wizard",
        "Satyr_3 Warlord" => "Satyr Aggressor Warlord",


        // Humanoid
        "Blacksmith Guy" => "Blacksmith",        
        "Blacksmith Guy Warrior" => "Blacksmith Warrior",
        "Blacksmith Guy Wizard" => "Blacksmith Wizard",
        "Blacksmith Guy Warlord" => "Blacksmith Warlord",

        "Chibi Prisoner Guy" => "Prisoner",          
        "Chibi Prisoner Guy Warrior" => "Prisoner Warrior",
        "Chibi Prisoner Guy Wizard" => "Prisoner Wizard",
        "Chibi Prisoner Guy Warlord" => "Prisoner Warlord",

        "Gnome_1" => "Gnome",             
        "Gnome_1 Warrior" => "Gnome Warrior",
        "Gnome_1 Wizard" => "Gnome Wizard",
        "Gnome_1 Warlord" => "Gnome Warlord",

        "Gnome_2" => "Gnome Leader",      
        "Gnome_2 Warrior" => "Gnome Leader Warrior",
        "Gnome_2 Wizard" => "Gnome Leader Wizard",
        "Gnome_2 Warlord" => "Gnome Leader Warlord",

        "Gnome_3" => "Gnome Trainer",     
        "Gnome_3 Warrior" => "Gnome Trainer Warrior",
        "Gnome_3 Wizard" => "Gnome Trainer Wizard",
        "Gnome_3 Warlord" => "Gnome Trainer Warlord",

        "Knight_1" => "Knight",            
        "Knight_1 Warrior" => "Knight Warrior",
        "Knight_1 Wizard" => "Knight Wizard",
        "Knight_1 Warlord" => "Knight Warlord",

        "Knight_2" => "Fighter",           
        "Knight_2 Warrior" => "Fighter Warrior",
        "Knight_2 Wizard" => "Fighter Wizard",
        "Knight_2 Warlord" => "Fighter Warlord",

        "Knight_3" => "Champion",          
        "Knight_3 Warrior" => "Champion Warrior",
        "Knight_3 Wizard" => "Champion Wizard",
        "Knight_3 Warlord" => "Champion Warlord",

        "Medieval Commander" => "Commander",         
        "Medieval Commander Warrior" => "Commander Warrior",
        "Medieval Commander Wizard" => "Commander Wizard",
        "Medieval Commander Warlord" => "Commander Warlord",

        "Medieval Thug" => "Thug",              
        "Medieval Thug Warrior" => "Thug Warrior",
        "Medieval Thug Wizard" => "Thug Wizard",
        "Medieval Thug Warlord" => "Thug Warlord",

        "Medieval Warrior" => "Berserker",         
        "Medieval Warrior Warrior" => "Berserker Warrior",
        "Medieval Warrior Wizard" => "Berserker Wizard",
        "Medieval Warrior Warlord" => "Berserker Warlord",

        "Medieval Warrior Girl" => "Huntress",          
        "Medieval Warrior Girl Warrior" => "Huntress Warrior",
        "Medieval Warrior Girl Wizard" => "Huntress Wizard",
        "Medieval Warrior Girl Warlord" => "Huntress Warlord",

        "Romanian Settler" => "Settler",           
        "Romanian Settler Warrior" => "Settler Warrior",
        "Romanian Settler Wizard" => "Settler Wizard",
        "Romanian Settler Warlord" => "Settler Warlord",


        // Undead
        "Archer Guy" => "Undead Archer",     
        "Archer Guy Warrior" => "Undead Archer Warrior",
        "Archer Guy Wizard" => "Undead Archer Wizard",
        "Archer Guy Warlord" => "Undead Archer Warlord",

        "Barbarian Warrior" => "Barbarian",         
        "Barbarian Warrior Warrior" => "Barbarian Warrior",
        "Barbarian Warrior Wizard" => "Barbarian Wizard",
        "Barbarian Warrior Warlord" => "Barbarian Warlord",

        "Ghoul" => "Ghoul",
        "Ghoul Warrior" => "Ghoul Warrior",
        "Ghoul Wizard" => "Ghoul Wizard",
        "Ghoul Warlord" => "Ghoul Warlord",

        "Lich" => "Lich",  
        "Lich Warrior" => "Lich Warrior",
        "Lich Wizard" => "Lich Wizard",
        "Lich Warlord" => "Lich Warlord",

        "Medieval Mage" => "Undead Priest",     
        "Medieval Mage Warrior" => "Undead Priest Warrior",
        "Medieval Mage Wizard" => "Undead Priest Wizard",
        "Medieval Mage Warlord" => "Undead Priest Warlord",

        "Mummy" => "Undead Mummy",      
        "Mummy Warrior" => "Undead Mummy Warrior",
        "Mummy Wizard" => "Undead Mummy Wizard",
        "Mummy Warlord" => "Undead Mummy Warlord",

        "Skeleton_1" => "Skeleton",          
        "Skeleton_1 Warrior" => "Skeleton Warrior",
        "Skeleton_1 Wizard" => "Skeleton Wizard",
        "Skeleton_1 Warlord" => "Skeleton Warlord",

        "Skeleton_2" => "Brittle Bone",      
        "Skeleton_2 Warrior" => "Brittle Bone Warrior",
        "Skeleton_2 Wizard" => "Brittle Bone Wizard",
        "Skeleton_2 Warlord" => "Brittle Bone Warlord",

        "Skeleton_3" => "Skeledon",          
        "Skeleton_3 Warrior" => "Skeledon Warrior",
        "Skeleton_3 Wizard" => "Skeledon Wizard",
        "Skeleton_3 Warlord" => "Skeledon Warlord",

        "Undead Archer_1" => "Undead Archer",     
        "Undead Archer_1 Warrior" => "Undead Archer Warrior",
        "Undead Archer_1 Wizard" => "Undead Archer Wizard",
        "Undead Archer_1 Warlord" => "Undead Archer Warlord",

        "Undead Archer_2" => "Undead Hunter",     
        "Undead Archer_2 Warrior" => "Undead Hunter Warrior",
        "Undead Archer_2 Wizard" => "Undead Hunter Wizard",
        "Undead Archer_2 Warlord" => "Undead Hunter Warlord",

        "Undead Archer_3" => "Undead Ranger",
        "Undead Archer_3 Warrior" => "Undead Ranger Warrior",
        "Undead Archer_3 Wizard" => "Undead Ranger Wizard",
        "Undead Archer_3 Warlord" => "Undead Ranger Warlord",

        "Undead Magician_1" => "Undead Magician",   
        "Undead Magician_1 Warrior" => "Undead Magician Warrior",
        "Undead Magician_1 Wizard" => "Undead Magician Wizard",
        "Undead Magician_1 Warlord" => "Undead Magician Warlord",

        "Undead Magician_2" => "Undead Conjurer",   
        "Undead Magician_2 Warrior" => "Undead Conjurer Warrior",
        "Undead Magician_2 Wizard" => "Undead Conjurer Wizard",
        "Undead Magician_2 Warlord" => "Undead Conjurer Warlord",

        "Undead Magician_3" => "Undead Summoner", 
        "Undead Magician_3 Warrior" => "Undead Summoner Warrior",
        "Undead Magician_3 Wizard" => "Undead Summoner Wizard",
        "Undead Magician_3 Warlord" => "Undead Summoner Warlord",

        _ => name.as_str()
    };

    converted_name.to_string()
}


// function is used to convert "special" creature names into normal creature names for use in referencing sprite images
pub fn get_sprite_name_from_player_name(name: String) -> &'static str {
    
    match name.as_str() {
        // Aquatic
        "Archer_1" => "Archer_1",
        "Archer_1 Warrior" => "Archer_1",
        "Archer_1 Wizard" => "Archer_1",
        "Archer_1 Warlord" => "Archer_1",

        "Archer_2" => "Archer_2",
        "Archer_2 Warrior" => "Archer_2",
        "Archer_2 Wizard" => "Archer_2",
        "Archer_2 Warlord" => "Archer_2",

        "Archer_3" => "Archer_3",
        "Archer_3 Warrior" => "Archer_3",
        "Archer_3 Wizard" => "Archer_3",
        "Archer_3 Warlord" => "Archer_3",

        "Elf Archer_1" => "Elf Archer_1",
        "Elf Archer_1 Warrior" => "Elf Archer_1",
        "Elf Archer_1 Wizard" => "Elf Archer_1",
        "Elf Archer_1 Warlord" => "Elf Archer_1",

        "Elf Archer_2" => "Elf Archer_2",
        "Elf Archer_2 Warrior" => "Elf Archer_2",
        "Elf Archer_2 Wizard" => "Elf Archer_2",
        "Elf Archer_2 Warlord" => "Elf Archer_2",

        "Elf Archer_3" => "Elf Archer_3",
        "Elf Archer_3 Warrior" => "Elf Archer_3",
        "Elf Archer_3 Wizard" => "Elf Archer_3",
        "Elf Archer_3 Warlord" => "Elf Archer_3",

        "Evil Bald Guy" => "Evil Bald Guy",
        "Evil Bald Guy Warrior" => "Evil Bald Guy",
        "Evil Bald Guy Wizard" => "Evil Bald Guy",
        "Evil Bald Guy Warlord" => "Evil Bald Guy",

        "Frontier Defender Spartan Knight" => "Frontier Defender Spartan Knight",
        "Frontier Defender Spartan Knight Warrior" => "Frontier Defender Spartan Knight",
        "Frontier Defender Spartan Knight Wizard" => "Frontier Defender Spartan Knight",
        "Frontier Defender Spartan Knight Warlord" => "Frontier Defender Spartan Knight",

        "Greek Warrior" => "Greek Warrior",
        "Greek Warrior Warrior" => "Greek Warrior",
        "Greek Warrior Wizard" => "Greek Warrior",
        "Greek Warrior Warlord" => "Greek Warrior",

        "Monk Guy" => "Monk Guy",
        "Monk Guy Warrior" => "Monk Guy",
        "Monk Guy Wizard" => "Monk Guy",
        "Monk Guy Warlord" => "Monk Guy",

        "Old Guy" => "Old Guy",
        "Old Guy Warrior" => "Old Guy",
        "Old Guy Wizard" => "Old Guy",
        "Old Guy Warlord" => "Old Guy",

        "Spartan Knight with Spear" => "Spartan Knight with Spear",
        "Spartan Knight with Spear Warrior" => "Spartan Knight with Spear",
        "Spartan Knight with Spear Wizard" => "Spartan Knight with Spear",
        "Spartan Knight with Spear Warlord" => "Spartan Knight with Spear",


        // Beast
        "Gnoll_1" => "Gnoll_1",
        "Gnoll_1 Warrior" => "Gnoll_1",
        "Gnoll_1 Wizard" => "Gnoll_1",
        "Gnoll_1 Warlord" => "Gnoll_1",

        "Gnoll_2" => "Gnoll_2",
        "Gnoll_2 Warrior" => "Gnoll_2",
        "Gnoll_2 Wizard" => "Gnoll_2",
        "Gnoll_2 Warlord" => "Gnoll_2",

        "Gnoll_3" => "Gnoll_3",
        "Gnoll_3 Warrior" => "Gnoll_3",
        "Gnoll_3 Wizard" => "Gnoll_3",
        "Gnoll_3 Warlord" => "Gnoll_3",

        "Goblin" => "Goblin",
        "Goblin Warrior" => "Goblin",
        "Goblin Wizard" => "Goblin",
        "Goblin Warlord" => "Goblin",

        "Goblin_1" => "Goblin_1",
        "Goblin_1 Warrior" => "Goblin_1",
        "Goblin_1 Wizard" => "Goblin_1",
        "Goblin_1 Warlord" => "Goblin_1",

        "Goblin_2" => "Goblin_2",
        "Goblin_2 Warrior" => "Goblin_2",
        "Goblin_2 Wizard" => "Goblin_2",
        "Goblin_2 Warlord" => "Goblin_2",

        "Goblin_3" => "Goblin_3",
        "Goblin_3 Warrior" => "Goblin_3",
        "Goblin_3 Wizard" => "Goblin_3",
        "Goblin_3 Warlord" => "Goblin_3",

        "Heavy Armored Defender Knight" => "Heavy Armored Defender Knight",
        "Heavy Armored Defender Knight Warrior" => "Heavy Armored Defender Knight",
        "Heavy Armored Defender Knight Wizard" => "Heavy Armored Defender Knight",
        "Heavy Armored Defender Knight Warlord" => "Heavy Armored Defender Knight",

        "Medieval Masked Guy" => "Medieval Masked Guy",
        "Medieval Masked Guy Warrior" => "Medieval Masked Guy",
        "Medieval Masked Guy Wizard" => "Medieval Masked Guy",
        "Medieval Masked Guy Warlord" => "Medieval Masked Guy",

        "Ogre" => "Ogre",
        "Ogre Warrior" => "Ogre",
        "Ogre Wizard" => "Ogre",
        "Ogre Warlord" => "Ogre",

        "Orc" => "Orc",
        "Orc Warrior" => "Orc",
        "Orc Wizard" => "Orc",
        "Orc Warlord" => "Orc",

        "Persian Warrior" => "Persian Warrior",
        "Persian Warrior Warrior" => "Persian Warrior",
        "Persian Warrior Wizard" => "Persian Warrior",
        "Persian Warrior Warlord" => "Persian Warrior",

        "Shamans_1" => "Shamans_1",
        "Shamans_1 Warrior" => "Shamans_1",
        "Shamans_1 Wizard" => "Shamans_1",
        "Shamans_1 Warlord" => "Shamans_1",

        "Shamans_2" => "Shamans_2",
        "Shamans_2 Warrior" => "Shamans_2",
        "Shamans_2 Wizard" => "Shamans_2",
        "Shamans_2 Warlord" => "Shamans_2",

        "Shamans_3" => "Shamans_3",
        "Shamans_3 Warrior" => "Shamans_3",
        "Shamans_3 Wizard" => "Shamans_3",
        "Shamans_3 Warlord" => "Shamans_3",


        // Dark
        "Assassin Guy" => "Assassin Guy",
        "Assassin Guy Warrior" => "Assassin Guy",
        "Assassin Guy Wizard" => "Assassin Guy",
        "Assassin Guy Warlord" => "Assassin Guy",

        "Black Ninja" => "Black Ninja",
        "Black Ninja Warrior" => "Black Ninja",
        "Black Ninja Wizard" => "Black Ninja",
        "Black Ninja Warlord" => "Black Ninja",

        "Dark_Elves_1" => "Dark_Elves_1",
        "Dark_Elves_1 Warrior" => "Dark_Elves_1",
        "Dark_Elves_1 Wizard" => "Dark_Elves_1",
        "Dark_Elves_1 Warlord" => "Dark_Elves_1",

        "Dark_Elves_2" => "Dark_Elves_2",
        "Dark_Elves_2 Warrior" => "Dark_Elves_2",
        "Dark_Elves_2 Wizard" => "Dark_Elves_2",
        "Dark_Elves_2 Warlord" => "Dark_Elves_2",

        "Dark_Elves_3" => "Dark_Elves_3",
        "Dark_Elves_3 Warrior" => "Dark_Elves_3",
        "Dark_Elves_3 Wizard" => "Dark_Elves_3",
        "Dark_Elves_3 Warlord" => "Dark_Elves_3",

        "Medieval King" => "Medieval King",
        "Medieval King Warrior" => "Medieval King",
        "Medieval King Wizard" => "Medieval King",
        "Medieval King Warlord" => "Medieval King",

        "Medieval Sergeant" => "Medieval Sergeant",
        "Medieval Sergeant Warrior" => "Medieval Sergeant",
        "Medieval Sergeant Wizard" => "Medieval Sergeant",
        "Medieval Sergeant Warlord" => "Medieval Sergeant",

        "Pirate" => "Pirate",
        "Pirate Warrior" => "Pirate",
        "Pirate Wizard" => "Pirate",
        "Pirate Warlord" => "Pirate",

        "Pumpkin Head Guy" => "Pumpkin Head Guy",
        "Pumpkin Head Guy Warrior" => "Pumpkin Head Guy",
        "Pumpkin Head Guy Wizard" => "Pumpkin Head Guy",
        "Pumpkin Head Guy Warlord" => "Pumpkin Head Guy",

        "Rouge" => "Rouge",
        "Rouge Warrior" => "Rouge",
        "Rouge Wizard" => "Rouge",
        "Rouge Warlord" => "Rouge",

        "Skull Knight" => "Skull Knight",
        "Skull Knight Warrior" => "Skull Knight",
        "Skull Knight Wizard" => "Skull Knight",
        "Skull Knight Warlord" => "Skull Knight",

        "Thief" => "Thief",
        "Thief Warrior" => "Thief",
        "Thief Wizard" => "Thief",
        "Thief Warlord" => "Thief",

        "Vampire" => "Vampire",
        "Vampire Warrior" => "Vampire",
        "Vampire Wizard" => "Vampire",
        "Vampire Warlord" => "Vampire",

        "Very Heavy Armored Frontier Defender" => "Very Heavy Armored Frontier Defender",
        "Very Heavy Armored Frontier Defender Warrior" => "Very Heavy Armored Frontier Defender",
        "Very Heavy Armored Frontier Defender Wizard" => "Very Heavy Armored Frontier Defender",
        "Very Heavy Armored Frontier Defender Warlord" => "Very Heavy Armored Frontier Defender",

        "White Ninja" => "White Ninja",
        "White Ninja Warrior" => "White Ninja",
        "White Ninja Wizard" => "White Ninja",
        "White Ninja Warlord" => "White Ninja",


        // Demon
        "Anubis" => "Anubis",
        "Anubis Warrior" => "Anubis",
        "Anubis Wizard" => "Anubis",
        "Anubis Warlord" => "Anubis",

        "Demon Archer_1" => "Demon Archer_1",
        "Demon Archer_1 Warrior" => "Demon Archer_1",
        "Demon Archer_1 Wizard" => "Demon Archer_1",
        "Demon Archer_1 Warlord" => "Demon Archer_1",

        "Demon Archer_2" => "Demon Archer_2",
        "Demon Archer_2 Warrior" => "Demon Archer_2",
        "Demon Archer_2 Wizard" => "Demon Archer_2",
        "Demon Archer_2 Warlord" => "Demon Archer_2",

        "Demon Archer_3" => "Demon Archer_3",
        "Demon Archer_3 Warrior" => "Demon Archer_3",
        "Demon Archer_3 Wizard" => "Demon Archer_3",
        "Demon Archer_3 Warlord" => "Demon Archer_3",

        "Egyptian Mummy" => "Egyptian Mummy",
        "Egyptian Mummy Warrior" => "Egyptian Mummy",
        "Egyptian Mummy Wizard" => "Egyptian Mummy",
        "Egyptian Mummy Warlord" => "Egyptian Mummy",

        "Egyptian Sentry" => "Egyptian Sentry",
        "Egyptian Sentry Warrior" => "Egyptian Sentry",
        "Egyptian Sentry Wizard" => "Egyptian Sentry",
        "Egyptian Sentry Warlord" => "Egyptian Sentry",

        "Magician_1" => "Magician_1",
        "Magician_1 Warrior" => "Magician_1",
        "Magician_1 Wizard" => "Magician_1",
        "Magician_1 Warlord" => "Magician_1",

        "Magician_2" => "Magician_2",
        "Magician_2 Warrior" => "Magician_2",
        "Magician_2 Wizard" => "Magician_2",
        "Magician_2 Warlord" => "Magician_2",

        "Magician_3" => "Magician_3",
        "Magician_3 Warrior" => "Magician_3",
        "Magician_3 Wizard" => "Magician_3",
        "Magician_3 Warlord" => "Magician_3",

        "Medieval Knight" => "Medieval Knight",
        "Medieval Knight Warrior" => "Medieval Knight",
        "Medieval Knight Wizard" => "Medieval Knight",
        "Medieval Knight Warlord" => "Medieval Knight",

        "Reaper_Man_1" => "Reaper_Man_1",
        "Reaper_Man_1 Warrior" => "Reaper_Man_1",
        "Reaper_Man_1 Wizard" => "Reaper_Man_1",
        "Reaper_Man_1 Warlord" => "Reaper_Man_1",

        "Reaper_Man_2" => "Reaper_Man_2",
        "Reaper_Man_2 Warrior" => "Reaper_Man_2",
        "Reaper_Man_2 Wizard" => "Reaper_Man_2",
        "Reaper_Man_2 Warlord" => "Reaper_Man_2",

        "Reaper_Man_3" => "Reaper_Man_3",
        "Reaper_Man_3 Warrior" => "Reaper_Man_3",
        "Reaper_Man_3 Wizard" => "Reaper_Man_3",
        "Reaper_Man_3 Warlord" => "Reaper_Man_3",

        "Templar Knight" => "Templar Knight",
        "Templar Knight Warrior" => "Templar Knight",
        "Templar Knight Wizard" => "Templar Knight",
        "Templar Knight Warlord" => "Templar Knight",

        "White Armored Knight" => "White Armored Knight",
        "White Armored Knight Warrior" => "White Armored Knight",
        "White Armored Knight Wizard" => "White Armored Knight",
        "White Armored Knight Warlord" => "White Armored Knight",


        // Dragon
        "Death_Knight" => "Death_Knight",
        "Death_Knight Warrior" => "Death_Knight",
        "Death_Knight Wizard" => "Death_Knight",
        "Death_Knight Warlord" => "Death_Knight",

        "Demons_of_Darkness_1" => "Demons_of_Darkness_1",
        "Demons_of_Darkness_1 Warrior" => "Demons_of_Darkness_1",
        "Demons_of_Darkness_1 Wizard" => "Demons_of_Darkness_1",
        "Demons_of_Darkness_1 Warlord" => "Demons_of_Darkness_1",

        "Demons_of_Darkness_2" => "Demons_of_Darkness_2",
        "Demons_of_Darkness_2 Warrior" => "Demons_of_Darkness_2",
        "Demons_of_Darkness_2 Wizard" => "Demons_of_Darkness_2",
        "Demons_of_Darkness_2 Warlord" => "Demons_of_Darkness_2",

        "Demons_of_Darkness_3" => "Demons_of_Darkness_3",
        "Demons_of_Darkness_3 Warrior" => "Demons_of_Darkness_3",
        "Demons_of_Darkness_3 Wizard" => "Demons_of_Darkness_3",
        "Demons_of_Darkness_3 Warlord" => "Demons_of_Darkness_3",

        "Devil" => "Devil",
        "Devil Warrior" => "Devil",
        "Devil Wizard" => "Devil",
        "Devil Warlord" => "Devil",

        "Fallen_Angels_1" => "Fallen_Angels_1",
        "Fallen_Angels_1 Warrior" => "Fallen_Angels_1",
        "Fallen_Angels_1 Wizard" => "Fallen_Angels_1",
        "Fallen_Angels_1 Warlord" => "Fallen_Angels_1",

        "Fallen_Angels_2" => "Fallen_Angels_2",
        "Fallen_Angels_2 Warrior" => "Fallen_Angels_2",
        "Fallen_Angels_2 Wizard" => "Fallen_Angels_2",
        "Fallen_Angels_2 Warlord" => "Fallen_Angels_2",

        "Fallen_Angels_3" => "Fallen_Angels_3",
        "Fallen_Angels_3 Warrior" => "Fallen_Angels_3",
        "Fallen_Angels_3 Wizard" => "Fallen_Angels_3",
        "Fallen_Angels_3 Warlord" => "Fallen_Angels_3",

        "Golem_1" => "Golem_1",
        "Golem_1 Warrior" => "Golem_1",
        "Golem_1 Wizard" => "Golem_1",
        "Golem_1 Warlord" => "Golem_1",

        "Golem_2" => "Golem_2",
        "Golem_2 Warrior" => "Golem_2",
        "Golem_2 Wizard" => "Golem_2",
        "Golem_2 Warlord" => "Golem_2",

        "Golem_3" => "Golem_3",
        "Golem_3 Warrior" => "Golem_3",
        "Golem_3 Wizard" => "Golem_3",
        "Golem_3 Warlord" => "Golem_3",

        "Hell_Knight" => "Hell_Knight",
        "Hell_Knight Warrior" => "Hell_Knight",
        "Hell_Knight Wizard" => "Hell_Knight",
        "Hell_Knight Warlord" => "Hell_Knight",

        "Skeleton" => "Skeleton",
        "Skeleton Warrior" => "Skeleton",
        "Skeleton Wizard" => "Skeleton",
        "Skeleton Warlord" => "Skeleton",

        "Succubus" => "Succubus",
        "Succubus Warrior" => "Succubus",
        "Succubus Wizard" => "Succubus",
        "Succubus Warlord" => "Succubus",

        "Zombie" => "Zombie",
        "Zombie Warrior" => "Zombie",
        "Zombie Wizard" => "Zombie",
        "Zombie Warlord" => "Zombie",


        // Elemental
        "Black Wizard" => "Black Wizard",
        "Black Wizard Warrior" => "Black Wizard",
        "Black Wizard Wizard" => "Black Wizard",
        "Black Wizard Warlord" => "Black Wizard",

        "Devil Masked Guy" => "Devil Masked Guy",
        "Devil Masked Guy Warrior" => "Devil Masked Guy",
        "Devil Masked Guy Wizard" => "Devil Masked Guy",
        "Devil Masked Guy Warlord" => "Devil Masked Guy",

        "Inca Tribe" => "Inca Tribe",
        "Inca Tribe Warrior" => "Inca Tribe",
        "Inca Tribe Wizard" => "Inca Tribe",
        "Inca Tribe Warlord" => "Inca Tribe",

        "Indian Tribe Knight" => "Indian Tribe Knight",
        "Indian Tribe Knight Warrior" => "Indian Tribe Knight",
        "Indian Tribe Knight Wizard" => "Indian Tribe Knight",
        "Indian Tribe Knight Warlord" => "Indian Tribe Knight",

        "Elemental_Magician_1" => "Elemental_Magician_1",
        "Elemental_Magician_1 Warrior" => "Elemental_Magician_1",
        "Elemental_Magician_1 Wizard" => "Elemental_Magician_1",
        "Elemental_Magician_1 Warlord" => "Elemental_Magician_1",

        "Elemental_Magician_2" => "Elemental_Magician_2",
        "Elemental_Magician_2 Warrior" => "Elemental_Magician_2",
        "Elemental_Magician_2 Wizard" => "Elemental_Magician_2",
        "Elemental_Magician_2 Warlord" => "Elemental_Magician_2",

        "Elemental_Magician_3" => "Elemental_Magician_3",
        "Elemental_Magician_3 Warrior" => "Elemental_Magician_3",
        "Elemental_Magician_3 Wizard" => "Elemental_Magician_3",
        "Elemental_Magician_3 Warlord" => "Elemental_Magician_3",

        "Mayan Tribe Knight" => "Mayan Tribe Knight",
        "Mayan Tribe Knight Warrior" => "Mayan Tribe Knight",
        "Mayan Tribe Knight Wizard" => "Mayan Tribe Knight",
        "Mayan Tribe Knight Warlord" => "Mayan Tribe Knight",

        "Medieval Hooded Girl" => "Medieval Hooded Girl",
        "Medieval Hooded Girl Warrior" => "Medieval Hooded Girl",
        "Medieval Hooded Girl Wizard" => "Medieval Hooded Girl",
        "Medieval Hooded Girl Warlord" => "Medieval Hooded Girl",

        "Satyr_1" => "Satyr_1",
        "Satyr_1 Warrior" => "Satyr_1",
        "Satyr_1 Wizard" => "Satyr_1",
        "Satyr_1 Warlord" => "Satyr_1",

        "Satyr_2" => "Satyr_2",
        "Satyr_2 Warrior" => "Satyr_2",
        "Satyr_2 Wizard" => "Satyr_2",
        "Satyr_2 Warlord" => "Satyr_2",

        "Satyr_3" => "Satyr_3",
        "Satyr_3 Warrior" => "Satyr_3",
        "Satyr_3 Wizard" => "Satyr_3",
        "Satyr_3 Warlord" => "Satyr_3",


        // Humanoid
        "Blacksmith Guy" => "Blacksmith Guy",
        "Blacksmith Guy Warrior" => "Blacksmith Guy",
        "Blacksmith Guy Wizard" => "Blacksmith Guy",
        "Blacksmith Guy Warlord" => "Blacksmith Guy",

        "Chibi Prisoner Guy" => "Chibi Prisoner Guy",
        "Chibi Prisoner Guy Warrior" => "Chibi Prisoner Guy",
        "Chibi Prisoner Guy Wizard" => "Chibi Prisoner Guy",
        "Chibi Prisoner Guy Warlord" => "Chibi Prisoner Guy",

        "Gnome_1" => "Gnome_1",
        "Gnome_1 Warrior" => "Gnome_1",
        "Gnome_1 Wizard" => "Gnome_1",
        "Gnome_1 Warlord" => "Gnome_1",

        "Gnome_2" => "Gnome_2",
        "Gnome_2 Warrior" => "Gnome_2",
        "Gnome_2 Wizard" => "Gnome_2",
        "Gnome_2 Warlord" => "Gnome_2",

        "Gnome_3" => "Gnome_3",
        "Gnome_3 Warrior" => "Gnome_3",
        "Gnome_3 Wizard" => "Gnome_3",
        "Gnome_3 Warlord" => "Gnome_3",

        "Knight_1" => "Knight_1",
        "Knight_1 Warrior" => "Knight_1",
        "Knight_1 Wizard" => "Knight_1",
        "Knight_1 Warlord" => "Knight_1",

        "Knight_2" => "Knight_2",
        "Knight_2 Warrior" => "Knight_2",
        "Knight_2 Wizard" => "Knight_2",
        "Knight_2 Warlord" => "Knight_2",

        "Knight_3" => "Knight_3",
        "Knight_3 Warrior" => "Knight_3",
        "Knight_3 Wizard" => "Knight_3",
        "Knight_3 Warlord" => "Knight_3",

        "Medieval Commander" => "Medieval Commander",
        "Medieval Commander Warrior" => "Medieval Commander",
        "Medieval Commander Wizard" => "Medieval Commander",
        "Medieval Commander Warlord" => "Medieval Commander",

        "Medieval Thug" => "Medieval Thug",
        "Medieval Thug Warrior" => "Medieval Thug",
        "Medieval Thug Wizard" => "Medieval Thug",
        "Medieval Thug Warlord" => "Medieval Thug",

        "Medieval Warrior" => "Medieval Warrior",
        "Medieval Warrior Warrior" => "Medieval Warrior",
        "Medieval Warrior Wizard" => "Medieval Warrior",
        "Medieval Warrior Warlord" => "Medieval Warrior",

        "Medieval Warrior Girl" => "Medieval Warrior Girl",
        "Medieval Warrior Girl Warrior" => "Medieval Warrior Girl",
        "Medieval Warrior Girl Wizard" => "Medieval Warrior Girl",
        "Medieval Warrior Girl Warlord" => "Medieval Warrior Girl",

        "Romanian Settler" => "Romanian Settler",
        "Romanian Settler Warrior" => "Romanian Settler",
        "Romanian Settler Wizard" => "Romanian Settler",
        "Romanian Settler Warlord" => "Romanian Settler",


        // Undead
        "Archer Guy" => "Archer Guy",
        "Archer Guy Warrior" => "Archer Guy",
        "Archer Guy Wizard" => "Archer Guy",
        "Archer Guy Warlord" => "Archer Guy",

        "Barbarian Warrior" => "Barbarian Warrior",
        "Barbarian Warrior Warrior" => "Barbarian Warrior",
        "Barbarian Warrior Wizard" => "Barbarian Warrior",
        "Barbarian Warrior Warlord" => "Barbarian Warrior",

        "Ghoul" => "Ghoul",
        "Ghoul Warrior" => "Ghoul",
        "Ghoul Wizard" => "Ghoul",
        "Ghoul Warlord" => "Ghoul",

        "Lich" => "Lich",
        "Lich Warrior" => "Lich",
        "Lich Wizard" => "Lich",
        "Lich Warlord" => "Lich",

        "Undead_Magician_1" => "Undead_Magician_1",
        "Undead_Magician_1 Warrior" => "Undead_Magician_1",
        "Undead_Magician_1 Wizard" => "Undead_Magician_1",
        "Undead_Magician_1 Warlord" => "Undead_Magician_1",

        "Undead_Magician_2" => "Undead_Magician_2",
        "Undead_Magician_2 Warrior" => "Undead_Magician_2",
        "Undead_Magician_2 Wizard" => "Undead_Magician_2",
        "Undead_Magician_2 Warlord" => "Undead_Magician_2",

        "Undead_Magician_3" => "Undead_Magician_3",
        "Undead_Magician_3 Warrior" => "Undead_Magician_3",
        "Undead_Magician_3 Wizard" => "Undead_Magician_3",
        "Undead_Magician_3 Warlord" => "Undead_Magician_3",

        "Medieval Mage" => "Medieval Mage",
        "Medieval Mage Warrior" => "Medieval Mage",
        "Medieval Mage Wizard" => "Medieval Mage",
        "Medieval Mage Warlord" => "Medieval Mage",

        "Mummy" => "Mummy",
        "Mummy Warrior" => "Mummy",
        "Mummy Wizard" => "Mummy",
        "Mummy Warlord" => "Mummy",

        "Skeleton_1" => "Skeleton_1",
        "Skeleton_1 Warrior" => "Skeleton_1",
        "Skeleton_1 Wizard" => "Skeleton_1",
        "Skeleton_1 Warlord" => "Skeleton_1",

        "Skeleton_2" => "Skeleton_2",
        "Skeleton_2 Warrior" => "Skeleton_2",
        "Skeleton_2 Wizard" => "Skeleton_2",
        "Skeleton_2 Warlord" => "Skeleton_2",

        "Skeleton_3" => "Skeleton_3",
        "Skeleton_3 Warrior" => "Skeleton_3",
        "Skeleton_3 Wizard" => "Skeleton_3",
        "Skeleton_3 Warlord" => "Skeleton_3",

        "Undead Archer_1" => "Undead Archer_1",
        "Undead Archer_1 Warrior" => "Undead Archer_1",
        "Undead Archer_1 Wizard" => "Undead Archer_1",
        "Undead Archer_1 Warlord" => "Undead Archer_1",

        "Undead Archer_2" => "Undead Archer_2",
        "Undead Archer_2 Warrior" => "Undead Archer_2",
        "Undead Archer_2 Wizard" => "Undead Archer_2",
        "Undead Archer_2 Warlord" => "Undead Archer_2",

        "Undead Archer_3" => "Undead Archer_3",
        "Undead Archer_3 Warrior" => "Undead Archer_3",
        "Undead Archer_3 Wizard" => "Undead Archer_3",
        "Undead Archer_3 Warlord" => "Undead Archer_3",

        _ => ""
    }
}


pub fn _generate_wizard_variant(mut creature: Player) {

    // main stats
    creature.base_stats.health -= creature.base_stats.health /4;                        // -25% health
    creature.base_stats.mana += creature.base_stats.mana /4;                            // +25% mana
    creature.base_stats.stamina -= creature.base_stats.stamina /4;                      // -25% stamina

    creature.base_stats.strength -= creature.base_stats.strength /4;                    // -25% strength
    creature.base_stats.intellect += creature.base_stats.intellect /4;                  // +25% intellect
    creature.base_stats.dexterity -= creature.base_stats.dexterity /4;                  // -25% dexterity

    // battle stats
    creature.base_stats.physical_attack -= creature.base_stats.physical_attack /4;      // -25% physical attack
    creature.base_stats.physical_defence -= creature.base_stats.physical_defence /4;    // -25% physical defence
    creature.base_stats.magical_attack += creature.base_stats.magical_attack /4;        // +25% magical attack
    creature.base_stats.magical_defence += creature.base_stats.magical_defence /4;      // +25% magical defence
    creature.base_stats.speed += creature.base_stats.speed /4;                          // +25% speed
    creature.base_stats.critical += creature.base_stats.critical /4;                    // +25% critical

    // recovery stats
    creature.base_stats.vitality -= creature.base_stats.vitality /4;                    // -25% vitality
    creature.base_stats.wisdom += creature.base_stats.wisdom /4;                        // +25% wisdom
    creature.base_stats.endurance -= creature.base_stats.endurance /4;                  // -25% endurance

    // hit chance stats
    creature.base_stats.accuracy += creature.base_stats.accuracy /4;                    // +25% accuracy
    creature.base_stats.magery += creature.base_stats.magery /4;                        // +25% magery

    // miss chance stats
    creature.base_stats.evasion += creature.base_stats.evasion /4;                      // +25% evasion
    creature.base_stats.resist += creature.base_stats.resist /4;                        // +25% resist

    // TOTAL
    creature.experience += creature.experience/4;                                       // +25% experience

    creature.recalculate_stats();

    // let creature_name = creature.name.to_owned() + " Wizard";
    creature.name = creature.name.to_owned() + " Wizard";

    let creature_soul = creature_generator::convert_soul_type_to_string(creature.soul.clone());

    let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + creature_soul.as_str() + "/" + creature.name.as_str() + ".json";

    // let soul_name = creature.slot.as_str();
    // let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + soul_name + "/" + creature_name.as_str() + ".json";
    // let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + soul_name + "/" + creature.name.as_str() + ".json";

    
    creature._save_generated_creature(file_path);
}

pub fn _generate_warrior_variant(mut creature: Player) {
    
    // main stats
    creature.base_stats.health += creature.base_stats.health /4;                        // +25% health
    creature.base_stats.mana -= creature.base_stats.mana /4;                            // -25% mana
    creature.base_stats.stamina += creature.base_stats.stamina /4;                      // +25% stamina

    creature.base_stats.strength += creature.base_stats.strength /4;                    // +25% strength
    creature.base_stats.intellect -= creature.base_stats.intellect /4;                  // -25% intellect
    creature.base_stats.dexterity += creature.base_stats.dexterity /4;                  // +25% dexterity

    // battle stats
    creature.base_stats.physical_attack += creature.base_stats.physical_attack /4;      // +25% physical attack
    creature.base_stats.physical_defence += creature.base_stats.physical_defence /4;    // +25% physical defence
    creature.base_stats.magical_attack -= creature.base_stats.magical_attack /4;        // -25% magical attack
    creature.base_stats.magical_defence -= creature.base_stats.magical_defence /4;      // -25% magical defence
    creature.base_stats.speed += creature.base_stats.speed /4;                          // +25% speed
    creature.base_stats.critical += creature.base_stats.critical /4;                    // +25% critical

    // recovery stats
    creature.base_stats.vitality += creature.base_stats.vitality /4;                    // +25% vitality
    creature.base_stats.wisdom -= creature.base_stats.wisdom /4;                        // -25% wisdom
    creature.base_stats.endurance += creature.base_stats.endurance /4;                  // +25% endurance

    // hit chance stats
    creature.base_stats.accuracy += creature.base_stats.accuracy /4;                    // +25% accuracy
    creature.base_stats.magery += creature.base_stats.magery /4;                        // +25% magery

    // miss chance stats
    creature.base_stats.evasion += creature.base_stats.evasion /4;                      // +25% evasion
    creature.base_stats.resist += creature.base_stats.resist /4;                        // +25% resist

    // TOTAL
    creature.experience += creature.experience/4;                                       // +25% experience

    creature.recalculate_stats();

    // let creature_name = creature.name.to_owned() + " Warrior";
    creature.name = creature.name.to_owned() + " Warrior";


    let creature_soul = creature_generator::convert_soul_type_to_string(creature.soul.clone());

    let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + creature_soul.as_str() + "/" + creature.name.as_str() + ".json";

    // let soul_name = creature.slot.as_str();

    // // let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + soul_name + "/" + creature_name.as_str() + ".json";
    // let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + soul_name + "/" + creature.name.as_str() + ".json";

    
    creature._save_generated_creature(file_path);
}

pub fn _generate_warlord_variant(mut creature: Player) {
    
    // main stats
    creature.base_stats.health += creature.base_stats.health /2;                        // +50% health
    creature.base_stats.mana += creature.base_stats.mana /2;                            // +50% mana
    creature.base_stats.stamina += creature.base_stats.stamina /2;                      // +50% stamina

    creature.base_stats.strength += creature.base_stats.strength /2;                    // +50% strength
    creature.base_stats.intellect += creature.base_stats.intellect /2;                  // +50% intellect
    creature.base_stats.dexterity += creature.base_stats.dexterity /2;                  // +50% dexterity

    // battle stats
    creature.base_stats.physical_attack += creature.base_stats.physical_attack /2;      // +50% physical attack
    creature.base_stats.physical_defence += creature.base_stats.physical_defence /2;    // +50% physical defence
    creature.base_stats.magical_attack += creature.base_stats.magical_attack /2;        // +50% magical attack
    creature.base_stats.magical_defence += creature.base_stats.magical_defence /2;      // +50% magical defence
    creature.base_stats.speed += creature.base_stats.speed /2;                          // +50% speed
    creature.base_stats.critical += creature.base_stats.critical /2;                    // +50% critical

    // recovery stats
    creature.base_stats.vitality += creature.base_stats.vitality /2;                    // +50% vitality
    creature.base_stats.wisdom += creature.base_stats.wisdom /2;                        // +50% wisdom
    creature.base_stats.endurance += creature.base_stats.endurance /2;                  // +50% endurance

    // hit chance stats
    creature.base_stats.accuracy += creature.base_stats.accuracy /2;                    // +50% accuracy
    creature.base_stats.magery += creature.base_stats.magery /2;                        // +50% magery

    // miss chance stats
    creature.base_stats.evasion += creature.base_stats.evasion /2;                      // +50% evasion
    creature.base_stats.resist += creature.base_stats.resist /2;                        // +50% resist

    // TOTAL
    creature.experience += creature.experience/2;                                       // +50% experience

    creature.recalculate_stats();

    // let creature_name = creature.name.to_owned() + " Warlord";
    creature.name = creature.name.to_owned() + " Warlord";


    let creature_soul = creature_generator::convert_soul_type_to_string(creature.soul.clone());

    let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + creature_soul.as_str() + "/" + creature.name.as_str() + ".json";

    // let soul_name = creature.slot.as_str();

    // // let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + soul_name + "/" + creature_name.as_str() + ".json";
    // let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + soul_name + "/" + creature.name.as_str() + ".json";

    
    creature._save_generated_creature(file_path);
}

pub fn _generate_all_creature_variants() {

    let creature_list = _get_creature_list();

    for (creature_name, soul_type) in creature_list.iter() {

        let creature_name = *creature_name;

        let soul_name = convert_soul_type_to_string(soul_type.clone());

        let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + soul_name.as_str() + "/" + creature_name + ".json";
        let creature: Player = load::load_saved_player(file_path.as_str());
        
        _generate_wizard_variant(creature.clone());
        _generate_warrior_variant(creature.clone());
        _generate_warlord_variant(creature.clone());
    }
}
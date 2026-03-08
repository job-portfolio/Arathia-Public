
use rand::Rng;

use crate::load;
use crate::character::{Player, Speciality};
use crate::generators::creature_generator::{self, SoulType};

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;

pub fn spawn_creature(soul_type: &SoulType, warlord_has_spawned: &bool) -> Player {

    let number_of_aquatic_creatures: u32 = 12;
    let number_of_beast_creatures: u32 = 15;
    let number_of_dark_creatures: u32 = 15;
    let number_of_demon_creatures: u32 = 15;
    let number_of_dragon_creatures: u32 = 15;
    let number_of_elemental_creatures: u32 = 12;
    let number_of_humanoid_creatures: u32 = 13;
    let number_of_undead_creatures: u32 = 15;

    let number_of_creatures: u32 = match soul_type {
        SoulType::Aquatic => number_of_aquatic_creatures,
        SoulType::Beast => number_of_beast_creatures,
        SoulType::Dark => number_of_dark_creatures,
        SoulType::Demon => number_of_demon_creatures,
        SoulType::Dragon => number_of_dragon_creatures,
        SoulType::Elemental => number_of_elemental_creatures,
        SoulType::Humanoid => number_of_humanoid_creatures,
        SoulType::Undead => number_of_undead_creatures
    };

    let roll: u32 = rand::thread_rng().gen_range(0..=number_of_creatures -1);

    let creature_reference: u32 = match soul_type {
        SoulType::Aquatic =>    roll,
        SoulType::Beast =>      number_of_aquatic_creatures + roll,
        SoulType::Dark =>       number_of_aquatic_creatures + number_of_beast_creatures + roll,
        SoulType::Demon =>      number_of_aquatic_creatures + number_of_beast_creatures + number_of_dark_creatures + roll,
        SoulType::Dragon =>     number_of_aquatic_creatures + number_of_beast_creatures + number_of_dark_creatures + number_of_demon_creatures + roll,
        SoulType::Elemental =>  number_of_aquatic_creatures + number_of_beast_creatures + number_of_dark_creatures + number_of_demon_creatures + number_of_dragon_creatures + roll,
        SoulType::Humanoid =>   number_of_aquatic_creatures + number_of_beast_creatures + number_of_dark_creatures + number_of_demon_creatures + number_of_dragon_creatures + number_of_elemental_creatures + roll,
        SoulType::Undead =>     number_of_aquatic_creatures + number_of_beast_creatures + number_of_dark_creatures + number_of_demon_creatures + number_of_dragon_creatures + number_of_elemental_creatures + number_of_humanoid_creatures + roll,
    };

    let creature_name: &str = creature_generator::get_creature_name_list()[creature_reference as usize];
    
    let soul_name: String = creature_generator::convert_soul_type_to_string(soul_type.clone());
    

    // check for Wizard, Warrior or Warlord modification
    // let is_warlord: bool = rand::thread_rng().gen_range(1..=1) == 1;
    // let is_warlord: bool = rand::thread_rng().gen_range(1..=25) == 1;
    let warrior_has_spawned: bool = rand::thread_rng().gen_range(1..=6) == 1;
    let wizard_has_spawned: bool = rand::thread_rng().gen_range(1..=6) == 1;

    if *warlord_has_spawned {
        let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + soul_name.as_str() + "/" + creature_name + " warlord.json";
        let mut creature: Player = load::load_saved_player(file_path.as_str());
        creature.special = Speciality::Warlord;
        randomise_creature_stats(&mut creature);
        unsafe {
            set_creature_level(&mut creature);
            // WARLORD_HAS_SPAWNED = true;
            // println!("WARLORD_HAS_SPAWNED set to {}", WARLORD_HAS_SPAWNED);
        }
        adjust_creature_experience_based_on_level(&mut creature);
        creature
    } else if wizard_has_spawned {
        let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + soul_name.as_str() + "/" + creature_name + " wizard.json";
        let mut creature: Player = load::load_saved_player(file_path.as_str());
        creature.special = Speciality::Wizard;
        randomise_creature_stats(&mut creature);
        unsafe {set_creature_level(&mut creature)}
        adjust_creature_experience_based_on_level(&mut creature);
        creature
    } else if warrior_has_spawned {
        let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + soul_name.as_str() + "/" + creature_name + " warrior.json";
        let mut creature: Player = load::load_saved_player(file_path.as_str());
        creature.special = Speciality::Warrior;
        randomise_creature_stats(&mut creature);
        unsafe {set_creature_level(&mut creature)}
        adjust_creature_experience_based_on_level(&mut creature);
        creature
    } else {
        let file_path = "/Users/silent/Documents/Github/Arathia/Arathia/client/assets/creatures/".to_owned() + soul_name.as_str() + "/" + creature_name + ".json";
        let mut creature: Player = load::load_saved_player(file_path.as_str());
        randomise_creature_stats(&mut creature);
        unsafe {set_creature_level(&mut creature)}
        adjust_creature_experience_based_on_level(&mut creature);
        creature
    }
}

// Function add some randomisation to the stats of the creature spawned into battle to reduce the feeling of repetition from grinding
fn randomise_creature_stats(creature: &mut Player) {

    // determine if the stat should be increased or decreased

    // main stats
    let is_health_up: bool = rand::thread_rng().gen_range(1..=2) == 1;              // true to increase stat | false to decrease stat
    let is_mana_up: bool = rand::thread_rng().gen_range(1..=2) == 1;                // true to increase stat | false to decrease stat
    let is_stamina_up: bool = rand::thread_rng().gen_range(1..=2) == 1;             // true to increase stat | false to decrease stat

    let is_strength_up: bool = rand::thread_rng().gen_range(1..=2) == 1;            // true to increase stat | false to decrease stat
    let is_intellect_up: bool = rand::thread_rng().gen_range(1..=2) == 1;           // true to increase stat | false to decrease stat
    let is_dexterity_up: bool = rand::thread_rng().gen_range(1..=2) == 1;           // true to increase stat | false to decrease stat

    // battle stats
    let is_physical_attack_up: bool = rand::thread_rng().gen_range(1..=2) == 1;     // true to increase stat | false to decrease stat
    let is_physical_defence_up: bool = rand::thread_rng().gen_range(1..=2) == 1;    // true to increase stat | false to decrease stat
    let is_magical_attack_up: bool = rand::thread_rng().gen_range(1..=2) == 1;      // true to increase stat | false to decrease stat
    let is_magical_defence_up: bool = rand::thread_rng().gen_range(1..=2) == 1;     // true to increase stat | false to decrease stat
    let is_speed_up: bool = rand::thread_rng().gen_range(1..=2) == 1;               // true to increase stat | false to decrease stat
    let is_critical_up: bool = rand::thread_rng().gen_range(1..=2) == 1;            // true to increase stat | false to decrease stat

    // recovery stats
    let is_vitality_up: bool = rand::thread_rng().gen_range(1..=2) == 1;            // true to increase stat | false to decrease stat
    let is_wisdom_up: bool = rand::thread_rng().gen_range(1..=2) == 1;              // true to increase stat | false to decrease stat
    let is_endurance_up: bool = rand::thread_rng().gen_range(1..=2) == 1;           // true to increase stat | false to decrease stat

    // hit chance stats
    let is_accuracy_up: bool = rand::thread_rng().gen_range(1..=2) == 1;            // true to increase stat | false to decrease stat
    let is_magery_up: bool = rand::thread_rng().gen_range(1..=2) == 1;              // true to increase stat | false to decrease stat

    // miss chance stats
    let is_evasion_up: bool = rand::thread_rng().gen_range(1..=2) == 1;             // true to increase stat | false to decrease stat
    let is_resist_up: bool = rand::thread_rng().gen_range(1..=2) == 1;              // true to increase stat | false to decrease stat

    // TOTAL
    let is_experience_up: bool = rand::thread_rng().gen_range(1..=2) == 1;               // true to increase stat | false to decrease stat


    
    // increase / decreased the stat by between 1% and 10%

    // main stats
    if is_health_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_mana_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_stamina_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }


    if is_strength_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_intellect_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_dexterity_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }


    // battle stats
    if is_physical_attack_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_physical_defence_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_magical_attack_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_magical_defence_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_speed_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_critical_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }


    // recovery stats
    if is_vitality_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_wisdom_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_endurance_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }


    // hit chance stats
    if is_accuracy_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_magery_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }


    // miss chance stats
    if is_evasion_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }

    if is_resist_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }


    if is_experience_up {
        creature.base_stats.health += creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // increase stat between 0% and 10%
    } else {
        creature.base_stats.health -= creature.base_stats.health /rand::thread_rng().gen_range(10..=100)    // decrease stat between 1% and 10%
    }
                                      // +50% experience

    creature.recalculate_stats();
}


// Function gets the average level of all players and set the creature level to that +2/-2
// Function iterates through each level from 2 to creature_level, adding 20% to all stats each level.
unsafe fn set_creature_level(mut creature: &mut Player) {

    let mut creature_level: u8 = (PLAYER_ONE.level + PLAYER_TWO.level)/2;

    // randomise the creature level by between -2 and +2. This process starts at level 3 because you don't want creatures level minus 3 or level zero
    if creature_level >= 3 {
        creature_level = match rand::thread_rng().gen_range(1..=5) {
            1 => creature_level - 2,
            2 => creature_level - 1,
            3 => creature_level + 0,
            4 => creature_level + 1,
            5 => creature_level + 2,
            _ => creature_level + 0,
        };
    }
    

    for _ in 2..=creature_level {

        // -------------------------------
        // calculate the 20% stat increase
        // -------------------------------

        let hp: u32 = (creature.base_stats.health as f32 * 1.2) as u32;
        let mana: u32 = (creature.base_stats.mana as f32 * 1.2) as u32;
        let stamina: u32 = (creature.base_stats.stamina as f32 * 1.2) as u32;

        // battle stats
        let physical_attack = (creature.base_stats.physical_attack as f32 * 1.2) as u32;
        let physical_defence = (creature.base_stats.physical_defence as f32 * 1.2) as u32;
        let magical_attack = (creature.base_stats.magical_attack as f32 * 1.2) as u32;
        let magical_defence = (creature.base_stats.magical_defence as f32 * 1.2) as u32;
    
        // recovery stats
        let vitality = (creature.base_stats.vitality as f32 * 1.2) as u32;
        let wisdom = (creature.base_stats.wisdom as f32 * 1.2) as u32;
        let endurance = (creature.base_stats.endurance as f32 * 1.2) as u32;
    
        // miss chance stats
        let evasion = (creature.base_stats.evasion as f32 * 1.2) as u16;
        let resist = (creature.base_stats.resist as f32 * 1.2) as u16;

        // hit chance stats
        let accuracy = (creature.base_stats.accuracy as f32 * 1.2) as u16;
        let magery = (creature.base_stats.magery as f32 * 1.2) as u16;


        // ----------------------------
        // apply the 20% stat increase
        // ----------------------------
        
        // base stats
        creature.base_stats.health += hp;
        creature.base_stats.mana += mana;
        creature.base_stats.stamina += stamina;
    
        // battle stats
        creature.base_stats.physical_attack += physical_attack;
        creature.base_stats.physical_defence += physical_defence;
        creature.base_stats.magical_attack += magical_attack;
        creature.base_stats.magical_defence += magical_defence;
    
        // recovery stats
        creature.base_stats.vitality += vitality;
        creature.base_stats.wisdom += wisdom;
        creature.base_stats.endurance += endurance;
    
        // miss chance stats
        creature.base_stats.evasion += evasion;
        creature.base_stats.resist += resist;

        // hit chance stats
        creature.base_stats.accuracy += accuracy;
        creature.base_stats.magery += magery;
    
        // battle stats
        creature.max_health += hp;
        creature.max_mana += mana;
        creature.max_stamina += stamina;
    }

    creature.level = creature_level;

    creature.recalculate_stats();

}

fn adjust_creature_experience_based_on_level(mut creature: &mut Player) {

    match creature.level {
        1 => creature.experience /= 10,
        2 => creature.experience /= 8,
        3 => creature.experience /= 6,
        4 => creature.experience /= 4,
        5 => creature.experience /= 2,
        _ => {}
    }
}

use crate::character::Player;

use crate::battle::battle_feed::Colour;

use crate::FEED;


// Function takes the players current level and returns the EXP required to reach the next level
pub fn get_experience_required_for_next_level(current_level: u32) -> f32 {
    
    let experience_to_next_level = match current_level {
        1 => 10.,
        2 => 30.,
        3 => 90.,
        4 => 270.,
        5 => 810.,
        6 => 2430.,
        7 => 7290.,
        8 => 21870.,
        9 => 65610.,
        10 => 196830.,
        11 => 196830.,
        12 => 196830.,
        13 => 196830.,
        14 => 196830.,
        15 => 196830.,
        16 => 196830.,
        17 => 196830.,
        18 => 196830.,
        19 => 196830.,
        20 => 196830.,
        21 => 196830.,
        22 => 196830.,
        23 => 196830.,
        24 => 196830.,
        25 => 196830.,
        26 => 196830.,
        27 => 196830.,
        28 => 196830.,
        29 => 196830.,
        30 => 196830.,
        31 => 196830.,
        32 => 196830.,
        33 => 196830.,
        34 => 196830.,
        35 => 196830.,
        36 => 196830.,
        37 => 196830.,
        38 => 196830.,
        39 => 196830.,
        40 => 196830.,
        41 => 196830.,
        42 => 196830.,
        43 => 196830.,
        44 => 196830.,
        45 => 196830.,
        46 => 196830.,
        47 => 196830.,
        48 => 196830.,
        49 => 196830.,
        50 => 196830.,

        _ => 1000000000.
    };
    
    return experience_to_next_level
}


// Function takes the players current level and returns the EXP required to reach the next level
pub fn get_experience_required_for_next_primary_stat(current_level: u32) -> f32 {
    
    let experience_to_next_level:u32 = match current_level {
        10..=50 => (current_level - 10) * 10,
        51..=100 => 400 + (current_level - 50) * 25,
        101..=150 => 400 + 1225 + (current_level - 100) * 50,
        151..=200 => 400 + 1225 + 2450 + (current_level - 150) * 100,
        201..=250 => 400 + 1225 + 2450 + 4900 + (current_level - 200) * 200,
        251..=300 => 400 + 1225 + 2450 + 4900 + 9800 + (current_level - 250) * 400,
        301..=350 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + (current_level - 300) * 700,
        351..=400 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + (current_level - 350) * 1200,
        401..=450 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + 58_800 + (current_level - 400) * 1750,
        451..=500 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + 58_800 + 85_750 + (current_level - 450) * 2250,
        501..=550 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + 58_800 + 85_750 + 110_250 + (current_level - 500) * 5000,
        551..=600 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + 58_800 + 85_750 + 110_250 + 245_000 + (current_level - 550) * 8500,
        601..=650 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + 58_800 + 85_750 + 110_250 + 245_000 + 416_500 + (current_level - 600) * 12500,
        651..=700 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + 58_800 + 85_750 + 110_250 + 245_000 + 416_500 + 612_500 + (current_level - 650) * 18000,
        701..=750 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + 58_800 + 85_750 + 110_250 + 245_000 + 416_500 + 612_500 + 882_000 + (current_level - 700) * 30000,
        751..=800 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + 58_800 + 85_750 + 110_250 + 245_000 + 416_500 + 612_500 + 882_000 + 1_470_000 + (current_level - 750) * 45000,
        801..=850 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + 58_800 + 85_750 + 110_250 + 245_000 + 416_500 + 612_500 + 882_000 + 1_470_000 + 2_205_000 + (current_level - 800) * 55000,
        851..=900 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + 58_800 + 85_750 + 110_250 + 245_000 + 416_500 + 612_500 + 882_000 + 1_470_000 + 2_205_000 + 2_695_000 + (current_level - 850) * 65000,
        901..=950 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + 58_800 + 85_750 + 110_250 + 245_000 + 416_500 + 612_500 + 882_000 + 1_470_000 + 2_205_000 + 2_695_000 + 3_185_000 + (current_level - 900) * 75000,
        951..=1000 => 400 + 1225 + 2450 + 4900 + 9800 + 19_600 + 34_300 + 58_800 + 85_750 + 110_250 + 245_000 + 416_500 + 612_500 + 882_000 + 1_470_000 + 2_205_000 + 2_695_000 + 3_185_000 + 3_675_000 + (current_level - 950) * 85000,
        _ => 1_000_000
    };

    experience_to_next_level as f32
}


// Function takes the players current level and returns the EXP required to reach the next level
pub fn get_experience_required_for_next_secondary_stat(current_level: u32) -> f32 {
    
    let experience_to_next_level:u32 = match current_level {
        10..=100 => (current_level - 10) * 10,
        101..=200 => 900 + (current_level - 100) * 25,
        201..=300 => 900 + 2500 + (current_level - 200) * 40,
        301..=400 => 900 + 2500 + 4000 + (current_level - 300) * 55,
        401..=500 => 900 + 2500 + 4000 + 5500 + (current_level - 400) * 70,
        501..=600 => 900 + 2500 + 4000 + 5500 + 7000 + (current_level - 500) * 85,
        601..=700 => 900 + 2500 + 4000 + 5500 + 7000 + 8500 + (current_level - 600) * 100,
        701..=800 => 900 + 2500 + 4000 + 5500 + 7000 + 8500 + 10000 + (current_level - 700) * 115,
        801..=900 => 900 + 2500 + 4000 + 5500 + 7000 + 8500 + 10000 + 11500 + (current_level - 800) * 130,
        901..=1000 => 900 + 2500 + 4000 + 5500 + 7000 + 8500 + 10000 + 11500 + 13000 + (current_level - 900) * 145,
        _ => 1_000_000
    };

    experience_to_next_level as f32

}


// Function takes the players current level and returns the EXP required to reach the next level
pub fn get_experience_required_for_next_crafting_stat(current_level: u32) -> f32 {
    
    let experience_to_next_level:u32 = match current_level {
        10..=100 => (current_level - 10) * 5,
        101..=200 => 900 + (current_level - 100) * 10,
        201..=300 => 900 + 2500 + (current_level - 200) * 15,
        301..=400 => 900 + 2500 + 4000 + (current_level - 300) * 20,
        401..=500 => 900 + 2500 + 4000 + 5500 + (current_level - 400) * 25,
        501..=600 => 900 + 2500 + 4000 + 5500 + 7000 + (current_level - 500) * 30,
        601..=700 => 900 + 2500 + 4000 + 5500 + 7000 + 8500 + (current_level - 600) * 35,
        701..=800 => 900 + 2500 + 4000 + 5500 + 7000 + 8500 + 10000 + (current_level - 700) * 40,
        801..=900 => 900 + 2500 + 4000 + 5500 + 7000 + 8500 + 10000 + 11500 + (current_level - 800) * 45,
        901..=1000 => 900 + 2500 + 4000 + 5500 + 7000 + 8500 + 10000 + 11500 + 13000 + (current_level - 900) * 50,
        _ => 1_000_000
    };

    experience_to_next_level as f32
}



fn increase_stats(player: &mut std::sync::MutexGuard<&mut Player>) {

    let level = player.level();

    match level {
        2 => {
            let hp = 5;
            let mana = 5;
            let stamina = 5;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;

            player.recalculate_stats_during_battle();
        }
        3 => {
            let hp = 15;
            let mana = 15;
            let stamina = 15;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 2;
            player.base_stats.wisdom += 2;
            player.base_stats.endurance += 2;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        4 => {
            let hp = 45;
            let mana = 45;
            let stamina = 45;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 3;
            player.base_stats.wisdom += 3;
            player.base_stats.endurance += 3;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        5 => {
            let hp = 68;
            let mana = 68;
            let stamina = 68;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        6 => {
            let hp = 101;
            let mana = 101;
            let stamina = 101;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        7 => {
            let hp = 152;
            let mana = 152;
            let stamina = 152;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        8 => {
            let hp = 228;
            let mana = 228;
            let stamina = 228;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        9 => {
            let hp = 342;
            let mana = 342;
            let stamina = 342;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        10 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        11 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        12 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        13 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        14 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        15 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        16 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        17 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        18 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        19 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        20 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        21 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        22 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        23 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        24 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        25 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        26 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        27 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        28 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        29 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        30 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        31 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        32 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        33 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        34 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        35 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        36 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        37 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        38 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        39 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        40 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        41 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        42 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        43 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        44 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        45 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        46 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        47 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        48 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        49 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
        50 => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }

        _ => {
            let hp = 512;
            let mana = 512;
            let stamina = 512;

            // base stats
            player.base_stats.health += hp;
            player.base_stats.mana += mana;
            player.base_stats.stamina += stamina;
        
            // battle stats
            player.base_stats.physical_attack += 2;
            player.base_stats.physical_defence += 2;
            player.base_stats.magical_attack += 2;
            player.base_stats.magical_defence += 2;
        
            // recovery stats
            player.base_stats.vitality += 1;
            player.base_stats.wisdom += 1;
            player.base_stats.endurance += 1;
        
            // miss chance stats
            player.base_stats.evasion += 10;
            player.base_stats.resist += 10;

            // hit chance stats
            player.base_stats.accuracy += 10;
            player.base_stats.magery += 10;
        
            // battle stats
            player.max_health += hp;
            player.max_mana += mana;
            player.max_stamina += stamina;
        
            player.recalculate_stats_during_battle();
        }
    }
}


pub fn reward_experience(mut player: std::sync::MutexGuard<&mut Player>, reward_xp: u32) {
    
    player.experience += reward_xp;

    let current_level = player.level as u32;
    let mut current_xp = player.experience;
    let mut next_level = player.level + 1;
    let mut level_requirement = get_experience_required_for_next_level(current_level) as u32;

    if current_xp >= level_requirement {

        while current_xp >= level_requirement {

            player.set_level(next_level);
            player.set_experience(current_xp - level_requirement);
            increase_stats(&mut player);

            unsafe {
                FEED.add_feed_element( format!("{} become level {}", player.name, player.level) , Colour::Yellow );
            }

            level_requirement = get_experience_required_for_next_level(player.level as u32) as u32;
            current_xp = player.experience;
            next_level += 1;
        }

    } else {

        unsafe {
            FEED.add_feed_element( format!("{} received {} experience, now has {} experience", player.name, reward_xp, player.experience) , Colour::Yellow );
        }
    }

    player.save_player(player.name.as_str());

}


pub fn check_rewards(mut player: std::sync::MutexGuard<&mut Player>) {

    // check characters development of primary stats
    let strength = player.base_stats.strength;
    let physical_damage =  player.physical_damage;

    let intellect = player.base_stats.intellect;
    let magical_damage =  player.magical_damage;

    // let intellect = player.base_stats.intellect;
    let healed_damage =  player.healed_damage;

    let dexterity = player.base_stats.dexterity;
    let absorbed_damage =  player.absorbed_damage;

    if check_for_primary_stat_gain(strength, physical_damage) {
        player.base_stats.strength += 1;
        player.recalculate_stats_during_battle();

        unsafe {
            FEED.add_feed_element( format!("{}  {} increased 0.1 strength. Strength is now {}", "[ STAT UP! ]", player.name, u16_to_decimal_string(player.base_stats.strength).to_string()) , Colour::Yellow );
        }
    }
    if check_for_primary_stat_gain(intellect, magical_damage) {
        player.base_stats.intellect += 1;
        player.recalculate_stats_during_battle();

        unsafe {
            FEED.add_feed_element( format!("{}  {} increased 0.1 intellect. Intellect is now {}", "[ STAT UP! ]",player.name, u16_to_decimal_string(player.base_stats.intellect).to_string()) , Colour::Yellow );
        }
    }
    if check_for_primary_stat_gain(intellect, healed_damage) {
        player.base_stats.intellect += 1;
        player.recalculate_stats_during_battle();

        unsafe {
            FEED.add_feed_element( format!("{}  {} increased 0.1 intellect. Intellect is now {}", "[ STAT UP! ]",player.name, u16_to_decimal_string(player.base_stats.intellect).to_string()) , Colour::Yellow );
        }
    }
    if check_for_primary_stat_gain(dexterity, absorbed_damage) {
        player.base_stats.dexterity += 1;
        player.recalculate_stats_during_battle();

        unsafe {
            FEED.add_feed_element( format!("{}  {} increased 0.1 dexterity. Dexterity is now {}", "[ STAT UP! ]",player.name, u16_to_decimal_string(player.base_stats.dexterity).to_string()) , Colour::Yellow );
        }
    }

    // check characters development of secondary stats
    let accuracy = player.base_stats.accuracy;
    let physical_hits = player.physical_hits;
 
    let magery = player.base_stats.magery;
    let magical_hits = player.magical_hits;

    // let magery = player.base_stats.magery;
    let healed_hits = player.healed_hits;

    if check_for_secondary_stat_gain(accuracy, physical_hits) {
        player.base_stats.accuracy += 1;
        player.recalculate_stats_during_battle();
        
        unsafe {
            FEED.add_feed_element( format!("{}  {} increased 0.1 accuracy. Accuracy is now {}", "[ SKILL UP! ]", player.name, u16_to_decimal_string(player.base_stats.accuracy).to_string()) , Colour::Yellow );
        }
    }
    if check_for_secondary_stat_gain(magery, magical_hits) {
        player.base_stats.magery += 1;
        player.recalculate_stats_during_battle();

        unsafe {
            FEED.add_feed_element( format!("{}  {} increased 0.1 magery. Magery is now {}", "[ SKILL UP! ]", player.name, u16_to_decimal_string(player.base_stats.magery).to_string()) , Colour::Yellow );
        }
    }
    if check_for_secondary_stat_gain(magery, healed_hits) {
        player.base_stats.magery += 1;
        player.recalculate_stats_during_battle();

        unsafe {
            FEED.add_feed_element( format!("{}  {} increased 0.1 magery. Magery is now {}", "[ SKILL UP! ]", player.name, u16_to_decimal_string(player.base_stats.magery).to_string()) , Colour::Yellow );
        }
    }    
}


pub fn check_for_primary_stat_gain(base_stat: u16, damage: u32) -> bool {

    let damage_requirement = get_experience_required_for_next_primary_stat(base_stat as u32);

    if damage > damage_requirement as u32 {
        true
    } else {
        false
    }
}


pub fn check_for_secondary_stat_gain(skill: u16, hits: u32) -> bool {
    
    let hits_requirement = get_experience_required_for_next_secondary_stat(skill as u32);

    if hits > hits_requirement as u32 {
        true
    } else {
        false
    }
}


pub fn u16_to_decimal_string(number: u16) -> String {
    let mut string = number.to_string();
    let decimal = string.pop().unwrap();
    string.push('.');
    string.push(decimal);
    string
}


pub fn reward_crafting_skill_ui(mut player: &mut Player) -> bool {

    let mut crafting_skill_has_increased: bool = false;

    player.blacksmithing_count += 1;

    if check_crafting_stat(player.base_stats.blacksmithing, player.blacksmithing_count) {
        player.base_stats.blacksmithing += 1;
        println!("{}  {} increased 0.1 blacksmithing. Blacksmithing is now {}", "[ STAT UP! ]", player.name, u16_to_decimal_string(player.base_stats.blacksmithing).to_string());
        // NOTIFY USER: Blacksmithing increased by 0.1

        crafting_skill_has_increased = true;
    }

    player.recalculate_stats();
    player.save_player(player.name.as_str());

    crafting_skill_has_increased
}


pub fn check_crafting_stat(blacksmith_level: u16, blacksmith_count: u32) -> bool {

    let blacksmith_requirement = get_experience_required_for_next_secondary_stat(blacksmith_level as u32);

    if blacksmith_count > blacksmith_requirement as u32 {
        true
    } else {
        false
    }
}
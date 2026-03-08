
use rand::Rng;

use crate::generators::creature_generator::SoulType;

use crate::{OVERWORLD_ZONE, WARLORD_HAS_SPAWNED};



pub fn get_battleground() -> String {

    unsafe {
        if WARLORD_HAS_SPAWNED {
            choose_arena(&OVERWORLD_ZONE)
        } else {
            choose_battleground(&OVERWORLD_ZONE)
        }
    }
}

fn choose_battleground(soul_type: &SoulType) -> String {

    let number_of_aquatic_backgrounds: u32 = 10;
    let number_of_beast_backgrounds: u32 = 20;
    let number_of_dark_backgrounds: u32 = 18;
    let number_of_demon_backgrounds: u32 = 21;
    let number_of_dragon_backgrounds: u32 = 21;
    let number_of_elemental_backgrounds: u32 = 17;
    let number_of_humanoid_backgrounds: u32 = 7;
    let number_of_undead_backgrounds: u32 = 6;

    let number_of_background: u32 = match soul_type {
        SoulType::Aquatic => number_of_aquatic_backgrounds,
        SoulType::Beast => number_of_beast_backgrounds,
        SoulType::Dark => number_of_dark_backgrounds,
        SoulType::Demon => number_of_demon_backgrounds,
        SoulType::Dragon => number_of_dragon_backgrounds,
        SoulType::Elemental => number_of_elemental_backgrounds,
        SoulType::Humanoid => number_of_humanoid_backgrounds,
        SoulType::Undead => number_of_undead_backgrounds
    };
    
    let roll =rand::thread_rng().gen_range(1..=number_of_background);

    match soul_type {
        SoulType::Aquatic => match roll {
            1 => String::from("battlegrounds/001.png"),
            2 => String::from("battlegrounds/002.png"),
            3 => String::from("battlegrounds/003.png"),
            4 => String::from("battlegrounds/006.png"),
            5 => String::from("battlegrounds/007.png"),
            6 => String::from("battlegrounds/008.png"),
            7 => String::from("battlegrounds/018.png"),
            8 => String::from("battlegrounds/019.png"),
            9 => String::from("battlegrounds/020.png"),
            10 => String::from("battlegrounds/021.png"),
            _ => {
                println!("choose_battleground() was unable to match a battleground for SoulType::Aquatic so battlegrounds/001.png was passed");
                String::from("battlegrounds/001.png")
            }
        },
        SoulType::Beast => match roll {
            1 => String::from("battlegrounds/003.png"),
            2 => String::from("battlegrounds/006.png"),
            3 => String::from("battlegrounds/007.png"),
            4 => String::from("battlegrounds/008.png"),
            5 => String::from("battlegrounds/013.png"),
            6 => String::from("battlegrounds/014.png"),
            7 => String::from("battlegrounds/015.png"),
            8 => String::from("battlegrounds/016.png"),
            9 => String::from("battlegrounds/017.png"),
            10 => String::from("battlegrounds/022.png"),
            11 => String::from("battlegrounds/023.png"),
            12 => String::from("battlegrounds/024.png"),
            13 => String::from("battlegrounds/025.png"),
            14 => String::from("battlegrounds/026.png"),
            15 => String::from("battlegrounds/027.png"),
            16 => String::from("battlegrounds/028.png"),
            17 => String::from("battlegrounds/029.png"),
            18 => String::from("battlegrounds/030.png"),
            _ => {
                println!("choose_battleground() was unable to match a battleground for SoulType::Beast so battlegrounds/003.png was passed");
                String::from("battlegrounds/003.png")
            }
        },
        SoulType::Dark => match roll {
            1 => String::from("battlegrounds/004.png"),
            2 => String::from("battlegrounds/005.png"),
            3 => String::from("battlegrounds/009.png"),
            4 => String::from("battlegrounds/010.png"),
            5 => String::from("battlegrounds/011.png"),
            6 => String::from("battlegrounds/012.png"),
            7 => String::from("battlegrounds/015.png"),
            8 => String::from("battlegrounds/021.png"),
            9 => String::from("battlegrounds/023.png"),
            10 => String::from("battlegrounds/024.png"),
            11 => String::from("battlegrounds/026.png"),
            12 => String::from("battlegrounds/027.png"),
            13 => String::from("battlegrounds/028.png"),
            14 => String::from("battlegrounds/029.png"),
            15 => String::from("battlegrounds/030.png"),
            16 => String::from("battlegrounds/031.png"),
            17 => String::from("battlegrounds/032.png"),
            _ => {
                println!("choose_battleground() was unable to match a battleground for SoulType::Dark so battlegrounds/004.png was passed");
                String::from("battlegrounds/004.png")
            }
        },
        SoulType::Demon => match roll {
            1 => String::from("battlegrounds/004.png"),
            2 => String::from("battlegrounds/009.png"),
            3 => String::from("battlegrounds/010.png"),
            4 => String::from("battlegrounds/011.png"),
            5 => String::from("battlegrounds/012.png"),
            6 => String::from("battlegrounds/015.png"),
            7 => String::from("battlegrounds/018.png"),
            8 => String::from("battlegrounds/019.png"),
            9 => String::from("battlegrounds/020.png"),
            10 => String::from("battlegrounds/021.png"),
            11 => String::from("battlegrounds/022.png"),
            12 => String::from("battlegrounds/023.png"),
            13 => String::from("battlegrounds/024.png"),
            14 => String::from("battlegrounds/026.png"),
            15 => String::from("battlegrounds/027.png"),
            16 => String::from("battlegrounds/032.png"),
            _ => {
                println!("choose_battleground() was unable to match a battleground for SoulType::Demon so battlegrounds/004.png was passed");
                String::from("battlegrounds/004.png")
            }
        },
        SoulType::Dragon => match roll {
            1 => String::from("battlegrounds/005.png"),
            2 => String::from("battlegrounds/006.png"),
            3 => String::from("battlegrounds/007.png"),
            4 => String::from("battlegrounds/008.png"),
            5 => String::from("battlegrounds/009.png"),
            6 => String::from("battlegrounds/010.png"),
            7 => String::from("battlegrounds/012.png"),
            8 => String::from("battlegrounds/013.png"),
            9 => String::from("battlegrounds/018.png"),
            10 => String::from("battlegrounds/019.png"),
            11 => String::from("battlegrounds/020.png"),
            12 => String::from("battlegrounds/021.png"),
            13 => String::from("battlegrounds/022.png"),
            14 => String::from("battlegrounds/023.png"),
            15 => String::from("battlegrounds/024.png"),
            16 => String::from("battlegrounds/025.png"),
            17 => String::from("battlegrounds/026.png"),
            18 => String::from("battlegrounds/027.png"),
            19 => String::from("battlegrounds/029.png"),
            20 => String::from("battlegrounds/030.png"),
            21 => String::from("battlegrounds/031.png"),
            _ => {
                println!("choose_battleground() was unable to match a battleground for SoulType::Dragon so battlegrounds/005.png was passed");
                String::from("battlegrounds/005.png")
            }
        },
        SoulType::Elemental => match roll {
            1 => String::from("battlegrounds/003.png"),
            2 => String::from("battlegrounds/005.png"),
            3 => String::from("battlegrounds/006.png"),
            4 => String::from("battlegrounds/007.png"),
            5 => String::from("battlegrounds/008.png"),
            6 => String::from("battlegrounds/010.png"),
            7 => String::from("battlegrounds/013.png"),
            8 => String::from("battlegrounds/015.png"),
            9 => String::from("battlegrounds/018.png"),
            10 => String::from("battlegrounds/019.png"),
            11 => String::from("battlegrounds/020.png"),
            12 => String::from("battlegrounds/021.png"),
            13 => String::from("battlegrounds/022.png"),
            14 => String::from("battlegrounds/023.png"),
            15 => String::from("battlegrounds/024.png"),
            16 => String::from("battlegrounds/025.png"),
            17 => String::from("battlegrounds/026.png"),
            18 => String::from("battlegrounds/027.png"),
            19 => String::from("battlegrounds/028.png"),
            20 => String::from("battlegrounds/030.png"),
            21 => String::from("battlegrounds/031.png"),
            _ => {
                println!("choose_battleground() was unable to match a battleground for SoulType::Elemental so battlegrounds/003.png was passed");
                String::from("battlegrounds/003.png")
            }
        },
        SoulType::Humanoid => match roll {
            1 => String::from("battlegrounds/001.png"),
            2 => String::from("battlegrounds/002.png"),
            3 => String::from("battlegrounds/003.png"),
            4 => String::from("battlegrounds/005.png"),
            5 => String::from("battlegrounds/006.png"),
            6 => String::from("battlegrounds/007.png"),
            7 => String::from("battlegrounds/008.png"),
            8 => String::from("battlegrounds/014.png"),
            9 => String::from("battlegrounds/015.png"),
            10 => String::from("battlegrounds/016.png"),
            11 => String::from("battlegrounds/017.png"),
            12 => String::from("battlegrounds/018.png"),
            13 => String::from("battlegrounds/019.png"),
            14 => String::from("battlegrounds/020.png"),
            15 => String::from("battlegrounds/021.png"),
            16 => String::from("battlegrounds/022.png"),
            17 => String::from("battlegrounds/023.png"),
            18 => String::from("battlegrounds/024.png"),
            19 => String::from("battlegrounds/025.png"),
            20 => String::from("battlegrounds/028.png"),
            _ => {
                println!("choose_battleground() was unable to match a battleground for SoulType::Humanoid so battlegrounds/001.png was passed");
                String::from("battlegrounds/001.png")
            }
        },
        SoulType::Undead => match roll {
            1 => String::from("battlegrounds/001.png"),
            2 => String::from("battlegrounds/002.png"),
            3 => String::from("battlegrounds/004.png"),
            4 => String::from("battlegrounds/007.png"),
            5 => String::from("battlegrounds/009.png"),
            6 => String::from("battlegrounds/010.png"),
            7 => String::from("battlegrounds/011.png"),
            8 => String::from("battlegrounds/012.png"),
            9 => String::from("battlegrounds/013.png"),
            10 => String::from("battlegrounds/015.png"),
            11 => String::from("battlegrounds/016.png"),
            12 => String::from("battlegrounds/017.png"),
            13 => String::from("battlegrounds/021.png"),
            14 => String::from("battlegrounds/022.png"),
            15 => String::from("battlegrounds/023.png"),
            16 => String::from("battlegrounds/024.png"),
            17 => String::from("battlegrounds/025.png"),
            18 => String::from("battlegrounds/028.png"),
            19 => String::from("battlegrounds/032.png"),
            _ => {
                println!("choose_battleground() was unable to match a battleground for SoulType::Undead so battlegrounds/001.png was passed");
                String::from("battlegrounds/001.png")
            }
        }
    }
}

fn choose_arena(soul_type: &SoulType) -> String {

    match soul_type {
        SoulType::Aquatic => String::from("battlegrounds/arena-001.png"),
        SoulType::Beast => String::from("battlegrounds/arena-004.png"),
        SoulType::Dark => String::from("battlegrounds/arena-003.png"),
        SoulType::Demon => String::from("battlegrounds/arena-005.png"),
        SoulType::Dragon => String::from("battlegrounds/arena-006.png"),
        SoulType::Elemental => String::from("battlegrounds/arena-007.png"),
        SoulType::Humanoid => String::from("battlegrounds/arena-002.png"),
        SoulType::Undead => String::from("battlegrounds/arena-008.png")
    }
}
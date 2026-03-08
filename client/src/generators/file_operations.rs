
use std::fs;

use crate::generators::creature_generator;

pub fn _rename_idle_animation_directories_for_players() {
    
    let mut directories: Vec<String> = Vec::new();

    let x = creature_generator::_get_player_list();

    for (player_name, player_handle) in x {

        let directory = "../assets/animations/players/".to_owned() + player_handle + "/" + player_name + "/PNG/PNG Sequences/Idle/";
        directories.push(directory);
    }

    for directory in directories {
        _rename_files(directory);
    }

    // code to check for typos if there are "non existent directory" error
    // let paths = fs::read_dir("../assets/animations/creatures/demon/Egyptian Sentry/PNG/PNG Sequences/Idle/").unwrap();      // working    // not working

    // for path in paths {
    //     let old_path = path.unwrap().path().into_os_string().into_string().unwrap();
    //     println!("OLD PATH: {}", old_path);
    // }
}

pub fn _rename_idle_animation_directories_for_creatures() {
    
    let mut directories: Vec<String> = Vec::new();

    let x = creature_generator::_get_creature_list();

    for (creature_name, soul_type) in x {

        let soul_name: String = creature_generator::convert_soul_type_to_string(soul_type);

        let directory = "../assets/animations/creatures/".to_owned() + soul_name.as_str() + "/" + creature_name + "/PNG/PNG Sequences/Idle/";
        directories.push(directory);
    }

    for directory in directories {
        _rename_files(directory);
    }

    // code to check for typos if there are "non existent directory" error
    // let paths = fs::read_dir("../assets/animations/creatures/demon/Egyptian Sentry/PNG/PNG Sequences/Idle/").unwrap();      // working    // not working

    // for path in paths {
    //     let old_path = path.unwrap().path().into_os_string().into_string().unwrap();
    //     println!("OLD PATH: {}", old_path);
    // }
}


fn _rename_files(directory: String) {

    let directory = directory.as_str();

    println!("START: {}", directory);

    let paths = fs::read_dir(directory).unwrap();


    for path in paths {

        let old_path = path.unwrap().path().into_os_string().into_string().unwrap();

        println!("OLD PATH: {}", old_path);

        let mut split = old_path.split("/Idle/");


        let first = split.next().unwrap().to_owned() + "/Idle/";
        let last = split.last().unwrap();

        // check if we are dealing with PNG files that are already in teh correct format, if so escape out of the function
        if last.len() == 12 {
            println!("Escaped");
            return
        }

        // println!("FIRST: {}", first);
        // println!("LAST: {}", last);

        let last_twelve: Vec<char> = last.chars().rev().take(12).collect();

        let last_twelve_joined: String = last_twelve.into_iter().rev().collect();

        // println!("LAST 11: {:?}", last_twelve_joined);

        let new_path = first.to_owned() + last_twelve_joined.as_str();

        println!("NEW PATH: {}", new_path);

        let from = old_path;
        let to = new_path; 

        fs::rename(from, to).expect("hello"); // Rename a.txt to b.txt
    }
}


// ==================================

pub fn _creature_vector_directory_for_players() {
    
    let mut directories: Vec<String> = Vec::new();

    let x = creature_generator::_get_player_list();

    for (player_name, player_handle) in x {

        let directory = "../assets/animations/players/".to_owned() + player_handle + "/" + player_name + "/PNG/Vector Parts/";
        directories.push(directory);
    }

    for directory in directories {
        // _remove_vector_directories(directory);
        fs::remove_dir_all(directory).expect("hello");
    }
}

pub fn _creature_vector_directory_for_creatures() {
    
    let mut directories: Vec<String> = Vec::new();

    let x = creature_generator::_get_creature_list();

    for (creature_name, soul_type) in x {

        let soul_name: String = creature_generator::convert_soul_type_to_string(soul_type);

        let directory = "../assets/animations/creatures/".to_owned() + soul_name.as_str() + "/" + creature_name + "/PNG/Vector Parts/";
        directories.push(directory);
    }

    for directory in directories {
        // _remove_vector_directories(directory);
        fs::remove_dir_all(directory).expect("hello");
    }
}



// fn _remove_vector_directories(directory: String) {

//     fs::remove_dir_all("/some/dir")?;

// }



// ==================================
// Function gets all Idle000 images and creates normal, wizard, warrior and warlord version

pub fn _create_4_copies_of_idle000_and_rename() {
    
    let x = creature_generator::_get_creature_list();

    for (creature_name, soul_type) in x {

        let soul_name: String = creature_generator::convert_soul_type_to_string(soul_type);

        let src = "../assets/animations/creatures/".to_owned() + soul_name.as_str() + "/" + creature_name + "/PNG/PNG Sequences/Idle/Idle_000.png";
        
        // let dst = "../assets/artwork/".to_owned() + creature_name + ".png";
        let dst = "../assets/artwork/".to_owned() + soul_name.as_str() + "/" + creature_name + ".png";
        // let dst_warrior = "../assets/artwork/".to_owned() + creature_name + " warrior.png";
        // let dst_wizard = "../assets/artwork/".to_owned() + creature_name + " wizard.png";
        // let dst_warlord = "../assets/artwork/".to_owned() + creature_name + " warlord.png";
        // let dst_warrior = "../assets/artwork/".to_owned() + soul_name.as_str() + "/" + creature_name + " warrior.png";
        // let dst_wizard = "../assets/artwork/".to_owned() + soul_name.as_str() + "/" + creature_name + " wizard.png";
        // let dst_warlord = "../assets/artwork/".to_owned() + soul_name.as_str() + "/" + creature_name + " warlord.png";

        fs::copy(&src, dst).unwrap();
        // fs::copy(&src, dst_warrior).unwrap();
        // fs::copy(&src, dst_wizard).unwrap();
        // fs::copy(&src, dst_warlord).unwrap();

        println!("{} has normal, warrior, wizard and warlord versions created", creature_name);
    }
}



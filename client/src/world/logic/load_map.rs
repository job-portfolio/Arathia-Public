
use std::fs::File;
use std::io::{BufRead, BufReader};

use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;
use crate::world::constants::xy_constants::*;

use crate::ui_player::Player;

use crate::ENTERING_REALM;





#[derive(Component)]
pub struct Map;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Inspectable, Component)]

pub enum MapType {
    
    Nexus,

    TrainingArena,

    RealmBeast,
    RealmDark,
    RealmAquatic,
    RealmElemental,
    RealmDemon,
    RealmHumanoid,
    RealmUndead,
    RealmDragon,

    TrainingArenaFloor1,
    TrainingArenaFloor2,
    TrainingArenaFloor3,
    TrainingArenaFloor4,
    TrainingArenaFloor5,

    RealmBeastFloor1,
    RealmBeastFloor2,
    RealmBeastFloor3,
    RealmBeastFloor4,
    RealmBeastFloor5,
    RealmBeastFloor6,
    RealmBeastFloor7,
    RealmBeastFloor8,
    RealmBeastFloor9,
    RealmBeastFloor10,

    RealmDarkFloor1,
    RealmDarkFloor2,
    RealmDarkFloor3,
    RealmDarkFloor4,
    RealmDarkFloor5,
    RealmDarkFloor6,
    RealmDarkFloor7,
    RealmDarkFloor8,
    RealmDarkFloor9,
    RealmDarkFloor10,

    RealmAquaticFloor1,
    RealmAquaticFloor2,
    RealmAquaticFloor3,
    RealmAquaticFloor4,
    RealmAquaticFloor5,
    RealmAquaticFloor6,
    RealmAquaticFloor7,
    RealmAquaticFloor8,
    RealmAquaticFloor9,
    RealmAquaticFloor10,

    RealmElementalFloor1,
    RealmElementalFloor2,
    RealmElementalFloor3,
    RealmElementalFloor4,
    RealmElementalFloor5,
    RealmElementalFloor6,
    RealmElementalFloor7,
    RealmElementalFloor8,
    RealmElementalFloor9,
    RealmElementalFloor10,

    RealmDemonFloor1,
    RealmDemonFloor2,
    RealmDemonFloor3,
    RealmDemonFloor4,
    RealmDemonFloor5,
    RealmDemonFloor6,
    RealmDemonFloor7,
    RealmDemonFloor8,
    RealmDemonFloor9,
    RealmDemonFloor10,

    RealmHumanoidFloor1,
    RealmHumanoidFloor2,
    RealmHumanoidFloor3,
    RealmHumanoidFloor4,
    RealmHumanoidFloor5,
    RealmHumanoidFloor6,
    RealmHumanoidFloor7,
    RealmHumanoidFloor8,
    RealmHumanoidFloor9,
    RealmHumanoidFloor10,

    RealmUndeadFloor1,
    RealmUndeadFloor2,
    RealmUndeadFloor3,
    RealmUndeadFloor4,
    RealmUndeadFloor5,
    RealmUndeadFloor6,
    RealmUndeadFloor7,
    RealmUndeadFloor8,
    RealmUndeadFloor9,
    RealmUndeadFloor10,

    RealmDragonFloor1,
    RealmDragonFloor2,
    RealmDragonFloor3,
    RealmDragonFloor4,
    RealmDragonFloor5,
    RealmDragonFloor6,
    RealmDragonFloor7,
    RealmDragonFloor8,
    RealmDragonFloor9,
    RealmDragonFloor10,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum ZoneEnterType {
    Enter,
    ExitFromWallZone,
    ExitFromRaceTypeZone,
    Nexus
}


// --------------------------------
// -- TILE FUNCTIONALITY: NEXUS
// --------------------------------

#[derive(Component)]
pub struct NexusPortal;

#[derive(Component)]
pub struct Shop;

#[derive(Component)]
pub struct Craft;



// --------------------------------
// -- TILE FUNCTIONALITY: REALMS
// --------------------------------

#[derive(Component)]
pub struct Realm0TrainingArena;

#[derive(Component)]
pub struct Realm1Beast;

#[derive(Component)]
pub struct Realm2Dark;

#[derive(Component)]
pub struct Realm3Aquatic;

#[derive(Component)]
pub struct Realm4Elemental;

#[derive(Component)]
pub struct Realm5Demon;

#[derive(Component)]
pub struct Realm6Humanoid;

#[derive(Component)]
pub struct Realm7Undead;

#[derive(Component)]
pub struct Realm8Dragon;



// --------------------------------
// -- TILE FUNCTIONALITY: RaceType AREAS
// --------------------------------

#[derive(Component)]
pub struct Realm0RaceType;

#[derive(Component)]
pub struct Realm1RaceType;

#[derive(Component)]
pub struct Realm2RaceType;

#[derive(Component)]
pub struct Realm3RaceType;

#[derive(Component)]
pub struct Realm4RaceType;

#[derive(Component)]
pub struct Realm5RaceType;

#[derive(Component)]
pub struct Realm6RaceType;

#[derive(Component)]
pub struct Realm7RaceType;

#[derive(Component)]
pub struct Realm8RaceType;



// --------------------------------
// -- TILE FUNCTIONALITY: RaceType AREAS: Realm 0 Training Arena
// --------------------------------

#[derive(Component)]
pub struct TrainingArenaFloor1Exit;

#[derive(Component)]
pub struct TrainingArenaFloor2PreviousFloor;

#[derive(Component)]
pub struct TrainingArenaFloor3PreviousFloor;

#[derive(Component)]
pub struct TrainingArenaFloor4PreviousFloor;

#[derive(Component)]
pub struct TrainingArenaFloor5PreviousFloor;

#[derive(Component)]
pub struct TrainingArenaFloor1NextFloor;

#[derive(Component)]
pub struct TrainingArenaFloor2NextFloor;

#[derive(Component)]
pub struct TrainingArenaFloor3NextFloor;

#[derive(Component)]
pub struct TrainingArenaFloor4NextFloor;

#[derive(Component)]
pub struct TrainingArenaFloor5ExitToRealm;


// --------------------------------
// -- TILE FUNCTIONALITY: RaceType AREAS: Realm 1 Beast
// --------------------------------



#[derive(Component)]
pub struct Realm1Floor1Exit;

#[derive(Component)]
pub struct Realm1Floor2PreviousFloor;

#[derive(Component)]
pub struct Realm1Floor3PreviousFloor;

#[derive(Component)]
pub struct Realm1Floor4PreviousFloor;

#[derive(Component)]
pub struct Realm1Floor5PreviousFloor;

#[derive(Component)]
pub struct Realm1Floor6PreviousFloor;

#[derive(Component)]
pub struct Realm1Floor7PreviousFloor;

#[derive(Component)]
pub struct Realm1Floor8PreviousFloor;

#[derive(Component)]
pub struct Realm1Floor9PreviousFloor;

#[derive(Component)]
pub struct Realm1Floor10PreviousFloor;


#[derive(Component)]
pub struct Realm1Floor1NextFloor;

#[derive(Component)]
pub struct Realm1Floor2NextFloor;

#[derive(Component)]
pub struct Realm1Floor3NextFloor;

#[derive(Component)]
pub struct Realm1Floor4NextFloor;

#[derive(Component)]
pub struct Realm1Floor5NextFloor;

#[derive(Component)]
pub struct Realm1Floor6NextFloor;

#[derive(Component)]
pub struct Realm1Floor7NextFloor;

#[derive(Component)]
pub struct Realm1Floor8NextFloor;

#[derive(Component)]
pub struct Realm1Floor9NextFloor;

#[derive(Component)]
pub struct Realm1Floor10ExitToNextRealm;



// --------------------------------
// -- TILE FUNCTIONALITY: RaceType AREAS: Realm 2 Dark
// --------------------------------


#[derive(Component)]
pub struct Realm2Floor1Exit;

#[derive(Component)]
pub struct Realm2Floor2PreviousFloor;

#[derive(Component)]
pub struct Realm2Floor3PreviousFloor;

#[derive(Component)]
pub struct Realm2Floor4PreviousFloor;

#[derive(Component)]
pub struct Realm2Floor5PreviousFloor;

#[derive(Component)]
pub struct Realm2Floor6PreviousFloor;

#[derive(Component)]
pub struct Realm2Floor7PreviousFloor;

#[derive(Component)]
pub struct Realm2Floor8PreviousFloor;

#[derive(Component)]
pub struct Realm2Floor9PreviousFloor;

#[derive(Component)]
pub struct Realm2Floor10PreviousFloor;


#[derive(Component)]
pub struct Realm2Floor1NextFloor;

#[derive(Component)]
pub struct Realm2Floor2NextFloor;

#[derive(Component)]
pub struct Realm2Floor3NextFloor;

#[derive(Component)]
pub struct Realm2Floor4NextFloor;

#[derive(Component)]
pub struct Realm2Floor5NextFloor;

#[derive(Component)]
pub struct Realm2Floor6NextFloor;

#[derive(Component)]
pub struct Realm2Floor7NextFloor;

#[derive(Component)]
pub struct Realm2Floor8NextFloor;

#[derive(Component)]
pub struct Realm2Floor9NextFloor;

#[derive(Component)]
pub struct Realm2Floor10ExitToNextRealm;



// --------------------------------
// -- TILE FUNCTIONALITY: RaceType AREAS: Realm 3 Aquatic
// --------------------------------


#[derive(Component)]
pub struct Realm3Floor1Exit;

#[derive(Component)]
pub struct Realm3Floor2PreviousFloor;

#[derive(Component)]
pub struct Realm3Floor3PreviousFloor;

#[derive(Component)]
pub struct Realm3Floor4PreviousFloor;

#[derive(Component)]
pub struct Realm3Floor5PreviousFloor;

#[derive(Component)]
pub struct Realm3Floor6PreviousFloor;

#[derive(Component)]
pub struct Realm3Floor7PreviousFloor;

#[derive(Component)]
pub struct Realm3Floor8PreviousFloor;

#[derive(Component)]
pub struct Realm3Floor9PreviousFloor;

#[derive(Component)]
pub struct Realm3Floor10PreviousFloor;


#[derive(Component)]
pub struct Realm3Floor1NextFloor;

#[derive(Component)]
pub struct Realm3Floor2NextFloor;

#[derive(Component)]
pub struct Realm3Floor3NextFloor;

#[derive(Component)]
pub struct Realm3Floor4NextFloor;

#[derive(Component)]
pub struct Realm3Floor5NextFloor;

#[derive(Component)]
pub struct Realm3Floor6NextFloor;

#[derive(Component)]
pub struct Realm3Floor7NextFloor;

#[derive(Component)]
pub struct Realm3Floor8NextFloor;

#[derive(Component)]
pub struct Realm3Floor9NextFloor;

#[derive(Component)]
pub struct Realm3Floor10ExitToNextRealm;



// --------------------------------
// -- TILE FUNCTIONALITY: RaceType AREAS: Realm 4 Elemental
// --------------------------------


#[derive(Component)]
pub struct Realm4Floor1Exit;

#[derive(Component)]
pub struct Realm4Floor2PreviousFloor;

#[derive(Component)]
pub struct Realm4Floor3PreviousFloor;

#[derive(Component)]
pub struct Realm4Floor4PreviousFloor;

#[derive(Component)]
pub struct Realm4Floor5PreviousFloor;

#[derive(Component)]
pub struct Realm4Floor6PreviousFloor;

#[derive(Component)]
pub struct Realm4Floor7PreviousFloor;

#[derive(Component)]
pub struct Realm4Floor8PreviousFloor;

#[derive(Component)]
pub struct Realm4Floor9PreviousFloor;

#[derive(Component)]
pub struct Realm4Floor10PreviousFloor;


#[derive(Component)]
pub struct Realm4Floor1NextFloor;

#[derive(Component)]
pub struct Realm4Floor2NextFloor;

#[derive(Component)]
pub struct Realm4Floor3NextFloor;

#[derive(Component)]
pub struct Realm4Floor4NextFloor;

#[derive(Component)]
pub struct Realm4Floor5NextFloor;

#[derive(Component)]
pub struct Realm4Floor6NextFloor;

#[derive(Component)]
pub struct Realm4Floor7NextFloor;

#[derive(Component)]
pub struct Realm4Floor8NextFloor;

#[derive(Component)]
pub struct Realm4Floor9NextFloor;

#[derive(Component)]
pub struct Realm4Floor10ExitToNextRealm;



// --------------------------------
// -- TILE FUNCTIONALITY: RaceType AREAS: Realm 5 Demon
// --------------------------------


#[derive(Component)]
pub struct Realm5Floor1Exit;

#[derive(Component)]
pub struct Realm5Floor2PreviousFloor;

#[derive(Component)]
pub struct Realm5Floor3PreviousFloor;

#[derive(Component)]
pub struct Realm5Floor4PreviousFloor;

#[derive(Component)]
pub struct Realm5Floor5PreviousFloor;

#[derive(Component)]
pub struct Realm5Floor6PreviousFloor;

#[derive(Component)]
pub struct Realm5Floor7PreviousFloor;

#[derive(Component)]
pub struct Realm5Floor8PreviousFloor;

#[derive(Component)]
pub struct Realm5Floor9PreviousFloor;

#[derive(Component)]
pub struct Realm5Floor10PreviousFloor;


#[derive(Component)]
pub struct Realm5Floor1NextFloor;

#[derive(Component)]
pub struct Realm5Floor2NextFloor;

#[derive(Component)]
pub struct Realm5Floor3NextFloor;

#[derive(Component)]
pub struct Realm5Floor4NextFloor;

#[derive(Component)]
pub struct Realm5Floor5NextFloor;

#[derive(Component)]
pub struct Realm5Floor6NextFloor;

#[derive(Component)]
pub struct Realm5Floor7NextFloor;

#[derive(Component)]
pub struct Realm5Floor8NextFloor;

#[derive(Component)]
pub struct Realm5Floor9NextFloor;

#[derive(Component)]
pub struct Realm5Floor10ExitToNextRealm;



// --------------------------------
// -- TILE FUNCTIONALITY: RaceType AREAS: Realm 6 Humanoid
// --------------------------------


#[derive(Component)]
pub struct Realm6Floor1Exit;

#[derive(Component)]
pub struct Realm6Floor2PreviousFloor;

#[derive(Component)]
pub struct Realm6Floor3PreviousFloor;

#[derive(Component)]
pub struct Realm6Floor4PreviousFloor;

#[derive(Component)]
pub struct Realm6Floor5PreviousFloor;

#[derive(Component)]
pub struct Realm6Floor6PreviousFloor;

#[derive(Component)]
pub struct Realm6Floor7PreviousFloor;

#[derive(Component)]
pub struct Realm6Floor8PreviousFloor;

#[derive(Component)]
pub struct Realm6Floor9PreviousFloor;

#[derive(Component)]
pub struct Realm6Floor10PreviousFloor;


#[derive(Component)]
pub struct Realm6Floor1NextFloor;

#[derive(Component)]
pub struct Realm6Floor2NextFloor;

#[derive(Component)]
pub struct Realm6Floor3NextFloor;

#[derive(Component)]
pub struct Realm6Floor4NextFloor;

#[derive(Component)]
pub struct Realm6Floor5NextFloor;

#[derive(Component)]
pub struct Realm6Floor6NextFloor;

#[derive(Component)]
pub struct Realm6Floor7NextFloor;

#[derive(Component)]
pub struct Realm6Floor8NextFloor;

#[derive(Component)]
pub struct Realm6Floor9NextFloor;

#[derive(Component)]
pub struct Realm6Floor10ExitToNextRealm;



// --------------------------------
// -- TILE FUNCTIONALITY: RaceType AREAS: Realm 7 Undead
// --------------------------------


#[derive(Component)]
pub struct Realm7Floor1Exit;

#[derive(Component)]
pub struct Realm7Floor2PreviousFloor;

#[derive(Component)]
pub struct Realm7Floor3PreviousFloor;

#[derive(Component)]
pub struct Realm7Floor4PreviousFloor;

#[derive(Component)]
pub struct Realm7Floor5PreviousFloor;

#[derive(Component)]
pub struct Realm7Floor6PreviousFloor;

#[derive(Component)]
pub struct Realm7Floor7PreviousFloor;

#[derive(Component)]
pub struct Realm7Floor8PreviousFloor;

#[derive(Component)]
pub struct Realm7Floor9PreviousFloor;

#[derive(Component)]
pub struct Realm7Floor10PreviousFloor;


#[derive(Component)]
pub struct Realm7Floor1NextFloor;

#[derive(Component)]
pub struct Realm7Floor2NextFloor;

#[derive(Component)]
pub struct Realm7Floor3NextFloor;

#[derive(Component)]
pub struct Realm7Floor4NextFloor;

#[derive(Component)]
pub struct Realm7Floor5NextFloor;

#[derive(Component)]
pub struct Realm7Floor6NextFloor;

#[derive(Component)]
pub struct Realm7Floor7NextFloor;

#[derive(Component)]
pub struct Realm7Floor8NextFloor;

#[derive(Component)]
pub struct Realm7Floor9NextFloor;

#[derive(Component)]
pub struct Realm7Floor10ExitToNextRealm;



// --------------------------------
// -- TILE FUNCTIONALITY: RaceType AREAS: Realm 8 Dragon
// --------------------------------


#[derive(Component)]
pub struct Realm8Floor1Exit;

#[derive(Component)]
pub struct Realm8Floor2PreviousFloor;

#[derive(Component)]
pub struct Realm8Floor3PreviousFloor;

#[derive(Component)]
pub struct Realm8Floor4PreviousFloor;

#[derive(Component)]
pub struct Realm8Floor5PreviousFloor;

#[derive(Component)]
pub struct Realm8Floor6PreviousFloor;

#[derive(Component)]
pub struct Realm8Floor7PreviousFloor;

#[derive(Component)]
pub struct Realm8Floor8PreviousFloor;

#[derive(Component)]
pub struct Realm8Floor9PreviousFloor;

#[derive(Component)]
pub struct Realm8Floor10PreviousFloor;


#[derive(Component)]
pub struct Realm8Floor1NextFloor;

#[derive(Component)]
pub struct Realm8Floor2NextFloor;

#[derive(Component)]
pub struct Realm8Floor3NextFloor;

#[derive(Component)]
pub struct Realm8Floor4NextFloor;

#[derive(Component)]
pub struct Realm8Floor5NextFloor;

#[derive(Component)]
pub struct Realm8Floor6NextFloor;

#[derive(Component)]
pub struct Realm8Floor7NextFloor;

#[derive(Component)]
pub struct Realm8Floor8NextFloor;

#[derive(Component)]
pub struct Realm8Floor9NextFloor;

#[derive(Component)]
pub struct Realm8Floor10ExitToNextRealm;




// --------------------------------
// -- TILE FUNCTIONALITY: ZONE WALL - ENTER
// --------------------------------

#[derive(Component)]
pub struct Realm0ZoneWallEnter;

#[derive(Component)]
pub struct Realm1ZoneWallEnter;

#[derive(Component)]
pub struct Realm2ZoneWallEnter;

#[derive(Component)]
pub struct Realm3ZoneWallEnter;

#[derive(Component)]
pub struct Realm4ZoneWallEnter;

#[derive(Component)]
pub struct Realm5ZoneWallEnter;

#[derive(Component)]
pub struct Realm6ZoneWallEnter;

#[derive(Component)]
pub struct Realm7ZoneWallEnter;

#[derive(Component)]
pub struct Realm8ZoneWallEnter;


// --------------------------------
// -- TILE FUNCTIONALITY: ZONE WALL - Exit
// --------------------------------

#[derive(Component)]
pub struct Realm0ZoneWallExit;

#[derive(Component)]
pub struct Realm1ZoneWallExit;

#[derive(Component)]
pub struct Realm2ZoneWallExit;

#[derive(Component)]
pub struct Realm3ZoneWallExit;

#[derive(Component)]
pub struct Realm4ZoneWallExit;

#[derive(Component)]
pub struct Realm5ZoneWallExit;

#[derive(Component)]
pub struct Realm6ZoneWallExit;

#[derive(Component)]
pub struct Realm7ZoneWallExit;

#[derive(Component)]
pub struct Realm8ZoneWallExit;


// --------------------------------
// -- TILE FUNCTIONALITY: MISC
// --------------------------------

#[derive(Component)]
pub struct NotInteractiveTile;

#[derive(Component)]
pub struct TileCollider;

#[derive(Component)]
pub struct WildSpawn;

#[derive(Component, Clone, Inspectable)]
pub struct Door {
    pub path: String,
    pub new_x: i32,
    pub new_y: i32,
}


// --------------------------------
// -- TILE FUNCTIONALITY: NPC
// --------------------------------

#[derive(Component)]
pub struct NexusShop;

#[derive(Component)]
pub struct NexusCraft;








// pub fn load_map(
//     mut commands: Commands, 
//     asset_server: &Res<AssetServer>,
//     map_type: MapType,
// ) {

//     // build map tiles
//     let map_path = get_map_path(&map_type);
    
//     let input = File::open(map_path).expect("No map found");

//     let mut tiles = Vec::new();

//     for (y, line) in BufReader::new(input).lines().enumerate() {

//         if let Ok(line) = line {

//             for (x, c) in line.chars().enumerate() {

//                 tiles.push(parse_tile(
//                     &mut commands,
//                     &asset_server,
//                     c,
//                     x as f32,
//                     -(y as f32),
//                     &map_type,
//                 ));
//                 // }
//             }
//         }
//     }

//     commands
//         .spawn()
//         // Needs transforms for parent heirarchy system to work
//         .insert(Transform::default())
//         .insert(GlobalTransform::default())
//         .insert(ComputedVisibility::default())
//         .insert(Visibility::visible())
//         .insert(Name::new("Map"))
//         .insert(Map)
//         .push_children(&tiles);
// }

pub fn load_map_v2(
    mut commands: Commands, 
    asset_server: &Res<AssetServer>,
    map_type: MapType,
    mut camera_query: Query<&mut Transform, (With<Camera>, Without<Player>)>,
    mut player_query: Query<(&mut Player, &mut Transform)>
) {
    // set player position on map
    let (player_x_position, player_y_position) = get_player_x_y_position(&map_type);
    let (_, mut player_transform) = player_query.single_mut();

    player_transform.translation.x = player_x_position;
    player_transform.translation.y = player_y_position;

    // set camera position to player position
    let mut cam_transform = camera_query.single_mut();

    cam_transform.translation.x = player_transform.translation.x;
    cam_transform.translation.y = player_transform.translation.y;


    // build map tiles
    let map_path = get_map_path(&map_type);
    
    let input = File::open(map_path).expect("No map found");

    let mut tiles = Vec::new();

    for (y, line) in BufReader::new(input).lines().enumerate() {

        if let Ok(line) = line {

            for (x, c) in line.chars().enumerate() {

                tiles.push(parse_tile(
                    &mut commands,
                    &asset_server,
                    c,
                    x as f32,
                    -(y as f32),
                    &map_type,
                ));
                // }
            }
        }
    }

    commands
        .spawn()
        // Needs transforms for parent heirarchy system to work
        .insert(Transform::default())
        .insert(GlobalTransform::default())
        .insert(ComputedVisibility::default())
        .insert(Visibility::visible())
        .insert(Name::new("Map"))
        .insert(Map)
        .push_children(&tiles);
}


fn get_map_path(map_type: &MapType) -> &str {

    let map_path = match map_type {

        MapType::Nexus => "../assets/maps/nexus/nexus.txt",

        MapType::TrainingArena => "../assets/maps/training-arena/training_arena.txt",

        MapType::RealmBeast => "../assets/maps/realm-beast/beast_realm.txt",
        MapType::RealmDark => "../assets/maps/realm-dark/dark_realm.txt",
        MapType::RealmAquatic => "../assets/maps/realm-aquatic/aquatic_realm.txt",
        MapType::RealmElemental => "../assets/maps/realm-elemental/elemental_realm.txt",
        MapType::RealmDemon => "../assets/maps/realm-demon/demon_realm.txt",
        MapType::RealmHumanoid => "../assets/maps/realm-humanoid/humanoid_realm.txt",
        MapType::RealmUndead => "../assets/maps/realm-undead/undead_realm.txt",
        MapType::RealmDragon => "../assets/maps/realm-dragon/dragon_realm.txt",

        MapType::TrainingArenaFloor1 => "../assets/maps/training-arena/training_arena_floor_1.txt",
        MapType::TrainingArenaFloor2 => "../assets/maps/training-arena/training_arena_floor_2.txt",
        MapType::TrainingArenaFloor3 => "../assets/maps/training-arena/training_arena_floor_3.txt",
        MapType::TrainingArenaFloor4 => "../assets/maps/training-arena/training_arena_floor_4.txt",
        MapType::TrainingArenaFloor5 => "../assets/maps/training-arena/training_arena_floor_5.txt",

        MapType::RealmBeastFloor1 => "../assets/maps/realm-beast/beast_realm_floor_1.txt",
        MapType::RealmBeastFloor2 => "../assets/maps/realm-beast/beast_realm_floor_2.txt",
        MapType::RealmBeastFloor3 => "../assets/maps/realm-beast/beast_realm_floor_3.txt",
        MapType::RealmBeastFloor4 => "../assets/maps/realm-beast/beast_realm_floor_4.txt",
        MapType::RealmBeastFloor5 => "../assets/maps/realm-beast/beast_realm_floor_5.txt",
        MapType::RealmBeastFloor6 => "../assets/maps/realm-beast/beast_realm_floor_6.txt",
        MapType::RealmBeastFloor7 => "../assets/maps/realm-beast/beast_realm_floor_7.txt",
        MapType::RealmBeastFloor8 => "../assets/maps/realm-beast/beast_realm_floor_8.txt",
        MapType::RealmBeastFloor9 => "../assets/maps/realm-beast/beast_realm_floor_9.txt",
        MapType::RealmBeastFloor10 => "../assets/maps/realm-beast/beast_realm_floor_10.txt",

        MapType::RealmDarkFloor1 => "../assets/maps/realm-dark/dark_realm_floor_1.txt",
        MapType::RealmDarkFloor2 => "../assets/maps/realm-dark/dark_realm_floor_2.txt",
        MapType::RealmDarkFloor3 => "../assets/maps/realm-dark/dark_realm_floor_3.txt",
        MapType::RealmDarkFloor4 => "../assets/maps/realm-dark/dark_realm_floor_4.txt",
        MapType::RealmDarkFloor5 => "../assets/maps/realm-dark/dark_realm_floor_5.txt",
        MapType::RealmDarkFloor6 => "../assets/maps/realm-dark/dark_realm_floor_6.txt",
        MapType::RealmDarkFloor7 => "../assets/maps/realm-dark/dark_realm_floor_7.txt",
        MapType::RealmDarkFloor8 => "../assets/maps/realm-dark/dark_realm_floor_8.txt",
        MapType::RealmDarkFloor9 => "../assets/maps/realm-dark/dark_realm_floor_9.txt",
        MapType::RealmDarkFloor10 => "../assets/maps/realm-dark/dark_realm_floor_10.txt",

        MapType::RealmAquaticFloor1 => "../assets/maps/realm-aquatic/aquatic_realm_floor_1.txt",
        MapType::RealmAquaticFloor2 => "../assets/maps/realm-aquatic/aquatic_realm_floor_2.txt",
        MapType::RealmAquaticFloor3 => "../assets/maps/realm-aquatic/aquatic_realm_floor_3.txt",
        MapType::RealmAquaticFloor4 => "../assets/maps/realm-aquatic/aquatic_realm_floor_4.txt",
        MapType::RealmAquaticFloor5 => "../assets/maps/realm-aquatic/aquatic_realm_floor_5.txt",
        MapType::RealmAquaticFloor6 => "../assets/maps/realm-aquatic/aquatic_realm_floor_6.txt",
        MapType::RealmAquaticFloor7 => "../assets/maps/realm-aquatic/aquatic_realm_floor_7.txt",
        MapType::RealmAquaticFloor8 => "../assets/maps/realm-aquatic/aquatic_realm_floor_8.txt",
        MapType::RealmAquaticFloor9 => "../assets/maps/realm-aquatic/aquatic_realm_floor_9.txt",
        MapType::RealmAquaticFloor10 => "../assets/maps/realm-aquatic/aquatic_realm_floor_10.txt",

        MapType::RealmElementalFloor1 => "../assets/maps/realm-elemental/elemental_realm_floor_1.txt",
        MapType::RealmElementalFloor2 => "../assets/maps/realm-elemental/elemental_realm_floor_2.txt",
        MapType::RealmElementalFloor3 => "../assets/maps/realm-elemental/elemental_realm_floor_3.txt",
        MapType::RealmElementalFloor4 => "../assets/maps/realm-elemental/elemental_realm_floor_4.txt",
        MapType::RealmElementalFloor5 => "../assets/maps/realm-elemental/elemental_realm_floor_5.txt",
        MapType::RealmElementalFloor6 => "../assets/maps/realm-elemental/elemental_realm_floor_6.txt",
        MapType::RealmElementalFloor7 => "../assets/maps/realm-elemental/elemental_realm_floor_7.txt",
        MapType::RealmElementalFloor8 => "../assets/maps/realm-elemental/elemental_realm_floor_8.txt",
        MapType::RealmElementalFloor9 => "../assets/maps/realm-elemental/elemental_realm_floor_9.txt",
        MapType::RealmElementalFloor10 => "../assets/maps/realm-elemental/elemental_realm_floor_10.txt",

        MapType::RealmDemonFloor1 => "../assets/maps/realm-demon/demon_realm_floor_1.txt",
        MapType::RealmDemonFloor2 => "../assets/maps/realm-demon/demon_realm_floor_2.txt",
        MapType::RealmDemonFloor3 => "../assets/maps/realm-demon/demon_realm_floor_3.txt",
        MapType::RealmDemonFloor4 => "../assets/maps/realm-demon/demon_realm_floor_4.txt",
        MapType::RealmDemonFloor5 => "../assets/maps/realm-demon/demon_realm_floor_5.txt",
        MapType::RealmDemonFloor6 => "../assets/maps/realm-demon/demon_realm_floor_6.txt",
        MapType::RealmDemonFloor7 => "../assets/maps/realm-demon/demon_realm_floor_7.txt",
        MapType::RealmDemonFloor8 => "../assets/maps/realm-demon/demon_realm_floor_8.txt",
        MapType::RealmDemonFloor9 => "../assets/maps/realm-demon/demon_realm_floor_9.txt",
        MapType::RealmDemonFloor10 => "../assets/maps/realm-demon/demon_realm_floor_10.txt",

        MapType::RealmHumanoidFloor1 => "../assets/maps/realm-humanoid/humanoid_realm_floor_1.txt",
        MapType::RealmHumanoidFloor2 => "../assets/maps/realm-humanoid/humanoid_realm_floor_2.txt",
        MapType::RealmHumanoidFloor3 => "../assets/maps/realm-humanoid/humanoid_realm_floor_3.txt",
        MapType::RealmHumanoidFloor4 => "../assets/maps/realm-humanoid/humanoid_realm_floor_4.txt",
        MapType::RealmHumanoidFloor5 => "../assets/maps/realm-humanoid/humanoid_realm_floor_5.txt",
        MapType::RealmHumanoidFloor6 => "../assets/maps/realm-humanoid/humanoid_realm_floor_6.txt",
        MapType::RealmHumanoidFloor7 => "../assets/maps/realm-humanoid/humanoid_realm_floor_7.txt",
        MapType::RealmHumanoidFloor8 => "../assets/maps/realm-humanoid/humanoid_realm_floor_8.txt",
        MapType::RealmHumanoidFloor9 => "../assets/maps/realm-humanoid/humanoid_realm_floor_9.txt",
        MapType::RealmHumanoidFloor10 => "../assets/maps/realm-humanoid/humanoid_realm_floor_10.txt",

        MapType::RealmUndeadFloor1 => "../assets/maps/realm-undead/undead_realm_floor_1.txt",
        MapType::RealmUndeadFloor2 => "../assets/maps/realm-undead/undead_realm_floor_2.txt",
        MapType::RealmUndeadFloor3 => "../assets/maps/realm-undead/undead_realm_floor_3.txt",
        MapType::RealmUndeadFloor4 => "../assets/maps/realm-undead/undead_realm_floor_4.txt",
        MapType::RealmUndeadFloor5 => "../assets/maps/realm-undead/undead_realm_floor_5.txt",
        MapType::RealmUndeadFloor6 => "../assets/maps/realm-undead/undead_realm_floor_6.txt",
        MapType::RealmUndeadFloor7 => "../assets/maps/realm-undead/undead_realm_floor_7.txt",
        MapType::RealmUndeadFloor8 => "../assets/maps/realm-undead/undead_realm_floor_8.txt",
        MapType::RealmUndeadFloor9 => "../assets/maps/realm-undead/undead_realm_floor_9.txt",
        MapType::RealmUndeadFloor10 => "../assets/maps/realm-undead/undead_realm_floor_10.txt",

        MapType::RealmDragonFloor1 => "../assets/maps/realm-dragon/dragon_realm_floor_1.txt",
        MapType::RealmDragonFloor2 => "../assets/maps/realm-dragon/dragon_realm_floor_2.txt",
        MapType::RealmDragonFloor3 => "../assets/maps/realm-dragon/dragon_realm_floor_3.txt",
        MapType::RealmDragonFloor4 => "../assets/maps/realm-dragon/dragon_realm_floor_4.txt",
        MapType::RealmDragonFloor5 => "../assets/maps/realm-dragon/dragon_realm_floor_5.txt",
        MapType::RealmDragonFloor6 => "../assets/maps/realm-dragon/dragon_realm_floor_6.txt",
        MapType::RealmDragonFloor7 => "../assets/maps/realm-dragon/dragon_realm_floor_7.txt",
        MapType::RealmDragonFloor8 => "../assets/maps/realm-dragon/dragon_realm_floor_8.txt",
        MapType::RealmDragonFloor9 => "../assets/maps/realm-dragon/dragon_realm_floor_9.txt",
        MapType::RealmDragonFloor10 => "../assets/maps/realm-dragon/dragon_realm_floor_10.txt",
        
    };

    map_path
}

fn get_player_x_y_position(map_type: &MapType) -> (f32,f32) {

    unsafe {

        let map_path = if ENTERING_REALM == ZoneEnterType::Enter {

            match map_type {
                MapType::Nexus => (NEXUS_X, NEXUS_Y),

                MapType::TrainingArena => (TRAINING_ARENA_BOTTOM_ROAD_X, TRAINING_ARENA_BOTTOM_ROAD_Y),

                MapType::RealmBeast => (BEAST_REALM_BOTTOM_ROAD_X, BOTTOM_ROAD_Y),
                MapType::RealmDark => (DARK_REALM_BOTTOM_ROAD_X, BOTTOM_ROAD_Y),
                MapType::RealmAquatic => (AQUATIC_REALM_BOTTOM_ROAD_X, BOTTOM_ROAD_Y),
                MapType::RealmElemental => (ELEMENTAL_REALM_BOTTOM_ROAD_X, BOTTOM_ROAD_Y),
                MapType::RealmDemon => (DEMON_REALM_BOTTOM_ROAD_X, BOTTOM_ROAD_Y),
                MapType::RealmHumanoid => (HUMANOID_REALM_BOTTOM_ROAD_X, BOTTOM_ROAD_Y),
                MapType::RealmUndead => (UNDEAD_REALM_BOTTOM_ROAD_X, BOTTOM_ROAD_Y),
                MapType::RealmDragon => (DRAGON_REALM_BOTTOM_ROAD_X, BOTTOM_ROAD_Y),

                // race zones
                MapType::TrainingArenaFloor1 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::TrainingArenaFloor2 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::TrainingArenaFloor3 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::TrainingArenaFloor4 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::TrainingArenaFloor5 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),

                MapType::RealmBeastFloor1 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmBeastFloor2 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmBeastFloor3 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmBeastFloor4 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmBeastFloor5 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmBeastFloor6 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmBeastFloor7 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmBeastFloor8 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmBeastFloor9 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmBeastFloor10 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),

                MapType::RealmDarkFloor1 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDarkFloor2 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDarkFloor3 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDarkFloor4 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDarkFloor5 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDarkFloor6 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDarkFloor7 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDarkFloor8 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDarkFloor9 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDarkFloor10 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),

                MapType::RealmAquaticFloor1 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmAquaticFloor2 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmAquaticFloor3 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmAquaticFloor4 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmAquaticFloor5 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmAquaticFloor6 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmAquaticFloor7 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmAquaticFloor8 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmAquaticFloor9 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmAquaticFloor10 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),

                MapType::RealmElementalFloor1 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmElementalFloor2 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmElementalFloor3 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmElementalFloor4 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmElementalFloor5 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmElementalFloor6 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmElementalFloor7 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmElementalFloor8 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmElementalFloor9 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmElementalFloor10 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),

                MapType::RealmDemonFloor1 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDemonFloor2 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDemonFloor3 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDemonFloor4 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDemonFloor5 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDemonFloor6 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDemonFloor7 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDemonFloor8 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDemonFloor9 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDemonFloor10 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),

                MapType::RealmHumanoidFloor1 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmHumanoidFloor2 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmHumanoidFloor3 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmHumanoidFloor4 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmHumanoidFloor5 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmHumanoidFloor6 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmHumanoidFloor7 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmHumanoidFloor8 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmHumanoidFloor9 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmHumanoidFloor10 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),

                MapType::RealmUndeadFloor1 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmUndeadFloor2 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmUndeadFloor3 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmUndeadFloor4 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmUndeadFloor5 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmUndeadFloor6 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmUndeadFloor7 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmUndeadFloor8 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmUndeadFloor9 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmUndeadFloor10 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),

                MapType::RealmDragonFloor1 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDragonFloor2 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDragonFloor3 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDragonFloor4 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDragonFloor5 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDragonFloor6 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDragonFloor7 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDragonFloor8 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDragonFloor9 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),
                MapType::RealmDragonFloor10 => (UNIVERSAL_RACETYPE_ENTER_ZONE_X, UNIVERSAL_RACETYPE_ENTER_ZONE_Y),

            }
        } else if ENTERING_REALM == ZoneEnterType::ExitFromWallZone {

            match map_type {
                MapType::Nexus => (NEXUS_X, NEXUS_Y),

                MapType::TrainingArena => (TRAINING_ARENA_TOP_ROAD_X, TRAINING_ARENA_TOP_ROAD_Y),

                MapType::RealmBeast => (BEAST_REALM_TOP_ROAD_X, TOP_ROAD_Y),
                MapType::RealmDark => (DARK_REALM_TOP_ROAD_X, TOP_ROAD_Y),
                MapType::RealmAquatic => (AQUATIC_REALM_TOP_ROAD_X, TOP_ROAD_Y),
                MapType::RealmElemental => (ELEMENTAL_REALM_TOP_ROAD_X, TOP_ROAD_Y),
                MapType::RealmDemon => (DEMON_REALM_TOP_ROAD_X, TOP_ROAD_Y),
                MapType::RealmHumanoid => (HUMANOID_REALM_TOP_ROAD_X, TOP_ROAD_Y),
                MapType::RealmUndead => (UNDEAD_REALM_TOP_ROAD_X, TOP_ROAD_Y),
                MapType::RealmDragon => (DRAGON_REALM_TOP_ROAD_X, TOP_ROAD_Y),

                // no other maps can be entered from exiting through a zone wall

                _ => {
                    println!("Error: get_player_x_y_position_for_higher_next_level_realm() cannot match MapType for ZoneEnterType::ExitFromWallZone");
                    (3.0 * TILE_SIZE, -5.0 * TILE_SIZE)
                }
            }
        } else if ENTERING_REALM == ZoneEnterType::ExitFromRaceTypeZone {

            match map_type {

                MapType::TrainingArena => (TRAINING_ARENA_RACETYPE_X, TRAINING_ARENA_RACETYPE_Y),

                MapType::RealmBeast => (BEAST_REALM_RACETYPE_X, BEAST_REALM_RACETYPE_Y),
                MapType::RealmDark => (DARK_REALM_RACETYPE_X, DARK_REALM_RACETYPE_Y),
                MapType::RealmAquatic => (AQUATIC_REALM_RACETYPE_X, AQUATIC_REALM_RACETYPE_Y),
                MapType::RealmElemental => (ELEMENTAL_REALM_RACETYPE_X, ELEMENTAL_REALM_RACETYPE_Y),
                MapType::RealmDemon => (DEMON_REALM_RACETYPE_X, DEMON_REALM_RACETYPE_Y),
                MapType::RealmHumanoid => (HUMANOID_REALM_RACETYPE_X, HUMANOID_REALM_RACETYPE_Y),
                MapType::RealmUndead => (UNDEAD_REALM_RACETYPE_X, UNDEAD_REALM_RACETYPE_Y),
                MapType::RealmDragon => (DRAGON_REALM_RACETYPE_X, DRAGON_REALM_RACETYPE_Y),

                // race zones
                MapType::TrainingArenaFloor1 => (TRAINING_ARENA_FLOOR_1_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::TrainingArenaFloor2 => (TRAINING_ARENA_FLOOR_2_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::TrainingArenaFloor3 => (TRAINING_ARENA_FLOOR_3_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::TrainingArenaFloor4 => (TRAINING_ARENA_FLOOR_4_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::TrainingArenaFloor5 => (TRAINING_ARENA_FLOOR_5_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),

                MapType::RealmBeastFloor1 => (BEAST_REALM_FLOOR_1_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmBeastFloor2 => (BEAST_REALM_FLOOR_2_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmBeastFloor3 => (BEAST_REALM_FLOOR_3_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmBeastFloor4 => (BEAST_REALM_FLOOR_4_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmBeastFloor5 => (BEAST_REALM_FLOOR_5_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmBeastFloor6 => (BEAST_REALM_FLOOR_6_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmBeastFloor7 => (BEAST_REALM_FLOOR_7_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmBeastFloor8 => (BEAST_REALM_FLOOR_8_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmBeastFloor9 => (BEAST_REALM_FLOOR_9_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmBeastFloor10 => (BEAST_REALM_FLOOR_10_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),

                MapType::RealmDarkFloor1 => (DARK_REALM_FLOOR_1_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDarkFloor2 => (DARK_REALM_FLOOR_2_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDarkFloor3 => (DARK_REALM_FLOOR_3_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDarkFloor4 => (DARK_REALM_FLOOR_4_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDarkFloor5 => (DARK_REALM_FLOOR_5_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDarkFloor6 => (DARK_REALM_FLOOR_6_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDarkFloor7 => (DARK_REALM_FLOOR_7_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDarkFloor8 => (DARK_REALM_FLOOR_8_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDarkFloor9 => (DARK_REALM_FLOOR_9_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDarkFloor10 => (DARK_REALM_FLOOR_10_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),

                MapType::RealmAquaticFloor1 => (AQUATIC_REALM_FLOOR_1_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmAquaticFloor2 => (AQUATIC_REALM_FLOOR_2_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmAquaticFloor3 => (AQUATIC_REALM_FLOOR_3_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmAquaticFloor4 => (AQUATIC_REALM_FLOOR_4_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmAquaticFloor5 => (AQUATIC_REALM_FLOOR_5_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmAquaticFloor6 => (AQUATIC_REALM_FLOOR_6_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmAquaticFloor7 => (AQUATIC_REALM_FLOOR_7_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmAquaticFloor8 => (AQUATIC_REALM_FLOOR_8_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmAquaticFloor9 => (AQUATIC_REALM_FLOOR_9_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmAquaticFloor10 => (AQUATIC_REALM_FLOOR_10_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),

                MapType::RealmElementalFloor1 => (ELEMENTAL_REALM_FLOOR_1_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmElementalFloor2 => (ELEMENTAL_REALM_FLOOR_2_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmElementalFloor3 => (ELEMENTAL_REALM_FLOOR_3_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmElementalFloor4 => (ELEMENTAL_REALM_FLOOR_4_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmElementalFloor5 => (ELEMENTAL_REALM_FLOOR_5_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmElementalFloor6 => (ELEMENTAL_REALM_FLOOR_6_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmElementalFloor7 => (ELEMENTAL_REALM_FLOOR_7_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmElementalFloor8 => (ELEMENTAL_REALM_FLOOR_8_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmElementalFloor9 => (ELEMENTAL_REALM_FLOOR_9_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmElementalFloor10 => (ELEMENTAL_REALM_FLOOR_10_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),

                MapType::RealmDemonFloor1 => (DEMON_REALM_FLOOR_1_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDemonFloor2 => (DEMON_REALM_FLOOR_2_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDemonFloor3 => (DEMON_REALM_FLOOR_3_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDemonFloor4 => (DEMON_REALM_FLOOR_4_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDemonFloor5 => (DEMON_REALM_FLOOR_5_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDemonFloor6 => (DEMON_REALM_FLOOR_6_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDemonFloor7 => (DEMON_REALM_FLOOR_7_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDemonFloor8 => (DEMON_REALM_FLOOR_8_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDemonFloor9 => (DEMON_REALM_FLOOR_9_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDemonFloor10 => (DEMON_REALM_FLOOR_10_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),

                MapType::RealmDragonFloor1 => (DRAGON_REALM_FLOOR_1_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDragonFloor2 => (DRAGON_REALM_FLOOR_2_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDragonFloor3 => (DRAGON_REALM_FLOOR_3_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDragonFloor4 => (DRAGON_REALM_FLOOR_4_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDragonFloor5 => (DRAGON_REALM_FLOOR_5_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDragonFloor6 => (DRAGON_REALM_FLOOR_6_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDragonFloor7 => (DRAGON_REALM_FLOOR_7_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDragonFloor8 => (DRAGON_REALM_FLOOR_8_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDragonFloor9 => (DRAGON_REALM_FLOOR_9_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmDragonFloor10 => (DRAGON_REALM_FLOOR_10_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),

                MapType::RealmHumanoidFloor1 => (HUMANOID_REALM_FLOOR_1_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmHumanoidFloor2 => (HUMANOID_REALM_FLOOR_2_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmHumanoidFloor3 => (HUMANOID_REALM_FLOOR_3_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmHumanoidFloor4 => (HUMANOID_REALM_FLOOR_4_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmHumanoidFloor5 => (HUMANOID_REALM_FLOOR_5_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmHumanoidFloor6 => (HUMANOID_REALM_FLOOR_6_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmHumanoidFloor7 => (HUMANOID_REALM_FLOOR_7_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmHumanoidFloor8 => (HUMANOID_REALM_FLOOR_8_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmHumanoidFloor9 => (HUMANOID_REALM_FLOOR_9_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmHumanoidFloor10 => (HUMANOID_REALM_FLOOR_10_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),

                MapType::RealmUndeadFloor1 => (UNDEAD_REALM_FLOOR_1_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmUndeadFloor2 => (UNDEAD_REALM_FLOOR_2_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmUndeadFloor3 => (UNDEAD_REALM_FLOOR_3_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmUndeadFloor4 => (UNDEAD_REALM_FLOOR_4_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmUndeadFloor5 => (UNDEAD_REALM_FLOOR_5_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmUndeadFloor6 => (UNDEAD_REALM_FLOOR_6_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmUndeadFloor7 => (UNDEAD_REALM_FLOOR_7_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmUndeadFloor8 => (UNDEAD_REALM_FLOOR_8_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmUndeadFloor9 => (UNDEAD_REALM_FLOOR_9_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),
                MapType::RealmUndeadFloor10 => (UNDEAD_REALM_FLOOR_10_NEXT_DOOR_X, UNIVERSAL_RACETYPE_EXIT_ZONE_Y),

                _ => {
                    println!("Error: get_player_x_y_position_for_higher_next_level_realm() cannot match MapType for ZoneEnterType::ExitFromRaceTypeZone");
                    (3.0 * TILE_SIZE, -5.0 * TILE_SIZE)
                }
            }
        } else {

            match map_type {
                MapType::Nexus => (NEXUS_X, NEXUS_Y),

                MapType::TrainingArena => (3.0 * TILE_SIZE, -5.0 * TILE_SIZE),

                MapType::RealmBeast => (BEAST_REALM_NEXUS_X, BEAST_REALM_NEXUS_Y),
                MapType::RealmDark => (DARK_REALM_NEXUS_X, DARK_REALM_NEXUS_Y),
                MapType::RealmAquatic => (AQUATIC_REALM_NEXUS_X, AQUATIC_REALM_NEXUS_Y),
                MapType::RealmElemental => (ELEMENTAL_REALM_NEXUS_X, ELEMENTAL_REALM_NEXUS_Y),
                MapType::RealmDemon => (DEMON_REALM_NEXUS_X, DEMON_REALM_NEXUS_Y),
                MapType::RealmHumanoid => (HUMANOID_REALM_NEXUS_X, HUMANOID_REALM_NEXUS_Y),
                MapType::RealmUndead => (UNDEAD_REALM_NEXUS_X, UNDEAD_REALM_NEXUS_Y),
                MapType::RealmDragon => (DRAGON_REALM_NEXUS_X, DRAGON_REALM_NEXUS_Y),

                // no other maps can be entered directed from the nexus.

                _ => {
                    println!("Error: get_player_x_y_position_for_higher_next_level_realm() cannot match MapType for ZoneEnterType::Nexus");
                    (3.0 * TILE_SIZE, -5.0 * TILE_SIZE)
                }
            }
        };

        map_path
    }
}



fn parse_tile(
    
    mut commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    c: char,
    x: f32,
    y: f32,
    map_type: &MapType
) -> Entity {


    // draw tile graphic on screen
    let image_file_path = get_tile_image_path(map_type, c);


    // create tile entity
    let tile_ent = commands

        .spawn_bundle(SpriteBundle {
            sprite: Sprite {
                custom_size: Some(Vec2::splat(TILE_SIZE)),
                ..Default::default()
            },
            texture: asset_server.load(image_file_path),
            transform: Transform {
                translation: Vec3::new(TILE_SIZE * x, TILE_SIZE * y, 100.0),
                ..Default::default()
            },
            ..Default::default()
        })
        .id();


    // attribute component to tile depending upon tile type
    let tile_ent = attribute_component_to_tile(&mut commands, map_type, c, tile_ent);
    

    tile_ent
}


// ---------------------------------------------------------------
// Function gets the image file path dependent upon the character written in the map text file

fn get_tile_image_path(map_type: &MapType, c: char) -> &str {

    let image_file_path = match map_type {
        
        MapType::Nexus => match c {

            // basic land
            '.' => "tiles/nexus/land-with-grass.png",
            ',' => "tiles/nexus/land-without-grass.png",

            // stone wall
            '#' => "tiles/nexus/walls/stone-wall.png",

            // walls
            '±' => "tiles/nexus/walls/river-top-left.png",
            '§' => "tiles/nexus/walls/river-top-right.png",
            '∞' => "tiles/nexus/walls/river-horizontal.png",
            '¡' => "tiles/nexus/walls/river-bottom-left.png",
            '€' => "tiles/nexus/walls/river-bottom-right.png",
            '¢' => "tiles/nexus/walls/river-vertical.png",

            // doors
            'º' => "tiles/nexus/door.png",

            // 1x1 decor
            '!' => "tiles/nexus/decor/1x1/1.png",
            '@' => "tiles/nexus/decor/1x1/2.png",
            '£' => "tiles/nexus/decor/1x1/3.png",
            '$' => "tiles/nexus/decor/1x1/4.png",
            '%' => "tiles/nexus/decor/1x1/5.png",
            '^' => "tiles/nexus/decor/1x1/6.png",
            '&' => "tiles/nexus/decor/1x1/7.png",
            '*' => "tiles/nexus/decor/1x1/8.png",
            '(' => "tiles/nexus/decor/1x1/9.png",
            ')' => "tiles/nexus/decor/1x1/10.png",
            '-' => "tiles/nexus/decor/1x1/11.png",
            '_' => "tiles/nexus/decor/1x1/12.png",
            '+' => "tiles/nexus/decor/1x1/13.png",
            '=' => "tiles/nexus/decor/1x1/14.png",
            '¶' => "tiles/nexus/decor/1x1/15.png",
            '•' => "tiles/nexus/decor/1x1/16.png",

            // 2x2 portals 
            'a' => "tiles/nexus/portals/realm-1/0-0.png",
            's' => "tiles/nexus/portals/realm-1/0-1.png",
            'd' => "tiles/nexus/portals/realm-1/1-0.png",
            'f' => "tiles/nexus/portals/realm-1/1-1.png",

            'g' => "tiles/nexus/portals/realm-2/0-0.png",
            'h' => "tiles/nexus/portals/realm-2/0-1.png",
            'j' => "tiles/nexus/portals/realm-2/1-0.png",
            'k' => "tiles/nexus/portals/realm-2/1-1.png",

            'l' => "tiles/nexus/portals/realm-3/0-0.png",
            'z' => "tiles/nexus/portals/realm-3/0-1.png",
            'x' => "tiles/nexus/portals/realm-3/1-0.png",
            'c' => "tiles/nexus/portals/realm-3/1-1.png",

            'v' => "tiles/nexus/portals/realm-4/0-0.png",
            'b' => "tiles/nexus/portals/realm-4/0-1.png",
            'n' => "tiles/nexus/portals/realm-4/1-0.png",
            'm' => "tiles/nexus/portals/realm-4/1-1.png",

            '`' => "tiles/nexus/portals/realm-5/0-0.png",
            '~' => "tiles/nexus/portals/realm-5/0-1.png",
            '/' => "tiles/nexus/portals/realm-5/1-0.png",
            '?' => "tiles/nexus/portals/realm-5/1-1.png",

            '|' => "tiles/nexus/portals/realm-6/0-0.png",
            '"' => "tiles/nexus/portals/realm-6/0-1.png",
            ':' => "tiles/nexus/portals/realm-6/1-0.png",
            ';' => "tiles/nexus/portals/realm-6/1-1.png",

            'Ÿ' => "tiles/nexus/portals/realm-7/0-0.png",
            'Û' => "tiles/nexus/portals/realm-7/0-1.png",
            '¯' => "tiles/nexus/portals/realm-7/1-0.png",
            'Ç' => "tiles/nexus/portals/realm-7/1-1.png",

            '◊' => "tiles/nexus/portals/realm-8/0-0.png",
            'ı' => "tiles/nexus/portals/realm-8/0-1.png",
            'ˆ' => "tiles/nexus/portals/realm-8/1-0.png",
            '˜' => "tiles/nexus/portals/realm-8/1-1.png",

            // training arena entrance
            'Q' => "tiles/nexus/zones/training-arena/0-0.png",
            'W' => "tiles/nexus/zones/training-arena/1-0.png",
            'E' => "tiles/nexus/zones/training-arena/2-0.png",
            'ª' => "tiles/nexus/zones/training-arena/3-0.png",
            'T' => "tiles/nexus/zones/training-arena/4-0.png",
            'Y' => "tiles/nexus/zones/training-arena/5-0.png",
            'U' => "tiles/nexus/zones/training-arena/0-1.png",
            'I' => "tiles/nexus/zones/training-arena/1-1.png",
            'O' => "tiles/nexus/zones/training-arena/2-1.png",
            'P' => "tiles/nexus/zones/training-arena/3-1.png",
            '{' => "tiles/nexus/zones/training-arena/4-1.png",
            '}' => "tiles/nexus/zones/training-arena/5-1.png",
            'q' => "tiles/nexus/zones/training-arena/0-2.png",
            'w' => "tiles/nexus/zones/training-arena/1-2.png",
            'e' => "tiles/nexus/zones/training-arena/2-2.png",
            'r' => "tiles/nexus/zones/training-arena/3-2.png",
            't' => "tiles/nexus/zones/training-arena/4-2.png",
            'y' => "tiles/nexus/zones/training-arena/5-2.png",
            'u' => "tiles/nexus/zones/training-arena/0-3.png",
            'i' => "tiles/nexus/zones/training-arena/1-3.png",
            'o' => "tiles/nexus/zones/training-arena/2-3.png",
            'p' => "tiles/nexus/zones/training-arena/3-3.png",
            '[' => "tiles/nexus/zones/training-arena/4-3.png",
            ']' => "tiles/nexus/zones/training-arena/5-3.png",

            // Shop entrance
            'œ' => "tiles/nexus/zones/shop/0-0.png",
            '∑' => "tiles/nexus/zones/shop/1-0.png",
            '®' => "tiles/nexus/zones/shop/2-0.png",
            '†' => "tiles/nexus/zones/shop/3-0.png",
            '¥' => "tiles/nexus/zones/shop/4-0.png",
            '¨' => "tiles/nexus/zones/shop/5-0.png",
            '÷' => "tiles/nexus/zones/shop/0-1.png",
            'ø' => "tiles/nexus/zones/shop/1-1.png",
            'π' => "tiles/nexus/zones/shop/2-1.png",
            'å' => "tiles/nexus/zones/shop/3-1.png",
            'ß' => "tiles/nexus/zones/shop/4-1.png",
            '∂' => "tiles/nexus/zones/shop/5-1.png",
            'ƒ' => "tiles/nexus/zones/shop/0-2.png",
            '©' => "tiles/nexus/zones/shop/1-2.png",
            '˙' => "tiles/nexus/zones/shop/2-2.png",
            '∆' => "tiles/nexus/zones/shop/3-2.png",
            '˚' => "tiles/nexus/zones/shop/4-2.png",
            '¬' => "tiles/nexus/zones/shop/5-2.png",
            '…' => "tiles/nexus/zones/shop/0-3.png",
            'æ' => "tiles/nexus/zones/shop/1-3.png",
            '«' => "tiles/nexus/zones/shop/2-3.png",
            '⁄' => "tiles/nexus/zones/shop/3-3.png",
            '≈' => "tiles/nexus/zones/shop/4-3.png",
            'ç' => "tiles/nexus/zones/shop/5-3.png",

            // Craft entrance
            '‹' => "tiles/nexus/zones/craft/0-0.png",
            '›' => "tiles/nexus/zones/craft/1-0.png",
            'ﬁ' => "tiles/nexus/zones/craft/2-0.png",
            '‡' => "tiles/nexus/zones/craft/3-0.png",
            '°' => "tiles/nexus/zones/craft/4-0.png",
            '·' => "tiles/nexus/zones/craft/5-0.png",
            '‚' => "tiles/nexus/zones/craft/0-1.png",
            '—' => "tiles/nexus/zones/craft/1-1.png",
            'Œ' => "tiles/nexus/zones/craft/2-1.png",
            '„' => "tiles/nexus/zones/craft/3-1.png",
            '‰' => "tiles/nexus/zones/craft/4-1.png",
            'Â' => "tiles/nexus/zones/craft/5-1.png",
            'Ê' => "tiles/nexus/zones/craft/0-2.png",
            'Á' => "tiles/nexus/zones/craft/1-2.png",
            'Ë' => "tiles/nexus/zones/craft/2-2.png",
            'Ø' => "tiles/nexus/zones/craft/3-2.png",
            '∏' => "tiles/nexus/zones/craft/4-2.png",
            'β' => "tiles/nexus/zones/craft/5-2.png",
            'γ' => "tiles/nexus/zones/craft/0-3.png",
            'Γ' => "tiles/nexus/zones/craft/1-3.png",
            'Ò' => "tiles/nexus/zones/craft/2-3.png",
            'Ú' => "tiles/nexus/zones/craft/3-3.png",
            'Æ' => "tiles/nexus/zones/craft/4-3.png",
            '»' => "tiles/nexus/zones/craft/5-3.png",

            // roads
            'L' => "tiles/nexus/roads/road-middle-left.png",
            'R' => "tiles/nexus/roads/road-middle-right.png",
            'A' => "tiles/nexus/roads/road-bottom-left.png",
            'B' => "tiles/nexus/roads/road-bottom-right.png",
            'C' => "tiles/nexus/roads/road-top-left.png",
            'D' => "tiles/nexus/roads/road-top-right.png",

            // stepping stones
            '√' => "tiles/nexus/roads/stepping-stone-1.png",
            '∫' => "tiles/nexus/roads/stepping-stone-2.png",
            '™' => "tiles/nexus/roads/stepping-stone-3.png",
            'µ' => "tiles/nexus/roads/stepping-stone-4.png",
            '≤' => "tiles/nexus/roads/stepping-stone-5.png",
            '≥' => "tiles/nexus/roads/stepping-stone-6.png",

            //β γ  Γ 
            // tiles outside wall
            'Í' => "tiles/nexus/decor/outside-wall/0-0.png",
            'Ì' => "tiles/nexus/decor/outside-wall/0-1.png",
            'Ô' => "tiles/nexus/decor/outside-wall/1-0.png",
            '' => "tiles/nexus/decor/outside-wall/1-1.png",

            _ => "tiles/nexus/land-without-grass.png",
        },

        MapType::TrainingArena => match c {

            // basic land
            '.' => "tiles/training-arena/land-with-grass.png",
            '_' => "tiles/training-arena/land-for-graveyard.png",
            // ',' => "tiles/training-arena/land-without-grass.png",

            // stone wall
            '#' => "tiles/training-arena/walls/stone-wall.png",

            // walls
            '±' => "tiles/training-arena/walls/river-top-left.png",
            '§' => "tiles/training-arena/walls/river-top-right.png",
            '∞' => "tiles/training-arena/walls/river-horizontal.png",
            '¡' => "tiles/training-arena/walls/river-bottom-left.png",
            '€' => "tiles/training-arena/walls/river-bottom-right.png",
            '¢' => "tiles/training-arena/walls/river-vertical.png",

            // doors
            'º' => "tiles/training-arena/door.png",

            // 1x1 decor
            // '!' => "tiles/training-arena/decor/1x1/1.png",
            // '@' => "tiles/training-arena/decor/1x1/2.png",
            // '£' => "tiles/training-arena/decor/1x1/3.png",
            // '$' => "tiles/training-arena/decor/1x1/4.png",
            // '%' => "tiles/training-arena/decor/1x1/5.png",
            // '^' => "tiles/training-arena/decor/1x1/6.png",
            // '&' => "tiles/training-arena/decor/1x1/7.png",
            // '*' => "tiles/training-arena/decor/1x1/8.png",
            // '(' => "tiles/training-arena/decor/1x1/9.png",
            // ')' => "tiles/training-arena/decor/1x1/10.png",
            // '-' => "tiles/training-arena/decor/1x1/11.png",
            // '_' => "tiles/training-arena/decor/1x1/12.png",
            // '+' => "tiles/training-arena/decor/1x1/13.png",
            // '=' => "tiles/training-arena/decor/1x1/14.png",
            // '¶' => "tiles/training-arena/decor/1x1/15.png",
            // '•' => "tiles/training-arena/decor/1x1/16.png",

            // 2x2 decor
            // 'a' => "tiles/training-arena/decor/2x2-1/0-0.png",
            // 's' => "tiles/training-arena/decor/2x2-1/0-1.png",
            // 'd' => "tiles/training-arena/decor/2x2-1/1-0.png",
            // 'f' => "tiles/training-arena/decor/2x2-1/1-1.png",

            // 'g' => "tiles/training-arena/decor/2x2-2/0-0.png",
            // 'h' => "tiles/training-arena/decor/2x2-2/0-1.png",
            // 'j' => "tiles/training-arena/decor/2x2-2/1-0.png",
            // 'k' => "tiles/training-arena/decor/2x2-2/1-1.png",

            // 'l' => "tiles/training-arena/decor/2x2-3/0-0.png",
            // 'z' => "tiles/training-arena/decor/2x2-3/0-1.png",
            // 'x' => "tiles/training-arena/decor/2x2-3/1-0.png",
            // 'c' => "tiles/training-arena/decor/2x2-3/1-1.png",

            // 'v' => "tiles/training-arena/decor/2x2-4/0-0.png",
            // 'b' => "tiles/training-arena/decor/2x2-4/0-1.png",
            // 'n' => "tiles/training-arena/decor/2x2-4/1-0.png",
            // 'm' => "tiles/training-arena/decor/2x2-4/1-1.png",

            // '`' => "tiles/training-arena/decor/2x2-5/0-0.png",
            // '~' => "tiles/training-arena/decor/2x2-5/0-1.png",
            // '/' => "tiles/training-arena/decor/2x2-5/1-0.png",
            // '?' => "tiles/training-arena/decor/2x2-5/1-1.png",

            // '|' => "tiles/training-arena/decor/2x2-6/0-0.png",
            // '"' => "tiles/training-arena/decor/2x2-6/0-1.png",
            // ':' => "tiles/training-arena/decor/2x2-6/1-0.png",
            // ';' => "tiles/training-arena/decor/2x2-6/1-1.png",

            // nexus portal
            // 'Ÿ' => "tiles/training-arena/portals/0-0.png",
            // 'Û' => "tiles/training-arena/portals/0-1.png",
            // '¯' => "tiles/training-arena/portals/1-0.png",
            // 'Ç' => "tiles/training-arena/portals/1-1.png",

            // zone wall entrance
            'Q' => "tiles/training-arena/zones/zone-wall/0-0.png",
            'W' => "tiles/training-arena/zones/zone-wall/1-0.png",
            'E' => "tiles/training-arena/zones/zone-wall/2-0.png",
            'ª' => "tiles/training-arena/zones/zone-wall/3-0.png",
            'T' => "tiles/training-arena/zones/zone-wall/4-0.png",
            'Y' => "tiles/training-arena/zones/zone-wall/5-0.png",
            'U' => "tiles/training-arena/zones/zone-wall/0-1.png",
            'I' => "tiles/training-arena/zones/zone-wall/1-1.png",
            'O' => "tiles/training-arena/zones/zone-wall/2-1.png",
            'P' => "tiles/training-arena/zones/zone-wall/3-1.png",
            '{' => "tiles/training-arena/zones/zone-wall/4-1.png",
            '}' => "tiles/training-arena/zones/zone-wall/5-1.png",
            'q' => "tiles/training-arena/zones/zone-wall/0-2.png",
            'w' => "tiles/training-arena/zones/zone-wall/1-2.png",
            'e' => "tiles/training-arena/zones/zone-wall/2-2.png",
            'r' => "tiles/training-arena/zones/zone-wall/3-2.png",
            't' => "tiles/training-arena/zones/zone-wall/4-2.png",
            'y' => "tiles/training-arena/zones/zone-wall/5-2.png",
            'u' => "tiles/training-arena/zones/zone-wall/0-3.png",
            'i' => "tiles/training-arena/zones/zone-wall/1-3.png",
            'o' => "tiles/training-arena/zones/zone-wall/2-3.png",
            'p' => "tiles/training-arena/zones/zone-wall/3-3.png",
            '[' => "tiles/training-arena/zones/zone-wall/4-3.png",
            ']' => "tiles/training-arena/zones/zone-wall/5-3.png",

            // RaceType zone entrance
            'œ' => "tiles/training-arena/zones/race-type/0-0.png",
            '∑' => "tiles/training-arena/zones/race-type/1-0.png",
            '®' => "tiles/training-arena/zones/race-type/2-0.png",
            '†' => "tiles/training-arena/zones/race-type/3-0.png",
            '¥' => "tiles/training-arena/zones/race-type/4-0.png",
            '¨' => "tiles/training-arena/zones/race-type/5-0.png",
            '÷' => "tiles/training-arena/zones/race-type/0-1.png",
            'ø' => "tiles/training-arena/zones/race-type/1-1.png",
            'π' => "tiles/training-arena/zones/race-type/2-1.png",
            'å' => "tiles/training-arena/zones/race-type/3-1.png",
            'ß' => "tiles/training-arena/zones/race-type/4-1.png",
            '∂' => "tiles/training-arena/zones/race-type/5-1.png",
            'ƒ' => "tiles/training-arena/zones/race-type/0-2.png",
            '©' => "tiles/training-arena/zones/race-type/1-2.png",
            '˙' => "tiles/training-arena/zones/race-type/2-2.png",
            '∆' => "tiles/training-arena/zones/race-type/3-2.png",
            '˚' => "tiles/training-arena/zones/race-type/4-2.png",
            '¬' => "tiles/training-arena/zones/race-type/5-2.png",
            '…' => "tiles/training-arena/zones/race-type/0-3.png",
            'æ' => "tiles/training-arena/zones/race-type/1-3.png",
            '«' => "tiles/training-arena/zones/race-type/2-3.png",
            '⁄' => "tiles/training-arena/zones/race-type/3-3.png",
            '≈' => "tiles/training-arena/zones/race-type/4-3.png",
            'ç' => "tiles/training-arena/zones/race-type/5-3.png",

            // zone wall exit
            'Ù' => "tiles/training-arena/roads/road-middle-left.png",
            '˘' => "tiles/training-arena/roads/road-bottom-left.png",
            '¿' => "tiles/training-arena/roads/road-top-left.png",

            // roads
            'L' => "tiles/training-arena/roads/road-middle-left.png",
            'R' => "tiles/training-arena/roads/road-middle-right.png",
            'A' => "tiles/training-arena/roads/road-bottom-left.png",
            'B' => "tiles/training-arena/roads/road-bottom-right.png",
            'C' => "tiles/training-arena/roads/road-top-left.png",
            'D' => "tiles/training-arena/roads/road-top-right.png",

            // stepping stones
            '√' => "tiles/training-arena/roads/stepping-stone-1.png",
            '∫' => "tiles/training-arena/roads/stepping-stone-2.png",
            '™' => "tiles/training-arena/roads/stepping-stone-3.png",
            'µ' => "tiles/training-arena/roads/stepping-stone-4.png",
            '≤' => "tiles/training-arena/roads/stepping-stone-5.png",
            '≥' => "tiles/training-arena/roads/stepping-stone-6.png",

            _ => "tiles/training-arena/land-with-grass.png",
        },

        MapType::RealmAquatic => match c {
            
            // basic land
            '.' => "tiles/realm-aquatic/land-with-grass.png",
            ',' => "tiles/realm-aquatic/land-without-grass.png",

            // stone wall
            // '#' => "tiles/realm-aquatic/walls/stone-wall.png",

            // walls
            '±' => "tiles/realm-aquatic/walls/river-top-left.png",
            '§' => "tiles/realm-aquatic/walls/river-top-right.png",
            '∞' => "tiles/realm-aquatic/walls/river-horizontal.png",
            '¡' => "tiles/realm-aquatic/walls/river-bottom-left.png",
            '€' => "tiles/realm-aquatic/walls/river-bottom-right.png",
            '¢' => "tiles/realm-aquatic/walls/river-vertical.png",

            // doors
            'º' => "tiles/realm-aquatic/door.png",

            // 1x1 decor
            '!' => "tiles/realm-aquatic/decor/1x1/1.png",
            '@' => "tiles/realm-aquatic/decor/1x1/2.png",
            '£' => "tiles/realm-aquatic/decor/1x1/3.png",
            '$' => "tiles/realm-aquatic/decor/1x1/4.png",
            '%' => "tiles/realm-aquatic/decor/1x1/5.png",
            '^' => "tiles/realm-aquatic/decor/1x1/6.png",
            '&' => "tiles/realm-aquatic/decor/1x1/7.png",
            '*' => "tiles/realm-aquatic/decor/1x1/8.png",
            '(' => "tiles/realm-aquatic/decor/1x1/9.png",
            ')' => "tiles/realm-aquatic/decor/1x1/10.png",
            '-' => "tiles/realm-aquatic/decor/1x1/11.png",
            '_' => "tiles/realm-aquatic/decor/1x1/12.png",
            '+' => "tiles/realm-aquatic/decor/1x1/13.png",
            '=' => "tiles/realm-aquatic/decor/1x1/14.png",
            '¶' => "tiles/realm-aquatic/decor/1x1/15.png",
            '•' => "tiles/realm-aquatic/decor/1x1/16.png",

            // 2x2 decor
            'a' => "tiles/realm-aquatic/decor/2x2-1/0-0.png",
            's' => "tiles/realm-aquatic/decor/2x2-1/0-1.png",
            'd' => "tiles/realm-aquatic/decor/2x2-1/1-0.png",
            'f' => "tiles/realm-aquatic/decor/2x2-1/1-1.png",

            'g' => "tiles/realm-aquatic/decor/2x2-2/0-0.png",
            'h' => "tiles/realm-aquatic/decor/2x2-2/0-1.png",
            'j' => "tiles/realm-aquatic/decor/2x2-2/1-0.png",
            'k' => "tiles/realm-aquatic/decor/2x2-2/1-1.png",

            'l' => "tiles/realm-aquatic/decor/2x2-3/0-0.png",
            'z' => "tiles/realm-aquatic/decor/2x2-3/0-1.png",
            'x' => "tiles/realm-aquatic/decor/2x2-3/1-0.png",
            'c' => "tiles/realm-aquatic/decor/2x2-3/1-1.png",

            'v' => "tiles/realm-aquatic/decor/2x2-4/0-0.png",
            'b' => "tiles/realm-aquatic/decor/2x2-4/0-1.png",
            'n' => "tiles/realm-aquatic/decor/2x2-4/1-0.png",
            'm' => "tiles/realm-aquatic/decor/2x2-4/1-1.png",

            '`' => "tiles/realm-aquatic/decor/2x2-5/0-0.png",
            '~' => "tiles/realm-aquatic/decor/2x2-5/0-1.png",
            '/' => "tiles/realm-aquatic/decor/2x2-5/1-0.png",
            '?' => "tiles/realm-aquatic/decor/2x2-5/1-1.png",

            '|' => "tiles/realm-aquatic/decor/2x2-6/0-0.png",
            '"' => "tiles/realm-aquatic/decor/2x2-6/0-1.png",
            ':' => "tiles/realm-aquatic/decor/2x2-6/1-0.png",
            ';' => "tiles/realm-aquatic/decor/2x2-6/1-1.png",

            // nexus portal
            'Ÿ' => "tiles/realm-aquatic/portals/0-0.png",
            'Û' => "tiles/realm-aquatic/portals/0-1.png",
            '¯' => "tiles/realm-aquatic/portals/1-0.png",
            'Ç' => "tiles/realm-aquatic/portals/1-1.png",

            // zone wall entrance
            'Q' => "tiles/realm-aquatic/zones/zone-wall/0-0.png",
            'W' => "tiles/realm-aquatic/zones/zone-wall/1-0.png",
            'E' => "tiles/realm-aquatic/zones/zone-wall/2-0.png",
            'ª' => "tiles/realm-aquatic/zones/zone-wall/3-0.png",
            'T' => "tiles/realm-aquatic/zones/zone-wall/4-0.png",
            'Y' => "tiles/realm-aquatic/zones/zone-wall/5-0.png",
            'U' => "tiles/realm-aquatic/zones/zone-wall/0-1.png",
            'I' => "tiles/realm-aquatic/zones/zone-wall/1-1.png",
            'O' => "tiles/realm-aquatic/zones/zone-wall/2-1.png",
            'P' => "tiles/realm-aquatic/zones/zone-wall/3-1.png",
            '{' => "tiles/realm-aquatic/zones/zone-wall/4-1.png",
            '}' => "tiles/realm-aquatic/zones/zone-wall/5-1.png",
            'q' => "tiles/realm-aquatic/zones/zone-wall/0-2.png",
            'w' => "tiles/realm-aquatic/zones/zone-wall/1-2.png",
            'e' => "tiles/realm-aquatic/zones/zone-wall/2-2.png",
            'r' => "tiles/realm-aquatic/zones/zone-wall/3-2.png",
            't' => "tiles/realm-aquatic/zones/zone-wall/4-2.png",
            'y' => "tiles/realm-aquatic/zones/zone-wall/5-2.png",
            'u' => "tiles/realm-aquatic/zones/zone-wall/0-3.png",
            'i' => "tiles/realm-aquatic/zones/zone-wall/1-3.png",
            'o' => "tiles/realm-aquatic/zones/zone-wall/2-3.png",
            'p' => "tiles/realm-aquatic/zones/zone-wall/3-3.png",
            '[' => "tiles/realm-aquatic/zones/zone-wall/4-3.png",
            ']' => "tiles/realm-aquatic/zones/zone-wall/5-3.png",

            // RaceType zone entrance
            'œ' => "tiles/realm-aquatic/zones/race-type/0-0.png",
            '∑' => "tiles/realm-aquatic/zones/race-type/1-0.png",
            '®' => "tiles/realm-aquatic/zones/race-type/2-0.png",
            '†' => "tiles/realm-aquatic/zones/race-type/3-0.png",
            '¥' => "tiles/realm-aquatic/zones/race-type/4-0.png",
            '¨' => "tiles/realm-aquatic/zones/race-type/5-0.png",
            '÷' => "tiles/realm-aquatic/zones/race-type/0-1.png",
            'ø' => "tiles/realm-aquatic/zones/race-type/1-1.png",
            'π' => "tiles/realm-aquatic/zones/race-type/2-1.png",
            'å' => "tiles/realm-aquatic/zones/race-type/3-1.png",
            'ß' => "tiles/realm-aquatic/zones/race-type/4-1.png",
            '∂' => "tiles/realm-aquatic/zones/race-type/5-1.png",
            'ƒ' => "tiles/realm-aquatic/zones/race-type/0-2.png",
            '©' => "tiles/realm-aquatic/zones/race-type/1-2.png",
            '˙' => "tiles/realm-aquatic/zones/race-type/2-2.png",
            '∆' => "tiles/realm-aquatic/zones/race-type/3-2.png",
            '˚' => "tiles/realm-aquatic/zones/race-type/4-2.png",
            '¬' => "tiles/realm-aquatic/zones/race-type/5-2.png",
            '…' => "tiles/realm-aquatic/zones/race-type/0-3.png",
            'æ' => "tiles/realm-aquatic/zones/race-type/1-3.png",
            '«' => "tiles/realm-aquatic/zones/race-type/2-3.png",
            '⁄' => "tiles/realm-aquatic/zones/race-type/3-3.png",
            '≈' => "tiles/realm-aquatic/zones/race-type/4-3.png",
            'ç' => "tiles/realm-aquatic/zones/race-type/5-3.png",

            // zone wall exit
            'Ù' => "tiles/realm-aquatic/roads/road-middle-left.png",
            '˘' => "tiles/realm-aquatic/roads/road-bottom-left.png",
            '¿' => "tiles/realm-aquatic/roads/road-top-left.png",

            // roads
            'L' => "tiles/realm-aquatic/roads/road-middle-left.png",
            'R' => "tiles/realm-aquatic/roads/road-middle-right.png",
            'A' => "tiles/realm-aquatic/roads/road-bottom-left.png",
            'B' => "tiles/realm-aquatic/roads/road-bottom-right.png",
            'C' => "tiles/realm-aquatic/roads/road-top-left.png",
            'D' => "tiles/realm-aquatic/roads/road-top-right.png",

            // stepping stones
            '√' => "tiles/realm-aquatic/roads/stepping-stone-1.png",
            '∫' => "tiles/realm-aquatic/roads/stepping-stone-2.png",
            '™' => "tiles/realm-aquatic/roads/stepping-stone-3.png",
            'µ' => "tiles/realm-aquatic/roads/stepping-stone-4.png",
            '≤' => "tiles/realm-aquatic/roads/stepping-stone-5.png",
            '≥' => "tiles/realm-aquatic/roads/stepping-stone-6.png",

            // tiles outside wall
            'Í' => "tiles/realm-aquatic/decor/outside-wall/0-0.png",
            'Ì' => "tiles/realm-aquatic/decor/outside-wall/0-1.png",
            'Ô' => "tiles/realm-aquatic/decor/outside-wall/1-0.png",
            '' => "tiles/realm-aquatic/decor/outside-wall/1-1.png",

            _ => "tiles/realm-aquatic/land-with-grass.png",
        },

        MapType::RealmBeast => match c {
            
            // basic land
            '.' => "tiles/realm-beast/land-with-grass.png",
            ',' => "tiles/realm-beast/land-without-grass.png",

            // stone wall
            '#' => "tiles/realm-beast/walls/stone-wall.png",

            // walls
            '±' => "tiles/realm-beast/walls/river-top-left.png",
            '§' => "tiles/realm-beast/walls/river-top-right.png",
            '∞' => "tiles/realm-beast/walls/river-horizontal.png",
            '¡' => "tiles/realm-beast/walls/river-bottom-left.png",
            '€' => "tiles/realm-beast/walls/river-bottom-right.png",
            '¢' => "tiles/realm-beast/walls/river-vertical.png",

            // doors
            'º' => "tiles/realm-beast/door.png",

            // 1x1 decor
            '!' => "tiles/realm-beast/decor/1x1/1.png",
            '@' => "tiles/realm-beast/decor/1x1/2.png",
            '£' => "tiles/realm-beast/decor/1x1/3.png",
            '$' => "tiles/realm-beast/decor/1x1/4.png",
            '%' => "tiles/realm-beast/decor/1x1/5.png",
            '^' => "tiles/realm-beast/decor/1x1/6.png",
            '&' => "tiles/realm-beast/decor/1x1/7.png",
            '*' => "tiles/realm-beast/decor/1x1/8.png",
            '(' => "tiles/realm-beast/decor/1x1/9.png",
            ')' => "tiles/realm-beast/decor/1x1/10.png",
            '-' => "tiles/realm-beast/decor/1x1/11.png",
            '_' => "tiles/realm-beast/decor/1x1/12.png",
            '+' => "tiles/realm-beast/decor/1x1/13.png",
            '=' => "tiles/realm-beast/decor/1x1/14.png",
            '¶' => "tiles/realm-beast/decor/1x1/15.png",
            '•' => "tiles/realm-beast/decor/1x1/16.png",

            // 2x2 decor
            'a' => "tiles/realm-beast/decor/2x2-1/0-0.png",
            's' => "tiles/realm-beast/decor/2x2-1/0-1.png",
            'd' => "tiles/realm-beast/decor/2x2-1/1-0.png",
            'f' => "tiles/realm-beast/decor/2x2-1/1-1.png",

            'g' => "tiles/realm-beast/decor/2x2-2/0-0.png",
            'h' => "tiles/realm-beast/decor/2x2-2/0-1.png",
            'j' => "tiles/realm-beast/decor/2x2-2/1-0.png",
            'k' => "tiles/realm-beast/decor/2x2-2/1-1.png",

            'l' => "tiles/realm-beast/decor/2x2-3/0-0.png",
            'z' => "tiles/realm-beast/decor/2x2-3/0-1.png",
            'x' => "tiles/realm-beast/decor/2x2-3/1-0.png",
            'c' => "tiles/realm-beast/decor/2x2-3/1-1.png",

            'v' => "tiles/realm-beast/decor/2x2-4/0-0.png",
            'b' => "tiles/realm-beast/decor/2x2-4/0-1.png",
            'n' => "tiles/realm-beast/decor/2x2-4/1-0.png",
            'm' => "tiles/realm-beast/decor/2x2-4/1-1.png",

            '`' => "tiles/realm-beast/decor/2x2-5/0-0.png",
            '~' => "tiles/realm-beast/decor/2x2-5/0-1.png",
            '/' => "tiles/realm-beast/decor/2x2-5/1-0.png",
            '?' => "tiles/realm-beast/decor/2x2-5/1-1.png",

            '|' => "tiles/realm-beast/decor/2x2-6/0-0.png",
            '"' => "tiles/realm-beast/decor/2x2-6/0-1.png",
            ':' => "tiles/realm-beast/decor/2x2-6/1-0.png",
            ';' => "tiles/realm-beast/decor/2x2-6/1-1.png",

            // nexus portal
            'Ÿ' => "tiles/realm-beast/portals/0-0.png",
            'Û' => "tiles/realm-beast/portals/0-1.png",
            '¯' => "tiles/realm-beast/portals/1-0.png",
            'Ç' => "tiles/realm-beast/portals/1-1.png",

            // zone wall entrance
            'Q' => "tiles/realm-beast/zones/zone-wall/0-0.png",
            'W' => "tiles/realm-beast/zones/zone-wall/1-0.png",
            'E' => "tiles/realm-beast/zones/zone-wall/2-0.png",
            'ª' => "tiles/realm-beast/zones/zone-wall/3-0.png",
            'T' => "tiles/realm-beast/zones/zone-wall/4-0.png",
            'Y' => "tiles/realm-beast/zones/zone-wall/5-0.png",
            'U' => "tiles/realm-beast/zones/zone-wall/0-1.png",
            'I' => "tiles/realm-beast/zones/zone-wall/1-1.png",
            'O' => "tiles/realm-beast/zones/zone-wall/2-1.png",
            'P' => "tiles/realm-beast/zones/zone-wall/3-1.png",
            '{' => "tiles/realm-beast/zones/zone-wall/4-1.png",
            '}' => "tiles/realm-beast/zones/zone-wall/5-1.png",
            'q' => "tiles/realm-beast/zones/zone-wall/0-2.png",
            'w' => "tiles/realm-beast/zones/zone-wall/1-2.png",
            'e' => "tiles/realm-beast/zones/zone-wall/2-2.png",
            'r' => "tiles/realm-beast/zones/zone-wall/3-2.png",
            't' => "tiles/realm-beast/zones/zone-wall/4-2.png",
            'y' => "tiles/realm-beast/zones/zone-wall/5-2.png",
            'u' => "tiles/realm-beast/zones/zone-wall/0-3.png",
            'i' => "tiles/realm-beast/zones/zone-wall/1-3.png",
            'o' => "tiles/realm-beast/zones/zone-wall/2-3.png",
            'p' => "tiles/realm-beast/zones/zone-wall/3-3.png",
            '[' => "tiles/realm-beast/zones/zone-wall/4-3.png",
            ']' => "tiles/realm-beast/zones/zone-wall/5-3.png",

            // RaceType zone entrance
            'œ' => "tiles/realm-beast/zones/race-type/0-0.png",
            '∑' => "tiles/realm-beast/zones/race-type/1-0.png",
            '®' => "tiles/realm-beast/zones/race-type/2-0.png",
            '†' => "tiles/realm-beast/zones/race-type/3-0.png",
            '¥' => "tiles/realm-beast/zones/race-type/4-0.png",
            '¨' => "tiles/realm-beast/zones/race-type/5-0.png",
            '÷' => "tiles/realm-beast/zones/race-type/0-1.png",
            'ø' => "tiles/realm-beast/zones/race-type/1-1.png",
            'π' => "tiles/realm-beast/zones/race-type/2-1.png",
            'å' => "tiles/realm-beast/zones/race-type/3-1.png",
            'ß' => "tiles/realm-beast/zones/race-type/4-1.png",
            '∂' => "tiles/realm-beast/zones/race-type/5-1.png",
            'ƒ' => "tiles/realm-beast/zones/race-type/0-2.png",
            '©' => "tiles/realm-beast/zones/race-type/1-2.png",
            '˙' => "tiles/realm-beast/zones/race-type/2-2.png",
            '∆' => "tiles/realm-beast/zones/race-type/3-2.png",
            '˚' => "tiles/realm-beast/zones/race-type/4-2.png",
            '¬' => "tiles/realm-beast/zones/race-type/5-2.png",
            '…' => "tiles/realm-beast/zones/race-type/0-3.png",
            'æ' => "tiles/realm-beast/zones/race-type/1-3.png",
            '«' => "tiles/realm-beast/zones/race-type/2-3.png",
            '⁄' => "tiles/realm-beast/zones/race-type/3-3.png",
            '≈' => "tiles/realm-beast/zones/race-type/4-3.png",
            'ç' => "tiles/realm-beast/zones/race-type/5-3.png",

            // zone wall exit
            'Ù' => "tiles/realm-beast/roads/road-middle-left.png",
            '˘' => "tiles/realm-beast/roads/road-bottom-left.png",
            '¿' => "tiles/realm-beast/roads/road-top-left.png",

            // roads
            'L' => "tiles/realm-beast/roads/road-middle-left.png",
            'R' => "tiles/realm-beast/roads/road-middle-right.png",
            'A' => "tiles/realm-beast/roads/road-bottom-left.png",
            'B' => "tiles/realm-beast/roads/road-bottom-right.png",
            'C' => "tiles/realm-beast/roads/road-top-left.png",
            'D' => "tiles/realm-beast/roads/road-top-right.png",

            // stepping stones
            '√' => "tiles/realm-beast/roads/stepping-stone-1.png",
            '∫' => "tiles/realm-beast/roads/stepping-stone-2.png",
            '™' => "tiles/realm-beast/roads/stepping-stone-3.png",
            'µ' => "tiles/realm-beast/roads/stepping-stone-4.png",
            '≤' => "tiles/realm-beast/roads/stepping-stone-5.png",
            '≥' => "tiles/realm-beast/roads/stepping-stone-6.png",

            // tiles outside wall
            'Í' => "tiles/realm-beast/decor/outside-wall/0-0.png",
            'Ì' => "tiles/realm-beast/decor/outside-wall/0-1.png",
            'Ô' => "tiles/realm-beast/decor/outside-wall/1-0.png",
            '' => "tiles/realm-beast/decor/outside-wall/1-1.png",

            _ => "tiles/realm-beast/land-with-grass.png",
        },

        MapType::RealmDark => match c {
            
            // basic land
            '.' => "tiles/realm-dark/land-with-grass.png",
            ',' => "tiles/realm-dark/land-without-grass.png",

            // stone wall
            '#' => "tiles/realm-dark/walls/stone-wall.png",

            // walls
            '±' => "tiles/realm-dark/walls/stone-wall.png",
            '§' => "tiles/realm-dark/walls/stone-wall.png",
            '∞' => "tiles/realm-dark/walls/stone-wall.png",
            '¡' => "tiles/realm-dark/walls/stone-wall.png",
            '€' => "tiles/realm-dark/walls/stone-wall.png",
            '¢' => "tiles/realm-dark/walls/stone-wall.png",

            // doors
            'º' => "tiles/realm-dark/door.png",

            // 1x1 decor
            '!' => "tiles/realm-dark/decor/1x1/1.png",
            '@' => "tiles/realm-dark/decor/1x1/2.png",
            '£' => "tiles/realm-dark/decor/1x1/3.png",
            '$' => "tiles/realm-dark/decor/1x1/4.png",
            '%' => "tiles/realm-dark/decor/1x1/5.png",
            '^' => "tiles/realm-dark/decor/1x1/6.png",
            '&' => "tiles/realm-dark/decor/1x1/7.png",
            '*' => "tiles/realm-dark/decor/1x1/8.png",
            '(' => "tiles/realm-dark/decor/1x1/9.png",
            ')' => "tiles/realm-dark/decor/1x1/10.png",
            '-' => "tiles/realm-dark/decor/1x1/11.png",
            '_' => "tiles/realm-dark/decor/1x1/12.png",
            '+' => "tiles/realm-dark/decor/1x1/13.png",
            '=' => "tiles/realm-dark/decor/1x1/14.png",
            '¶' => "tiles/realm-dark/decor/1x1/15.png",
            '•' => "tiles/realm-dark/decor/1x1/16.png",

            // 2x2 decor
            'a' => "tiles/realm-dark/decor/2x2-1/0-0.png",
            's' => "tiles/realm-dark/decor/2x2-1/0-1.png",
            'd' => "tiles/realm-dark/decor/2x2-1/1-0.png",
            'f' => "tiles/realm-dark/decor/2x2-1/1-1.png",

            'g' => "tiles/realm-dark/decor/2x2-2/0-0.png",
            'h' => "tiles/realm-dark/decor/2x2-2/0-1.png",
            'j' => "tiles/realm-dark/decor/2x2-2/1-0.png",
            'k' => "tiles/realm-dark/decor/2x2-2/1-1.png",

            'l' => "tiles/realm-dark/decor/2x2-3/0-0.png",
            'z' => "tiles/realm-dark/decor/2x2-3/0-1.png",
            'x' => "tiles/realm-dark/decor/2x2-3/1-0.png",
            'c' => "tiles/realm-dark/decor/2x2-3/1-1.png",

            'v' => "tiles/realm-dark/decor/2x2-4/0-0.png",
            'b' => "tiles/realm-dark/decor/2x2-4/0-1.png",
            'n' => "tiles/realm-dark/decor/2x2-4/1-0.png",
            'm' => "tiles/realm-dark/decor/2x2-4/1-1.png",

            '`' => "tiles/realm-dark/decor/2x2-5/0-0.png",
            '~' => "tiles/realm-dark/decor/2x2-5/0-1.png",
            '/' => "tiles/realm-dark/decor/2x2-5/1-0.png",
            '?' => "tiles/realm-dark/decor/2x2-5/1-1.png",

            '|' => "tiles/realm-dark/decor/2x2-6/0-0.png",
            '"' => "tiles/realm-dark/decor/2x2-6/0-1.png",
            ':' => "tiles/realm-dark/decor/2x2-6/1-0.png",
            ';' => "tiles/realm-dark/decor/2x2-6/1-1.png",

            // nexus portal
            'Ÿ' => "tiles/realm-dark/portals/0-0.png",
            'Û' => "tiles/realm-dark/portals/0-1.png",
            '¯' => "tiles/realm-dark/portals/1-0.png",
            'Ç' => "tiles/realm-dark/portals/1-1.png",

            // zone wall entrance
            'Q' => "tiles/realm-dark/zones/zone-wall/0-0.png",
            'W' => "tiles/realm-dark/zones/zone-wall/1-0.png",
            'E' => "tiles/realm-dark/zones/zone-wall/2-0.png",
            'ª' => "tiles/realm-dark/zones/zone-wall/3-0.png",
            'T' => "tiles/realm-dark/zones/zone-wall/4-0.png",
            'Y' => "tiles/realm-dark/zones/zone-wall/5-0.png",
            'U' => "tiles/realm-dark/zones/zone-wall/0-1.png",
            'I' => "tiles/realm-dark/zones/zone-wall/1-1.png",
            'O' => "tiles/realm-dark/zones/zone-wall/2-1.png",
            'P' => "tiles/realm-dark/zones/zone-wall/3-1.png",
            '{' => "tiles/realm-dark/zones/zone-wall/4-1.png",
            '}' => "tiles/realm-dark/zones/zone-wall/5-1.png",
            'q' => "tiles/realm-dark/zones/zone-wall/0-2.png",
            'w' => "tiles/realm-dark/zones/zone-wall/1-2.png",
            'e' => "tiles/realm-dark/zones/zone-wall/2-2.png",
            'r' => "tiles/realm-dark/zones/zone-wall/3-2.png",
            't' => "tiles/realm-dark/zones/zone-wall/4-2.png",
            'y' => "tiles/realm-dark/zones/zone-wall/5-2.png",
            'u' => "tiles/realm-dark/zones/zone-wall/0-3.png",
            'i' => "tiles/realm-dark/zones/zone-wall/1-3.png",
            'o' => "tiles/realm-dark/zones/zone-wall/2-3.png",
            'p' => "tiles/realm-dark/zones/zone-wall/3-3.png",
            '[' => "tiles/realm-dark/zones/zone-wall/4-3.png",
            ']' => "tiles/realm-dark/zones/zone-wall/5-3.png",

            // RaceType zone entrance
            'œ' => "tiles/realm-dark/zones/race-type/0-0.png",
            '∑' => "tiles/realm-dark/zones/race-type/1-0.png",
            '®' => "tiles/realm-dark/zones/race-type/2-0.png",
            '†' => "tiles/realm-dark/zones/race-type/3-0.png",
            '¥' => "tiles/realm-dark/zones/race-type/4-0.png",
            '¨' => "tiles/realm-dark/zones/race-type/5-0.png",
            '÷' => "tiles/realm-dark/zones/race-type/0-1.png",
            'ø' => "tiles/realm-dark/zones/race-type/1-1.png",
            'π' => "tiles/realm-dark/zones/race-type/2-1.png",
            'å' => "tiles/realm-dark/zones/race-type/3-1.png",
            'ß' => "tiles/realm-dark/zones/race-type/4-1.png",
            '∂' => "tiles/realm-dark/zones/race-type/5-1.png",
            'ƒ' => "tiles/realm-dark/zones/race-type/0-2.png",
            '©' => "tiles/realm-dark/zones/race-type/1-2.png",
            '˙' => "tiles/realm-dark/zones/race-type/2-2.png",
            '∆' => "tiles/realm-dark/zones/race-type/3-2.png",
            '˚' => "tiles/realm-dark/zones/race-type/4-2.png",
            '¬' => "tiles/realm-dark/zones/race-type/5-2.png",
            '…' => "tiles/realm-dark/zones/race-type/0-3.png",
            'æ' => "tiles/realm-dark/zones/race-type/1-3.png",
            '«' => "tiles/realm-dark/zones/race-type/2-3.png",
            '⁄' => "tiles/realm-dark/zones/race-type/3-3.png",
            '≈' => "tiles/realm-dark/zones/race-type/4-3.png",
            'ç' => "tiles/realm-dark/zones/race-type/5-3.png",

            // zone wall exit
            'Ù' => "tiles/realm-dark/roads/road-middle-left.png",
            '˘' => "tiles/realm-dark/roads/road-bottom-left.png",
            '¿' => "tiles/realm-dark/roads/road-top-left.png",

            // roads
            'L' => "tiles/realm-dark/roads/road-middle-left.png",
            'R' => "tiles/realm-dark/roads/road-middle-right.png",
            'A' => "tiles/realm-dark/roads/road-bottom-left.png",
            'B' => "tiles/realm-dark/roads/road-bottom-right.png",
            'C' => "tiles/realm-dark/roads/road-top-left.png",
            'D' => "tiles/realm-dark/roads/road-top-right.png",

            // stepping stones
            '√' => "tiles/realm-dark/roads/stepping-stone-1.png",
            '∫' => "tiles/realm-dark/roads/stepping-stone-2.png",
            '™' => "tiles/realm-dark/roads/stepping-stone-3.png",
            'µ' => "tiles/realm-dark/roads/stepping-stone-4.png",
            '≤' => "tiles/realm-dark/roads/stepping-stone-5.png",
            '≥' => "tiles/realm-dark/roads/stepping-stone-6.png",

            // tiles outside wall
            'Í' => "tiles/realm-dark/decor/outside-wall/0-0.png",
            'Ì' => "tiles/realm-dark/decor/outside-wall/0-1.png",
            'Ô' => "tiles/realm-dark/decor/outside-wall/1-0.png",
            '' => "tiles/realm-dark/decor/outside-wall/1-1.png",

            _ => "tiles/realm-dark/land-with-grass.png",
        },

        MapType::RealmDemon => match c {
            
            // basic land
            '.' => "tiles/realm-demon/land-with-grass.png",
            ',' => "tiles/realm-demon/land-without-grass.png",

            // stone wall
            // '#' => "tiles/realm-demon/walls/stone-wall.png",

            // walls
            '±' => "tiles/realm-demon/walls/river-top-left.png",
            '§' => "tiles/realm-demon/walls/river-top-right.png",
            '∞' => "tiles/realm-demon/walls/river-horizontal.png",
            '¡' => "tiles/realm-demon/walls/river-bottom-left.png",
            '€' => "tiles/realm-demon/walls/river-bottom-right.png",
            '¢' => "tiles/realm-demon/walls/river-vertical.png",

            // doors
            'º' => "tiles/realm-demon/door.png",

            // 1x1 decor
            '!' => "tiles/realm-demon/decor/1x1/1.png",
            '@' => "tiles/realm-demon/decor/1x1/2.png",
            '£' => "tiles/realm-demon/decor/1x1/3.png",
            '$' => "tiles/realm-demon/decor/1x1/4.png",
            '%' => "tiles/realm-demon/decor/1x1/5.png",
            '^' => "tiles/realm-demon/decor/1x1/6.png",
            '&' => "tiles/realm-demon/decor/1x1/7.png",
            '*' => "tiles/realm-demon/decor/1x1/8.png",
            '(' => "tiles/realm-demon/decor/1x1/9.png",
            ')' => "tiles/realm-demon/decor/1x1/10.png",
            '-' => "tiles/realm-demon/decor/1x1/11.png",
            '_' => "tiles/realm-demon/decor/1x1/12.png",
            '+' => "tiles/realm-demon/decor/1x1/13.png",
            '=' => "tiles/realm-demon/decor/1x1/14.png",
            '¶' => "tiles/realm-demon/decor/1x1/15.png",
            '•' => "tiles/realm-demon/decor/1x1/16.png",

            // 2x2 decor
            'a' => "tiles/realm-demon/decor/2x2-1/0-0.png",
            's' => "tiles/realm-demon/decor/2x2-1/0-1.png",
            'd' => "tiles/realm-demon/decor/2x2-1/1-0.png",
            'f' => "tiles/realm-demon/decor/2x2-1/1-1.png",

            'g' => "tiles/realm-demon/decor/2x2-2/0-0.png",
            'h' => "tiles/realm-demon/decor/2x2-2/0-1.png",
            'j' => "tiles/realm-demon/decor/2x2-2/1-0.png",
            'k' => "tiles/realm-demon/decor/2x2-2/1-1.png",

            'l' => "tiles/realm-demon/decor/2x2-3/0-0.png",
            'z' => "tiles/realm-demon/decor/2x2-3/0-1.png",
            'x' => "tiles/realm-demon/decor/2x2-3/1-0.png",
            'c' => "tiles/realm-demon/decor/2x2-3/1-1.png",

            'v' => "tiles/realm-demon/decor/2x2-4/0-0.png",
            'b' => "tiles/realm-demon/decor/2x2-4/0-1.png",
            'n' => "tiles/realm-demon/decor/2x2-4/1-0.png",
            'm' => "tiles/realm-demon/decor/2x2-4/1-1.png",

            '`' => "tiles/realm-demon/decor/2x2-5/0-0.png",
            '~' => "tiles/realm-demon/decor/2x2-5/0-1.png",
            '/' => "tiles/realm-demon/decor/2x2-5/1-0.png",
            '?' => "tiles/realm-demon/decor/2x2-5/1-1.png",

            '|' => "tiles/realm-demon/decor/2x2-6/0-0.png",
            '"' => "tiles/realm-demon/decor/2x2-6/0-1.png",
            ':' => "tiles/realm-demon/decor/2x2-6/1-0.png",
            ';' => "tiles/realm-demon/decor/2x2-6/1-1.png",

            // nexus portal
            'Ÿ' => "tiles/realm-demon/portals/0-0.png",
            'Û' => "tiles/realm-demon/portals/0-1.png",
            '¯' => "tiles/realm-demon/portals/1-0.png",
            'Ç' => "tiles/realm-demon/portals/1-1.png",

            // zone wall entrance
            'Q' => "tiles/realm-demon/zones/zone-wall/0-0.png",
            'W' => "tiles/realm-demon/zones/zone-wall/1-0.png",
            'E' => "tiles/realm-demon/zones/zone-wall/2-0.png",
            'ª' => "tiles/realm-demon/zones/zone-wall/3-0.png",
            'T' => "tiles/realm-demon/zones/zone-wall/4-0.png",
            'Y' => "tiles/realm-demon/zones/zone-wall/5-0.png",
            'U' => "tiles/realm-demon/zones/zone-wall/0-1.png",
            'I' => "tiles/realm-demon/zones/zone-wall/1-1.png",
            'O' => "tiles/realm-demon/zones/zone-wall/2-1.png",
            'P' => "tiles/realm-demon/zones/zone-wall/3-1.png",
            '{' => "tiles/realm-demon/zones/zone-wall/4-1.png",
            '}' => "tiles/realm-demon/zones/zone-wall/5-1.png",
            'q' => "tiles/realm-demon/zones/zone-wall/0-2.png",
            'w' => "tiles/realm-demon/zones/zone-wall/1-2.png",
            'e' => "tiles/realm-demon/zones/zone-wall/2-2.png",
            'r' => "tiles/realm-demon/zones/zone-wall/3-2.png",
            't' => "tiles/realm-demon/zones/zone-wall/4-2.png",
            'y' => "tiles/realm-demon/zones/zone-wall/5-2.png",
            'u' => "tiles/realm-demon/zones/zone-wall/0-3.png",
            'i' => "tiles/realm-demon/zones/zone-wall/1-3.png",
            'o' => "tiles/realm-demon/zones/zone-wall/2-3.png",
            'p' => "tiles/realm-demon/zones/zone-wall/3-3.png",
            '[' => "tiles/realm-demon/zones/zone-wall/4-3.png",
            ']' => "tiles/realm-demon/zones/zone-wall/5-3.png",

            // RaceType zone entrance
            'œ' => "tiles/realm-demon/zones/race-type/0-0.png",
            '∑' => "tiles/realm-demon/zones/race-type/1-0.png",
            '®' => "tiles/realm-demon/zones/race-type/2-0.png",
            '†' => "tiles/realm-demon/zones/race-type/3-0.png",
            '¥' => "tiles/realm-demon/zones/race-type/4-0.png",
            '¨' => "tiles/realm-demon/zones/race-type/5-0.png",
            '÷' => "tiles/realm-demon/zones/race-type/0-1.png",
            'ø' => "tiles/realm-demon/zones/race-type/1-1.png",
            'π' => "tiles/realm-demon/zones/race-type/2-1.png",
            'å' => "tiles/realm-demon/zones/race-type/3-1.png",
            'ß' => "tiles/realm-demon/zones/race-type/4-1.png",
            '∂' => "tiles/realm-demon/zones/race-type/5-1.png",
            'ƒ' => "tiles/realm-demon/zones/race-type/0-2.png",
            '©' => "tiles/realm-demon/zones/race-type/1-2.png",
            '˙' => "tiles/realm-demon/zones/race-type/2-2.png",
            '∆' => "tiles/realm-demon/zones/race-type/3-2.png",
            '˚' => "tiles/realm-demon/zones/race-type/4-2.png",
            '¬' => "tiles/realm-demon/zones/race-type/5-2.png",
            '…' => "tiles/realm-demon/zones/race-type/0-3.png",
            'æ' => "tiles/realm-demon/zones/race-type/1-3.png",
            '«' => "tiles/realm-demon/zones/race-type/2-3.png",
            '⁄' => "tiles/realm-demon/zones/race-type/3-3.png",
            '≈' => "tiles/realm-demon/zones/race-type/4-3.png",
            'ç' => "tiles/realm-demon/zones/race-type/5-3.png",

            // zone wall exit
            'Ù' => "tiles/realm-demon/roads/road-middle-left.png",
            '˘' => "tiles/realm-demon/roads/road-bottom-left.png",
            '¿' => "tiles/realm-demon/roads/road-top-left.png",

            // roads
            'L' => "tiles/realm-demon/roads/road-middle-left.png",
            'R' => "tiles/realm-demon/roads/road-middle-right.png",
            'A' => "tiles/realm-demon/roads/road-bottom-left.png",
            'B' => "tiles/realm-demon/roads/road-bottom-right.png",
            'C' => "tiles/realm-demon/roads/road-top-left.png",
            'D' => "tiles/realm-demon/roads/road-top-right.png",

            // stepping stones
            '√' => "tiles/realm-demon/roads/stepping-stone-1.png",
            '∫' => "tiles/realm-demon/roads/stepping-stone-2.png",
            '™' => "tiles/realm-demon/roads/stepping-stone-3.png",
            'µ' => "tiles/realm-demon/roads/stepping-stone-4.png",
            '≤' => "tiles/realm-demon/roads/stepping-stone-5.png",
            '≥' => "tiles/realm-demon/roads/stepping-stone-6.png",
            
            // tiles outside wall
            'Í' => "tiles/realm-demon/decor/outside-wall/0-0.png",
            'Ì' => "tiles/realm-demon/decor/outside-wall/0-1.png",
            'Ô' => "tiles/realm-demon/decor/outside-wall/1-0.png",
            '' => "tiles/realm-demon/decor/outside-wall/1-1.png",

            _ => "tiles/realm-demon/land-with-grass.png",
        },

        MapType::RealmDragon => match c {
            
            // basic land
            '.' => "tiles/realm-dragon/land-with-grass.png",
            ',' => "tiles/realm-dragon/land-without-grass.png",

            // stone wall
            // '#' => "tiles/realm-dragon/walls/stone-wall.png",

            // walls
            '±' => "tiles/realm-dragon/walls/river-top-left.png",
            '§' => "tiles/realm-dragon/walls/river-top-right.png",
            '∞' => "tiles/realm-dragon/walls/river-horizontal.png",
            '¡' => "tiles/realm-dragon/walls/river-bottom-left.png",
            '€' => "tiles/realm-dragon/walls/river-bottom-right.png",
            '¢' => "tiles/realm-dragon/walls/river-vertical.png",

            // doors
            'º' => "tiles/realm-dragon/door.png",

            // 1x1 decor
            '!' => "tiles/realm-dragon/decor/1x1/1.png",
            '@' => "tiles/realm-dragon/decor/1x1/2.png",
            '£' => "tiles/realm-dragon/decor/1x1/3.png",
            '$' => "tiles/realm-dragon/decor/1x1/4.png",
            '%' => "tiles/realm-dragon/decor/1x1/5.png",
            '^' => "tiles/realm-dragon/decor/1x1/6.png",
            '&' => "tiles/realm-dragon/decor/1x1/7.png",
            '*' => "tiles/realm-dragon/decor/1x1/8.png",
            '(' => "tiles/realm-dragon/decor/1x1/9.png",
            ')' => "tiles/realm-dragon/decor/1x1/10.png",
            '-' => "tiles/realm-dragon/decor/1x1/11.png",
            '_' => "tiles/realm-dragon/decor/1x1/12.png",
            '+' => "tiles/realm-dragon/decor/1x1/13.png",
            '=' => "tiles/realm-dragon/decor/1x1/14.png",
            '¶' => "tiles/realm-dragon/decor/1x1/15.png",
            '•' => "tiles/realm-dragon/decor/1x1/16.png",

            // 2x2 decor
            'a' => "tiles/realm-dragon/decor/2x2-1/0-0.png",
            's' => "tiles/realm-dragon/decor/2x2-1/0-1.png",
            'd' => "tiles/realm-dragon/decor/2x2-1/1-0.png",
            'f' => "tiles/realm-dragon/decor/2x2-1/1-1.png",

            'g' => "tiles/realm-dragon/decor/2x2-2/0-0.png",
            'h' => "tiles/realm-dragon/decor/2x2-2/0-1.png",
            'j' => "tiles/realm-dragon/decor/2x2-2/1-0.png",
            'k' => "tiles/realm-dragon/decor/2x2-2/1-1.png",

            'l' => "tiles/realm-dragon/decor/2x2-3/0-0.png",
            'z' => "tiles/realm-dragon/decor/2x2-3/0-1.png",
            'x' => "tiles/realm-dragon/decor/2x2-3/1-0.png",
            'c' => "tiles/realm-dragon/decor/2x2-3/1-1.png",

            'v' => "tiles/realm-dragon/decor/2x2-4/0-0.png",
            'b' => "tiles/realm-dragon/decor/2x2-4/0-1.png",
            'n' => "tiles/realm-dragon/decor/2x2-4/1-0.png",
            'm' => "tiles/realm-dragon/decor/2x2-4/1-1.png",

            '`' => "tiles/realm-dragon/decor/2x2-5/0-0.png",
            '~' => "tiles/realm-dragon/decor/2x2-5/0-1.png",
            '/' => "tiles/realm-dragon/decor/2x2-5/1-0.png",
            '?' => "tiles/realm-dragon/decor/2x2-5/1-1.png",

            '|' => "tiles/realm-dragon/decor/2x2-6/0-0.png",
            '"' => "tiles/realm-dragon/decor/2x2-6/0-1.png",
            ':' => "tiles/realm-dragon/decor/2x2-6/1-0.png",
            ';' => "tiles/realm-dragon/decor/2x2-6/1-1.png",

            // nexus portal
            'Ÿ' => "tiles/realm-dragon/portals/0-0.png",
            'Û' => "tiles/realm-dragon/portals/0-1.png",
            '¯' => "tiles/realm-dragon/portals/1-0.png",
            'Ç' => "tiles/realm-dragon/portals/1-1.png",

            // zone wall entrance
            'Q' => "tiles/realm-dragon/zones/zone-wall/0-0.png",
            'W' => "tiles/realm-dragon/zones/zone-wall/1-0.png",
            'E' => "tiles/realm-dragon/zones/zone-wall/2-0.png",
            'ª' => "tiles/realm-dragon/zones/zone-wall/3-0.png",
            'T' => "tiles/realm-dragon/zones/zone-wall/4-0.png",
            'Y' => "tiles/realm-dragon/zones/zone-wall/5-0.png",
            'U' => "tiles/realm-dragon/zones/zone-wall/0-1.png",
            'I' => "tiles/realm-dragon/zones/zone-wall/1-1.png",
            'O' => "tiles/realm-dragon/zones/zone-wall/2-1.png",
            'P' => "tiles/realm-dragon/zones/zone-wall/3-1.png",
            '{' => "tiles/realm-dragon/zones/zone-wall/4-1.png",
            '}' => "tiles/realm-dragon/zones/zone-wall/5-1.png",
            'q' => "tiles/realm-dragon/zones/zone-wall/0-2.png",
            'w' => "tiles/realm-dragon/zones/zone-wall/1-2.png",
            'e' => "tiles/realm-dragon/zones/zone-wall/2-2.png",
            'r' => "tiles/realm-dragon/zones/zone-wall/3-2.png",
            't' => "tiles/realm-dragon/zones/zone-wall/4-2.png",
            'y' => "tiles/realm-dragon/zones/zone-wall/5-2.png",
            'u' => "tiles/realm-dragon/zones/zone-wall/0-3.png",
            'i' => "tiles/realm-dragon/zones/zone-wall/1-3.png",
            'o' => "tiles/realm-dragon/zones/zone-wall/2-3.png",
            'p' => "tiles/realm-dragon/zones/zone-wall/3-3.png",
            '[' => "tiles/realm-dragon/zones/zone-wall/4-3.png",
            ']' => "tiles/realm-dragon/zones/zone-wall/5-3.png",

            // RaceType zone entrance
            'œ' => "tiles/realm-dragon/zones/race-type/0-0.png",
            '∑' => "tiles/realm-dragon/zones/race-type/1-0.png",
            '®' => "tiles/realm-dragon/zones/race-type/2-0.png",
            '†' => "tiles/realm-dragon/zones/race-type/3-0.png",
            '¥' => "tiles/realm-dragon/zones/race-type/4-0.png",
            '¨' => "tiles/realm-dragon/zones/race-type/5-0.png",
            '÷' => "tiles/realm-dragon/zones/race-type/0-1.png",
            'ø' => "tiles/realm-dragon/zones/race-type/1-1.png",
            'π' => "tiles/realm-dragon/zones/race-type/2-1.png",
            'å' => "tiles/realm-dragon/zones/race-type/3-1.png",
            'ß' => "tiles/realm-dragon/zones/race-type/4-1.png",
            '∂' => "tiles/realm-dragon/zones/race-type/5-1.png",
            'ƒ' => "tiles/realm-dragon/zones/race-type/0-2.png",
            '©' => "tiles/realm-dragon/zones/race-type/1-2.png",
            '˙' => "tiles/realm-dragon/zones/race-type/2-2.png",
            '∆' => "tiles/realm-dragon/zones/race-type/3-2.png",
            '˚' => "tiles/realm-dragon/zones/race-type/4-2.png",
            '¬' => "tiles/realm-dragon/zones/race-type/5-2.png",
            '…' => "tiles/realm-dragon/zones/race-type/0-3.png",
            'æ' => "tiles/realm-dragon/zones/race-type/1-3.png",
            '«' => "tiles/realm-dragon/zones/race-type/2-3.png",
            '⁄' => "tiles/realm-dragon/zones/race-type/3-3.png",
            '≈' => "tiles/realm-dragon/zones/race-type/4-3.png",
            'ç' => "tiles/realm-dragon/zones/race-type/5-3.png",

            // zone wall exit
            'Ù' => "tiles/realm-dragon/roads/road-middle-left.png",
            '˘' => "tiles/realm-dragon/roads/road-bottom-left.png",
            '¿' => "tiles/realm-dragon/roads/road-top-left.png",

            // roads
            'L' => "tiles/realm-dragon/roads/road-middle-left.png",
            'R' => "tiles/realm-dragon/roads/road-middle-right.png",
            'A' => "tiles/realm-dragon/roads/road-bottom-left.png",
            'B' => "tiles/realm-dragon/roads/road-bottom-right.png",
            'C' => "tiles/realm-dragon/roads/road-top-left.png",
            'D' => "tiles/realm-dragon/roads/road-top-right.png",

            // stepping stones
            '√' => "tiles/realm-dragon/roads/stepping-stone-1.png",
            '∫' => "tiles/realm-dragon/roads/stepping-stone-2.png",
            '™' => "tiles/realm-dragon/roads/stepping-stone-3.png",
            'µ' => "tiles/realm-dragon/roads/stepping-stone-4.png",
            '≤' => "tiles/realm-dragon/roads/stepping-stone-5.png",
            '≥' => "tiles/realm-dragon/roads/stepping-stone-6.png",

            // tiles outside wall
            'Í' => "tiles/realm-dragon/decor/outside-wall/0-0.png",
            'Ì' => "tiles/realm-dragon/decor/outside-wall/0-1.png",
            'Ô' => "tiles/realm-dragon/decor/outside-wall/1-0.png",
            '' => "tiles/realm-dragon/decor/outside-wall/1-1.png",

            _ => "tiles/realm-dragon/land-with-grass.png",
        },

        MapType::RealmElemental => match c {
            
            // basic land
            '.' => "tiles/realm-elemental/land-with-grass.png",
            ',' => "tiles/realm-elemental/land-without-grass.png",

            // stone wall
            // '#' => "tiles/realm-elemental/walls/stone-wall.png",

            // walls
            '±' => "tiles/realm-elemental/walls/river-top-left.png",
            '§' => "tiles/realm-elemental/walls/river-top-right.png",
            '∞' => "tiles/realm-elemental/walls/river-horizontal.png",
            '¡' => "tiles/realm-elemental/walls/river-bottom-left.png",
            '€' => "tiles/realm-elemental/walls/river-bottom-right.png",
            '¢' => "tiles/realm-elemental/walls/river-vertical.png",

            // doors
            'º' => "tiles/realm-elemental/door.png",

            // 1x1 decor
            '!' => "tiles/realm-elemental/decor/1x1/1.png",
            '@' => "tiles/realm-elemental/decor/1x1/2.png",
            '£' => "tiles/realm-elemental/decor/1x1/3.png",
            '$' => "tiles/realm-elemental/decor/1x1/4.png",
            '%' => "tiles/realm-elemental/decor/1x1/5.png",
            '^' => "tiles/realm-elemental/decor/1x1/6.png",
            '&' => "tiles/realm-elemental/decor/1x1/7.png",
            '*' => "tiles/realm-elemental/decor/1x1/8.png",
            '(' => "tiles/realm-elemental/decor/1x1/9.png",
            ')' => "tiles/realm-elemental/decor/1x1/10.png",
            '-' => "tiles/realm-elemental/decor/1x1/11.png",
            '_' => "tiles/realm-elemental/decor/1x1/12.png",
            '+' => "tiles/realm-elemental/decor/1x1/13.png",
            '=' => "tiles/realm-elemental/decor/1x1/14.png",
            '¶' => "tiles/realm-elemental/decor/1x1/15.png",
            '•' => "tiles/realm-elemental/decor/1x1/16.png",

            // 2x2 decor
            'a' => "tiles/realm-elemental/decor/2x2-1/0-0.png",
            's' => "tiles/realm-elemental/decor/2x2-1/0-1.png",
            'd' => "tiles/realm-elemental/decor/2x2-1/1-0.png",
            'f' => "tiles/realm-elemental/decor/2x2-1/1-1.png",

            'g' => "tiles/realm-elemental/decor/2x2-2/0-0.png",
            'h' => "tiles/realm-elemental/decor/2x2-2/0-1.png",
            'j' => "tiles/realm-elemental/decor/2x2-2/1-0.png",
            'k' => "tiles/realm-elemental/decor/2x2-2/1-1.png",

            'l' => "tiles/realm-elemental/decor/2x2-3/0-0.png",
            'z' => "tiles/realm-elemental/decor/2x2-3/0-1.png",
            'x' => "tiles/realm-elemental/decor/2x2-3/1-0.png",
            'c' => "tiles/realm-elemental/decor/2x2-3/1-1.png",

            'v' => "tiles/realm-elemental/decor/2x2-4/0-0.png",
            'b' => "tiles/realm-elemental/decor/2x2-4/0-1.png",
            'n' => "tiles/realm-elemental/decor/2x2-4/1-0.png",
            'm' => "tiles/realm-elemental/decor/2x2-4/1-1.png",

            '`' => "tiles/realm-elemental/decor/2x2-5/0-0.png",
            '~' => "tiles/realm-elemental/decor/2x2-5/0-1.png",
            '/' => "tiles/realm-elemental/decor/2x2-5/1-0.png",
            '?' => "tiles/realm-elemental/decor/2x2-5/1-1.png",

            '|' => "tiles/realm-elemental/decor/2x2-6/0-0.png",
            '"' => "tiles/realm-elemental/decor/2x2-6/0-1.png",
            ':' => "tiles/realm-elemental/decor/2x2-6/1-0.png",
            ';' => "tiles/realm-elemental/decor/2x2-6/1-1.png",

            // nexus portal
            'Ÿ' => "tiles/realm-elemental/portals/0-0.png",
            'Û' => "tiles/realm-elemental/portals/0-1.png",
            '¯' => "tiles/realm-elemental/portals/1-0.png",
            'Ç' => "tiles/realm-elemental/portals/1-1.png",

            // zone wall entrance
            'Q' => "tiles/realm-elemental/zones/zone-wall/0-0.png",
            'W' => "tiles/realm-elemental/zones/zone-wall/1-0.png",
            'E' => "tiles/realm-elemental/zones/zone-wall/2-0.png",
            'ª' => "tiles/realm-elemental/zones/zone-wall/3-0.png",
            'T' => "tiles/realm-elemental/zones/zone-wall/4-0.png",
            'Y' => "tiles/realm-elemental/zones/zone-wall/5-0.png",
            'U' => "tiles/realm-elemental/zones/zone-wall/0-1.png",
            'I' => "tiles/realm-elemental/zones/zone-wall/1-1.png",
            'O' => "tiles/realm-elemental/zones/zone-wall/2-1.png",
            'P' => "tiles/realm-elemental/zones/zone-wall/3-1.png",
            '{' => "tiles/realm-elemental/zones/zone-wall/4-1.png",
            '}' => "tiles/realm-elemental/zones/zone-wall/5-1.png",
            'q' => "tiles/realm-elemental/zones/zone-wall/0-2.png",
            'w' => "tiles/realm-elemental/zones/zone-wall/1-2.png",
            'e' => "tiles/realm-elemental/zones/zone-wall/2-2.png",
            'r' => "tiles/realm-elemental/zones/zone-wall/3-2.png",
            't' => "tiles/realm-elemental/zones/zone-wall/4-2.png",
            'y' => "tiles/realm-elemental/zones/zone-wall/5-2.png",
            'u' => "tiles/realm-elemental/zones/zone-wall/0-3.png",
            'i' => "tiles/realm-elemental/zones/zone-wall/1-3.png",
            'o' => "tiles/realm-elemental/zones/zone-wall/2-3.png",
            'p' => "tiles/realm-elemental/zones/zone-wall/3-3.png",
            '[' => "tiles/realm-elemental/zones/zone-wall/4-3.png",
            ']' => "tiles/realm-elemental/zones/zone-wall/5-3.png",

            // RaceType zone entrance
            'œ' => "tiles/realm-elemental/zones/race-type/0-0.png",
            '∑' => "tiles/realm-elemental/zones/race-type/1-0.png",
            '®' => "tiles/realm-elemental/zones/race-type/2-0.png",
            '†' => "tiles/realm-elemental/zones/race-type/3-0.png",
            '¥' => "tiles/realm-elemental/zones/race-type/4-0.png",
            '¨' => "tiles/realm-elemental/zones/race-type/5-0.png",
            '÷' => "tiles/realm-elemental/zones/race-type/0-1.png",
            'ø' => "tiles/realm-elemental/zones/race-type/1-1.png",
            'π' => "tiles/realm-elemental/zones/race-type/2-1.png",
            'å' => "tiles/realm-elemental/zones/race-type/3-1.png",
            'ß' => "tiles/realm-elemental/zones/race-type/4-1.png",
            '∂' => "tiles/realm-elemental/zones/race-type/5-1.png",
            'ƒ' => "tiles/realm-elemental/zones/race-type/0-2.png",
            '©' => "tiles/realm-elemental/zones/race-type/1-2.png",
            '˙' => "tiles/realm-elemental/zones/race-type/2-2.png",
            '∆' => "tiles/realm-elemental/zones/race-type/3-2.png",
            '˚' => "tiles/realm-elemental/zones/race-type/4-2.png",
            '¬' => "tiles/realm-elemental/zones/race-type/5-2.png",
            '…' => "tiles/realm-elemental/zones/race-type/0-3.png",
            'æ' => "tiles/realm-elemental/zones/race-type/1-3.png",
            '«' => "tiles/realm-elemental/zones/race-type/2-3.png",
            '⁄' => "tiles/realm-elemental/zones/race-type/3-3.png",
            '≈' => "tiles/realm-elemental/zones/race-type/4-3.png",
            'ç' => "tiles/realm-elemental/zones/race-type/5-3.png",

            // zone wall exit
            'Ù' => "tiles/realm-elemental/roads/road-middle-left.png",
            '˘' => "tiles/realm-elemental/roads/road-bottom-left.png",
            '¿' => "tiles/realm-elemental/roads/road-top-left.png",

            // roads
            'L' => "tiles/realm-elemental/roads/road-middle-left.png",
            'R' => "tiles/realm-elemental/roads/road-middle-right.png",
            'A' => "tiles/realm-elemental/roads/road-bottom-left.png",
            'B' => "tiles/realm-elemental/roads/road-bottom-right.png",
            'C' => "tiles/realm-elemental/roads/road-top-left.png",
            'D' => "tiles/realm-elemental/roads/road-top-right.png",

            // stepping stones
            '√' => "tiles/realm-elemental/roads/stepping-stone-1.png",
            '∫' => "tiles/realm-elemental/roads/stepping-stone-2.png",
            '™' => "tiles/realm-elemental/roads/stepping-stone-3.png",
            'µ' => "tiles/realm-elemental/roads/stepping-stone-4.png",
            '≤' => "tiles/realm-elemental/roads/stepping-stone-5.png",
            '≥' => "tiles/realm-elemental/roads/stepping-stone-6.png",

            // tiles outside wall
            'Í' => "tiles/realm-elemental/decor/outside-wall/0-0.png",
            'Ì' => "tiles/realm-elemental/decor/outside-wall/0-1.png",
            'Ô' => "tiles/realm-elemental/decor/outside-wall/1-0.png",
            '' => "tiles/realm-elemental/decor/outside-wall/1-1.png",

            _ => "tiles/realm-elemental/land-with-grass.png",
        },

        MapType::RealmHumanoid => match c {
            
            // basic land
            '.' => "tiles/realm-humanoid/land-with-grass.png",
            ',' => "tiles/realm-humanoid/land-without-grass.png",

            // stone wall
            // '#' => "tiles/realm-humanoid/walls/stone-wall.png",

            // walls
            '±' => "tiles/realm-humanoid/walls/river-top-left.png",
            '§' => "tiles/realm-humanoid/walls/river-top-right.png",
            '∞' => "tiles/realm-humanoid/walls/river-horizontal.png",
            '¡' => "tiles/realm-humanoid/walls/river-bottom-left.png",
            '€' => "tiles/realm-humanoid/walls/river-bottom-right.png",
            '¢' => "tiles/realm-humanoid/walls/river-vertical.png",

            // doors
            'º' => "tiles/realm-humanoid/door.png",

            // 1x1 decor
            '!' => "tiles/realm-humanoid/decor/1x1/1.png",
            '@' => "tiles/realm-humanoid/decor/1x1/2.png",
            '£' => "tiles/realm-humanoid/decor/1x1/3.png",
            '$' => "tiles/realm-humanoid/decor/1x1/4.png",
            '%' => "tiles/realm-humanoid/decor/1x1/5.png",
            '^' => "tiles/realm-humanoid/decor/1x1/6.png",
            '&' => "tiles/realm-humanoid/decor/1x1/7.png",
            '*' => "tiles/realm-humanoid/decor/1x1/8.png",
            '(' => "tiles/realm-humanoid/decor/1x1/9.png",
            ')' => "tiles/realm-humanoid/decor/1x1/10.png",
            '-' => "tiles/realm-humanoid/decor/1x1/11.png",
            '_' => "tiles/realm-humanoid/decor/1x1/12.png",
            '+' => "tiles/realm-humanoid/decor/1x1/13.png",
            '=' => "tiles/realm-humanoid/decor/1x1/14.png",
            '¶' => "tiles/realm-humanoid/decor/1x1/15.png",
            '•' => "tiles/realm-humanoid/decor/1x1/16.png",

            // 2x2 decor
            'a' => "tiles/realm-humanoid/decor/2x2-1/0-0.png",
            's' => "tiles/realm-humanoid/decor/2x2-1/0-1.png",
            'd' => "tiles/realm-humanoid/decor/2x2-1/1-0.png",
            'f' => "tiles/realm-humanoid/decor/2x2-1/1-1.png",

            'g' => "tiles/realm-humanoid/decor/2x2-2/0-0.png",
            'h' => "tiles/realm-humanoid/decor/2x2-2/0-1.png",
            'j' => "tiles/realm-humanoid/decor/2x2-2/1-0.png",
            'k' => "tiles/realm-humanoid/decor/2x2-2/1-1.png",

            'l' => "tiles/realm-humanoid/decor/2x2-3/0-0.png",
            'z' => "tiles/realm-humanoid/decor/2x2-3/0-1.png",
            'x' => "tiles/realm-humanoid/decor/2x2-3/1-0.png",
            'c' => "tiles/realm-humanoid/decor/2x2-3/1-1.png",

            'v' => "tiles/realm-humanoid/decor/2x2-4/0-0.png",
            'b' => "tiles/realm-humanoid/decor/2x2-4/0-1.png",
            'n' => "tiles/realm-humanoid/decor/2x2-4/1-0.png",
            'm' => "tiles/realm-humanoid/decor/2x2-4/1-1.png",

            '`' => "tiles/realm-humanoid/decor/2x2-5/0-0.png",
            '~' => "tiles/realm-humanoid/decor/2x2-5/0-1.png",
            '/' => "tiles/realm-humanoid/decor/2x2-5/1-0.png",
            '?' => "tiles/realm-humanoid/decor/2x2-5/1-1.png",

            '|' => "tiles/realm-humanoid/decor/2x2-6/0-0.png",
            '"' => "tiles/realm-humanoid/decor/2x2-6/0-1.png",
            ':' => "tiles/realm-humanoid/decor/2x2-6/1-0.png",
            ';' => "tiles/realm-humanoid/decor/2x2-6/1-1.png",

            // nexus portal
            'Ÿ' => "tiles/realm-humanoid/portals/0-0.png",
            'Û' => "tiles/realm-humanoid/portals/0-1.png",
            '¯' => "tiles/realm-humanoid/portals/1-0.png",
            'Ç' => "tiles/realm-humanoid/portals/1-1.png",

            // zone wall entrance
            'Q' => "tiles/realm-humanoid/zones/zone-wall/0-0.png",
            'W' => "tiles/realm-humanoid/zones/zone-wall/1-0.png",
            'E' => "tiles/realm-humanoid/zones/zone-wall/2-0.png",
            'ª' => "tiles/realm-humanoid/zones/zone-wall/3-0.png",
            'T' => "tiles/realm-humanoid/zones/zone-wall/4-0.png",
            'Y' => "tiles/realm-humanoid/zones/zone-wall/5-0.png",
            'U' => "tiles/realm-humanoid/zones/zone-wall/0-1.png",
            'I' => "tiles/realm-humanoid/zones/zone-wall/1-1.png",
            'O' => "tiles/realm-humanoid/zones/zone-wall/2-1.png",
            'P' => "tiles/realm-humanoid/zones/zone-wall/3-1.png",
            '{' => "tiles/realm-humanoid/zones/zone-wall/4-1.png",
            '}' => "tiles/realm-humanoid/zones/zone-wall/5-1.png",
            'q' => "tiles/realm-humanoid/zones/zone-wall/0-2.png",
            'w' => "tiles/realm-humanoid/zones/zone-wall/1-2.png",
            'e' => "tiles/realm-humanoid/zones/zone-wall/2-2.png",
            'r' => "tiles/realm-humanoid/zones/zone-wall/3-2.png",
            't' => "tiles/realm-humanoid/zones/zone-wall/4-2.png",
            'y' => "tiles/realm-humanoid/zones/zone-wall/5-2.png",
            'u' => "tiles/realm-humanoid/zones/zone-wall/0-3.png",
            'i' => "tiles/realm-humanoid/zones/zone-wall/1-3.png",
            'o' => "tiles/realm-humanoid/zones/zone-wall/2-3.png",
            'p' => "tiles/realm-humanoid/zones/zone-wall/3-3.png",
            '[' => "tiles/realm-humanoid/zones/zone-wall/4-3.png",
            ']' => "tiles/realm-humanoid/zones/zone-wall/5-3.png",

            // RaceType zone entrance
            'œ' => "tiles/realm-humanoid/zones/race-type/0-0.png",
            '∑' => "tiles/realm-humanoid/zones/race-type/1-0.png",
            '®' => "tiles/realm-humanoid/zones/race-type/2-0.png",
            '†' => "tiles/realm-humanoid/zones/race-type/3-0.png",
            '¥' => "tiles/realm-humanoid/zones/race-type/4-0.png",
            '¨' => "tiles/realm-humanoid/zones/race-type/5-0.png",
            '÷' => "tiles/realm-humanoid/zones/race-type/0-1.png",
            'ø' => "tiles/realm-humanoid/zones/race-type/1-1.png",
            'π' => "tiles/realm-humanoid/zones/race-type/2-1.png",
            'å' => "tiles/realm-humanoid/zones/race-type/3-1.png",
            'ß' => "tiles/realm-humanoid/zones/race-type/4-1.png",
            '∂' => "tiles/realm-humanoid/zones/race-type/5-1.png",
            'ƒ' => "tiles/realm-humanoid/zones/race-type/0-2.png",
            '©' => "tiles/realm-humanoid/zones/race-type/1-2.png",
            '˙' => "tiles/realm-humanoid/zones/race-type/2-2.png",
            '∆' => "tiles/realm-humanoid/zones/race-type/3-2.png",
            '˚' => "tiles/realm-humanoid/zones/race-type/4-2.png",
            '¬' => "tiles/realm-humanoid/zones/race-type/5-2.png",
            '…' => "tiles/realm-humanoid/zones/race-type/0-3.png",
            'æ' => "tiles/realm-humanoid/zones/race-type/1-3.png",
            '«' => "tiles/realm-humanoid/zones/race-type/2-3.png",
            '⁄' => "tiles/realm-humanoid/zones/race-type/3-3.png",
            '≈' => "tiles/realm-humanoid/zones/race-type/4-3.png",
            'ç' => "tiles/realm-humanoid/zones/race-type/5-3.png",

            // zone wall exit
            'Ù' => "tiles/realm-humanoid/roads/road-middle-left.png",
            '˘' => "tiles/realm-humanoid/roads/road-bottom-left.png",
            '¿' => "tiles/realm-humanoid/roads/road-top-left.png",

            // roads
            'L' => "tiles/realm-humanoid/roads/road-middle-left.png",
            'R' => "tiles/realm-humanoid/roads/road-middle-right.png",
            'A' => "tiles/realm-humanoid/roads/road-bottom-left.png",
            'B' => "tiles/realm-humanoid/roads/road-bottom-right.png",
            'C' => "tiles/realm-humanoid/roads/road-top-left.png",
            'D' => "tiles/realm-humanoid/roads/road-top-right.png",

            // stepping stones
            '√' => "tiles/realm-humanoid/roads/stepping-stone-1.png",
            '∫' => "tiles/realm-humanoid/roads/stepping-stone-2.png",
            '™' => "tiles/realm-humanoid/roads/stepping-stone-3.png",
            'µ' => "tiles/realm-humanoid/roads/stepping-stone-4.png",
            '≤' => "tiles/realm-humanoid/roads/stepping-stone-5.png",
            '≥' => "tiles/realm-humanoid/roads/stepping-stone-6.png",

            // tiles outside wall
            'Í' => "tiles/realm-humanoid/decor/outside-wall/0-0.png",
            'Ì' => "tiles/realm-humanoid/decor/outside-wall/0-1.png",
            'Ô' => "tiles/realm-humanoid/decor/outside-wall/1-0.png",
            '' => "tiles/realm-humanoid/decor/outside-wall/1-1.png",

            _ => "tiles/realm-humanoid/land-with-grass.png",
        },

        MapType::RealmUndead => match c {
            
            // basic land
            '.' => "tiles/realm-undead/land-with-grass.png",
            ',' => "tiles/realm-undead/land-without-grass.png",

            // stone wall
            '#' => "tiles/realm-undead/walls/stone-wall.png",

            // walls
            '±' => "tiles/realm-undead/walls/stone-wall.png",
            '§' => "tiles/realm-undead/walls/stone-wall.png",
            '∞' => "tiles/realm-undead/walls/stone-wall.png",
            '¡' => "tiles/realm-undead/walls/stone-wall.png",
            '€' => "tiles/realm-undead/walls/stone-wall.png",
            '¢' => "tiles/realm-undead/walls/stone-wall.png",

            // doors
            'º' => "tiles/realm-undead/door.png",

            // 1x1 decor
            '!' => "tiles/realm-undead/decor/1x1/1.png",
            '@' => "tiles/realm-undead/decor/1x1/2.png",
            '£' => "tiles/realm-undead/decor/1x1/3.png",
            '$' => "tiles/realm-undead/decor/1x1/4.png",
            '%' => "tiles/realm-undead/decor/1x1/5.png",
            '^' => "tiles/realm-undead/decor/1x1/6.png",
            '&' => "tiles/realm-undead/decor/1x1/7.png",
            '*' => "tiles/realm-undead/decor/1x1/8.png",
            '(' => "tiles/realm-undead/decor/1x1/9.png",
            ')' => "tiles/realm-undead/decor/1x1/10.png",
            '-' => "tiles/realm-undead/decor/1x1/11.png",
            '_' => "tiles/realm-undead/decor/1x1/12.png",
            '+' => "tiles/realm-undead/decor/1x1/13.png",
            '=' => "tiles/realm-undead/decor/1x1/14.png",
            '¶' => "tiles/realm-undead/decor/1x1/15.png",
            '•' => "tiles/realm-undead/decor/1x1/16.png",

            // 2x2 decor
            'a' => "tiles/realm-undead/decor/2x2-1/0-0.png",
            's' => "tiles/realm-undead/decor/2x2-1/0-1.png",
            'd' => "tiles/realm-undead/decor/2x2-1/1-0.png",
            'f' => "tiles/realm-undead/decor/2x2-1/1-1.png",

            'g' => "tiles/realm-undead/decor/2x2-2/0-0.png",
            'h' => "tiles/realm-undead/decor/2x2-2/0-1.png",
            'j' => "tiles/realm-undead/decor/2x2-2/1-0.png",
            'k' => "tiles/realm-undead/decor/2x2-2/1-1.png",

            'l' => "tiles/realm-undead/decor/2x2-3/0-0.png",
            'z' => "tiles/realm-undead/decor/2x2-3/0-1.png",
            'x' => "tiles/realm-undead/decor/2x2-3/1-0.png",
            'c' => "tiles/realm-undead/decor/2x2-3/1-1.png",

            'v' => "tiles/realm-undead/decor/2x2-4/0-0.png",
            'b' => "tiles/realm-undead/decor/2x2-4/0-1.png",
            'n' => "tiles/realm-undead/decor/2x2-4/1-0.png",
            'm' => "tiles/realm-undead/decor/2x2-4/1-1.png",

            '`' => "tiles/realm-undead/decor/2x2-5/0-0.png",
            '~' => "tiles/realm-undead/decor/2x2-5/0-1.png",
            '/' => "tiles/realm-undead/decor/2x2-5/1-0.png",
            '?' => "tiles/realm-undead/decor/2x2-5/1-1.png",

            '|' => "tiles/realm-undead/decor/2x2-6/0-0.png",
            '"' => "tiles/realm-undead/decor/2x2-6/0-1.png",
            ':' => "tiles/realm-undead/decor/2x2-6/1-0.png",
            ';' => "tiles/realm-undead/decor/2x2-6/1-1.png",

            // nexus portal
            'Ÿ' => "tiles/realm-undead/portals/0-0.png",
            'Û' => "tiles/realm-undead/portals/0-1.png",
            '¯' => "tiles/realm-undead/portals/1-0.png",
            'Ç' => "tiles/realm-undead/portals/1-1.png",

            // zone wall entrance
            'Q' => "tiles/realm-undead/zones/zone-wall/0-0.png",
            'W' => "tiles/realm-undead/zones/zone-wall/1-0.png",
            'E' => "tiles/realm-undead/zones/zone-wall/2-0.png",
            'ª' => "tiles/realm-undead/zones/zone-wall/3-0.png",
            'T' => "tiles/realm-undead/zones/zone-wall/4-0.png",
            'Y' => "tiles/realm-undead/zones/zone-wall/5-0.png",
            'U' => "tiles/realm-undead/zones/zone-wall/0-1.png",
            'I' => "tiles/realm-undead/zones/zone-wall/1-1.png",
            'O' => "tiles/realm-undead/zones/zone-wall/2-1.png",
            'P' => "tiles/realm-undead/zones/zone-wall/3-1.png",
            '{' => "tiles/realm-undead/zones/zone-wall/4-1.png",
            '}' => "tiles/realm-undead/zones/zone-wall/5-1.png",
            'q' => "tiles/realm-undead/zones/zone-wall/0-2.png",
            'w' => "tiles/realm-undead/zones/zone-wall/1-2.png",
            'e' => "tiles/realm-undead/zones/zone-wall/2-2.png",
            'r' => "tiles/realm-undead/zones/zone-wall/3-2.png",
            't' => "tiles/realm-undead/zones/zone-wall/4-2.png",
            'y' => "tiles/realm-undead/zones/zone-wall/5-2.png",
            'u' => "tiles/realm-undead/zones/zone-wall/0-3.png",
            'i' => "tiles/realm-undead/zones/zone-wall/1-3.png",
            'o' => "tiles/realm-undead/zones/zone-wall/2-3.png",
            'p' => "tiles/realm-undead/zones/zone-wall/3-3.png",
            '[' => "tiles/realm-undead/zones/zone-wall/4-3.png",
            ']' => "tiles/realm-undead/zones/zone-wall/5-3.png",

            // RaceType zone entrance
            'œ' => "tiles/realm-undead/zones/race-type/0-0.png",
            '∑' => "tiles/realm-undead/zones/race-type/1-0.png",
            '®' => "tiles/realm-undead/zones/race-type/2-0.png",
            '†' => "tiles/realm-undead/zones/race-type/3-0.png",
            '¥' => "tiles/realm-undead/zones/race-type/4-0.png",
            '¨' => "tiles/realm-undead/zones/race-type/5-0.png",
            '÷' => "tiles/realm-undead/zones/race-type/0-1.png",
            'ø' => "tiles/realm-undead/zones/race-type/1-1.png",
            'π' => "tiles/realm-undead/zones/race-type/2-1.png",
            'å' => "tiles/realm-undead/zones/race-type/3-1.png",
            'ß' => "tiles/realm-undead/zones/race-type/4-1.png",
            '∂' => "tiles/realm-undead/zones/race-type/5-1.png",
            'ƒ' => "tiles/realm-undead/zones/race-type/0-2.png",
            '©' => "tiles/realm-undead/zones/race-type/1-2.png",
            '˙' => "tiles/realm-undead/zones/race-type/2-2.png",
            '∆' => "tiles/realm-undead/zones/race-type/3-2.png",
            '˚' => "tiles/realm-undead/zones/race-type/4-2.png",
            '¬' => "tiles/realm-undead/zones/race-type/5-2.png",
            '…' => "tiles/realm-undead/zones/race-type/0-3.png",
            'æ' => "tiles/realm-undead/zones/race-type/1-3.png",
            '«' => "tiles/realm-undead/zones/race-type/2-3.png",
            '⁄' => "tiles/realm-undead/zones/race-type/3-3.png",
            '≈' => "tiles/realm-undead/zones/race-type/4-3.png",
            'ç' => "tiles/realm-undead/zones/race-type/5-3.png",

            // zone wall exit
            'Ù' => "tiles/realm-undead/roads/road-middle-left.png",
            '˘' => "tiles/realm-undead/roads/road-bottom-left.png",
            '¿' => "tiles/realm-undead/roads/road-top-left.png",

            // roads
            'L' => "tiles/realm-undead/roads/road-middle-left.png",
            'R' => "tiles/realm-undead/roads/road-middle-right.png",
            'A' => "tiles/realm-undead/roads/road-bottom-left.png",
            'B' => "tiles/realm-undead/roads/road-bottom-right.png",
            'C' => "tiles/realm-undead/roads/road-top-left.png",
            'D' => "tiles/realm-undead/roads/road-top-right.png",

            // stepping stones
            '√' => "tiles/realm-undead/roads/stepping-stone-1.png",
            '∫' => "tiles/realm-undead/roads/stepping-stone-2.png",
            '™' => "tiles/realm-undead/roads/stepping-stone-3.png",
            'µ' => "tiles/realm-undead/roads/stepping-stone-4.png",
            '≤' => "tiles/realm-undead/roads/stepping-stone-5.png",
            '≥' => "tiles/realm-undead/roads/stepping-stone-6.png",

            // tiles outside wall
            'Í' => "tiles/realm-undead/decor/outside-wall/0-0.png",
            'Ì' => "tiles/realm-undead/decor/outside-wall/0-1.png",
            'Ô' => "tiles/realm-undead/decor/outside-wall/1-0.png",
            '' => "tiles/realm-undead/decor/outside-wall/1-1.png",

            _ => "tiles/realm-undead/land-with-grass.png",
        },


        // ----------------------------
        // --- zone walls 
        // ----------------------------




        // ----------------------------
        // --- race-type zones
        // ----------------------------

        MapType::TrainingArenaFloor1 
            |  MapType::TrainingArenaFloor2 
            |  MapType::TrainingArenaFloor3
            |  MapType::TrainingArenaFloor4 
            |  MapType::TrainingArenaFloor5 

            => match c {
            
            // basic land
            '.' => "tiles/training-arena/land-with-grass.png",
            ',' => "tiles/training-arena/land-without-grass.png",

            // stone wall
            '#' => "tiles/training-arena/walls/stone-wall.png",

            // floors
            'N' => "tiles/training-arena/door.png",
            'P' => "tiles/training-arena/door.png",

            // 1x1 decor
            '!' => "tiles/training-arena/decor/1x1/1.png",
            '@' => "tiles/training-arena/decor/1x1/2.png",
            '£' => "tiles/training-arena/decor/1x1/3.png",
            '$' => "tiles/training-arena/decor/1x1/4.png",
            '%' => "tiles/training-arena/decor/1x1/5.png",
            '^' => "tiles/training-arena/decor/1x1/6.png",
            '&' => "tiles/training-arena/decor/1x1/7.png",
            '*' => "tiles/training-arena/decor/1x1/8.png",
            '(' => "tiles/training-arena/decor/1x1/9.png",
            ')' => "tiles/training-arena/decor/1x1/10.png",
            '-' => "tiles/training-arena/decor/1x1/11.png",
            'ß' => "tiles/training-arena/decor/1x1/12.png",
            '+' => "tiles/training-arena/decor/1x1/13.png",
            '=' => "tiles/training-arena/decor/1x1/14.png",
            '¶' => "tiles/training-arena/decor/1x1/15.png",
            '•' => "tiles/training-arena/decor/1x1/16.png",

            // 2x2 decor
            'a' => "tiles/training-arena/decor/2x2-1/0-0.png",
            's' => "tiles/training-arena/decor/2x2-1/0-1.png",
            'd' => "tiles/training-arena/decor/2x2-1/1-0.png",
            'f' => "tiles/training-arena/decor/2x2-1/1-1.png",

            'g' => "tiles/training-arena/decor/2x2-2/0-0.png",
            'h' => "tiles/training-arena/decor/2x2-2/0-1.png",
            'j' => "tiles/training-arena/decor/2x2-2/1-0.png",
            'k' => "tiles/training-arena/decor/2x2-2/1-1.png",

            'l' => "tiles/training-arena/decor/2x2-3/0-0.png",
            'z' => "tiles/training-arena/decor/2x2-3/0-1.png",
            'x' => "tiles/training-arena/decor/2x2-3/1-0.png",
            'c' => "tiles/training-arena/decor/2x2-3/1-1.png",

            'v' => "tiles/training-arena/decor/2x2-4/0-0.png",
            'b' => "tiles/training-arena/decor/2x2-4/0-1.png",
            'n' => "tiles/training-arena/decor/2x2-4/1-0.png",
            'm' => "tiles/training-arena/decor/2x2-4/1-1.png",

            '`' => "tiles/training-arena/decor/2x2-5/0-0.png",
            '~' => "tiles/training-arena/decor/2x2-5/0-1.png",
            '/' => "tiles/training-arena/decor/2x2-5/1-0.png",
            '?' => "tiles/training-arena/decor/2x2-5/1-1.png",

            '|' => "tiles/training-arena/decor/2x2-6/0-0.png",
            '"' => "tiles/training-arena/decor/2x2-6/0-1.png",
            ':' => "tiles/training-arena/decor/2x2-6/1-0.png",
            ';' => "tiles/training-arena/decor/2x2-6/1-1.png",

            _ => "tiles/black.png",
        },


        MapType::RealmBeastFloor1 
            |  MapType::RealmBeastFloor2 
            |  MapType::RealmBeastFloor3
            |  MapType::RealmBeastFloor4 
            |  MapType::RealmBeastFloor5 
            |  MapType::RealmBeastFloor6 
            |  MapType::RealmBeastFloor7 
            |  MapType::RealmBeastFloor8 
            |  MapType::RealmBeastFloor9 
            |  MapType::RealmBeastFloor10 

            => match c {
            
            // basic land
            '.' => "tiles/realm-beast/land-with-grass.png",
            ',' => "tiles/realm-beast/land-without-grass.png",

            // stone wall
            '#' => "tiles/realm-beast/walls/stone-wall.png",

            // floors
            'N' => "tiles/realm-beast/door.png",
            'P' => "tiles/realm-beast/door.png",

            // 1x1 decor
            '!' => "tiles/realm-beast/decor/1x1/1.png",
            '@' => "tiles/realm-beast/decor/1x1/2.png",
            '£' => "tiles/realm-beast/decor/1x1/3.png",
            '$' => "tiles/realm-beast/decor/1x1/4.png",
            '%' => "tiles/realm-beast/decor/1x1/5.png",
            '^' => "tiles/realm-beast/decor/1x1/6.png",
            '&' => "tiles/realm-beast/decor/1x1/7.png",
            '*' => "tiles/realm-beast/decor/1x1/8.png",
            '(' => "tiles/realm-beast/decor/1x1/9.png",
            ')' => "tiles/realm-beast/decor/1x1/10.png",
            '-' => "tiles/realm-beast/decor/1x1/11.png",
            'ß' => "tiles/realm-beast/decor/1x1/12.png",
            '+' => "tiles/realm-beast/decor/1x1/13.png",
            '=' => "tiles/realm-beast/decor/1x1/14.png",
            '¶' => "tiles/realm-beast/decor/1x1/15.png",
            '•' => "tiles/realm-beast/decor/1x1/16.png",

            // 2x2 decor
            'a' => "tiles/realm-beast/decor/2x2-1/0-0.png",
            's' => "tiles/realm-beast/decor/2x2-1/0-1.png",
            'd' => "tiles/realm-beast/decor/2x2-1/1-0.png",
            'f' => "tiles/realm-beast/decor/2x2-1/1-1.png",

            'g' => "tiles/realm-beast/decor/2x2-2/0-0.png",
            'h' => "tiles/realm-beast/decor/2x2-2/0-1.png",
            'j' => "tiles/realm-beast/decor/2x2-2/1-0.png",
            'k' => "tiles/realm-beast/decor/2x2-2/1-1.png",

            'l' => "tiles/realm-beast/decor/2x2-3/0-0.png",
            'z' => "tiles/realm-beast/decor/2x2-3/0-1.png",
            'x' => "tiles/realm-beast/decor/2x2-3/1-0.png",
            'c' => "tiles/realm-beast/decor/2x2-3/1-1.png",

            'v' => "tiles/realm-beast/decor/2x2-4/0-0.png",
            'b' => "tiles/realm-beast/decor/2x2-4/0-1.png",
            'n' => "tiles/realm-beast/decor/2x2-4/1-0.png",
            'm' => "tiles/realm-beast/decor/2x2-4/1-1.png",

            '`' => "tiles/realm-beast/decor/2x2-5/0-0.png",
            '~' => "tiles/realm-beast/decor/2x2-5/0-1.png",
            '/' => "tiles/realm-beast/decor/2x2-5/1-0.png",
            '?' => "tiles/realm-beast/decor/2x2-5/1-1.png",

            '|' => "tiles/realm-beast/decor/2x2-6/0-0.png",
            '"' => "tiles/realm-beast/decor/2x2-6/0-1.png",
            ':' => "tiles/realm-beast/decor/2x2-6/1-0.png",
            ';' => "tiles/realm-beast/decor/2x2-6/1-1.png",

            _ => "tiles/black.png",
        },

        MapType::RealmDarkFloor1 
            |  MapType::RealmDarkFloor2 
            |  MapType::RealmDarkFloor3
            |  MapType::RealmDarkFloor4 
            |  MapType::RealmDarkFloor5 
            |  MapType::RealmDarkFloor6 
            |  MapType::RealmDarkFloor7 
            |  MapType::RealmDarkFloor8 
            |  MapType::RealmDarkFloor9 
            |  MapType::RealmDarkFloor10 

            => match c {
            
                // basic land
                '.' => "tiles/realm-dark/land-with-grass.png",
                ',' => "tiles/realm-dark/land-without-grass.png",
    
                // stone wall
                '#' => "tiles/realm-dark/walls/stone-wall.png",
    
                // floors
                'N' => "tiles/realm-dark/door.png",
                'P' => "tiles/realm-dark/door.png",
    
                // 1x1 decor
                '!' => "tiles/realm-dark/decor/1x1/1.png",
                '@' => "tiles/realm-dark/decor/1x1/2.png",
                '£' => "tiles/realm-dark/decor/1x1/3.png",
                '$' => "tiles/realm-dark/decor/1x1/4.png",
                '%' => "tiles/realm-dark/decor/1x1/5.png",
                '^' => "tiles/realm-dark/decor/1x1/6.png",
                '&' => "tiles/realm-dark/decor/1x1/7.png",
                '*' => "tiles/realm-dark/decor/1x1/8.png",
                '(' => "tiles/realm-dark/decor/1x1/9.png",
                ')' => "tiles/realm-dark/decor/1x1/10.png",
                '-' => "tiles/realm-dark/decor/1x1/11.png",
                'ß' => "tiles/realm-dark/decor/1x1/12.png",
                '+' => "tiles/realm-dark/decor/1x1/13.png",
                '=' => "tiles/realm-dark/decor/1x1/14.png",
                '¶' => "tiles/realm-dark/decor/1x1/15.png",
                '•' => "tiles/realm-dark/decor/1x1/16.png",
    
                // 2x2 decor
                'a' => "tiles/realm-dark/decor/2x2-1/0-0.png",
                's' => "tiles/realm-dark/decor/2x2-1/0-1.png",
                'd' => "tiles/realm-dark/decor/2x2-1/1-0.png",
                'f' => "tiles/realm-dark/decor/2x2-1/1-1.png",
    
                'g' => "tiles/realm-dark/decor/2x2-2/0-0.png",
                'h' => "tiles/realm-dark/decor/2x2-2/0-1.png",
                'j' => "tiles/realm-dark/decor/2x2-2/1-0.png",
                'k' => "tiles/realm-dark/decor/2x2-2/1-1.png",
    
                'l' => "tiles/realm-dark/decor/2x2-3/0-0.png",
                'z' => "tiles/realm-dark/decor/2x2-3/0-1.png",
                'x' => "tiles/realm-dark/decor/2x2-3/1-0.png",
                'c' => "tiles/realm-dark/decor/2x2-3/1-1.png",
    
                'v' => "tiles/realm-dark/decor/2x2-4/0-0.png",
                'b' => "tiles/realm-dark/decor/2x2-4/0-1.png",
                'n' => "tiles/realm-dark/decor/2x2-4/1-0.png",
                'm' => "tiles/realm-dark/decor/2x2-4/1-1.png",
    
                '`' => "tiles/realm-dark/decor/2x2-5/0-0.png",
                '~' => "tiles/realm-dark/decor/2x2-5/0-1.png",
                '/' => "tiles/realm-dark/decor/2x2-5/1-0.png",
                '?' => "tiles/realm-dark/decor/2x2-5/1-1.png",
    
                '|' => "tiles/realm-dark/decor/2x2-6/0-0.png",
                '"' => "tiles/realm-dark/decor/2x2-6/0-1.png",
                ':' => "tiles/realm-dark/decor/2x2-6/1-0.png",
                ';' => "tiles/realm-dark/decor/2x2-6/1-1.png",
    
                _ => "tiles/black.png",
            },

        MapType::RealmAquaticFloor1 
            |  MapType::RealmAquaticFloor2 
            |  MapType::RealmAquaticFloor3
            |  MapType::RealmAquaticFloor4 
            |  MapType::RealmAquaticFloor5 
            |  MapType::RealmAquaticFloor6 
            |  MapType::RealmAquaticFloor7 
            |  MapType::RealmAquaticFloor8 
            |  MapType::RealmAquaticFloor9 
            |  MapType::RealmAquaticFloor10 

            => match c {
            
                // basic land
                '.' => "tiles/realm-aquatic/land-with-grass.png",
                ',' => "tiles/realm-aquatic/land-without-grass.png",
    
                // stone wall
                '#' => "tiles/realm-aquatic/walls/stone-wall.png",
    
                // floors
                'N' => "tiles/realm-aquatic/door.png",
                'P' => "tiles/realm-aquatic/door.png",
    
                // 1x1 decor
                '!' => "tiles/realm-aquatic/decor/1x1/1.png",
                '@' => "tiles/realm-aquatic/decor/1x1/2.png",
                '£' => "tiles/realm-aquatic/decor/1x1/3.png",
                '$' => "tiles/realm-aquatic/decor/1x1/4.png",
                '%' => "tiles/realm-aquatic/decor/1x1/5.png",
                '^' => "tiles/realm-aquatic/decor/1x1/6.png",
                '&' => "tiles/realm-aquatic/decor/1x1/7.png",
                '*' => "tiles/realm-aquatic/decor/1x1/8.png",
                '(' => "tiles/realm-aquatic/decor/1x1/9.png",
                ')' => "tiles/realm-aquatic/decor/1x1/10.png",
                '-' => "tiles/realm-aquatic/decor/1x1/11.png",
                'ß' => "tiles/realm-aquatic/decor/1x1/12.png",
                '+' => "tiles/realm-aquatic/decor/1x1/13.png",
                '=' => "tiles/realm-aquatic/decor/1x1/14.png",
                '¶' => "tiles/realm-aquatic/decor/1x1/15.png",
                '•' => "tiles/realm-aquatic/decor/1x1/16.png",
    
                // 2x2 decor
                'a' => "tiles/realm-aquatic/decor/2x2-1/0-0.png",
                's' => "tiles/realm-aquatic/decor/2x2-1/0-1.png",
                'd' => "tiles/realm-aquatic/decor/2x2-1/1-0.png",
                'f' => "tiles/realm-aquatic/decor/2x2-1/1-1.png",
    
                'g' => "tiles/realm-aquatic/decor/2x2-2/0-0.png",
                'h' => "tiles/realm-aquatic/decor/2x2-2/0-1.png",
                'j' => "tiles/realm-aquatic/decor/2x2-2/1-0.png",
                'k' => "tiles/realm-aquatic/decor/2x2-2/1-1.png",
    
                'l' => "tiles/realm-aquatic/decor/2x2-3/0-0.png",
                'z' => "tiles/realm-aquatic/decor/2x2-3/0-1.png",
                'x' => "tiles/realm-aquatic/decor/2x2-3/1-0.png",
                'c' => "tiles/realm-aquatic/decor/2x2-3/1-1.png",
    
                'v' => "tiles/realm-aquatic/decor/2x2-4/0-0.png",
                'b' => "tiles/realm-aquatic/decor/2x2-4/0-1.png",
                'n' => "tiles/realm-aquatic/decor/2x2-4/1-0.png",
                'm' => "tiles/realm-aquatic/decor/2x2-4/1-1.png",
    
                '`' => "tiles/realm-aquatic/decor/2x2-5/0-0.png",
                '~' => "tiles/realm-aquatic/decor/2x2-5/0-1.png",
                '/' => "tiles/realm-aquatic/decor/2x2-5/1-0.png",
                '?' => "tiles/realm-aquatic/decor/2x2-5/1-1.png",
    
                '|' => "tiles/realm-aquatic/decor/2x2-6/0-0.png",
                '"' => "tiles/realm-aquatic/decor/2x2-6/0-1.png",
                ':' => "tiles/realm-aquatic/decor/2x2-6/1-0.png",
                ';' => "tiles/realm-aquatic/decor/2x2-6/1-1.png",
    
                _ => "tiles/black.png",
            },

        MapType::RealmElementalFloor1 
            |  MapType::RealmElementalFloor2 
            |  MapType::RealmElementalFloor3
            |  MapType::RealmElementalFloor4 
            |  MapType::RealmElementalFloor5 
            |  MapType::RealmElementalFloor6 
            |  MapType::RealmElementalFloor7 
            |  MapType::RealmElementalFloor8 
            |  MapType::RealmElementalFloor9 
            |  MapType::RealmElementalFloor10 

            => match c {
            
                // basic land
                '.' => "tiles/realm-elemental/land-with-grass.png",
                ',' => "tiles/realm-elemental/land-without-grass.png",
    
                // stone wall
                '#' => "tiles/realm-elemental/walls/stone-wall.png",
    
                // floors
                'N' => "tiles/realm-elemental/door.png",
                'P' => "tiles/realm-elemental/door.png",
    
                // 1x1 decor
                '!' => "tiles/realm-elemental/decor/1x1/1.png",
                '@' => "tiles/realm-elemental/decor/1x1/2.png",
                '£' => "tiles/realm-elemental/decor/1x1/3.png",
                '$' => "tiles/realm-elemental/decor/1x1/4.png",
                '%' => "tiles/realm-elemental/decor/1x1/5.png",
                '^' => "tiles/realm-elemental/decor/1x1/6.png",
                '&' => "tiles/realm-elemental/decor/1x1/7.png",
                '*' => "tiles/realm-elemental/decor/1x1/8.png",
                '(' => "tiles/realm-elemental/decor/1x1/9.png",
                ')' => "tiles/realm-elemental/decor/1x1/10.png",
                '-' => "tiles/realm-elemental/decor/1x1/11.png",
                'ß' => "tiles/realm-elemental/decor/1x1/12.png",
                '+' => "tiles/realm-elemental/decor/1x1/13.png",
                '=' => "tiles/realm-elemental/decor/1x1/14.png",
                '¶' => "tiles/realm-elemental/decor/1x1/15.png",
                '•' => "tiles/realm-elemental/decor/1x1/16.png",
    
                // 2x2 decor
                'a' => "tiles/realm-elemental/decor/2x2-1/0-0.png",
                's' => "tiles/realm-elemental/decor/2x2-1/0-1.png",
                'd' => "tiles/realm-elemental/decor/2x2-1/1-0.png",
                'f' => "tiles/realm-elemental/decor/2x2-1/1-1.png",
    
                'g' => "tiles/realm-elemental/decor/2x2-2/0-0.png",
                'h' => "tiles/realm-elemental/decor/2x2-2/0-1.png",
                'j' => "tiles/realm-elemental/decor/2x2-2/1-0.png",
                'k' => "tiles/realm-elemental/decor/2x2-2/1-1.png",
    
                'l' => "tiles/realm-elemental/decor/2x2-3/0-0.png",
                'z' => "tiles/realm-elemental/decor/2x2-3/0-1.png",
                'x' => "tiles/realm-elemental/decor/2x2-3/1-0.png",
                'c' => "tiles/realm-elemental/decor/2x2-3/1-1.png",
    
                'v' => "tiles/realm-elemental/decor/2x2-4/0-0.png",
                'b' => "tiles/realm-elemental/decor/2x2-4/0-1.png",
                'n' => "tiles/realm-elemental/decor/2x2-4/1-0.png",
                'm' => "tiles/realm-elemental/decor/2x2-4/1-1.png",
    
                '`' => "tiles/realm-elemental/decor/2x2-5/0-0.png",
                '~' => "tiles/realm-elemental/decor/2x2-5/0-1.png",
                '/' => "tiles/realm-elemental/decor/2x2-5/1-0.png",
                '?' => "tiles/realm-elemental/decor/2x2-5/1-1.png",
    
                '|' => "tiles/realm-elemental/decor/2x2-6/0-0.png",
                '"' => "tiles/realm-elemental/decor/2x2-6/0-1.png",
                ':' => "tiles/realm-elemental/decor/2x2-6/1-0.png",
                ';' => "tiles/realm-elemental/decor/2x2-6/1-1.png",
    
                _ => "tiles/black.png",
            },

        MapType::RealmDemonFloor1 
            |  MapType::RealmDemonFloor2 
            |  MapType::RealmDemonFloor3
            |  MapType::RealmDemonFloor4 
            |  MapType::RealmDemonFloor5 
            |  MapType::RealmDemonFloor6 
            |  MapType::RealmDemonFloor7 
            |  MapType::RealmDemonFloor8 
            |  MapType::RealmDemonFloor9 
            |  MapType::RealmDemonFloor10 

            => match c {
            
                // basic land
                '.' => "tiles/realm-demon/land-with-grass.png",
                ',' => "tiles/realm-demon/land-without-grass.png",
    
                // stone wall
                '#' => "tiles/realm-demon/walls/stone-wall.png",
    
                // floors
                'N' => "tiles/realm-demon/door.png",
                'P' => "tiles/realm-demon/door.png",
    
                // 1x1 decor
                '!' => "tiles/realm-demon/decor/1x1/1.png",
                '@' => "tiles/realm-demon/decor/1x1/2.png",
                '£' => "tiles/realm-demon/decor/1x1/3.png",
                '$' => "tiles/realm-demon/decor/1x1/4.png",
                '%' => "tiles/realm-demon/decor/1x1/5.png",
                '^' => "tiles/realm-demon/decor/1x1/6.png",
                '&' => "tiles/realm-demon/decor/1x1/7.png",
                '*' => "tiles/realm-demon/decor/1x1/8.png",
                '(' => "tiles/realm-demon/decor/1x1/9.png",
                ')' => "tiles/realm-demon/decor/1x1/10.png",
                '-' => "tiles/realm-demon/decor/1x1/11.png",
                'ß' => "tiles/realm-demon/decor/1x1/12.png",
                '+' => "tiles/realm-demon/decor/1x1/13.png",
                '=' => "tiles/realm-demon/decor/1x1/14.png",
                '¶' => "tiles/realm-demon/decor/1x1/15.png",
                '•' => "tiles/realm-demon/decor/1x1/16.png",
    
                // 2x2 decor
                'a' => "tiles/realm-demon/decor/2x2-1/0-0.png",
                's' => "tiles/realm-demon/decor/2x2-1/0-1.png",
                'd' => "tiles/realm-demon/decor/2x2-1/1-0.png",
                'f' => "tiles/realm-demon/decor/2x2-1/1-1.png",
    
                'g' => "tiles/realm-demon/decor/2x2-2/0-0.png",
                'h' => "tiles/realm-demon/decor/2x2-2/0-1.png",
                'j' => "tiles/realm-demon/decor/2x2-2/1-0.png",
                'k' => "tiles/realm-demon/decor/2x2-2/1-1.png",
    
                'l' => "tiles/realm-demon/decor/2x2-3/0-0.png",
                'z' => "tiles/realm-demon/decor/2x2-3/0-1.png",
                'x' => "tiles/realm-demon/decor/2x2-3/1-0.png",
                'c' => "tiles/realm-demon/decor/2x2-3/1-1.png",
    
                'v' => "tiles/realm-demon/decor/2x2-4/0-0.png",
                'b' => "tiles/realm-demon/decor/2x2-4/0-1.png",
                'n' => "tiles/realm-demon/decor/2x2-4/1-0.png",
                'm' => "tiles/realm-demon/decor/2x2-4/1-1.png",
    
                '`' => "tiles/realm-demon/decor/2x2-5/0-0.png",
                '~' => "tiles/realm-demon/decor/2x2-5/0-1.png",
                '/' => "tiles/realm-demon/decor/2x2-5/1-0.png",
                '?' => "tiles/realm-demon/decor/2x2-5/1-1.png",
    
                '|' => "tiles/realm-demon/decor/2x2-6/0-0.png",
                '"' => "tiles/realm-demon/decor/2x2-6/0-1.png",
                ':' => "tiles/realm-demon/decor/2x2-6/1-0.png",
                ';' => "tiles/realm-demon/decor/2x2-6/1-1.png",
    
                _ => "tiles/black.png",
            },

        MapType::RealmHumanoidFloor1 
            |  MapType::RealmHumanoidFloor2 
            |  MapType::RealmHumanoidFloor3
            |  MapType::RealmHumanoidFloor4 
            |  MapType::RealmHumanoidFloor5 
            |  MapType::RealmHumanoidFloor6 
            |  MapType::RealmHumanoidFloor7 
            |  MapType::RealmHumanoidFloor8 
            |  MapType::RealmHumanoidFloor9 
            |  MapType::RealmHumanoidFloor10 

            => match c {
            
                // basic land
                '.' => "tiles/realm-humanoid/land-with-grass.png",
                ',' => "tiles/realm-humanoid/land-without-grass.png",
    
                // stone wall
                '#' => "tiles/realm-humanoid/walls/stone-wall.png",
    
                // floors
                'N' => "tiles/realm-humanoid/door.png",
                'P' => "tiles/realm-humanoid/door.png",
    
                // 1x1 decor
                '!' => "tiles/realm-humanoid/decor/1x1/1.png",
                '@' => "tiles/realm-humanoid/decor/1x1/2.png",
                '£' => "tiles/realm-humanoid/decor/1x1/3.png",
                '$' => "tiles/realm-humanoid/decor/1x1/4.png",
                '%' => "tiles/realm-humanoid/decor/1x1/5.png",
                '^' => "tiles/realm-humanoid/decor/1x1/6.png",
                '&' => "tiles/realm-humanoid/decor/1x1/7.png",
                '*' => "tiles/realm-humanoid/decor/1x1/8.png",
                '(' => "tiles/realm-humanoid/decor/1x1/9.png",
                ')' => "tiles/realm-humanoid/decor/1x1/10.png",
                '-' => "tiles/realm-humanoid/decor/1x1/11.png",
                'ß' => "tiles/realm-humanoid/decor/1x1/12.png",
                '+' => "tiles/realm-humanoid/decor/1x1/13.png",
                '=' => "tiles/realm-humanoid/decor/1x1/14.png",
                '¶' => "tiles/realm-humanoid/decor/1x1/15.png",
                '•' => "tiles/realm-humanoid/decor/1x1/16.png",
    
                // 2x2 decor
                'a' => "tiles/realm-humanoid/decor/2x2-1/0-0.png",
                's' => "tiles/realm-humanoid/decor/2x2-1/0-1.png",
                'd' => "tiles/realm-humanoid/decor/2x2-1/1-0.png",
                'f' => "tiles/realm-humanoid/decor/2x2-1/1-1.png",
    
                'g' => "tiles/realm-humanoid/decor/2x2-2/0-0.png",
                'h' => "tiles/realm-humanoid/decor/2x2-2/0-1.png",
                'j' => "tiles/realm-humanoid/decor/2x2-2/1-0.png",
                'k' => "tiles/realm-humanoid/decor/2x2-2/1-1.png",
    
                'l' => "tiles/realm-humanoid/decor/2x2-3/0-0.png",
                'z' => "tiles/realm-humanoid/decor/2x2-3/0-1.png",
                'x' => "tiles/realm-humanoid/decor/2x2-3/1-0.png",
                'c' => "tiles/realm-humanoid/decor/2x2-3/1-1.png",
    
                'v' => "tiles/realm-humanoid/decor/2x2-4/0-0.png",
                'b' => "tiles/realm-humanoid/decor/2x2-4/0-1.png",
                'n' => "tiles/realm-humanoid/decor/2x2-4/1-0.png",
                'm' => "tiles/realm-humanoid/decor/2x2-4/1-1.png",
    
                '`' => "tiles/realm-humanoid/decor/2x2-5/0-0.png",
                '~' => "tiles/realm-humanoid/decor/2x2-5/0-1.png",
                '/' => "tiles/realm-humanoid/decor/2x2-5/1-0.png",
                '?' => "tiles/realm-humanoid/decor/2x2-5/1-1.png",
    
                '|' => "tiles/realm-humanoid/decor/2x2-6/0-0.png",
                '"' => "tiles/realm-humanoid/decor/2x2-6/0-1.png",
                ':' => "tiles/realm-humanoid/decor/2x2-6/1-0.png",
                ';' => "tiles/realm-humanoid/decor/2x2-6/1-1.png",
    
                _ => "tiles/black.png",
            },

        MapType::RealmUndeadFloor1 
            |  MapType::RealmUndeadFloor2 
            |  MapType::RealmUndeadFloor3
            |  MapType::RealmUndeadFloor4 
            |  MapType::RealmUndeadFloor5 
            |  MapType::RealmUndeadFloor6 
            |  MapType::RealmUndeadFloor7 
            |  MapType::RealmUndeadFloor8 
            |  MapType::RealmUndeadFloor9 
            |  MapType::RealmUndeadFloor10 

            => match c {
            
                // basic land
                '.' => "tiles/realm-undead/land-with-grass.png",
                ',' => "tiles/realm-undead/land-without-grass.png",
    
                // stone wall
                '#' => "tiles/realm-undead/walls/stone-wall.png",
    
                // floors
                'N' => "tiles/realm-undead/door.png",
                'P' => "tiles/realm-undead/door.png",
    
                // 1x1 decor
                '!' => "tiles/realm-undead/decor/1x1/1.png",
                '@' => "tiles/realm-undead/decor/1x1/2.png",
                '£' => "tiles/realm-undead/decor/1x1/3.png",
                '$' => "tiles/realm-undead/decor/1x1/4.png",
                '%' => "tiles/realm-undead/decor/1x1/5.png",
                '^' => "tiles/realm-undead/decor/1x1/6.png",
                '&' => "tiles/realm-undead/decor/1x1/7.png",
                '*' => "tiles/realm-undead/decor/1x1/8.png",
                '(' => "tiles/realm-undead/decor/1x1/9.png",
                ')' => "tiles/realm-undead/decor/1x1/10.png",
                '-' => "tiles/realm-undead/decor/1x1/11.png",
                'ß' => "tiles/realm-undead/decor/1x1/12.png",
                '+' => "tiles/realm-undead/decor/1x1/13.png",
                '=' => "tiles/realm-undead/decor/1x1/14.png",
                '¶' => "tiles/realm-undead/decor/1x1/15.png",
                '•' => "tiles/realm-undead/decor/1x1/16.png",
    
                // 2x2 decor
                'a' => "tiles/realm-undead/decor/2x2-1/0-0.png",
                's' => "tiles/realm-undead/decor/2x2-1/0-1.png",
                'd' => "tiles/realm-undead/decor/2x2-1/1-0.png",
                'f' => "tiles/realm-undead/decor/2x2-1/1-1.png",
    
                'g' => "tiles/realm-undead/decor/2x2-2/0-0.png",
                'h' => "tiles/realm-undead/decor/2x2-2/0-1.png",
                'j' => "tiles/realm-undead/decor/2x2-2/1-0.png",
                'k' => "tiles/realm-undead/decor/2x2-2/1-1.png",
    
                'l' => "tiles/realm-undead/decor/2x2-3/0-0.png",
                'z' => "tiles/realm-undead/decor/2x2-3/0-1.png",
                'x' => "tiles/realm-undead/decor/2x2-3/1-0.png",
                'c' => "tiles/realm-undead/decor/2x2-3/1-1.png",
    
                'v' => "tiles/realm-undead/decor/2x2-4/0-0.png",
                'b' => "tiles/realm-undead/decor/2x2-4/0-1.png",
                'n' => "tiles/realm-undead/decor/2x2-4/1-0.png",
                'm' => "tiles/realm-undead/decor/2x2-4/1-1.png",
    
                '`' => "tiles/realm-undead/decor/2x2-5/0-0.png",
                '~' => "tiles/realm-undead/decor/2x2-5/0-1.png",
                '/' => "tiles/realm-undead/decor/2x2-5/1-0.png",
                '?' => "tiles/realm-undead/decor/2x2-5/1-1.png",
    
                '|' => "tiles/realm-undead/decor/2x2-6/0-0.png",
                '"' => "tiles/realm-undead/decor/2x2-6/0-1.png",
                ':' => "tiles/realm-undead/decor/2x2-6/1-0.png",
                ';' => "tiles/realm-undead/decor/2x2-6/1-1.png",
    
                _ => "tiles/black.png",
            },

        MapType::RealmDragonFloor1 
            |  MapType::RealmDragonFloor2 
            |  MapType::RealmDragonFloor3
            |  MapType::RealmDragonFloor4 
            |  MapType::RealmDragonFloor5 
            |  MapType::RealmDragonFloor6 
            |  MapType::RealmDragonFloor7 
            |  MapType::RealmDragonFloor8 
            |  MapType::RealmDragonFloor9 
            |  MapType::RealmDragonFloor10 

            => match c {
            
                // basic land
                '.' => "tiles/realm-dragon/land-with-grass.png",
                ',' => "tiles/realm-dragon/land-without-grass.png",
    
                // stone wall
                '#' => "tiles/realm-dragon/walls/stone-wall.png",
    
                // floors
                'N' => "tiles/realm-dragon/door.png",
                'P' => "tiles/realm-dragon/door.png",
    
                // 1x1 decor
                '!' => "tiles/realm-dragon/decor/1x1/1.png",
                '@' => "tiles/realm-dragon/decor/1x1/2.png",
                '£' => "tiles/realm-dragon/decor/1x1/3.png",
                '$' => "tiles/realm-dragon/decor/1x1/4.png",
                '%' => "tiles/realm-dragon/decor/1x1/5.png",
                '^' => "tiles/realm-dragon/decor/1x1/6.png",
                '&' => "tiles/realm-dragon/decor/1x1/7.png",
                '*' => "tiles/realm-dragon/decor/1x1/8.png",
                '(' => "tiles/realm-dragon/decor/1x1/9.png",
                ')' => "tiles/realm-dragon/decor/1x1/10.png",
                '-' => "tiles/realm-dragon/decor/1x1/11.png",
                'ß' => "tiles/realm-dragon/decor/1x1/12.png",
                '+' => "tiles/realm-dragon/decor/1x1/13.png",
                '=' => "tiles/realm-dragon/decor/1x1/14.png",
                '¶' => "tiles/realm-dragon/decor/1x1/15.png",
                '•' => "tiles/realm-dragon/decor/1x1/16.png",
    
                // 2x2 decor
                'a' => "tiles/realm-dragon/decor/2x2-1/0-0.png",
                's' => "tiles/realm-dragon/decor/2x2-1/0-1.png",
                'd' => "tiles/realm-dragon/decor/2x2-1/1-0.png",
                'f' => "tiles/realm-dragon/decor/2x2-1/1-1.png",
    
                'g' => "tiles/realm-dragon/decor/2x2-2/0-0.png",
                'h' => "tiles/realm-dragon/decor/2x2-2/0-1.png",
                'j' => "tiles/realm-dragon/decor/2x2-2/1-0.png",
                'k' => "tiles/realm-dragon/decor/2x2-2/1-1.png",
    
                'l' => "tiles/realm-dragon/decor/2x2-3/0-0.png",
                'z' => "tiles/realm-dragon/decor/2x2-3/0-1.png",
                'x' => "tiles/realm-dragon/decor/2x2-3/1-0.png",
                'c' => "tiles/realm-dragon/decor/2x2-3/1-1.png",
    
                'v' => "tiles/realm-dragon/decor/2x2-4/0-0.png",
                'b' => "tiles/realm-dragon/decor/2x2-4/0-1.png",
                'n' => "tiles/realm-dragon/decor/2x2-4/1-0.png",
                'm' => "tiles/realm-dragon/decor/2x2-4/1-1.png",
    
                '`' => "tiles/realm-dragon/decor/2x2-5/0-0.png",
                '~' => "tiles/realm-dragon/decor/2x2-5/0-1.png",
                '/' => "tiles/realm-dragon/decor/2x2-5/1-0.png",
                '?' => "tiles/realm-dragon/decor/2x2-5/1-1.png",
    
                '|' => "tiles/realm-dragon/decor/2x2-6/0-0.png",
                '"' => "tiles/realm-dragon/decor/2x2-6/0-1.png",
                ':' => "tiles/realm-dragon/decor/2x2-6/1-0.png",
                ';' => "tiles/realm-dragon/decor/2x2-6/1-1.png",
    
                _ => "tiles/black.png",
            },
    };

    image_file_path
}



// ---------------------------------------------------------------
// Function attribute component to tile depending upon tile type

fn attribute_component_to_tile(
    commands: &mut Commands,
    map_type: &MapType, 
    c: char,
    tile_ent: Entity,
) -> Entity {

    match map_type {
        
        MapType::Nexus => match c {

            // realms
            'a' => { commands.entity(tile_ent).insert(Realm1Beast); },           // Realm 1
            'g' => { commands.entity(tile_ent).insert(Realm2Dark); },            // Realm 2
            'l' => { commands.entity(tile_ent).insert(Realm3Aquatic); },         // Realm 3
            'v' => { commands.entity(tile_ent).insert(Realm4Elemental); },       // Realm 4
            '`' => { commands.entity(tile_ent).insert(Realm5Demon); },           // Realm 5
            '|' => { commands.entity(tile_ent).insert(Realm6Humanoid); },        // Realm 6
            'Ÿ' => { commands.entity(tile_ent).insert(Realm7Undead); },          // Realm 7
            '◊' => { commands.entity(tile_ent).insert(Realm8Dragon); },          // Realm 8

            // zone entrances
            'E' => { commands.entity(tile_ent).insert(Realm0TrainingArena); },   // Realm 0 Training Area
            '®' => { commands.entity(tile_ent).insert(Shop); },                  // Shop
            'ﬁ' => { commands.entity(tile_ent).insert(Craft); },                 // Craft

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // river walls
            '±' => { commands.entity(tile_ent).insert(TileCollider); },
            '§' => { commands.entity(tile_ent).insert(TileCollider); },
            '∞' => { commands.entity(tile_ent).insert(TileCollider); },
            '¡' => { commands.entity(tile_ent).insert(TileCollider); },
            '€' => { commands.entity(tile_ent).insert(TileCollider); },
            '¢' => { commands.entity(tile_ent).insert(TileCollider); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::TrainingArena => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // river walls
            '±' => { commands.entity(tile_ent).insert(TileCollider); },
            '§' => { commands.entity(tile_ent).insert(TileCollider); },
            '∞' => { commands.entity(tile_ent).insert(TileCollider); },
            '¡' => { commands.entity(tile_ent).insert(TileCollider); },
            '€' => { commands.entity(tile_ent).insert(TileCollider); },
            '¢' => { commands.entity(tile_ent).insert(TileCollider); },

            // nexus entrance
            'Ÿ' => { commands.entity(tile_ent).insert(NexusPortal); },

            // zone wall entrance
            'W' => { commands.entity(tile_ent).insert(Realm0ZoneWallEnter); },
            'ª' => { commands.entity(tile_ent).insert(Realm0ZoneWallEnter); },
            'Y' => { commands.entity(tile_ent).insert(Realm0ZoneWallEnter); },
            'r' => { commands.entity(tile_ent).insert(Realm0ZoneWallEnter); },

            // RaceType zone entrance
            '∑' => { commands.entity(tile_ent).insert(Realm0RaceType); },
            '†' => { commands.entity(tile_ent).insert(Realm0RaceType); },
            '©' => { commands.entity(tile_ent).insert(Realm0RaceType); },
            '˚' => { commands.entity(tile_ent).insert(Realm0RaceType); },

            // zone wall exit
            'Ù' => { commands.entity(tile_ent).insert(Realm0ZoneWallExit); },
            '˘' => { commands.entity(tile_ent).insert(Realm0ZoneWallExit); },
            '¿' => { commands.entity(tile_ent).insert(Realm0ZoneWallExit); },
            
            // battle
            // _ => { commands.entity(tile_ent).insert(WildSpawn); },
            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }

        },

        MapType::RealmAquatic => match c {
            
            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // river walls
            '±' => { commands.entity(tile_ent).insert(TileCollider); },
            '§' => { commands.entity(tile_ent).insert(TileCollider); },
            '∞' => { commands.entity(tile_ent).insert(TileCollider); },
            '¡' => { commands.entity(tile_ent).insert(TileCollider); },
            '€' => { commands.entity(tile_ent).insert(TileCollider); },
            '¢' => { commands.entity(tile_ent).insert(TileCollider); },

            // nexus entrance
            'Ÿ' => { commands.entity(tile_ent).insert(NexusPortal); },

            // zone wall entrance
            'W' => { commands.entity(tile_ent).insert(Realm3ZoneWallEnter); },
            'ª' => { commands.entity(tile_ent).insert(Realm3ZoneWallEnter); },
            'Y' => { commands.entity(tile_ent).insert(Realm3ZoneWallEnter); },
            'r' => { commands.entity(tile_ent).insert(Realm3ZoneWallEnter); },

            // RaceType zone entrance
            '∑' => { commands.entity(tile_ent).insert(Realm3RaceType); },
            '†' => { commands.entity(tile_ent).insert(Realm3RaceType); },
            '©' => { commands.entity(tile_ent).insert(Realm3RaceType); },
            '˚' => { commands.entity(tile_ent).insert(Realm3RaceType); },

            // zone wall exit
            'Ù' => { commands.entity(tile_ent).insert(Realm3ZoneWallExit); },
            '˘' => { commands.entity(tile_ent).insert(Realm3ZoneWallExit); },
            '¿' => { commands.entity(tile_ent).insert(Realm3ZoneWallExit); },

            // battle
            // _ => { commands.entity(tile_ent).insert(WildSpawn); },
            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }

        },

        MapType::RealmBeast => match c {
            
            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // river walls
            '±' => { commands.entity(tile_ent).insert(TileCollider); },
            '§' => { commands.entity(tile_ent).insert(TileCollider); },
            '∞' => { commands.entity(tile_ent).insert(TileCollider); },
            '¡' => { commands.entity(tile_ent).insert(TileCollider); },
            '€' => { commands.entity(tile_ent).insert(TileCollider); },
            '¢' => { commands.entity(tile_ent).insert(TileCollider); },

            // nexus entrance
            'Ÿ' => { commands.entity(tile_ent).insert(NexusPortal); },

            // zone wall entrance
            'W' => { commands.entity(tile_ent).insert(Realm1ZoneWallEnter); },
            'ª' => { commands.entity(tile_ent).insert(Realm1ZoneWallEnter); },
            'Y' => { commands.entity(tile_ent).insert(Realm1ZoneWallEnter); },
            'r' => { commands.entity(tile_ent).insert(Realm1ZoneWallEnter); },

            // RaceType zone entrance
            '∑' => { commands.entity(tile_ent).insert(Realm1RaceType); },
            '†' => { commands.entity(tile_ent).insert(Realm1RaceType); },
            '©' => { commands.entity(tile_ent).insert(Realm1RaceType); },
            '˚' => { commands.entity(tile_ent).insert(Realm1RaceType); },

            // zone wall exit
            'Ù' => { commands.entity(tile_ent).insert(Realm1ZoneWallExit); },
            '˘' => { commands.entity(tile_ent).insert(Realm1ZoneWallExit); },
            '¿' => { commands.entity(tile_ent).insert(Realm1ZoneWallExit); },

            // battle
            // _ => { commands.entity(tile_ent).insert(WildSpawn); },
            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
            
        },

        MapType::RealmDark => match c {
            
            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // river walls
            '±' => { commands.entity(tile_ent).insert(TileCollider); },
            '§' => { commands.entity(tile_ent).insert(TileCollider); },
            '∞' => { commands.entity(tile_ent).insert(TileCollider); },
            '¡' => { commands.entity(tile_ent).insert(TileCollider); },
            '€' => { commands.entity(tile_ent).insert(TileCollider); },
            '¢' => { commands.entity(tile_ent).insert(TileCollider); },

            // nexus entrance
            'Ÿ' => { commands.entity(tile_ent).insert(NexusPortal); },

            // zone wall entrance
            'W' => { commands.entity(tile_ent).insert(Realm2ZoneWallEnter); },
            'ª' => { commands.entity(tile_ent).insert(Realm2ZoneWallEnter); },
            'Y' => { commands.entity(tile_ent).insert(Realm2ZoneWallEnter); },
            'r' => { commands.entity(tile_ent).insert(Realm2ZoneWallEnter); },

            // RaceType zone entrance
            '∑' => { commands.entity(tile_ent).insert(Realm2RaceType); },
            '†' => { commands.entity(tile_ent).insert(Realm2RaceType); },
            '©' => { commands.entity(tile_ent).insert(Realm2RaceType); },
            '˚' => { commands.entity(tile_ent).insert(Realm2RaceType); },

            // zone wall exit
            'Ù' => { commands.entity(tile_ent).insert(Realm2ZoneWallExit); },
            '˘' => { commands.entity(tile_ent).insert(Realm2ZoneWallExit); },
            '¿' => { commands.entity(tile_ent).insert(Realm2ZoneWallExit); },

            // battle
            // _ => { commands.entity(tile_ent).insert(WildSpawn); },
            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }

        },

        MapType::RealmDemon => match c {
            
            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // river walls
            '±' => { commands.entity(tile_ent).insert(TileCollider); },
            '§' => { commands.entity(tile_ent).insert(TileCollider); },
            '∞' => { commands.entity(tile_ent).insert(TileCollider); },
            '¡' => { commands.entity(tile_ent).insert(TileCollider); },
            '€' => { commands.entity(tile_ent).insert(TileCollider); },
            '¢' => { commands.entity(tile_ent).insert(TileCollider); },

            // nexus entrance
            'Ÿ' => { commands.entity(tile_ent).insert(NexusPortal); },

            // zone wall entrance
            'W' => { commands.entity(tile_ent).insert(Realm5ZoneWallEnter); },
            'ª' => { commands.entity(tile_ent).insert(Realm5ZoneWallEnter); },
            'Y' => { commands.entity(tile_ent).insert(Realm5ZoneWallEnter); },
            'r' => { commands.entity(tile_ent).insert(Realm5ZoneWallEnter); },

            // RaceType zone entrance
            '∑' => { commands.entity(tile_ent).insert(Realm5RaceType); },
            '†' => { commands.entity(tile_ent).insert(Realm5RaceType); },
            '©' => { commands.entity(tile_ent).insert(Realm5RaceType); },
            '˚' => { commands.entity(tile_ent).insert(Realm5RaceType); },

            // zone wall exit
            'Ù' => { commands.entity(tile_ent).insert(Realm5ZoneWallExit); },
            '˘' => { commands.entity(tile_ent).insert(Realm5ZoneWallExit); },
            '¿' => { commands.entity(tile_ent).insert(Realm5ZoneWallExit); },

            // battle
            // _ => { commands.entity(tile_ent).insert(WildSpawn); },
            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDragon => match c {
            
            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // river walls
            '±' => { commands.entity(tile_ent).insert(TileCollider); },
            '§' => { commands.entity(tile_ent).insert(TileCollider); },
            '∞' => { commands.entity(tile_ent).insert(TileCollider); },
            '¡' => { commands.entity(tile_ent).insert(TileCollider); },
            '€' => { commands.entity(tile_ent).insert(TileCollider); },
            '¢' => { commands.entity(tile_ent).insert(TileCollider); },

            // nexus entrance
            'Ÿ' => { commands.entity(tile_ent).insert(NexusPortal); },

            // zone wall entrance
            'W' => { commands.entity(tile_ent).insert(Realm8ZoneWallEnter); },
            'ª' => { commands.entity(tile_ent).insert(Realm8ZoneWallEnter); },
            'Y' => { commands.entity(tile_ent).insert(Realm8ZoneWallEnter); },
            'r' => { commands.entity(tile_ent).insert(Realm8ZoneWallEnter); },

            // RaceType zone entrance
            '∑' => { commands.entity(tile_ent).insert(Realm8RaceType); },
            '†' => { commands.entity(tile_ent).insert(Realm8RaceType); },
            '©' => { commands.entity(tile_ent).insert(Realm8RaceType); },
            '˚' => { commands.entity(tile_ent).insert(Realm8RaceType); },

            // zone wall exit
            'Ù' => { commands.entity(tile_ent).insert(Realm8ZoneWallExit); },
            '˘' => { commands.entity(tile_ent).insert(Realm8ZoneWallExit); },
            '¿' => { commands.entity(tile_ent).insert(Realm8ZoneWallExit); },

            // battle
            // _ => { commands.entity(tile_ent).insert(WildSpawn); },
            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }

        },

        MapType::RealmElemental => match c {
            
            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // river walls
            '±' => { commands.entity(tile_ent).insert(TileCollider); },
            '§' => { commands.entity(tile_ent).insert(TileCollider); },
            '∞' => { commands.entity(tile_ent).insert(TileCollider); },
            '¡' => { commands.entity(tile_ent).insert(TileCollider); },
            '€' => { commands.entity(tile_ent).insert(TileCollider); },
            '¢' => { commands.entity(tile_ent).insert(TileCollider); },

            // nexus entrance
            'Ÿ' => { commands.entity(tile_ent).insert(NexusPortal); },

            // zone wall entrance
            'W' => { commands.entity(tile_ent).insert(Realm4ZoneWallEnter); },
            'ª' => { commands.entity(tile_ent).insert(Realm4ZoneWallEnter); },
            'Y' => { commands.entity(tile_ent).insert(Realm4ZoneWallEnter); },
            'r' => { commands.entity(tile_ent).insert(Realm4ZoneWallEnter); },

            // RaceType zone entrance
            '∑' => { commands.entity(tile_ent).insert(Realm4RaceType); },
            '†' => { commands.entity(tile_ent).insert(Realm4RaceType); },
            '©' => { commands.entity(tile_ent).insert(Realm4RaceType); },
            '˚' => { commands.entity(tile_ent).insert(Realm4RaceType); },

            // zone wall exit
            'Ù' => { commands.entity(tile_ent).insert(Realm4ZoneWallExit); },
            '˘' => { commands.entity(tile_ent).insert(Realm4ZoneWallExit); },
            '¿' => { commands.entity(tile_ent).insert(Realm4ZoneWallExit); },

            // battle
            // _ => { commands.entity(tile_ent).insert(WildSpawn); },
            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }

        },

        MapType::RealmHumanoid => match c {
            
            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // river walls
            '±' => { commands.entity(tile_ent).insert(TileCollider); },
            '§' => { commands.entity(tile_ent).insert(TileCollider); },
            '∞' => { commands.entity(tile_ent).insert(TileCollider); },
            '¡' => { commands.entity(tile_ent).insert(TileCollider); },
            '€' => { commands.entity(tile_ent).insert(TileCollider); },
            '¢' => { commands.entity(tile_ent).insert(TileCollider); },

            // nexus entrance
            'Ÿ' => { commands.entity(tile_ent).insert(NexusPortal); },

            // zone wall entrance
            'W' => { commands.entity(tile_ent).insert(Realm6ZoneWallEnter); },
            'ª' => { commands.entity(tile_ent).insert(Realm6ZoneWallEnter); },
            'Y' => { commands.entity(tile_ent).insert(Realm6ZoneWallEnter); },
            'r' => { commands.entity(tile_ent).insert(Realm6ZoneWallEnter); },

            // RaceType zone entrance
            '∑' => { commands.entity(tile_ent).insert(Realm6RaceType); },
            '†' => { commands.entity(tile_ent).insert(Realm6RaceType); },
            '©' => { commands.entity(tile_ent).insert(Realm6RaceType); },
            '˚' => { commands.entity(tile_ent).insert(Realm6RaceType); },

            // zone wall exit
            'Ù' => { commands.entity(tile_ent).insert(Realm6ZoneWallExit); },
            '˘' => { commands.entity(tile_ent).insert(Realm6ZoneWallExit); },
            '¿' => { commands.entity(tile_ent).insert(Realm6ZoneWallExit); },

            // battle
            // _ => { commands.entity(tile_ent).insert(WildSpawn); },
            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }

        },

        MapType::RealmUndead => match c {
            
            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // river walls
            '±' => { commands.entity(tile_ent).insert(TileCollider); },
            '§' => { commands.entity(tile_ent).insert(TileCollider); },
            '∞' => { commands.entity(tile_ent).insert(TileCollider); },
            '¡' => { commands.entity(tile_ent).insert(TileCollider); },
            '€' => { commands.entity(tile_ent).insert(TileCollider); },
            '¢' => { commands.entity(tile_ent).insert(TileCollider); },

            // nexus entrance
            'Ÿ' => { commands.entity(tile_ent).insert(NexusPortal); },

            // zone wall entrance
            'W' => { commands.entity(tile_ent).insert(Realm7ZoneWallEnter); },
            'ª' => { commands.entity(tile_ent).insert(Realm7ZoneWallEnter); },
            'Y' => { commands.entity(tile_ent).insert(Realm7ZoneWallEnter); },
            'r' => { commands.entity(tile_ent).insert(Realm7ZoneWallEnter); },

            // RaceType zone entrance
            '∑' => { commands.entity(tile_ent).insert(Realm7RaceType); },
            '†' => { commands.entity(tile_ent).insert(Realm7RaceType); },
            '©' => { commands.entity(tile_ent).insert(Realm7RaceType); },
            '˚' => { commands.entity(tile_ent).insert(Realm7RaceType); },

            // zone wall exit
            'Ù' => { commands.entity(tile_ent).insert(Realm7ZoneWallExit); },
            '˘' => { commands.entity(tile_ent).insert(Realm7ZoneWallExit); },
            '¿' => { commands.entity(tile_ent).insert(Realm7ZoneWallExit); },

            // battle
            // _ => { commands.entity(tile_ent).insert(WildSpawn); },
            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }

        },



        // ----------------------------
        // --- Race Zones: Training Arena 
        // ----------------------------

        MapType::TrainingArenaFloor1 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(TrainingArenaFloor1NextFloor); },
            'P' => { commands.entity(tile_ent).insert(TrainingArenaFloor1Exit); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::TrainingArenaFloor2 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(TrainingArenaFloor2NextFloor); },
            'P' => { commands.entity(tile_ent).insert(TrainingArenaFloor2PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::TrainingArenaFloor3 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(TrainingArenaFloor3NextFloor); },
            'P' => { commands.entity(tile_ent).insert(TrainingArenaFloor3PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::TrainingArenaFloor4 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(TrainingArenaFloor4NextFloor); },
            'P' => { commands.entity(tile_ent).insert(TrainingArenaFloor5ExitToRealm); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::TrainingArenaFloor5 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(TrainingArenaFloor5ExitToRealm); },
            'P' => { commands.entity(tile_ent).insert(TrainingArenaFloor5PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        // ----------------------------
        // --- Race Zones: Beast
        // ----------------------------

        MapType::RealmBeastFloor1 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm1Floor1NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm1Floor1Exit); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmBeastFloor2 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm1Floor2NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm1Floor2PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmBeastFloor3 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm1Floor3NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm1Floor3PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmBeastFloor4 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm1Floor4NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm1Floor4PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmBeastFloor5 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm1Floor5NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm1Floor5PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmBeastFloor6 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm1Floor6NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm1Floor6PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmBeastFloor7 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm1Floor7NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm1Floor7PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmBeastFloor8 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm1Floor8NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm1Floor8PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmBeastFloor9 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm1Floor9NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm1Floor9PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmBeastFloor10 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm1Floor10ExitToNextRealm); },
            'P' => { commands.entity(tile_ent).insert(Realm1Floor10PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },



        // ----------------------------
        // --- Race Zones: Dark
        // ----------------------------

        MapType::RealmDarkFloor1 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm2Floor1NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm2Floor1Exit); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDarkFloor2 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm2Floor2NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm2Floor2PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDarkFloor3 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm2Floor3NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm2Floor3PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDarkFloor4 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm2Floor4NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm2Floor4PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDarkFloor5 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm2Floor5NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm2Floor5PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDarkFloor6 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm2Floor6NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm2Floor6PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDarkFloor7 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm2Floor7NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm2Floor7PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDarkFloor8 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm2Floor8NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm2Floor8PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDarkFloor9 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm2Floor9NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm2Floor9PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDarkFloor10 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm2Floor10ExitToNextRealm); },
            'P' => { commands.entity(tile_ent).insert(Realm2Floor10PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },


        // ----------------------------
        // --- Race Zones: Aquatic
        // ----------------------------

        MapType::RealmAquaticFloor1 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm3Floor1NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm3Floor1Exit); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmAquaticFloor2 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm3Floor2NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm3Floor2PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmAquaticFloor3 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm3Floor3NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm3Floor3PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmAquaticFloor4 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm3Floor4NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm3Floor4PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmAquaticFloor5 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm3Floor5NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm3Floor5PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmAquaticFloor6 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm3Floor6NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm3Floor6PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmAquaticFloor7 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm3Floor7NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm3Floor7PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmAquaticFloor8 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm3Floor8NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm3Floor8PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmAquaticFloor9 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm3Floor9NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm3Floor9PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmAquaticFloor10 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm3Floor10ExitToNextRealm); },
            'P' => { commands.entity(tile_ent).insert(Realm3Floor10PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },


        // ----------------------------
        // --- Race Zones: Elemental
        // ----------------------------

        MapType::RealmElementalFloor1 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm4Floor1NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm4Floor1Exit); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmElementalFloor2 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm4Floor2NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm4Floor2PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmElementalFloor3 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm4Floor3NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm4Floor3PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmElementalFloor4 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm4Floor4NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm4Floor4PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmElementalFloor5 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm4Floor5NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm4Floor5PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmElementalFloor6 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm4Floor6NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm4Floor6PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmElementalFloor7 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm4Floor7NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm4Floor7PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmElementalFloor8 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm4Floor8NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm4Floor8PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmElementalFloor9 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm4Floor9NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm4Floor9PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmElementalFloor10 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm4Floor10ExitToNextRealm); },
            'P' => { commands.entity(tile_ent).insert(Realm4Floor10PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },


        // ----------------------------
        // --- Race Zones: Demon
        // ----------------------------

        MapType::RealmDemonFloor1 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm5Floor1NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm5Floor1Exit); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDemonFloor2 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm5Floor2NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm5Floor2PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDemonFloor3 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm5Floor3NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm5Floor3PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDemonFloor4 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm5Floor4NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm5Floor4PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDemonFloor5 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm5Floor5NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm5Floor5PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDemonFloor6 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm5Floor6NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm5Floor6PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDemonFloor7 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm5Floor7NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm5Floor7PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDemonFloor8 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm5Floor8NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm5Floor8PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDemonFloor9 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm5Floor9NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm5Floor9PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDemonFloor10 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm5Floor10ExitToNextRealm); },
            'P' => { commands.entity(tile_ent).insert(Realm5Floor10PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },



        // ----------------------------
        // --- Race Zones: Humanoid
        // ----------------------------

        MapType::RealmHumanoidFloor1 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm6Floor1NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm6Floor1Exit); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmHumanoidFloor2 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm6Floor2NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm6Floor2PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmHumanoidFloor3 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm6Floor3NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm6Floor3PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmHumanoidFloor4 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm6Floor4NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm6Floor4PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmHumanoidFloor5 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm6Floor5NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm6Floor5PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmHumanoidFloor6 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm6Floor6NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm6Floor6PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmHumanoidFloor7 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm6Floor7NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm6Floor7PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmHumanoidFloor8 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm6Floor8NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm6Floor8PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmHumanoidFloor9 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm6Floor9NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm6Floor9PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmHumanoidFloor10 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm6Floor10ExitToNextRealm); },
            'P' => { commands.entity(tile_ent).insert(Realm6Floor10PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },
        
        

        // ----------------------------
        // --- Race Zones: Undead
        // ----------------------------

        MapType::RealmUndeadFloor1 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm7Floor1NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm7Floor1Exit); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmUndeadFloor2 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm7Floor2NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm7Floor2PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmUndeadFloor3 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm7Floor3NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm7Floor3PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmUndeadFloor4 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm7Floor4NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm7Floor4PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmUndeadFloor5 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm7Floor5NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm7Floor5PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmUndeadFloor6 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm7Floor6NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm7Floor6PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmUndeadFloor7 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm7Floor7NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm7Floor7PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmUndeadFloor8 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm7Floor8NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm7Floor8PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmUndeadFloor9 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm7Floor9NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm7Floor9PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmUndeadFloor10 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm7Floor10ExitToNextRealm); },
            'P' => { commands.entity(tile_ent).insert(Realm7Floor10PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        
        
        // ----------------------------
        // --- Race Zones: Dragon
        // ----------------------------

        MapType::RealmDragonFloor1 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm8Floor1NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm8Floor1Exit); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDragonFloor2 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm8Floor2NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm8Floor2PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDragonFloor3 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm8Floor3NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm8Floor3PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDragonFloor4 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm8Floor4NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm8Floor4PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDragonFloor5 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm8Floor5NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm8Floor5PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDragonFloor6 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm8Floor6NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm8Floor6PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDragonFloor7 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm8Floor7NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm8Floor7PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDragonFloor8 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm8Floor8NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm8Floor8PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDragonFloor9 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm8Floor9NextFloor); },
            'P' => { commands.entity(tile_ent).insert(Realm8Floor9PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },

        MapType::RealmDragonFloor10 => match c {

            // stone wall
            '#' => { commands.entity(tile_ent).insert(TileCollider); },

            // floors
            'N' => { commands.entity(tile_ent).insert(Realm8Floor10ExitToNextRealm); },
            'P' => { commands.entity(tile_ent).insert(Realm8Floor10PreviousFloor); },

            _ => { commands.entity(tile_ent).insert(NotInteractiveTile); }
        },
    }

    tile_ent
}
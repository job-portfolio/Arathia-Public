
use bevy::prelude::*;
use bevy::sprite::collide_aabb::collide;

use crate::arathia::GameState;

use crate::ui::ui_constants::*;

use crate::world::logic::load_map::Realm0TrainingArena; 
use crate::world::logic::load_map::Realm1Beast; 
use crate::world::logic::load_map::Realm2Dark;
use crate::world::logic::load_map::Realm3Aquatic;
use crate::world::logic::load_map::Realm4Elemental;
use crate::world::logic::load_map::Realm5Demon;
use crate::world::logic::load_map::Realm6Humanoid;
use crate::world::logic::load_map::Realm7Undead;
use crate::world::logic::load_map::Realm8Dragon;

use crate::ui_player::Player;

use crate::generators::creature_generator::SoulType;
use crate::world::logic::load_map::ZoneEnterType;


use crate::OVERWORLD_ZONE;
use crate::ENTERING_REALM;





pub fn realm_0_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm0TrainingArena), Without<Player>>,
    mut game_state: ResMut<State<GameState>>,
) {
    let (player, player_transform) = player_query.single_mut();
    if !player.active {
        return;
    }

    for (door_trans, _door) in wall_query.iter() {

        let collision = collide(
            player_transform.translation,
            Vec2::splat(TILE_SIZE * player.hitbox_size),
            door_trans.translation,
            Vec2::splat(TILE_SIZE),
        );

        if collision.is_some() {

            // set ENTERING_REALM to ENTRANCE
            unsafe {
                if ENTERING_REALM != ZoneEnterType::Enter {
                    ENTERING_REALM = ZoneEnterType::Enter;
                }
            }

            // set GameState to RealmBeast
            if game_state.current().clone() != GameState::TrainingArena {
                game_state.set(GameState::TrainingArena).expect("Overlay Button System failed to change state to TrainingArena");
            }
        }
    }
}

pub fn realm_1_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm1Beast), Without<Player>>,
    mut game_state: ResMut<State<GameState>>,
) {
    let (player, player_transform) = player_query.single_mut();
    if !player.active {
        return;
    }

    for (door_trans, _door) in wall_query.iter() {

        let collision = collide(
            player_transform.translation,
            Vec2::splat(TILE_SIZE * player.hitbox_size),
            door_trans.translation,
            Vec2::splat(TILE_SIZE),
        );

        if collision.is_some() {

            // set ENTERING_REALM to Nexus
            unsafe {
                if ENTERING_REALM != ZoneEnterType::Nexus {
                    ENTERING_REALM = ZoneEnterType::Nexus;
                }
            }

            // set GameState to RealmBeast
            if game_state.current().clone() != GameState::RealmBeast {
                game_state.set(GameState::RealmBeast).expect("Overlay Button System failed to change state to Beast");

                // overworld zone to Beast
                unsafe {
                    OVERWORLD_ZONE = SoulType::Beast;

                    println!("GameState changed to RealmBeast and OVERWORLD_ZONE changed to {:?}", OVERWORLD_ZONE);
                }
            }
        }
    }
}


pub fn realm_2_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm2Dark), Without<Player>>,
    mut game_state: ResMut<State<GameState>>,
) {
    let (player, player_transform) = player_query.single_mut();
    if !player.active {
        return;
    }

    for (door_trans, _door) in wall_query.iter() {

        let collision = collide(
            player_transform.translation,
            Vec2::splat(TILE_SIZE * player.hitbox_size),
            door_trans.translation,
            Vec2::splat(TILE_SIZE),
        );

        if collision.is_some() {

            // set ENTERING_REALM to Nexus
            unsafe {
                if ENTERING_REALM != ZoneEnterType::Nexus {
                    ENTERING_REALM = ZoneEnterType::Nexus;
                }
            }

            // set GameState to RealmDark
            if game_state.current().clone() != GameState::RealmDark {
                game_state.set(GameState::RealmDark).expect("Overlay Button System failed to change state to Dark");

                // overworld zone to Dark
                unsafe {
                    OVERWORLD_ZONE = SoulType::Dark;

                    println!("GameState changed to RealmDark and OVERWORLD_ZONE changed to {:?}", OVERWORLD_ZONE);
                }
            }
        }
    }
}


pub fn realm_3_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm3Aquatic), Without<Player>>,
    mut game_state: ResMut<State<GameState>>,
) {
    let (player, player_transform) = player_query.single_mut();
    if !player.active {
        return;
    }

    for (door_trans, _door) in wall_query.iter() {

        let collision = collide(
            player_transform.translation,
            Vec2::splat(TILE_SIZE * player.hitbox_size),
            door_trans.translation,
            Vec2::splat(TILE_SIZE),
        );

        if collision.is_some() {

            // set ENTERING_REALM to Nexus
            unsafe {
                if ENTERING_REALM != ZoneEnterType::Nexus {
                    ENTERING_REALM = ZoneEnterType::Nexus;
                }
            }

            // set GameState to RealmAquatic
            if game_state.current().clone() != GameState::RealmAquatic {
                game_state.set(GameState::RealmAquatic).expect("Overlay Button System failed to change state to Aquatic");

                // overworld zone to Aquatic
                unsafe {
                    OVERWORLD_ZONE = SoulType::Aquatic;

                    println!("GameState changed to RealmAquatic and OVERWORLD_ZONE changed to {:?}", OVERWORLD_ZONE);
                }
            }
        }
    }
}


pub fn realm_4_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm4Elemental), Without<Player>>,
    mut game_state: ResMut<State<GameState>>,
) {
    let (player, player_transform) = player_query.single_mut();
    if !player.active {
        return;
    }

    for (door_trans, _door) in wall_query.iter() {

        let collision = collide(
            player_transform.translation,
            Vec2::splat(TILE_SIZE * player.hitbox_size),
            door_trans.translation,
            Vec2::splat(TILE_SIZE),
        );

        if collision.is_some() {

            // set ENTERING_REALM to Nexus
            unsafe {
                if ENTERING_REALM != ZoneEnterType::Nexus {
                    ENTERING_REALM = ZoneEnterType::Nexus;
                }
            }

            // set GameState to RealmElemental
            if game_state.current().clone() != GameState::RealmElemental {
                game_state.set(GameState::RealmElemental).expect("Overlay Button System failed to change state to Elemental");

                // overworld zone to Elemental
                unsafe {
                    OVERWORLD_ZONE = SoulType::Elemental;

                    println!("GameState changed to RealmElemental and OVERWORLD_ZONE changed to {:?}", OVERWORLD_ZONE);
                }
            }
        }
    }
}


pub fn realm_5_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm5Demon), Without<Player>>,
    mut game_state: ResMut<State<GameState>>,
) {
    let (player, player_transform) = player_query.single_mut();
    if !player.active {
        return;
    }

    for (door_trans, _door) in wall_query.iter() {

        let collision = collide(
            player_transform.translation,
            Vec2::splat(TILE_SIZE * player.hitbox_size),
            door_trans.translation,
            Vec2::splat(TILE_SIZE),
        );

        if collision.is_some() {

            // set ENTERING_REALM to Nexus
            unsafe {
                if ENTERING_REALM != ZoneEnterType::Nexus {
                    ENTERING_REALM = ZoneEnterType::Nexus;
                }
            }

            // set GameState to RealmDemon
            if game_state.current().clone() != GameState::RealmDemon {
                game_state.set(GameState::RealmDemon).expect("Overlay Button System failed to change state to Demon");

                // overworld zone to Demon
                unsafe {
                    OVERWORLD_ZONE = SoulType::Demon;

                    println!("GameState changed to RealmDemon and OVERWORLD_ZONE changed to {:?}", OVERWORLD_ZONE);
                }
            }
        }
    }
}


pub fn realm_6_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm6Humanoid), Without<Player>>,
    mut game_state: ResMut<State<GameState>>,
) {
    let (player, player_transform) = player_query.single_mut();
    if !player.active {
        return;
    }

    for (door_trans, _door) in wall_query.iter() {

        let collision = collide(
            player_transform.translation,
            Vec2::splat(TILE_SIZE * player.hitbox_size),
            door_trans.translation,
            Vec2::splat(TILE_SIZE),
        );

        if collision.is_some() {

            // set ENTERING_REALM to Nexus
            unsafe {
                if ENTERING_REALM != ZoneEnterType::Nexus {
                    ENTERING_REALM = ZoneEnterType::Nexus;
                }
            }

            // set GameState to RealmHumanoid
            if game_state.current().clone() != GameState::RealmHumanoid {
                game_state.set(GameState::RealmHumanoid).expect("Overlay Button System failed to change state to Humanoid");

                // overworld zone to Humanoid
                unsafe {
                    OVERWORLD_ZONE = SoulType::Humanoid;

                    println!("GameState changed to RealmHumanoid and OVERWORLD_ZONE changed to {:?}", OVERWORLD_ZONE);
                }
            }
        }
    }
}


pub fn realm_7_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm7Undead), Without<Player>>,
    mut game_state: ResMut<State<GameState>>,
) {
    let (player, player_transform) = player_query.single_mut();
    if !player.active {
        return;
    }

    for (door_trans, _door) in wall_query.iter() {

        let collision = collide(
            player_transform.translation,
            Vec2::splat(TILE_SIZE * player.hitbox_size),
            door_trans.translation,
            Vec2::splat(TILE_SIZE),
        );

        if collision.is_some() {

            // set ENTERING_REALM to Nexus
            unsafe {
                if ENTERING_REALM != ZoneEnterType::Nexus {
                    ENTERING_REALM = ZoneEnterType::Nexus;
                }
            }

            // set GameState to RealmUndead
            if game_state.current().clone() != GameState::RealmUndead {
                game_state.set(GameState::RealmUndead).expect("Overlay Button System failed to change state to Undead");

                // overworld zone to Undead
                unsafe {
                    OVERWORLD_ZONE = SoulType::Undead;

                    println!("GameState changed to RealmUndead and OVERWORLD_ZONE changed to {:?}", OVERWORLD_ZONE);
                }
            }
        }
    }
}


pub fn realm_8_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm8Dragon), Without<Player>>,
    mut game_state: ResMut<State<GameState>>,
) {
    let (player, player_transform) = player_query.single_mut();
    if !player.active {
        return;
    }

    for (door_trans, _door) in wall_query.iter() {

        let collision = collide(
            player_transform.translation,
            Vec2::splat(TILE_SIZE * player.hitbox_size),
            door_trans.translation,
            Vec2::splat(TILE_SIZE),
        );

        if collision.is_some() {

            // set ENTERING_REALM to Nexus
            unsafe {
                if ENTERING_REALM != ZoneEnterType::Nexus {
                    ENTERING_REALM = ZoneEnterType::Nexus;
                }
            }

            // set GameState to RealmDragon
            if game_state.current().clone() != GameState::RealmDragon {
                game_state.set(GameState::RealmDragon).expect("Overlay Button System failed to change state to Dragon");

                // overworld zone to Dragon
                unsafe {
                    OVERWORLD_ZONE = SoulType::Dragon;

                    println!("GameState changed to RealmDragon and OVERWORLD_ZONE changed to {:?}", OVERWORLD_ZONE);
                }
            }
        }
    }
}
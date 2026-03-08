
use bevy::prelude::*;
use bevy::sprite::collide_aabb::collide;

use crate::arathia::GameState;

use crate::ui::ui_constants::*;

use crate::world::logic::load_map::Realm4RaceType;
use crate::world::logic::load_map::Realm4ZoneWallEnter;
use crate::world::logic::load_map::Realm4ZoneWallExit;


use crate::ui_player::Player;

use crate::world::logic::load_map::ZoneEnterType;

use crate::ENTERING_REALM;







// --------------------------------
// -- RaceType
// --------------------------------


pub fn race_type_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm4RaceType), Without<Player>>,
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

            // set GameState to RealmElementalFloor1
            if game_state.current().clone() != GameState::RealmElementalFloor1 {
                game_state.set(GameState::RealmElementalFloor1).expect("race_type_collision failed to change state to RealmElementalFloor1");
            }
        }
    }
}


// --------------------------------
// -- WALL ZONE
// --------------------------------


pub fn wall_zone_enter_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm4ZoneWallEnter), Without<Player>>,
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

            // set ENTERING_REALM to Enter
            unsafe {
                if ENTERING_REALM != ZoneEnterType::Enter {
                    ENTERING_REALM = ZoneEnterType::Enter;
                }
            }

            // set GameState to RealmDemon
            if game_state.current().clone() != GameState::RealmDemon {
                game_state.set(GameState::RealmDemon).expect("wall_zone_enter_collision failed to change state to RealmDemon");
            }
        }
    }
}


pub fn wall_zone_exit_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm4ZoneWallExit), Without<Player>>,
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

            // set ENTERING_REALM to Exit
            unsafe {
                if ENTERING_REALM != ZoneEnterType::ExitFromWallZone {
                    ENTERING_REALM = ZoneEnterType::ExitFromWallZone;
                }
            }

            // set GameState to RealmAquatic
            if game_state.current().clone() != GameState::RealmAquatic {
                game_state.set(GameState::RealmAquatic).expect("wall_zone_exit_collision failed to change state to RealmAquatic");
            }
        }
    }
}
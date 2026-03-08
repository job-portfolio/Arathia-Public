
use bevy::prelude::*;
use bevy::sprite::collide_aabb::collide;

use crate::arathia::GameState;

use crate::ui::ui_constants::*;

use crate::world::logic::load_map::Realm8RaceType;
use crate::world::logic::load_map::Realm8ZoneWallEnter;
use crate::world::logic::load_map::Realm8ZoneWallExit;


use crate::ui_player::Player;

use crate::world::logic::load_map::ZoneEnterType;

use crate::ENTERING_REALM;






// --------------------------------
// -- RaceType
// --------------------------------


pub fn race_type_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm8RaceType), Without<Player>>,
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

            // set GameState to RealmDragonFloor1
            if game_state.current().clone() != GameState::RealmDragonFloor1 {
                game_state.set(GameState::RealmDragonFloor1).expect("race_type_collision failed to change state to RealmDragonFloor1");
            }
        }
    }
}


// --------------------------------
// -- WALL ZONE
// --------------------------------


pub fn wall_zone_enter_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm8ZoneWallEnter), Without<Player>>,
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

            // set GameState to RealmBeast
            if game_state.current().clone() != GameState::RealmBeast {
                game_state.set(GameState::RealmBeast).expect("wall_zone_enter_collision failed to change state to RealmBeast");
            }
        }
    }
}


pub fn wall_zone_exit_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm8ZoneWallExit), Without<Player>>,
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

            // set GameState to RealmUndead
            if game_state.current().clone() != GameState::RealmUndead {
                game_state.set(GameState::RealmUndead).expect("wall_zone_exit_collision failed to change state to RealmUndead");
            }
        }
    }
}
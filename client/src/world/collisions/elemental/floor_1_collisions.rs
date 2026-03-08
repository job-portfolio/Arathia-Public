
use bevy::prelude::*;
use bevy::sprite::collide_aabb::collide;

use crate::arathia::GameState;

use crate::ui::ui_constants::*;

use crate::world::logic::load_map::Realm4Floor1NextFloor;
use crate::world::logic::load_map::Realm4Floor1Exit;


use crate::ui_player::Player;

use crate::world::logic::load_map::ZoneEnterType;

use crate::ENTERING_REALM;





// --------------------------------
// -- Next Floor
// --------------------------------


pub fn next_floor_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm4Floor1NextFloor), Without<Player>>,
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

            // set GameState to RealmElementalFloor2
            if game_state.current().clone() != GameState::RealmElementalFloor2 {
                game_state.set(GameState::RealmElementalFloor2).expect("race_type_collision failed to change state to RealmElementalFloor2");
            }
        }
    }
}


// --------------------------------
// -- Previous Floor
// --------------------------------


pub fn race_zone_exit_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm4Floor1Exit), Without<Player>>,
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
                if ENTERING_REALM != ZoneEnterType::ExitFromRaceTypeZone {
                    ENTERING_REALM = ZoneEnterType::ExitFromRaceTypeZone;
                }
            }

            // set GameState to RealmElemental
            if game_state.current().clone() != GameState::RealmElemental {
                game_state.set(GameState::RealmElemental).expect("wall_zone_enter_collision failed to change state to RealmElemental");
            }
        }
    }
}
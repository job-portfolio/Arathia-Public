
use bevy::prelude::*;
use bevy::sprite::collide_aabb::collide;

use crate::arathia::GameState;

use crate::ui::ui_constants::*;

use crate::world::logic::load_map::Realm4Floor10ExitToNextRealm;
use crate::world::logic::load_map::Realm4Floor10PreviousFloor;


use crate::ui_player::Player;

use crate::world::logic::load_map::ZoneEnterType;

use crate::ENTERING_REALM;





// --------------------------------
// -- Next Floor
// --------------------------------


pub fn exit_to_next_realm_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm4Floor10ExitToNextRealm), Without<Player>>,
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
                game_state.set(GameState::RealmElemental).expect("next_floor_collision failed to change state to RealmElemental");
            }
        }
    }
}


// --------------------------------
// -- Previous Floor
// --------------------------------


pub fn previous_floor_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm4Floor10PreviousFloor), Without<Player>>,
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

            // set GameState to RealmElementalFloor9
            if game_state.current().clone() != GameState::RealmElementalFloor9 {
                game_state.set(GameState::RealmElementalFloor9).expect("race_zone_exit_collision failed to change state to RealmElementalFloor9");
            }
        }
    }
}

use bevy::prelude::*;
use bevy::sprite::collide_aabb::collide;

use crate::arathia::GameState;

use crate::ui::ui_constants::*;

use crate::world::logic::load_map::Realm7Floor9NextFloor;
use crate::world::logic::load_map::Realm7Floor9PreviousFloor;


use crate::ui_player::Player;

use crate::world::logic::load_map::ZoneEnterType;

use crate::ENTERING_REALM;





// --------------------------------
// -- Next Floor
// --------------------------------


pub fn next_floor_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm7Floor9NextFloor), Without<Player>>,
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

            // set GameState to RealmUndeadFloor8
            if game_state.current().clone() != GameState::RealmUndeadFloor8 {
                game_state.set(GameState::RealmUndeadFloor8).expect("next_floor_collision failed to change state to RealmUndeadFloor8");
            }
        }
    }
}


// --------------------------------
// -- Previous Floor
// --------------------------------


pub fn previous_floor_collision(
    mut player_query: Query<(&mut Player, &Transform)>,
    wall_query: Query<(&Transform, &Realm7Floor9PreviousFloor), Without<Player>>,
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

            // set GameState to RealmUndeadFloor10
            if game_state.current().clone() != GameState::RealmUndeadFloor10 {
                game_state.set(GameState::RealmUndeadFloor10).expect("race_zone_exit_collision failed to change state to RealmUndeadFloor10");
            }
        }
    }
}
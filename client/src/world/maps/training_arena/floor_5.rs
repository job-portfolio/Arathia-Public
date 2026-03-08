
use bevy::prelude::*;

use crate::arathia::GameState;

use crate::world::logic::load_map;
use crate::world::logic::load_map::MapType;
use crate::world::logic::despawn_map;

use crate::world::collisions::training_arena::floor_5_collisions;

use crate::ui_player::Player;






pub struct Realm0Floor5Plugin;

impl Plugin for Realm0Floor5Plugin {
    fn build(&self, app: &mut App) {

        app

            .add_system_set(
                SystemSet::on_enter(GameState::TrainingArenaFloor5)
                    .with_system(spawn_realm)
            )
            .add_system_set(
                SystemSet::on_update(GameState::TrainingArenaFloor5)
                    .with_system(floor_5_collisions::exit_to_next_realm_collision)
                    .with_system(floor_5_collisions::previous_floor_collision)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::TrainingArenaFloor5)
                    .with_system(despawn_map::despawn_map)
            )
            ;
    }
}


fn spawn_realm(
    commands: Commands, 
    asset_server: Res<AssetServer>,
    camera_query: Query<&mut Transform, (With<Camera>, Without<Player>)>,
    player_query: Query<(&mut Player, &mut Transform)>
) {

    load_map::load_map_v2(commands, &asset_server, MapType::TrainingArenaFloor5, camera_query, player_query);
}
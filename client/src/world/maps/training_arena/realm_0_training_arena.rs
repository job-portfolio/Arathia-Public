
use bevy::prelude::*;

use crate::arathia::GameState;

use crate::world::logic::load_map;
use crate::world::logic::load_map::MapType;
use crate::world::logic::despawn_map;

use crate::ui_player::Player;

use crate::world::collisions::training_arena::realm_0_collisions;



pub struct Realm0Plugin;

impl Plugin for Realm0Plugin {
    fn build(&self, app: &mut App) {

        app

            // --------------------------------
            // -- TRAINING ARENA
            // --------------------------------

            .add_system_set(
                SystemSet::on_enter(GameState::TrainingArena)
                    .with_system(spawn_realm)
            )
            .add_system_set(
                SystemSet::on_update(GameState::TrainingArena)
                    .with_system(realm_0_collisions::race_type_collision)
                    .with_system(realm_0_collisions::wall_zone_enter_collision)
                    .with_system(realm_0_collisions::wall_zone_exit_collision)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::TrainingArena)
                    .with_system(despawn_map::despawn_map)
            )
            ;
    }
}


// fn spawn_realm(commands: Commands, asset_server: Res<AssetServer>) {

//     load_map::load_map(commands, &asset_server, MapType::TrainingArena);
// }

fn spawn_realm(
    commands: Commands, 
    asset_server: Res<AssetServer>,
    camera_query: Query<&mut Transform, (With<Camera>, Without<Player>)>,
    player_query: Query<(&mut Player, &mut Transform)>
) {

    load_map::load_map_v2(commands, &asset_server, MapType::TrainingArena, camera_query, player_query);
}
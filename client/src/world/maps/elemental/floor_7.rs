
use bevy::prelude::*;

use crate::arathia::GameState;

use crate::world::logic::load_map;
use crate::world::logic::load_map::MapType;
use crate::world::logic::despawn_map;

use crate::world::collisions::elemental::floor_7_collisions;

use crate::ui_player::Player;






pub struct Realm4Floor7Plugin;

impl Plugin for Realm4Floor7Plugin {
    fn build(&self, app: &mut App) {

        app

            .add_system_set(
                SystemSet::on_enter(GameState::RealmElementalFloor7)
                    .with_system(spawn_realm)
            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmElementalFloor7)
                    .with_system(floor_7_collisions::next_floor_collision)
                    .with_system(floor_7_collisions::previous_floor_collision)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmElementalFloor7)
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

    load_map::load_map_v2(commands, &asset_server, MapType::RealmElementalFloor7, camera_query, player_query);
}
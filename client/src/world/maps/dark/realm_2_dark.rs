
use bevy::prelude::*;

use crate::arathia::GameState;

use crate::world::logic::load_map;
use crate::world::logic::load_map::MapType;
use crate::world::logic::despawn_map;

use crate::world::collisions::nexus::nexus_return_collision;
use crate::world::collisions::dark::realm_2_collisions;

use crate::generators::creature_generator::SoulType;

use crate::ui_player::Player;

use crate::OVERWORLD_ZONE;





pub struct Realm2Plugin;

impl Plugin for Realm2Plugin {
    fn build(&self, app: &mut App) {

        app
            .add_system_set(
                SystemSet::on_enter(GameState::RealmDark)
                    .with_system(spawn_realm)
                    .with_system(set_overworld_zone_to_dark)

            )
            .add_system_set(
                SystemSet::on_update(GameState::RealmDark)
                    .with_system(nexus_return_collision::nexus_portal_collision)
                    .with_system(realm_2_collisions::race_type_collision)
                    .with_system(realm_2_collisions::wall_zone_enter_collision)
                    .with_system(realm_2_collisions::wall_zone_exit_collision)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::RealmDark)
                    .with_system(despawn_map::despawn_map)
            )
            ;
    }
}


// fn spawn_realm(commands: Commands, asset_server: Res<AssetServer>) {

//     load_map::load_map(commands, &asset_server, MapType::RealmDark);
// }

fn spawn_realm(
    commands: Commands, 
    asset_server: Res<AssetServer>,
    camera_query: Query<&mut Transform, (With<Camera>, Without<Player>)>,
    player_query: Query<(&mut Player, &mut Transform)>
) {

    load_map::load_map_v2(commands, &asset_server, MapType::RealmDark, camera_query, player_query);
}


fn set_overworld_zone_to_dark() {
    
    // set overworld zone to Dark
    unsafe {
        if OVERWORLD_ZONE != SoulType::Dark {
            
            OVERWORLD_ZONE = SoulType::Dark;

            println!("OVERWORLD_ZONE changed to {:?}", OVERWORLD_ZONE);
        }
    }
}
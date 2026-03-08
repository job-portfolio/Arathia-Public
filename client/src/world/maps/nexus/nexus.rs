use bevy::prelude::*;

use crate::arathia::GameState;

use crate::world::logic::load_map;
use crate::world::logic::load_map::MapType;
use crate::world::logic::despawn_map;

use crate::ui_player::Player;




pub struct NexusPlugin;

impl Plugin for NexusPlugin {
    fn build(&self, app: &mut App) {

        println!("running nexus build...");

        app
            // .add_event::<ExitEvent>()
            // .add_system(load_exit)

            .add_system_set(
                SystemSet::on_enter(GameState::Nexus)
                    .with_system(spawn_realm)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::Nexus)
                    .with_system(despawn_map::despawn_map)
            )
            ;
    }
}


// fn spawn_nexus(commands: Commands, asset_server: Res<AssetServer>) {

//     load_map::load_map(commands, &asset_server, MapType::Nexus);
// }

fn spawn_realm(
    commands: Commands, 
    asset_server: Res<AssetServer>,
    camera_query: Query<&mut Transform, (With<Camera>, Without<Player>)>,
    player_query: Query<(&mut Player, &mut Transform)>
) {

    load_map::load_map_v2(commands, &asset_server, MapType::Nexus, camera_query, player_query);
}


// fn show_map(mut map_query: Query<&Children, With<Nexus>>, mut child_query: Query<&mut Visibility>) {
//     let children = map_query.single_mut();
//     for child in children.iter() {
//         if let Ok(mut child_visibility) = child_query.get_mut(*child) {
//             child_visibility.is_visible = true;
//         }
//     }
// }


// fn hide_map(mut map_query: Query<&Children, With<Nexus>>, mut child_query: Query<&mut Visibility>) {
//     let children = map_query.single_mut();
//     for child in children.iter() {
//         if let Ok(mut child_visibility) = child_query.get_mut(*child) {
//             child_visibility.is_visible = false;
//         }
//     }
// }


// fn load_exit(
//     mut commands: Commands,
//     graphics: Res<GraphicsHandles>,
//     map_query: Query<Entity, With<Map>>,
//     mut player_query: Query<(&mut Transform, &Player)>,
//     mut exit_event: EventReader<ExitEvent>,
// ) {
//     if let Some(event) = exit_event.iter().next() {
//         println!("Loading: {}", event.0.path);
//         //Unload current map
//         if !map_query.is_empty() {
//             let map = map_query.single();
//             commands.entity(map).despawn_recursive();
//         }
//         load_map(commands, graphics, Path::new(&event.0.path));
//         let (mut transform, _) = player_query.single_mut();
//         transform.translation.x = TILE_SIZE * event.0.new_x as f32;
//         transform.translation.y = -TILE_SIZE * event.0.new_y as f32;
//     }
// }


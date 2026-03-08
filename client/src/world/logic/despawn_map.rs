
use bevy::prelude::*;

use crate::world::logic::load_map::Map;

pub fn despawn_map(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<Map>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
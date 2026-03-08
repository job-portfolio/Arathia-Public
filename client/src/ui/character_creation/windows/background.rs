
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;





#[derive(Component, Inspectable)]
pub struct CharacterCreationBackgroundWindow;



// ---------------------------------------------------
// Function builds Character Creation background window

pub fn build_character_creation_background_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {

    commands
        .spawn_bundle(ButtonBundle {
            style: Style {
                size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                ..Default::default()
            },
            image: UiImage(asset_server.load("backgrounds/splash-background.png")),
            ..Default::default()
        })
        .insert(Name::new("CharacterCreationBackgroundWindow"))
        .insert(CharacterCreationBackgroundWindow)
        ;   
}

pub fn despawn_character_creation_background_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<CharacterCreationBackgroundWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}

use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::constants::battlegrounds;





#[derive(Component)]
pub struct BattleWindowBackground;





// ----------------------------------------------
// Function build Battle Background Window

pub fn build_background_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW), Val::Px(INVENTORY_PANEL_HEIGHT_NEW - 100.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("BattleWindowBackground"))
        .insert(BattleWindowBackground)


        .with_children(|parent| {

            // Fill background for battle window 
            parent 
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                        ..Default::default()
                    },
                    // image: UiImage(asset_server.load( get_random_battleground().as_str() )),
                    image: UiImage(asset_server.load( battlegrounds::get_battleground().as_str() )),

                    ..Default::default()
                });
            });
}

pub fn despawn_background_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<BattleWindowBackground>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
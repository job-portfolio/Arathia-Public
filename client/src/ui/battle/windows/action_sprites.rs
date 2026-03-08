
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;

use crate::ACTIVE_ACTION_SPRITES;







#[derive(Component)]
pub struct ActionSprites;









pub fn build_action_sprites_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    // println!("RUNNING: build_battle_window_spell_sprites");
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(0.0), Val::Px(0.0)),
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
        .insert(Name::new("ActionSprites"))
        .insert(ActionSprites )


        .with_children(|parent| {

            // Fill background for battle window 
            parent 
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .with_children(|parent| {

                    unsafe {
                        for active_effect in ACTIVE_ACTION_SPRITES.iter() {

                            if active_effect.positions.len() != 0 {
                                
                                let positions = active_effect.positions.clone();
                                
                                let pngs = active_effect.pngs.clone();

                                parent // SPELL EFFECT
                                    .spawn_bundle(buttons::construct_button_with_scaling(&asset_server, positions[0].x, positions[0].y, pngs[0].as_str(), 1.0))
                                ;
                            }
                        }
                    }
                })
                ;
        });    
}

pub fn despawn_action_sprites_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<ActionSprites>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
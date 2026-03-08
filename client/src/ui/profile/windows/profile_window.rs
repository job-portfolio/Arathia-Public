

use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;



#[derive(Component)]
pub struct ProfileWindow;

#[derive(Component)]
pub struct ProfileButtons( pub ProfileType );

#[derive(PartialEq, Copy, Clone)]
pub enum ProfileType {
    Player1,
    Player2,
}




// ----------------------------------------------
// Function builds Profile window

pub fn build_profile_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW - 555.0), Val::Px(CRAFTING_BUTTON_HEIGHT + 20.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT + INVENTORY_PANEL_HEIGHT_NEW - 60.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("ProfileWindow"))
        .insert(ProfileWindow)


        .with_children(|parent| {

            // Fill background of Options menu
            parent 
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                        ..Default::default()
                    },
                    color: Color::rgb(0.2, 0.2, 0.2).into(),
                    ..Default::default()
                })
                .with_children(|parent| {

                    let mut button_absolute_left = 5.0;
                    let button_absolute_bottom = 0.0 + 5.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size: f32 = 20.0;

                    
                    parent // PLAYER 1
                        .spawn_bundle(buttons::construct_button(&asset_server, button_absolute_left, button_absolute_bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PLAYER 1", &asset_server, font_size));
                        })
                        .insert(ProfileButtons(ProfileType::Player1))
                        ;
                    
                        button_absolute_left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // PLAYER 2
                        .spawn_bundle(buttons::construct_button(&asset_server, button_absolute_left, button_absolute_bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PLAYER 2", &asset_server, font_size));
                        })
                        .insert(ProfileButtons(ProfileType::Player2))
                        ;
                })
                ;
        });    
}

pub fn despawn_profile_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<ProfileWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
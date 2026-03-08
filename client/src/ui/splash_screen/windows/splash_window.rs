
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;


use crate::ui::ui_constants::*;

use crate::ui::components::buttons;




#[derive(Component, Inspectable)]
pub struct SplashWindow;

#[derive(Component)]
pub struct SplashButtons( pub SplashButtonType );

#[derive(PartialEq, Copy, Clone)]
pub enum SplashButtonType {
    NewGame,
    SavedGame,
    Exit,
}




// ----------------------------------------------
// Function builds Splash window

pub fn build_splash_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(SPLASH_SCREEN_WINDOW_WIDTH), Val::Px(SPLASH_SCREEN_WINDOW_HEIGHT)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(SPLASH_SCREEN_WINDOW_LEFT),
                    bottom: Val::Px(SPLASH_SCREEN_WINDOW_BOTTOM),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("SplashWindow"))
        .insert(SplashWindow)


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

                    let left = (SPLASH_SCREEN_WINDOW_WIDTH - SPLASH_SCREEN_BUTTON_WIDTH) / 2.0;
                    let mut bottom = SPLASH_SCREEN_WINDOW_HEIGHT - 250.0;
                    let width: f32 = SPLASH_SCREEN_BUTTON_WIDTH;
                    let height: f32 = SPLASH_SCREEN_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size = SPLASH_SCREEN_FONT_SIZE;

                    
                    parent // KEYBOARD BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("NEW GAME", &asset_server, font_size));
                        })
                        .insert(SplashButtons(SplashButtonType::NewGame))
                        ;
                    
                    bottom -= SPLASH_SCREEN_BUTTON_HEIGHT + SPLASH_SCREEN_VERTICAL_SPACER;
                    

                    
                    parent // HOTBAR BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("SAVED GAME", &asset_server, font_size));
                        })
                        .insert(SplashButtons(SplashButtonType::SavedGame))
                        ;
                    
                    bottom -= SPLASH_SCREEN_BUTTON_HEIGHT + SPLASH_SCREEN_VERTICAL_SPACER;
                    

                    
                    parent // MOUSE BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("EXIT", &asset_server, font_size));
                        })
                        .insert(SplashButtons(SplashButtonType::Exit))
                        ;
                    
                })
                ;
        });    
}


// ----------------------------------------------
// Function despawns Splash window

pub fn despawn_splash_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<SplashWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
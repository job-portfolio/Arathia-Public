
use bevy::prelude::*;

use crate::splash_screen::windows::splash_window::SplashWindow;









// ----------------------------------------------
// Function build splash background window

pub fn build_splash_background_window(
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
        .insert(Name::new("SplashWindow"))
        .insert(SplashWindow)
        ;   
}
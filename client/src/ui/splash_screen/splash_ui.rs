
use bevy::prelude::*;

use crate::arathia::GameState;

use crate::splash_screen::windows::splash_background_window;
use crate::splash_screen::windows::splash_window;

use crate::splash_screen::systems::splash_button_system;




pub struct SplashScreenPlugin;

impl Plugin for SplashScreenPlugin {
    fn build(&self, app: &mut App) {

        app

            .add_system_set(
                SystemSet::on_enter(GameState::SplashScreen)
                    .with_system(splash_background_window::build_splash_background_window.label("splash_order"))
                    .with_system(splash_window::build_splash_window.after("splash_order"))
            )

            .add_system_set(
                SystemSet::on_update(GameState::SplashScreen)
                    .with_system(splash_button_system::activate_splash_button_system)
            )

            .add_system_set(
                SystemSet::on_exit(GameState::SplashScreen)
                    .with_system(splash_window::despawn_splash_window)
            )
            ;
    }
}


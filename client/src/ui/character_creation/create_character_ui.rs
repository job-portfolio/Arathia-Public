
use bevy::prelude::*;

use crate::arathia::GameState;

use crate::background;
use crate::creation;
use crate::display_stats;
use crate::stat_alteration_system;
use crate::finish_button_system;




pub struct CharacterCreationPlugin;

impl Plugin for CharacterCreationPlugin {
    fn build(&self, app: &mut App) {

        app

            .add_system_set(
                SystemSet::on_enter(GameState::CharacterCreation)
                    .with_system(background::build_character_creation_background_window.label("character_creation_order"))
                    .with_system(creation::build_character_creation_window.after("character_creation_order"))
            )

            .add_system_set(
                SystemSet::on_update(GameState::CharacterCreation)
                    .with_system(display_stats::despawn_display_statistics_window.label("stat_order"))
                    .with_system(display_stats::build_display_statistics_window.after("stat_order"))
                    .with_system(stat_alteration_system::stat_alteration_button_system)
                    .with_system(finish_button_system::finish_character_creation_button_system)
            )

            .add_system_set(
                SystemSet::on_exit(GameState::CharacterCreation)
                    .with_system(creation::despawn_character_creation_window)
                    .with_system(background::despawn_character_creation_background_window)
                    .with_system(display_stats::despawn_display_statistics_window)
            )
            ;
    }
}

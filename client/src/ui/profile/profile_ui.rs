use bevy::prelude::*;
use bevy_stat_bars::*;

use crate::ui::profile::windows::profile_window;
use crate::ui::profile::windows::profile_statistics_window;
use crate::ui::profile::systems::profile_button_system;

use crate::ui::profile::windows::profile_bars_window::*;
use crate::ui::profile::windows::profile_bars_window;


use crate::arathia::GameState;


#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum ProfileState {
    Player1,
    Player2,
    None,
}



pub struct ProfilePlugin;

impl Plugin for ProfilePlugin {
    fn build(&self, app: &mut App) {
        app
            .add_state(ProfileState::None)

            .register_type::<WizardCharacter>()
            .register_type::<Experience>()
            .register_type::<Strength>()
            .register_type::<Intellect>()
            .register_type::<Dexterity>()
            .register_type::<MageryDamage>()
            .register_type::<MageryHealing>()
            .register_type::<Accuracy>()
            .register_type::<Blacksmith>()
            .register_type::<Alchemy>()
            // .register_type::<Spellcrafting>()
            // .register_type::<Runecarving>()

            .add_statbar_component_observer::<Experience>()
            .add_statbar_component_observer::<Strength>()
            .add_statbar_component_observer::<Intellect>()
            .add_statbar_component_observer::<Dexterity>()
            .add_statbar_component_observer::<MageryDamage>()
            .add_statbar_component_observer::<MageryHealing>()
            .add_statbar_component_observer::<Accuracy>()
            .add_statbar_component_observer::<Blacksmith>()
            .add_statbar_component_observer::<Alchemy>()
            // .add_statbar_component_observer::<Spellcrafting>()
            // .add_statbar_component_observer::<Runecarving>()


            .add_system_set(
                SystemSet::on_enter(GameState::Profile)
                    .with_system(profile_window::build_profile_window)
            )
            .add_system_set(
                SystemSet::on_update(GameState::Profile)
                    .with_system(profile_button_system::build_profile_button_system)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::Profile)
                    .with_system(profile_window::despawn_profile_window)
                    .with_system(reset_states_for_profile)
            )


            .add_system_set(
                SystemSet::on_enter(ProfileState::Player1)
                    .with_system(profile_statistics_window::build_profile_statistics_window)
                    .with_system(profile_bars_window::build_bars)
            )
            .add_system_set(
                SystemSet::on_exit(ProfileState::Player1)
                    .with_system(profile_statistics_window::close_profile_statistics_window)
                    .with_system(profile_bars_window::close_bars)
                    .with_system(profile_bars_window::close_bar_labels)
            )


            .add_system_set(
                SystemSet::on_enter(ProfileState::Player2)
                    .with_system(profile_statistics_window::build_profile_statistics_window)
                    .with_system(profile_bars_window::build_bars)
            )
            .add_system_set(
                SystemSet::on_exit(ProfileState::Player2)
                    .with_system(profile_statistics_window::close_profile_statistics_window)
                    .with_system(profile_bars_window::close_bars)
                    .with_system(profile_bars_window::close_bar_labels)
            )

            ;
    }
}


fn reset_states_for_profile(
    mut profile_state: ResMut<State<ProfileState>>,
){
    // set ProfileState to None to instigate proper closing of windows.
    if profile_state.current().clone() != ProfileState::None {
        profile_state.set(ProfileState::None).expect("reset_states_for_profile failed to change ProfileState to None");
    }
}
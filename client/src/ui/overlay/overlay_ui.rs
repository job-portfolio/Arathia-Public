use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;
use bevy_stat_bars::*;

use crate::arathia::GameState;
use crate::battle::windows::stat_bars::Stat;

use crate::ui::overlay::windows::bottom_panel;
use crate::ui::overlay::windows::side_panel_toggle;
use crate::ui::overlay::windows::avatars;
use crate::ui::overlay::windows::resources;

use crate::ui::overlay::systems::bottom_panel_button_system;
use crate::ui::overlay::systems::side_panel_button_system;




#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum SidePanelState {
    Avatars,
    Resources,
    None
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum RefreshSidePanelState {
    Avatars,
    Resources,
    None
}


#[derive(Component)]
pub struct OverlayMenuButtons( pub ButtonType);

#[derive(PartialEq, Copy, Clone)]
pub enum ButtonType {
    Profile,
    Bag,
    Craft,
    Learn,
    Exit,
    Player1,
    Player2,
    Battle,
    Options,
    Shop,
    Books
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Reflect, Inspectable, Component)]
pub enum PlayerSelected {
    Player1,
    Player2,
    Player3,
    None,
}


#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct ExperienceValue;

pub type Experience = Stat<ExperienceValue>;


#[derive(Debug, Clone, Eq, PartialEq, Hash, Reflect, Inspectable)]
pub struct TransactionProcessed( pub TransactionStatus );

#[derive(Debug, Clone, Eq, PartialEq, Hash, Reflect, Inspectable)]
pub enum TransactionStatus {
    True,
    False,
    None
}

pub struct OverlayPlugin;

impl Plugin for OverlayPlugin {
    fn build(&self, app: &mut App) {
        app
            // .add_startup_system(bottom_panel::build_bottom_panel)
      
            .add_state(PlayerSelected::None)
            .add_state(SidePanelState::None)
            .add_state(RefreshSidePanelState::None)
            .add_state(TransactionProcessed (TransactionStatus::None) )

            .register_type::<Experience>()
            .add_statbar_component_observer::<Experience>()

            .add_system(bottom_panel_button_system::build_bottom_panel_button_system)
            .add_system(side_panel_button_system::build_side_panel_button_system)

            .add_system_set(
                SystemSet::on_enter(GameState::Nexus)
                    .with_system(side_panel_toggle::despawn_side_panel_toggle)
                    .with_system(bottom_panel::despawn_bottom_panel_window)
                    .with_system(side_panel_toggle::build_side_panel_toggle)
                    .with_system(bottom_panel::build_bottom_panel)
                    .with_system(initialise_side_panel)
                    // .with_system(build_experience_bar)
            )

            .add_system_set(
                SystemSet::on_enter(SidePanelState::Avatars)
                    .with_system(avatars::build_avatar_window)
            )
            .add_system_set(
                SystemSet::on_exit(SidePanelState::Avatars)
                    .with_system(avatars::despawn_avatar_window)
            )

            .add_system_set(
                SystemSet::on_enter(SidePanelState::Resources)
                    .with_system(resources::build_resource_window)
            )
            .add_system_set(
                SystemSet::on_exit(SidePanelState::Resources)
                    .with_system(resources::despawn_resource_window)
            )

            .add_system_set(
                SystemSet::on_enter(TransactionProcessed (TransactionStatus::True) )
                    .with_system(resources::despawn_resource_window.label("order"))
                    .with_system(resources::build_resource_window.after("order"))
            )
            .add_system_set(
                SystemSet::on_enter(TransactionProcessed (TransactionStatus::False) )
                    .with_system(resources::despawn_resource_window.label("order"))
                    .with_system(resources::build_resource_window.after("order"))
            )
            ;
    }
}


fn initialise_side_panel(
    mut side_panel_state: ResMut<State<SidePanelState>>,
) {
    let current_state = side_panel_state.current().clone();

    if current_state != SidePanelState::Avatars {
        
        side_panel_state.set(SidePanelState::Avatars).expect("initialise_side_panel() failed to change SidePanelState to Avatar");
    }
}


fn _set_refresh_side_panel_state_to_none(
    mut refresh_side_panel_state: ResMut<State<RefreshSidePanelState>>,
) {
    let current_state = refresh_side_panel_state.current().clone();

    if current_state != RefreshSidePanelState::None {
        
        refresh_side_panel_state.set(RefreshSidePanelState::None).expect("refresh_overlay_side_window failed to change RefreshSidePanelState to None");
    }
}
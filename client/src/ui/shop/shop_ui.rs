use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::arathia::GameState;

use crate::ui::ui_constants::*;

use crate::ui::overlay::overlay_ui::SidePanelState;

use crate::ui;

use crate::ui::shop::shop_logic;
use crate::ui::shop::shop_logic::ShopRequirements;

use crate::ui::shop::windows::transaction_buttons;
use crate::ui::shop::windows::shop_menu;
use crate::ui::shop::windows::crystal_list;
use crate::ui::shop::windows::material_list;
use crate::ui::shop::windows::reagent_list;
use crate::ui::shop::windows::soul_list;

use crate::ui::shop::systems::shop_menu_system;
use crate::ui::shop::systems::shop_slot_system;
use crate::ui::shop::systems::transaction_button_system;

use crate::ui::components::buttons;
use crate::ui::components::labels;

use crate::constants::images;




#[derive(Component, Inspectable)]
pub struct ShopSlot;

#[derive(Component)]
pub struct ShopRequirementsData {
    pub requirements: ShopRequirements
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Component)]
pub struct ShopChoice {
    pub shop_requirements: ShopRequirements,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum ShopState {
    Material,
    Reagent,
    Crystal,
    Soul,
    None,
}




pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_state(ShopState::None)
            .add_state(ShopChoice {shop_requirements: ShopRequirements::default() } )

            .add_system_set(
                SystemSet::on_enter(GameState::Shop)
                    .with_system(shop_menu::build_shop_menu)
                    .with_system(ensure_resource_panel_open)
            )
            .add_system_set(
                SystemSet::on_update(GameState::Shop)
                    .with_system(shop_menu_system::build_shop_menu_system)
                    .with_system(shop_slot_system::build_shop_slot_system)   
                    .with_system(transaction_button_system::build_transaction_button_system)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::Shop)
                    .with_system(transaction_buttons::despawn_shop_transaction_buttons_window)
                    .with_system(shop_menu::despawn_shop_menu)
                    .with_system(reset_states_for_shop)
                    .with_system(ui::general::item_details::despawn_item_details_window)
            )

            .add_system_set(
                SystemSet::on_exit(ShopState::None)
                    .with_system(transaction_buttons::build_shop_transaction_buttons_window)
            )
            


            .add_system_set(
                SystemSet::on_enter(ShopState::Material)
                    .with_system(material_list::build_material_list)
            )
            .add_system_set(
                SystemSet::on_exit(ShopState::Material)
                    .with_system(material_list::close_material_list)
            )


            .add_system_set(
                SystemSet::on_enter(ShopState::Reagent)
                    .with_system(reagent_list::build_reagent_list)
            )
            .add_system_set(
                SystemSet::on_exit(ShopState::Reagent)
                    .with_system(reagent_list::close_reagent_list)
            )


            .add_system_set(
                SystemSet::on_enter(ShopState::Crystal)
                    .with_system(crystal_list::build_crystal_list)
            )
            .add_system_set(
                SystemSet::on_exit(ShopState::Crystal)
                    .with_system(crystal_list::close_crystal_list)
            )


            .add_system_set(
                SystemSet::on_enter(ShopState::Soul)
                    .with_system(soul_list::build_soul_list)
            )
            .add_system_set(
                SystemSet::on_exit(ShopState::Soul)
                    .with_system(soul_list::close_soul_list)
            )
            ;
    }
}



// ----------------------------------------------
// Ensure SidePanelState is set to resources

fn ensure_resource_panel_open(
    mut side_panel_state: ResMut<State<SidePanelState>>,
) {
    let current_state = side_panel_state.current().clone();

    if current_state == SidePanelState::Avatars {
        
        side_panel_state.set(SidePanelState::Resources).expect("change_to_resource_panel failed to change RefreshSidePanelState to Avatars");
    }
}



// ----------------------------------------------
// Reset states

fn reset_states_for_shop(
    mut shop_state: ResMut<State<ShopState>>,
    mut shop_choice_state: ResMut<State<ShopChoice>>,
) {
    // reset ShopState to None
    if *shop_state.current() != ShopState::None {
        shop_state.set( ShopState::None ).expect("reset_states_for_shop failed to change ShopState to None");
    }

    // reset GetSelectedInventoryItem to 0
    if shop_choice_state.current().shop_requirements != ShopRequirements::default() {
        shop_choice_state.set( ShopChoice {shop_requirements: ShopRequirements::default()} ).expect("reset_states_for_shop failed to change ShopChoice to ShopRequirements::default()");
    }
}



pub fn create_entry(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    item_name: &str,
    left: f32,
    bottom: f32,
    width: f32,
    height: f32,
    font_size: f32,
) {
    let shop_requirements: ShopRequirements = shop_logic::get_shop_requirements(item_name);

    let image_file_path = images::get_image(item_name.to_string());

    parent // REAGENT_SLOT
        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, &image_file_path))
        .insert(ShopSlot)
        .insert(ShopRequirementsData { requirements: shop_requirements })
        ;
    parent.spawn_bundle(labels::construct_label(item_name, &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));

}
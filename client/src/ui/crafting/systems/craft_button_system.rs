
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::overlay::overlay_ui::RefreshSidePanelState;

use crate::ui::crafting::crafting_logic;
use crate::ui::inventory::inventory_logic::Inventory;
use crate::load;

use crate::ui::crafting::crafting_ui::CraftChoice;
use crate::ui::crafting::crafting_ui::CraftButton;

use crate::ui::general::notification_window;

use crate::PLAYER_ONE;

// ---------------------------------------------
// Function builds the Craft Button System

pub fn build_craft_button_system(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut interaction_query: Query<
        (&Interaction, &mut UiColor),
        (Changed<Interaction>, With<Button>, With<CraftButton>)>,
    craft_choice: ResMut<State<CraftChoice>>,
    mut refresh_side_panel_state: ResMut<State<RefreshSidePanelState>>,
) {
    for (interaction, mut color) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                
                *color = PRESSED_BUTTON.into();

                println!("exp_build_craft_button_system: Clicked!");

                let inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");

                let requirements = craft_choice.current().crafting_requirements.clone();

                
                unsafe {
                    // crafting_logic::craft_ui(&mut PLAYER_ONE, inventory , requirements);
                    let (craft_was_successful, title, message) = crafting_logic::craft_ui(&mut PLAYER_ONE, inventory , requirements);

                    let colour = match craft_was_successful {
                        true => Color::GREEN,
                        false => Color::RED
                    };
                    
                    notification_window::build_notification_window(&mut commands, &asset_server, title.as_str(), message.as_str(), colour)
                }

                // Refresh the overlay resources panel
                if refresh_side_panel_state.current().clone() == RefreshSidePanelState::None {
                    refresh_side_panel_state.set(RefreshSidePanelState::Resources).expect("build_craft_button_system failed to change RefreshSidePanelState to Avatars");
                }
            }
            Interaction::Hovered => {
                *color = HOVERED_BUTTON.into();
            }
            Interaction::None => {
                *color = NORMAL_BUTTON.into();
            }
        }
    }
}
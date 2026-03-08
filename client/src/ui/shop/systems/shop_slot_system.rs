

use bevy::prelude::*;
use crate::ui::ui_constants::*;

use crate::ui::shop::shop_ui::ShopSlot;
use crate::ui::shop::shop_ui::ShopRequirementsData;

use crate::ui::shop::shop_ui::ShopChoice;

use crate::ui::overlay::overlay_ui::RefreshSidePanelState;

use crate::ui::general::item_details;
use crate::ui::general::item_details::ItemDetailsWindow;




pub fn build_shop_slot_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &ShopRequirementsData),
        (Changed<Interaction>, With<Button>, With<ShopSlot>)>,
    mut shop_choice: ResMut<State<ShopChoice>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut refresh_side_panel_state: ResMut<State<RefreshSidePanelState>>,
    mut item_details_window_query: Query<Entity, With<ItemDetailsWindow>>
) {
    for (interaction, mut color, shop_requirements) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                
                *color = PRESSED_BUTTON.into();

                println!("build_shop_slot_system: Clicked!");

                // set the CraftChoice to the selected items CraftingRequirements
                let new_state = shop_requirements.requirements.clone();
                let current_state = shop_choice.current().shop_requirements.clone();

                if current_state != new_state {
                    shop_choice.set(ShopChoice { shop_requirements: new_state } ).expect("build_shop_slot_system was unable to set ShopChoice to shop_requirements: new_state");
                }

                // Ensure RefreshSidePanelState is set to None
                if refresh_side_panel_state.current().clone() != RefreshSidePanelState::None {
                    refresh_side_panel_state.set(RefreshSidePanelState::None).expect("build_shop_slot_system failed to change RefreshSidePanelState to None");
                }

                // despawn Item Details Window
                for entity in item_details_window_query.iter_mut(){
                    commands.entity(entity).despawn_recursive();
                }

                let item = shop_requirements.requirements.get_item();
                
                // spawn Item Details Window
                item_details::build_item_details_window(&mut commands, &asset_server, &item);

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
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::overlay::overlay_ui::RefreshSidePanelState;

use crate::ui::crafting::crafting_ui::RefreshEnchantSlots;
use crate::ui::crafting::crafting_ui::EnchantButton;

use crate::ui::crafting::crafting_logic;

use crate::ui::crafting::windows::enchanting_scrolls::SelectedEnchantingScrollItem;
use crate::ui::crafting::windows::enchantable_items::SelectedEnchantableItem;

use crate::ui::general::notification_window;

use crate::PLAYER_ONE;



pub fn build_enchant_button_system(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut interaction_query: Query<
        (&Interaction, &mut UiColor),
        (Changed<Interaction>, With<Button>, With<EnchantButton>)>,
    selected_item: ResMut<State<SelectedEnchantableItem>>,
    selected_scroll: ResMut<State<SelectedEnchantingScrollItem>>,
    mut refresh_side_panel_state: ResMut<State<RefreshSidePanelState>>,
    mut refresh_enchant_slots: ResMut<State<RefreshEnchantSlots>>
) {
    for (interaction, mut color) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                
                *color = PRESSED_BUTTON.into();

                println!("build_dismantle_button_system: Clicked!");
                
                let item_reference = selected_item.current().clone().inventory_reference;
                let scroll_reference = selected_scroll.current().clone().inventory_reference;

                unsafe {
                    let (enchant_was_successful, title, message) = crafting_logic::enchant_item_ui(&mut PLAYER_ONE, item_reference , scroll_reference);

                    let colour = match enchant_was_successful {
                        true => Color::GREEN,
                        false => Color::RED
                    };

                    notification_window::build_notification_window(&mut commands, &asset_server, title.as_str(), message.as_str(), colour)
                }

                // Refresh the overlay resources panel
                if refresh_side_panel_state.current().clone() == RefreshSidePanelState::None {
                    refresh_side_panel_state.set(RefreshSidePanelState::Resources).expect("build_dismantle_button_system failed to change RefreshSidePanelState to Avatars");
                }

                // Refresh the enchant slots panel
                if refresh_enchant_slots.current().clone() != RefreshEnchantSlots::True {
                    refresh_enchant_slots.set(RefreshEnchantSlots::True).expect("Interaction was unable to set RefreshEnchantSlots to True");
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
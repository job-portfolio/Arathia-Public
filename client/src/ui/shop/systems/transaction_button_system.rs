
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::shop::windows::transaction_buttons::TransactionButtons;
use crate::ui::shop::windows::transaction_buttons::TransactionType;

use crate::ui::shop::shop_ui::ShopChoice;

use crate::ui::overlay::overlay_ui::RefreshSidePanelState;
use crate::ui::overlay::overlay_ui::TransactionProcessed;
use crate::ui::overlay::overlay_ui::TransactionStatus;

use crate::ui::shop::shop_logic::buy_resource;
use crate::ui::shop::shop_logic::sell_resource;


pub fn build_transaction_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &TransactionButtons),
        (Changed<Interaction>, With<Button>, With<TransactionButtons>)>,
    shop_choice: ResMut<State<ShopChoice>>,
    mut refresh_side_panel_state: ResMut<State<RefreshSidePanelState>>,
    mut transaction_processed_state: ResMut<State<TransactionProcessed>>,
) {
    for (interaction, mut color, button_type) in interaction_query.iter_mut() {

        match *interaction {

            Interaction::Clicked => {
                
                *color = PRESSED_BUTTON.into();

                println!("exp_build_craft_button_system: Clicked!");

                match button_type.0 {
                    TransactionType::Buy1 => {
                        buy_resource( 1, shop_choice.current().shop_requirements.clone() );

                        if transaction_processed_state.current().0 != TransactionStatus::True {
                            transaction_processed_state.set( TransactionProcessed ( TransactionStatus::True ) ).expect("build_transaction_button_system failed to change TransactionProcessed to true");
                        } else 
                        if transaction_processed_state.current().0 != TransactionStatus::False {
                            transaction_processed_state.set( TransactionProcessed ( TransactionStatus::False ) ).expect("build_transaction_button_system failed to change TransactionProcessed to true");
                        }
                    }
                    TransactionType::Buy10 => {
                        buy_resource( 10, shop_choice.current().shop_requirements.clone() );

                        if transaction_processed_state.current().0 != TransactionStatus::True {
                            transaction_processed_state.set( TransactionProcessed ( TransactionStatus::True ) ).expect("build_transaction_button_system failed to change TransactionProcessed to true");
                        } else 
                        if transaction_processed_state.current().0 != TransactionStatus::False {
                            transaction_processed_state.set( TransactionProcessed ( TransactionStatus::False ) ).expect("build_transaction_button_system failed to change TransactionProcessed to true");
                        }
                    }
                    TransactionType::Sell1 => {
                        sell_resource( 1, shop_choice.current().shop_requirements.clone() );

                        if transaction_processed_state.current().0 != TransactionStatus::True {
                            transaction_processed_state.set( TransactionProcessed ( TransactionStatus::True ) ).expect("build_transaction_button_system failed to change TransactionProcessed to true");
                        } else 
                        if transaction_processed_state.current().0 != TransactionStatus::False {
                            transaction_processed_state.set( TransactionProcessed ( TransactionStatus::False ) ).expect("build_transaction_button_system failed to change TransactionProcessed to true");
                        }
                    }
                    TransactionType::Sell10 => {
                        sell_resource( 10, shop_choice.current().shop_requirements.clone() );

                        if transaction_processed_state.current().0 != TransactionStatus::True {
                            transaction_processed_state.set( TransactionProcessed ( TransactionStatus::True ) ).expect("build_transaction_button_system failed to change TransactionProcessed to true");
                        } else 
                        if transaction_processed_state.current().0 != TransactionStatus::False {
                            transaction_processed_state.set( TransactionProcessed ( TransactionStatus::False ) ).expect("build_transaction_button_system failed to change TransactionProcessed to true");
                        }
                    }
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
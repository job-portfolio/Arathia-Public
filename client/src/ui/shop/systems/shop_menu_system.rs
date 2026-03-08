
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::shop::windows::shop_menu::ShopButtons;
use crate::ui::shop::windows::shop_menu::ShopType;

use crate::ui::shop::shop_ui::ShopState;




pub fn build_shop_menu_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &ShopButtons),
        (Changed<Interaction>, With<Button>)>,
    mut shop_state: ResMut<State<ShopState>>,
) {
    for (interaction, mut color, classic_button) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {
                *color = PRESSED_BUTTON.into();
                match classic_button.0 {
                    ShopType::Material => {

                        // set ShopState to Weapon
                        if shop_state.current().clone() != ShopState::Material {
                            shop_state.set(ShopState::Material).expect("Main_Crafting_Button_System failed to change state to Weapon");
                        }
                        
                    },
                    ShopType::Reagent => {

                        // set ShopState to Armour
                        if shop_state.current().clone() != ShopState::Reagent {
                            shop_state.set(ShopState::Reagent).expect("Main_Crafting_Button_System failed to change state to Armour");
                        }
                        
                    },
                    ShopType::Crystal => {

                        // set ShopState to Spell
                        if shop_state.current().clone() != ShopState::Crystal {
                            shop_state.set(ShopState::Crystal).expect("Main_Crafting_Button_System failed to change state to Spell");
                        }
                        
                    }
                    ShopType::Soul => {

                        // set ShopState to Spell2
                        if shop_state.current().clone() != ShopState::Soul {
                            shop_state.set(ShopState::Soul).expect("Main_Crafting_Button_System failed to change state to Spell");
                        }
                        
                    }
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
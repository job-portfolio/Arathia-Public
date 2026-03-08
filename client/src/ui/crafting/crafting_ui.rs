use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::arathia::GameState;

use crate::ui::overlay::overlay_ui::SidePanelState;

use crate::ui::general::item_details;
use crate::ui::general::scroll_details;
use crate::ui::general::crafting_requirements;

use crate::ui::crafting::windows::dismantle;
use crate::ui::crafting::windows::dismantle::SelectedDismantleItem;

use crate::ui::crafting::windows::enchantable_items;
use crate::ui::crafting::windows::enchantable_items::SelectedEnchantableItem;

use crate::ui::crafting::windows::enchanting_scrolls;
use crate::ui::crafting::windows::enchanting_scrolls::SelectedEnchantingScrollItem;

use crate::ui::crafting::windows::weapon_list;
use crate::ui::crafting::windows::armour_list;
use crate::ui::crafting::windows::spell_list;
use crate::ui::crafting::windows::ability_list;
use crate::ui::crafting::windows::summon_list;
use crate::ui::crafting::windows::potion_list;

use crate::ui::crafting::crafting_logic;
use crate::ui::crafting::crafting_logic::CraftingRequirements;

use crate::constants::images;

use crate::ui::ui_constants::*;

use crate::ui::components::slots;
use crate::ui::components::labels;
use crate::ui::components::buttons;

use crate::ui::crafting::systems;

use crate::ui::general::notification_window;




#[derive(Component, Inspectable)]
struct CraftingListWindow;


#[derive(Component, Inspectable)]
pub struct CraftingSlot;

#[derive(Component)]
pub struct CraftingRequirementsData {
    pub requirements: CraftingRequirements
}

#[derive(Component, Inspectable)]
pub struct CraftButton;

#[derive(Component, Inspectable)]
pub struct DismantleButton;

#[derive(Component, Inspectable)]
pub struct EnchantButton;

#[derive(Component, Inspectable)]
struct CraftButtonWindow;

#[derive(Component, Inspectable)]
pub struct ItemDetailsTextField;


#[derive(Component)]
pub struct MainCraftingButtons( pub CraftingType );

#[derive(PartialEq, Copy, Clone)]
pub enum CraftingType {
    Weapon,
    Armour,
    Armour2,
    Spell,
    Spell2,
    Spell3,
    Ability,
    Ability2,
    Summon,
    Potion,
    Dismantle,
    Enchant
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum CraftingListState {
    Weapon,
    Armour,
    Armour2,
    Spell,
    Spell2,
    Spell3,
    Ability,
    Ability2,
    Summon,
    Potion,
    Dismantle,
    Enchant,
    None,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Component)]
pub struct CraftChoice {
    pub crafting_requirements: CraftingRequirements,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum RefreshDismantleSlots {
    True,
    False
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Component)]
pub struct DismantleCompleted ( pub CompletedType );

#[derive(Debug, Clone, Eq, PartialEq, Hash, Component)]
pub enum CompletedType {
    True,
    False,
    None
}

#[derive(Component, Inspectable)]
struct EnchantSlot;


#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum RefreshEnchantSlots {
    True,
    False
}




pub struct CraftingPlugin;

impl Plugin for CraftingPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_state(CraftingListState::None)
            .add_state(CraftChoice {crafting_requirements: CraftingRequirements::default() } )
            .add_state(SelectedDismantleItem {inventory_reference: 0})
            .add_state(SelectedEnchantableItem {inventory_reference: 0})
            .add_state(SelectedEnchantingScrollItem {inventory_reference: 0})
            .add_state(RefreshDismantleSlots::False)
            .add_state(RefreshEnchantSlots::False)
            .add_state(DismantleCompleted ( CompletedType::None ))

            .add_system_set(
                SystemSet::on_enter(GameState::Crafting)
                    .with_system(build_crafting_list_window)
                    .with_system(ensure_resource_panel_open)
            )
            .add_system_set(
                SystemSet::on_update(GameState::Crafting)
                    .with_system(systems::craft_slot_system::build_craft_slot_system)
                    .with_system(systems::dismantle_slot_system::build_dismantle_slot_system)
                    .with_system(systems::enchantable_item_slot_system::build_enchantable_item_slot_system)
                    .with_system(systems::enchanting_scroll_slot_system::build_enchanting_scroll_slot_system)

                    .with_system(build_main_crafting_button_system)
                    .with_system(systems::craft_button_system::build_craft_button_system)
                    .with_system(systems::dismantle_button_system::build_dismantle_button_system)
                    .with_system(systems::enchant_button_system::build_enchant_button_system)
            )
            .add_system_set(
                SystemSet::on_exit(GameState::Crafting)
                    .with_system(despawn_crafting_list_window)
                    .with_system(item_details::despawn_item_details_window)
                    .with_system(scroll_details::despawn_scroll_details_window)
                    .with_system(reset_states_for_craft)
                    .with_system(crafting_requirements::despawn_crafting_requirements_window)
                    .with_system(enchantable_items::close_enchantable_item_window)
                    .with_system(enchanting_scrolls::close_enchanting_scroll_window)
                    .with_system(notification_window::despawn_notification_window)
            )


            .add_system_set(
                SystemSet::on_enter(CraftingListState::Weapon)
                    .with_system(weapon_list::build_weapon_list)
                    .with_system(build_craft_button)
            )
            .add_system_set(
                SystemSet::on_exit(CraftingListState::Weapon)
                    .with_system(weapon_list::close_weapon_list)
                    .with_system(despawn_craft_button)
                    .with_system(notification_window::despawn_notification_window)
            )


            .add_system_set(
                SystemSet::on_enter(CraftingListState::Armour)
                    .with_system(armour_list::build_armour_list)
                    .with_system(build_craft_button)
            )
            .add_system_set(
                SystemSet::on_exit(CraftingListState::Armour)
                    .with_system(armour_list::close_armour_list)
                    .with_system(despawn_craft_button)
                    .with_system(notification_window::despawn_notification_window)
            )

            .add_system_set(
                SystemSet::on_enter(CraftingListState::Armour2)
                    .with_system(armour_list::build_armour_list_2)
                    .with_system(build_craft_button)
            )
            .add_system_set(
                SystemSet::on_exit(CraftingListState::Armour2)
                    .with_system(armour_list::close_armour_list)
                    .with_system(despawn_craft_button)
                    .with_system(notification_window::despawn_notification_window)
            )


            .add_system_set(
                SystemSet::on_enter(CraftingListState::Spell)
                    .with_system(spell_list::build_spell_list)
                    .with_system(build_craft_button)
            )
            .add_system_set(
                SystemSet::on_exit(CraftingListState::Spell)
                    .with_system(spell_list::close_spell_list)
                    .with_system(despawn_craft_button)
                    .with_system(notification_window::despawn_notification_window)
            )

            .add_system_set(
                SystemSet::on_enter(CraftingListState::Spell2)
                    .with_system(spell_list::build_spell_list_2)
                    .with_system(build_craft_button)
            )
            .add_system_set(
                SystemSet::on_exit(CraftingListState::Spell2)
                    .with_system(spell_list::close_spell_list)
                    .with_system(despawn_craft_button)
                    .with_system(notification_window::despawn_notification_window)
            )

            .add_system_set(
                SystemSet::on_enter(CraftingListState::Spell3)
                    .with_system(spell_list::build_spell_list_3)
                    .with_system(build_craft_button)
            )
            .add_system_set(
                SystemSet::on_exit(CraftingListState::Spell3)
                    .with_system(spell_list::close_spell_list)
                    .with_system(despawn_craft_button)
                    .with_system(notification_window::despawn_notification_window)
            )


            .add_system_set(
                SystemSet::on_enter(CraftingListState::Ability)
                    .with_system(ability_list::build_ability_list)
                    .with_system(build_craft_button)
            )
            .add_system_set(
                SystemSet::on_exit(CraftingListState::Ability)
                    .with_system(ability_list::close_ability_list)
                    .with_system(despawn_craft_button)
                    .with_system(notification_window::despawn_notification_window)
            )


            .add_system_set(
                SystemSet::on_enter(CraftingListState::Ability2)
                    .with_system(ability_list::build_ability_list_2)
                    .with_system(build_craft_button)
            )
            .add_system_set(
                SystemSet::on_exit(CraftingListState::Ability2)
                    .with_system(ability_list::close_ability_list)
                    .with_system(despawn_craft_button)
            )


            .add_system_set(
                SystemSet::on_enter(CraftingListState::Summon)
                    .with_system(summon_list::build_summon_list)
                    .with_system(build_craft_button)
            )
            .add_system_set(
                SystemSet::on_exit(CraftingListState::Summon)
                    .with_system(summon_list::close_summon_list)
                    .with_system(despawn_craft_button)
                    .with_system(notification_window::despawn_notification_window)
            )


            .add_system_set(
                SystemSet::on_enter(CraftingListState::Potion)
                    .with_system(potion_list::build_potion_list)
                    .with_system(build_craft_button)
            )
            .add_system_set(
                SystemSet::on_exit(CraftingListState::Potion)
                    .with_system(potion_list::close_potion_list)
                    .with_system(despawn_craft_button)
                    .with_system(notification_window::despawn_notification_window)
            )
            

            .add_system_set(
                SystemSet::on_enter(CraftingListState::Dismantle)
                    .with_system(dismantle::build_dismantle_window)
                    .with_system(item_details::despawn_item_details_window)
            )
            .add_system_set(
                SystemSet::on_exit(CraftingListState::Dismantle)
                    .with_system(dismantle::close_dismantle_window)
                    .with_system(despawn_craft_button)
                    .with_system(crafting_requirements::despawn_crafting_requirements_window)
                    .with_system(notification_window::despawn_notification_window)
            )
            .add_system_set(
                SystemSet::on_enter(RefreshDismantleSlots::True)
                    .with_system(dismantle::close_dismantle_window.label("order"))
                    .with_system(dismantle::build_dismantle_window.after("order"))
            )


            .add_system_set(
                SystemSet::on_enter(DismantleCompleted (CompletedType::False) )
                    .with_system(build_craft_button)
            )
            .add_system_set(
                SystemSet::on_enter(DismantleCompleted (CompletedType::True) )
                    .with_system(despawn_craft_button)
                    .with_system(crafting_requirements::despawn_crafting_requirements_window)
                    .with_system(item_details::despawn_item_details_window)
            )
            

            .add_system_set(
                SystemSet::on_enter(CraftingListState::Enchant)
                    .with_system(enchantable_items::build_enchantable_item_window)
                    .with_system(enchanting_scrolls::build_enchanting_scroll_window)
                    .with_system(build_craft_button)
                    .with_system(item_details::despawn_item_details_window)
            )
            .add_system_set(
                SystemSet::on_exit(CraftingListState::Enchant)
                    .with_system(enchantable_items::close_enchantable_item_window)
                    .with_system(enchanting_scrolls::close_enchanting_scroll_window)
                    .with_system(despawn_craft_button)
                    .with_system(notification_window::despawn_notification_window)
            )
            .add_system_set(
                SystemSet::on_enter(RefreshEnchantSlots::True)
                    .with_system(enchantable_items::close_enchantable_item_window.label("order1"))
                    .with_system(enchantable_items::build_enchantable_item_window.after("order1"))

                    .with_system(enchanting_scrolls::close_enchanting_scroll_window.label("order2"))
                    .with_system(enchanting_scrolls::build_enchanting_scroll_window.after("order2"))
            )
            ;
    }
}



// ----------------------------------------------
// Crafting button

fn build_craft_button(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    crafting_list_state: ResMut<State<CraftingListState>>
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(EQUIPMENT_PANEL_WIDTH), Val::Px(INVENTORY_PANEL_HEIGHT_NEW)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + 0.0),
                    bottom: Val::Px(80.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("CraftButtonWindow"))
        .insert(CraftButtonWindow)


        .with_children(|parent| {

            // Equipment Panel: Fill background
            parent  
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                        ..Default::default()
                    },
                    color: Color::rgb(0.2, 0.2, 0.2).into(),
                    ..Default::default()
                })
                .with_children(|parent| {

                    
                    // CRAFT BUTTON

                    let state = crafting_list_state.current().clone();
                    
                    if state == CraftingListState::Dismantle {
                        
                        parent 
                            .spawn_bundle(craft_button_bundle(&asset_server))
                            .with_children(|parent| {
                                parent.spawn_bundle(craft_button_text_bundle("DISMANTLE", &asset_server));
                            })
                            .insert(DismantleButton)
                            ;
                    } else
                    if state == CraftingListState::Enchant {
                        
                        parent 
                            .spawn_bundle(craft_button_bundle(&asset_server))
                            .with_children(|parent| {
                                parent.spawn_bundle(craft_button_text_bundle("ENCHANT", &asset_server));
                            })
                            .insert(EnchantButton)
                            ;
                    } else {

                        parent 
                            .spawn_bundle(craft_button_bundle(&asset_server))
                            .with_children(|parent| {
                                parent.spawn_bundle(craft_button_text_bundle("CRAFT", &asset_server));
                            })
                            .insert(CraftButton)
                            ;
                    }
                });
        });      
}

fn despawn_craft_button(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<CraftButtonWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}

fn craft_button_bundle(
    asset_server: &Res<AssetServer>,
) -> ButtonBundle {

    ButtonBundle {
        style: Style {
            size: Size::new(Val::Px(200.0), Val::Px(INVENTORY_SLOT_HEIGHT)),
            margin: UiRect::all(Val::Auto),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + INVENTORY_PANEL_WIDTH_NEW + 150.0),
                    bottom: Val::Px(10.0),
                    ..default()
                },
            ..Default::default()
        },
        color: NORMAL_BUTTON.into(),
        image: UiImage(asset_server.load("sprites/button.png")),
        ..Default::default()
    }
}

fn craft_button_text_bundle(value: &str, asset_server: &Res<AssetServer>) -> TextBundle {

    TextBundle::from_section(
        value,
        TextStyle {
            font: asset_server.load("fonts/Symtext.ttf"),
            font_size: 30.0,
            color: Color::rgb(0.9, 0.9, 0.9),
        },
    )
}



fn build_main_crafting_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut UiColor, &MainCraftingButtons),
        (Changed<Interaction>, With<Button>)>,
    mut crafting_list_state: ResMut<State<CraftingListState>>,
) {
    for (interaction, mut color, classic_button) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Clicked => {
                *color = PRESSED_BUTTON.into();
                match classic_button.0 {
                    CraftingType::Weapon => {

                        // set CraftingListState to Weapon
                        if crafting_list_state.current().clone() != CraftingListState::Weapon {
                            crafting_list_state.set(CraftingListState::Weapon).expect("Main_Crafting_Button_System failed to change CraftingListState to Weapon");
                        }
                    },
                    CraftingType::Armour => {

                        // set CraftingListState to Armour
                        if crafting_list_state.current().clone() != CraftingListState::Armour {
                            crafting_list_state.set(CraftingListState::Armour).expect("Main_Crafting_Button_System failed to change CraftingListState to Armour");
                        }
                    },
                    CraftingType::Armour2 => {

                        // set CraftingListState to Armour
                        if crafting_list_state.current().clone() != CraftingListState::Armour2 {
                            crafting_list_state.set(CraftingListState::Armour2).expect("Main_Crafting_Button_System failed to change CraftingListState to Armour2");
                        }
                    },
                    CraftingType::Spell => {

                        // set CraftingListState to Spell
                        if crafting_list_state.current().clone() != CraftingListState::Spell {
                            crafting_list_state.set(CraftingListState::Spell).expect("Main_Crafting_Button_System failed to change CraftingListState to Spell");
                        }
                    }
                    CraftingType::Spell2 => {

                        // set CraftingListState to Spell2
                        if crafting_list_state.current().clone() != CraftingListState::Spell2 {
                            crafting_list_state.set(CraftingListState::Spell2).expect("Main_Crafting_Button_System failed to change CraftingListState to Spell2");
                        }
                    }
                    CraftingType::Spell3 => {

                        // set CraftingListState to Spell3
                        if crafting_list_state.current().clone() != CraftingListState::Spell3 {
                            crafting_list_state.set(CraftingListState::Spell3).expect("Main_Crafting_Button_System failed to change CraftingListState to Spell3");
                        }
                    }
                    CraftingType::Ability => {

                        // set CraftingListState to Ability
                        if crafting_list_state.current().clone() != CraftingListState::Ability {
                            crafting_list_state.set(CraftingListState::Ability).expect("Main_Crafting_Button_System failed to change CraftingListState to Abilty");
                        }
                    }
                    CraftingType::Ability2 => {

                        // set CraftingListState to Ability
                        if crafting_list_state.current().clone() != CraftingListState::Ability2 {
                            crafting_list_state.set(CraftingListState::Ability2).expect("Main_Crafting_Button_System failed to change CraftingListState to Abilty2");
                        }
                    }
                    CraftingType::Summon => {

                        // set CraftingListState to Summon
                        if crafting_list_state.current().clone() != CraftingListState::Summon {
                            crafting_list_state.set(CraftingListState::Summon).expect("Main_Crafting_Button_System failed to change CraftingListState to Summon");
                        }
                    }
                    CraftingType::Potion => {

                        // set CraftingListState to Potion
                        if crafting_list_state.current().clone() != CraftingListState::Potion {
                            crafting_list_state.set(CraftingListState::Potion).expect("Main_Crafting_Button_System failed to change CraftingListState to Potion");
                        }
                    }
                    CraftingType::Dismantle => {

                        // set CraftingListState to Dismantle
                        if crafting_list_state.current().clone() != CraftingListState::Dismantle {
                            crafting_list_state.set(CraftingListState::Dismantle).expect("Main_Crafting_Button_System failed to change CraftingListState to Dismantle");
                        }
                    }
                    CraftingType::Enchant => {

                        // set CraftingListState to Enchant
                        if crafting_list_state.current().clone() != CraftingListState::Enchant {
                            crafting_list_state.set(CraftingListState::Enchant).expect("Main_Crafting_Button_System failed to change CraftingListState to Enchant");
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


// ----------------------------------------------
// Crafting List Panel

fn build_crafting_list_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(CRAFTING_LIST_WINDOW_WIDTH), Val::Px(CRAFTING_BUTTON_HEIGHT + 20.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT + INVENTORY_PANEL_HEIGHT_NEW - 60.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("CraftingWindow"))
        .insert(CraftingListWindow)


        .with_children(|parent| {
            parent // top window: BG fill 
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                        ..Default::default()
                    },
                    color: Color::rgb(0.2, 0.2, 0.2).into(),
                    ..Default::default()
                })
                .with_children(|parent| {

                    let mut left = 5.0;
                    let bottom = 0.0 + 5.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path = "sprites/button.png"; 
                    let font_size = 20.0;

                    
                    parent // WEAPON BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("WEAPON", &asset_server, font_size));
                        })
                        .insert(MainCraftingButtons(CraftingType::Weapon))
                        ;
                    
                        left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // ARMOUR BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("ARMOUR", &asset_server, font_size));
                        })
                        .insert(MainCraftingButtons(CraftingType::Armour))
                        ;
                    
                        left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // SPELLS BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("SPELLS", &asset_server, font_size));
                        })
                        .insert(MainCraftingButtons(CraftingType::Spell))
                        ;
                    
                        left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // ABILITIES BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("ABILITIES", &asset_server, font_size));
                        })
                        .insert(MainCraftingButtons(CraftingType::Ability))
                        ;
                    
                        left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;

                    
                    parent // SUMMONS BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("SUMMONS", &asset_server, font_size));
                        })
                        .insert(MainCraftingButtons(CraftingType::Summon))
                        ;

                        left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;

                    
                    parent // POTIONS BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("POTIONS", &asset_server, font_size));
                        })
                        .insert(MainCraftingButtons(CraftingType::Potion))
                        ;

                        left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    parent // DISMANTLE BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("DISMANTLE", &asset_server, font_size));
                        })
                        .insert(MainCraftingButtons(CraftingType::Dismantle))
                        ;

                        left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;

                    parent // ENCHANT BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("ENCHANT", &asset_server, font_size));
                        })
                        .insert(MainCraftingButtons(CraftingType::Enchant))
                        ;
                })
                ;
        });    
}

fn despawn_crafting_list_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<CraftingListWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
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

fn reset_states_for_craft (
    mut crafting_list_state: ResMut<State<CraftingListState>>,
    mut craft_choice_state: ResMut<State<CraftChoice>>,
    mut selected_dismantle_item_state: ResMut<State<SelectedDismantleItem>>,
    mut selected_enchantbale_item_state: ResMut<State<SelectedEnchantableItem>>,
    mut selected_enchanting_scroll_state: ResMut<State<SelectedEnchantingScrollItem>>,
    mut refresh_dismantle_slots_state: ResMut<State<RefreshDismantleSlots>>,
    mut refresh_enchant_slots_state: ResMut<State<RefreshEnchantSlots>>,
    mut dismantle_completed_state: ResMut<State<DismantleCompleted>>,
) {
    // reset CraftingListState to None
    if *crafting_list_state.current() != CraftingListState::None {
        crafting_list_state.set(CraftingListState::None).expect("reset_states_for_crafting failed to change CraftingListState to None");
    }

    // reset CraftChoice to CraftingRequirements::default()
    if craft_choice_state.current().crafting_requirements != CraftingRequirements::default() {
        craft_choice_state.set( CraftChoice {crafting_requirements: CraftingRequirements::default() }).expect("reset_states_for_crafting failed to change CraftChoice to CraftingRequirements::default()");
    }

    // reset SelectedDismantleItem to inventory_reference: 0
    if selected_dismantle_item_state.current().inventory_reference != 0 {
        selected_dismantle_item_state.set( SelectedDismantleItem {inventory_reference: 0} ).expect("reset_states_for_crafting failed to change SelectedDismantleItem to inventory_reference: 0");
    }

    // reset SelectedEnchantableItem to inventory_reference: 0
    if selected_enchantbale_item_state.current().inventory_reference != 0 {
        selected_enchantbale_item_state.set( SelectedEnchantableItem {inventory_reference: 0} ).expect("reset_states_for_crafting failed to change SelectedEnchantableItem to inventory_reference: 0");
    }

    // reset SelectedEnchantingScrollItem to inventory_reference: 0
    if selected_enchanting_scroll_state.current().inventory_reference != 0 {
        selected_enchanting_scroll_state.set( SelectedEnchantingScrollItem {inventory_reference: 0} ).expect("reset_states_for_crafting failed to change SelectedEnchantingScrollItem to inventory_reference: 0");
    }

    // reset RefreshDismantleSlots to False
    if *refresh_dismantle_slots_state.current() != RefreshDismantleSlots::False {
        refresh_dismantle_slots_state.set(RefreshDismantleSlots::False).expect("reset_states_for_crafting failed to change RefreshDismantleSlots to False");
    }

    // reset RefreshEnchantSlots to False
    if *refresh_enchant_slots_state.current() != RefreshEnchantSlots::False {
        refresh_enchant_slots_state.set(RefreshEnchantSlots::False).expect("reset_states_for_crafting failed to change RefreshEnchantSlots to False");
    }

    // reset RefreshEnchantSlots to False
    if dismantle_completed_state.current().0 != CompletedType::None {
        dismantle_completed_state.set( DismantleCompleted (CompletedType::None) ).expect("reset_states_for_crafting failed to change DismantleCompleted to CompletedType::None");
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
    let crafting_requirement: CraftingRequirements = crafting_logic::get_crafting_requirements(item_name);

    let image = images::get_image(item_name.to_string());

    parent // ABILITY_SLOT
        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image ))
        .insert(CraftingSlot)
        .insert(CraftingRequirementsData { requirements: crafting_requirement })
        ;
    parent.spawn_bundle(labels::construct_label(item_name, &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));
}
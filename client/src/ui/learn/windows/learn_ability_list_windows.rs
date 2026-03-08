

use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;
use crate::ui::components::labels;
use crate::ui::components::slots;

use crate::constants::images;

use crate::ui::crafting::crafting_logic::CraftingRequirements;
use crate::ui::crafting::crafting_logic::get_crafting_requirements;

use crate::ui::learn::learn_ui::LearnSlot;
use crate::ui::learn::learn_ui::CraftingRequirementsData;

use crate::ui::learn::windows::learn_menu_window::MainLearnButtons;
use crate::ui::learn::windows::learn_menu_window::LearnType;




#[derive(Component, Inspectable)]
pub struct AbilityWindow;






// ----------------------------------------------
// Function build Ability List window

pub fn build_ability_list_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW), Val::Px(INVENTORY_PANEL_HEIGHT_NEW)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + 0.0),
                    bottom: Val::Px(100.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("AbilityWindow"))
        .insert(AbilityWindow)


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


                    let mut left = 5.0;
                    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
                    let width = LEARN_SLOT_WIDTH;
                    let height = LEARN_SLOT_HEIGHT;
                    let font_size = 20.0;

                    
                    // BLEED
                    create_entry(parent, &asset_server, "Lesser Bleed",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Minor Bleed", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Bleed", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Major Bleed", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Greater Bleed", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;

                    
                    // CRUSH
                    create_entry(parent, &asset_server, "Lesser Crush",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Minor Crush", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Crush", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Major Crush", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Greater Crush", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;

                    
                    // EXHAUST
                    create_entry(parent, &asset_server, "Lesser Exhaust",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Minor Exhaust", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Exhaust", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Major Exhaust", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Greater Exhaust", left, bottom,  width, height, font_size);

                    
                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // FLURRY
                    create_entry(parent, &asset_server, "Lesser Flurry",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Minor Flurry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Flurry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Major Flurry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Greater Flurry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    
                    
                    // FURY
                    create_entry(parent, &asset_server, "Lesser Fury",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Minor Fury", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Fury", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Major Fury", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Greater Fury", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    
                    
                    // HEAVY BLOW
                    create_entry(parent, &asset_server, "Lesser Heavy Blow",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Minor Heavy Blow", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Heavy Blow", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Major Heavy Blow", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Greater Heavy Blow", left, bottom,  width, height, font_size);

                    
                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // INTERRUPT
                    create_entry(parent, &asset_server, "Lesser Interrupt",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Minor Interrupt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Interrupt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Major Interrupt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Greater Interrupt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // MANA DRAIN
                    create_entry(parent, &asset_server, "Lesser Mana Drain",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Minor Mana Drain", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Mana Drain", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Major Mana Drain", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Greater Mana Drain", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    

                    // PROTECT
                    create_entry(parent, &asset_server, "Lesser Protect",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Minor Protect", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Protect", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Major Protect", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Greater Protect", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- ABILITY PAGE 2 BUTTON
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width = LEARN_MENU_BUTTON_WIDTH;
                    let height = LEARN_MENU_BUTTON_HEIGHT;
                    let image_file_path = "sprites/button.png";
                    let font_size = 20.0;

                    parent // ABILITY_PAGE_2_BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width , height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 2", &asset_server, font_size));
                        })
                        .insert(MainLearnButtons(LearnType::Ability2))
                        ;
                
                });
        });      
}



pub fn build_ability_list_window_2(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW), Val::Px(INVENTORY_PANEL_HEIGHT_NEW)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + 0.0),
                    bottom: Val::Px(100.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("AbilityWindow"))
        .insert(AbilityWindow)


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


                    let mut left = 5.0;
                    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
                    let width = LEARN_SLOT_WIDTH;
                    let height = LEARN_SLOT_HEIGHT;
                    let font_size = 20.0;

                    
                    // PROVOKE
                    create_entry(parent, &asset_server, "Lesser Provoke",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Minor Provoke", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Provoke", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Major Provoke", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Greater Provoke", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    
                    
                    // SLASH
                    create_entry(parent, &asset_server, "Lesser Slash",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Minor Slash", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Slash", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Major Slash", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, "Greater Slash", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- ABILITY PAGE 1 BUTTON
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width = LEARN_MENU_BUTTON_WIDTH;
                    let height = LEARN_MENU_BUTTON_HEIGHT;
                    let image_file_path = "sprites/button.png";
                    let font_size = 20.0;

                    parent // ABILITY_PAGE_1_BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 1", &asset_server, font_size));
                        })
                        .insert(MainLearnButtons(LearnType::Ability))
                        ;
                });
        });      
}

pub fn close_ability_list_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<AbilityWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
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
    let crafting_requirements: CraftingRequirements = get_crafting_requirements(item_name);

    let image_match_name = item_name.to_owned() + " Ability";

    let image_file_path = images::get_image(image_match_name);

    parent // ABILITY_SLOT
        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_file_path))
        .insert(LearnSlot)
        .insert(CraftingRequirementsData { requirements: crafting_requirements })
        ;
    parent.spawn_bundle(labels::construct_label(item_name, &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));
}
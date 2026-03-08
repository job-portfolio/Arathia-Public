

use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::crafting::crafting_ui;
use crate::ui::crafting::crafting_ui::CraftingType;

use crate::ui::ui_constants::*;
use crate::ui::components::buttons;





#[derive(Component, Inspectable)]
pub struct AbilityWindow;




// ----------------------------------------------
// Function builds a list of runes that can be crafted

pub fn build_ability_list(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut left = 5.0;
    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
    let width: f32 = 40.0;
    let height: f32 = 40.0;
    let font_size = 20.0;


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


                    // BLEED
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Bleed", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Bleed", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Bleed", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Bleed", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Bleed", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;

                    
                    
                    // CRUSH
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Crush", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Crush", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Crush", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Crush", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Crush", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    

                    
                    // EXHAUST
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Exhaust", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Exhaust", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Exhaust", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Exhaust", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Exhaust", left, bottom,  width, height, font_size);

                    
                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // FLURRY
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Flurry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Flurry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Flurry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Flurry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Flurry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    
                    

                    // FURY
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Fury", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Fury", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Fury", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Fury", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Fury", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    
                    
                    

                    // HEAVY BLOW
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Heavy Blow", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Heavy Blow", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Heavy Blow", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Heavy Blow", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Heavy Blow", left, bottom,  width, height, font_size);

                    
                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;



                    // INTERRUPT
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Interrupt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Interrupt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Interrupt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Interrupt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Interrupt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    

                    // MANA DRAIN
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Mana Drain", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Mana Drain", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Mana Drain", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Mana Drain", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Mana Drain", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    
                    

                    // PROTECT
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Protect", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Protect", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Protect", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Protect", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Protect", left, bottom,  width, height, font_size);

                    // ----------------------------------------------------
                    // -------- ABILITY PAGE 2 BUTTON
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size: f32 = 20.0;

                    parent // ABILITY_PAGE_2_BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 2", &asset_server, font_size));
                        })
                        .insert(crafting_ui::MainCraftingButtons(CraftingType::Ability2))
                        ;
                
                });
        });      
}


pub fn build_ability_list_2(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut left = 5.0;
    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
    let width: f32 = 40.0;
    let height: f32 = 40.0;
    let font_size = 20.0;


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


                    // PROVOKE
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Provoke", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Provoke", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Provoke", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Provoke", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Provoke", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;

                    
                    

                    // SLASH
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Slash", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Slash", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Slash", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Slash", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Slash", left, bottom,  width, height, font_size);
                    

                    // ----------------------------------------------------
                    // -------- ABILITY PAGE 1 BUTTON
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size: f32 = 20.0;

                    parent // ABILITY_PAGE_1_BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 1", &asset_server, font_size));
                        })
                        .insert(crafting_ui::MainCraftingButtons(CraftingType::Ability))
                        ;
                });
        });      
}


pub fn close_ability_list(
    mut commands: Commands,
    mut window_query: Query<Entity, With<AbilityWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}


use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::crafting::crafting_ui;
use crate::ui::crafting::crafting_ui::CraftingType;

use crate::ui::ui_constants::*;
use crate::ui::components::buttons;




#[derive(Component, Inspectable)]
pub struct ArmourWindow;




// ----------------------------------------------
// Function builds a list of armour that can be crafted

pub fn build_armour_list(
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
        .insert(Name::new("ArmourWindow"))
        .insert(ArmourWindow)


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
                    let width: f32 = 40.0;
                    let height: f32 = 40.0;
                    let font_size = 20.0;

                    
                    // RIPPED ARMOUR
                    crafting_ui::create_entry(parent, &asset_server, "Ripped Belt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Ripped Gloves", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Ripped Helmet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Ripped Leggings", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Ripped Necklace", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Ripped Ring", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Ripped Boots", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Ripped Trinket", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Ripped Tunic", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------

                    left = 5.0 + CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // LEATHER ARMOUR
                    crafting_ui::create_entry(parent, &asset_server, "Leather Belt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Leather Gloves", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Leather Helmet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Leather Leggings", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Leather Necklace", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Leather Ring", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Leather Boots", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Leather Trinket", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Leather Tunic", left, bottom,  width, height, font_size);

                    
                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------

                    left = 5.0 + CRAFTING_SLOT_LABEL_SPACER_WIDTH + CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // CHAINMAIL ARMOUR
                    crafting_ui::create_entry(parent, &asset_server, "Chainmail Belt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Chainmail Gloves", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Chainmail Helmet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Chainmail Leggings", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Chainmail Necklace", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Chainmail Ring", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Chainmail Boots", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Chainmail Trinket", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Chainmail Tunic", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- FIRST COLUMN
                    // ----------------------------------------------------
                    left = 5.0;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0 - (CRAFTING_SLOT_HEIGHT * 10.0);

                    // PLATE ARMOUR
                    crafting_ui::create_entry(parent, &asset_server, "Plate Belt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Plate Gloves", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Plate Helmet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Plate Leggings", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Plate Necklace", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Plate Ring", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Plate Boots", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- SECOND COLUMN
                    // ----------------------------------------------------
                    left = 5.0 + CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0 - (CRAFTING_SLOT_HEIGHT * 10.0);


                    crafting_ui::create_entry(parent, &asset_server, "Plate Trinket", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Plate Tunic", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= CRAFTING_SLOT_HEIGHT;

                    
                    // DRAGONSCALE ARMOUR
                    crafting_ui::create_entry(parent, &asset_server, "Dragonscale Belt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonscale Gloves", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonscale Helmet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonscale Leggings", left, bottom,  width, height, font_size);
                    


                    // ----------------------------------------------------
                    // -------- THIRD COLUMN
                    // ----------------------------------------------------    
                    left = 5.0 + CRAFTING_SLOT_LABEL_SPACER_WIDTH + CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0 - (CRAFTING_SLOT_HEIGHT * 10.0);


                    crafting_ui::create_entry(parent, &asset_server, "Dragonscale Necklace", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonscale Ring", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonscale Boots", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonscale Trinket", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonscale Tunic", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- PAGE 2
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size: f32 = 20.0;

                    parent // ARMOUR_PAGE_2_BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 2", &asset_server, font_size));
                        })
                        .insert(crafting_ui::MainCraftingButtons(CraftingType::Armour2))
                        ;

                    });
        });  
}


pub fn build_armour_list_2(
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
        .insert(Name::new("ArmourWindow"))
        .insert(ArmourWindow)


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
                    let width: f32 = 40.0;
                    let height: f32 = 40.0;
                    let font_size = 20.0;

                    
                    // CLOTH ARMOUR
                    crafting_ui::create_entry(parent, &asset_server, "Cloth Belt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Cloth Gloves", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Cloth Helmet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Cloth Leggings", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Cloth Necklace", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Cloth Ring", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Cloth Boots", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Cloth Trinket", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Cloth Tunic", left, bottom,  width, height, font_size);

                    
                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------

                    left = 5.0 + CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;

                    
                    // SATIN ARMOUR
                    crafting_ui::create_entry(parent, &asset_server, "Satin Belt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Satin Gloves", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Satin Helmet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Satin Leggings", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Satin Necklace", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Satin Ring", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Satin Boots", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Satin Trinket", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Satin Tunic", left, bottom,  width, height, font_size);

                    
                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------

                    left = 5.0 + CRAFTING_SLOT_LABEL_SPACER_WIDTH + CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;

                    
                    // SILK ARMOUR
                    crafting_ui::create_entry(parent, &asset_server, "Silk Belt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Silk Gloves", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Silk Helmet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Silk Leggings", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Silk Necklace", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Silk Ring", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Silk Boots", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Silk Trinket", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Silk Tunic", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- FIRST COLUMN
                    // ----------------------------------------------------

                    left = 5.0;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0 - (CRAFTING_SLOT_HEIGHT * 10.0);


                    // FEATHER ARMOUR
                    crafting_ui::create_entry(parent, &asset_server, "Feather Belt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Feather Gloves", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Feather Helmet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Feather Leggings", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Feather Necklace", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Feather Ring", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Feather Boots", left, bottom,  width, height, font_size);
                    

                    // ----------------------------------------------------
                    // -------- SECOND COLUMN
                    // ----------------------------------------------------

                    left = 5.0 + CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0 - (CRAFTING_SLOT_HEIGHT * 10.0);


                    crafting_ui::create_entry(parent, &asset_server, "Feather Trinket", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Feather Tunic", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= CRAFTING_SLOT_HEIGHT;


                    // DRAGONSKIN ARMOUR
                    crafting_ui::create_entry(parent, &asset_server, "Dragonskin Belt", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonskin Gloves", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonskin Helmet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonskin Leggings", left, bottom,  width, height, font_size);
                    

                    // ----------------------------------------------------
                    // -------- THIRD COLUMN
                    // ----------------------------------------------------


                    left = 5.0 + CRAFTING_SLOT_LABEL_SPACER_WIDTH + CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0 - (CRAFTING_SLOT_HEIGHT * 10.0);

                    crafting_ui::create_entry(parent, &asset_server, "Dragonskin Necklace", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonskin Ring", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonskin Boots", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonskin Trinket", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dragonskin Tunic", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- PAGE 1 BUTTON
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size: f32 = 20.0;

                    parent // ARMOUR_PAGE_1_BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 1", &asset_server, font_size));
                        })
                        .insert(crafting_ui::MainCraftingButtons(CraftingType::Armour))
                        ;

                    });
        });  
}

pub fn close_armour_list(
    mut commands: Commands,
    mut window_query: Query<Entity, With<ArmourWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
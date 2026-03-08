
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::crafting::crafting_ui;
use crate::ui::crafting::crafting_ui::CraftingType;

use crate::ui::ui_constants::*;
use crate::ui::components::buttons;





#[derive(Component, Inspectable)]
pub struct SpellWindow;



// ----------------------------------------------
// Function builds a list of scrolls that can be crafted

pub fn build_spell_list(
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
        .insert(Name::new("SpellWindow"))
        .insert(SpellWindow)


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

                    
                    // ANGER
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Anger", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Anger", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Anger", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Anger", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Anger", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // CALM
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Calm", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Calm", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Calm", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Calm", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Calm", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // CLARIFY
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Clarify", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Clarify", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Clarify", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Clarify", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Clarify", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // CONFUSE
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Confuse", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Confuse", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Confuse", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Confuse", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Confuse", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // CURE
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Cure", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Cure", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Cure", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Cure", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Cure", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // FIRE
                    crafting_ui::create_entry(parent, &asset_server, "Fire Touch", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Fire Dart", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Fire Channel", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Fireball", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Meteor", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Explosion", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // DAMPEN
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Dampen", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Dampen", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dampen", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Dampen", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Dampen", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // DRY
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Dry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Dry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Dry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Dry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Dry", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // FOCUS
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Focus", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Focus", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Focus", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Focus", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Focus", left, bottom,  width, height, font_size);
                    

                    // ----------------------------------------------------
                    // -------- SPELL PAGE 2 BUTTON
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size: f32 = 20.0;

                    parent // SPELLS_PAGE_2_BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 2", &asset_server, font_size));
                        })
                        .insert(crafting_ui::MainCraftingButtons(CraftingType::Spell2))
                        ;
                });
        });      
}


pub fn build_spell_list_2(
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
        .insert(Name::new("SpellWindow"))
        .insert(SpellWindow)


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

                    
                    // FORGET
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Forget", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Forget", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Forget", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Forget", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Forget", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // HATE
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Hate", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Hate", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Hate", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Hate", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Hate", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // HEAL
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Heal", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Heal", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Heal", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Heal", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Heal", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // KINDNESS
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Kindness", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Kindness", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Kindness", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Kindness", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Kindness", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // MESMERISE
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Mesmerise", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Mesmerise", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Mesmerise", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Mesmerise", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Mesmerise", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // PACIFY
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Pacify", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Pacify", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Pacify", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Pacify", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Pacify", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // PERVADE
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Pervade", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Pervade", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Pervade", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Pervade", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Pervade", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // POISON
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Poison", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Poison", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Poison", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Poison", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Poison", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // RECOVER
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Recover", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Recover", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Recover", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Recover", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Recover", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- SPELL PAGE 3 BUTTON
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size: f32 = 20.0;

                    parent // SPELLS_PAGE_1_BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 3", &asset_server, font_size));
                        })
                        .insert(crafting_ui::MainCraftingButtons(CraftingType::Spell3))
                        ;
                });
        });      
}


pub fn build_spell_list_3(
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
        .insert(Name::new("SpellWindow"))
        .insert(SpellWindow)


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

                    
                    // REFLECTION
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Reflection", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Reflection", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Reflection", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Reflection", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Reflection", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;

                    
                    // REMEMBER
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Remember", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Remember", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Remember", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Remember", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Remember", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // RESURRECT
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Resurrect", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Resurrect", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Resurrect", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Resurrect", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Resurrect", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // ROOT
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Root", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Root", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Root", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Root", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Root", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // SERUM
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Serum", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Serum", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Serum", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Serum", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Serum", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // STUN
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Stun", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Stun", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Stun", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Stun", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Stun", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // VENOM
                    crafting_ui::create_entry(parent, &asset_server, "Lesser Venom", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Minor Venom", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Venom", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Major Venom", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "Greater Venom", left, bottom,  width, height, font_size);


                    // ----------------------------------------------------
                    // -------- SPELL PAGE 1 BUTTON
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size: f32 = 20.0;

                    parent // SPELLS_PAGE_1_BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 1", &asset_server, font_size));
                        })
                        .insert(crafting_ui::MainCraftingButtons(CraftingType::Spell))
                        ;
                });
        });      
}
pub fn close_spell_list(
    mut commands: Commands,
    mut window_query: Query<Entity, With<SpellWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
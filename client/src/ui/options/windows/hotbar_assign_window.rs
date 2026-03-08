
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::constants::images;

use crate::ui::components::buttons;
use crate::ui::components::labels;
use crate::ui::components::slots;

use crate::battle::windows::hotbars::ActionType;

use crate::Action;



#[derive(Component)]
pub struct AssignHotbarWindow;

#[derive(Component)]
pub struct SetHotbarSlot;

#[derive(Component)]
pub struct PageNumbers( pub PageNumber );

#[derive(PartialEq, Copy, Clone)]
pub enum PageNumber {
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven
}




pub fn build_assign_hotbar_window_page_1(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut left = 5.0;
    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
    let width = OPTIONS_HOTBAR_SLOT_WIDTH;
    let height = OPTIONS_HOTBAR_SLOT_HEIGHT;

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
        .insert(Name::new("AssignHotbarWindow"))
        .insert(AssignHotbarWindow)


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

                    
                    // ANGER
                    create_entry(parent, &asset_server, Action::LesserAnger, "Lesser Anger Spell", "Lesser Anger", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorAnger, "Minor Anger Spell", "Minor Anger", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Anger, "Anger Spell", "Anger", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorAnger, "Major Anger Spell", "Major Anger", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterAnger, "Greater Anger Spell", "Greater Anger", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // CALM
                    create_entry(parent, &asset_server, Action::LesserCalm, "Lesser Calm Spell", "Lesser Calm", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorCalm, "Minor Calm Spell", "Minor Calm", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Calm, "Calm Spell", "Calm", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorCalm, "Major Calm Spell", "Major Calm", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterCalm, "Greater Calm Spell", "Greater Calm", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    

                    // CLARIFY
                    create_entry(parent, &asset_server, Action::LesserClarify, "Lesser Clarify Spell", "Lesser Clarify", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorClarify, "Minor Clarify Spell", "Minor Clarify", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Clarify, "Clarify Spell", "Clarify", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorClarify, "Major Clarify Spell", "Major Clarify", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterClarify, "Greater Clarify Spell", "Greater Clarify", left, bottom,  font_size, width, height);
                        

                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // CONFUSE
                    create_entry(parent, &asset_server, Action::LesserConfuse, "Lesser Confuse Spell", "Lesser Confuse", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorConfuse, "Minor Confuse Spell", "Minor Confuse", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Confuse, "Confuse Spell", "Confuse", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorConfuse, "Major Confuse Spell", "Major Confuse", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterConfuse, "Greater Confuse Spell", "Greater Confuse", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // CURE
                    create_entry(parent, &asset_server, Action::LesserCure, "Lesser Cure Spell", "Lesser Cure", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorCure, "Minor Cure Spell", "Minor Cure", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Cure, "Cure Spell", "Cure", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorCure, "Major Cure Spell", "Major Cure", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterCure, "Greater Cure Spell", "Greater Cure", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                        

                    // FIRE
                    create_entry(parent, &asset_server, Action::FireTouch, "Fire Touch Spell", "Fire Touch", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::FireDart, "Fire Dart Spell", "Fire Dart", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::FireChannel, "Fire Channel Spell", "Fire Channel", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Fireball, "Fireball Spell", "Fireball", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Meteor, "Meteor Spell", "Meteor", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Explosion, "Explosion Spell", "Explosion", left, bottom,  font_size, width, height);
                        

                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;



                    // DAMPEN
                    create_entry(parent, &asset_server, Action::LesserDampen, "Lesser Dampen Spell", "Lesser Dampen", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorDampen, "Minor Dampen Spell", "Minor Dampen", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Dampen, "Dampen Spell", "Dampen", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorDampen, "Major Dampen Spell", "Major Dampen", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterDampen, "Greater Dampen Spell", "Greater Dampen", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // DRY
                    create_entry(parent, &asset_server, Action::LesserDry, "Lesser Dry Spell", "Lesser Dry", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorDry, "Minor Dry Spell", "Minor Dry", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Dry, "Dry Spell", "Dry", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorDry, "Major Dry Spell", "Major Dry", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterDry, "Greater Dry Spell", "Greater Dry", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                        

                    // FOCUS
                    create_entry(parent, &asset_server, Action::LesserFocus, "Lesser Focus Spell", "Lesser Focus", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorFocus, "Minor Focus Spell", "Minor Focus", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Focus, "Focus Spell", "Focus", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorFocus, "Major Focus Spell", "Major Focus", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterFocus, "Greater Focus Spell", "Greater Focus", left, bottom,  font_size, width, height);
                        
                    

                    // ----------------------------------------------------
                    // -------- PAGE 2
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size = 20.0;

                    parent // PAGE 2
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, &image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 2", &asset_server, font_size));
                        })
                        .insert(PageNumbers(PageNumber::Two))
                        ;

                });
        });      
}


pub fn build_assign_hotbar_window_page_2(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut left = 5.0;
    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
    let width = OPTIONS_HOTBAR_SLOT_WIDTH;
    let height = OPTIONS_HOTBAR_SLOT_HEIGHT;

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
        .insert(Name::new("AssignHotbarWindow"))
        .insert(AssignHotbarWindow)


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

                    
                    // FORGET
                    create_entry(parent, &asset_server, Action::LesserForget, "Lesser Forget Spell", "Lesser Forget", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorForget, "Minor Forget Spell", "Minor Forget", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Forget, "Forget Spell", "Forget", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorForget, "Major Forget Spell", "Major Forget", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterForget, "Greater Forget Spell", "Greater Forget", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // HATE
                    create_entry(parent, &asset_server, Action::LesserHate, "Lesser Hate Spell", "Lesser Hate", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorHate, "Minor Hate Spell", "Minor Hate", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Hate, "Hate Spell", "Hate", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorHate, "Major Hate Spell", "Major Hate", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterHate, "Greater Hate Spell", "Greater Hate", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                        


                    // HEAL
                    create_entry(parent, &asset_server, Action::LesserHeal, "Lesser Heal Spell", "Lesser Heal", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorHeal, "Minor Heal Spell", "Minor Heal", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Heal, "Heal Spell", "Heal", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorHeal, "Major Heal Spell", "Major Heal", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterHeal, "Greater Heal Spell", "Greater Heal", left, bottom,  font_size, width, height);
                        

                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;

                    // KINDNESS
                    create_entry(parent, &asset_server, Action::LesserKindness, "Lesser Kindness Spell", "Lesser Kindness", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorKindness, "Minor Kindness Spell", "Minor Kindness", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Kindness, "Kindness Spell", "Kindness", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorKindness, "Major Kindness Spell", "Major Kindness", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterKindness, "Greater Kindness Spell", "Greater Kindness", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // MESMERISE
                    create_entry(parent, &asset_server, Action::LesserMesmerise, "Lesser Mesmerise Spell", "Lesser Mesmerise", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorMesmerise, "Minor Mesmerise Spell", "Minor Mesmerise", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Mesmerise, "Mesmerise Spell", "Mesmerise", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorMesmerise, "Major Mesmerise Spell", "Major Mesmerise", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterMesmerise, "Greater Mesmerise Spell", "Greater Mesmerise", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                        
                    // PACIFY
                    create_entry(parent, &asset_server, Action::LesserPacify, "Lesser Pacify Spell", "Lesser Pacify", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorPacify, "Minor Pacify Spell", "Minor Pacify", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Pacify, "Pacify Spell", "Pacify", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorPacify, "Major Pacify Spell", "Major Pacify", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterPacify, "Greater Pacify Spell", "Greater Pacify", left, bottom,  font_size, width, height);
                        


                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // PERVADE
                    create_entry(parent, &asset_server, Action::LesserPervade, "Lesser Pervade Spell", "Lesser Pervade", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorPervade, "Minor Pervade Spell", "Minor Pervade", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Pervade, "Pervade Spell", "Pervade", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorPervade, "Major Pervade Spell", "Major Pervade", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterPervade, "Greater Pervade Spell", "Greater Pervade", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;

                    // POISON
                    create_entry(parent, &asset_server, Action::LesserPoison, "Lesser Poison Spell", "Lesser Poison", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorPoison, "Minor Poison Spell", "Minor Poison", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Poison, "Poison Spell", "Poison", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorPoison, "Major Poison Spell", "Major Poison", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterPoison, "Greater Poison Spell", "Greater Poison", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                        


                    // RECOVER
                    create_entry(parent, &asset_server, Action::LesserRecover, "Lesser Recover Spell", "Lesser Recover", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorRecover, "Minor Recover Spell", "Minor Recover", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Recover, "Recover Spell", "Recover", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorRecover, "Major Recover Spell", "Major Recover", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterRecover, "Greater Recover Spell", "Greater Recover", left, bottom,  font_size, width, height);
                        

                    // ----------------------------------------------------
                    // -------- PAGE 3
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size = 20.0;

                    parent // PAGE 3
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, &image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 3", &asset_server, font_size));
                        })
                        .insert(PageNumbers(PageNumber::Three))
                        ;
                });
        });      
}


pub fn build_assign_hotbar_window_page_3(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut left = 5.0;
    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
    let width = OPTIONS_HOTBAR_SLOT_WIDTH;
    let height = OPTIONS_HOTBAR_SLOT_HEIGHT;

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
        .insert(Name::new("AssignHotbarWindow"))
        .insert(AssignHotbarWindow)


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

                    
                    
                    // REFLECTION
                    create_entry(parent, &asset_server, Action::LesserReflection, "Lesser Reflection Spell", "Lesser Reflection", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorReflection, "Minor Reflection Spell", "Minor Reflection", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Reflection, "Reflection Spell", "Reflection", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorReflection, "Major Reflection Spell", "Major Reflection", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterReflection, "Greater Reflection Spell", "Greater Reflection", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;

                    

                    // REMEMBER
                    create_entry(parent, &asset_server, Action::LesserRemember, "Lesser Remember Spell", "Lesser Remember", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorRemember, "Minor Remember Spell", "Minor Remember", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Remember, "Remember Spell", "Remember", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorRemember, "Major Remember Spell", "Major Remember", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterRemember, "Greater Remember Spell", "Greater Remember", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                        


                    // RESURRECT
                    create_entry(parent, &asset_server, Action::LesserResurrect, "Lesser Resurrect Spell", "Lesser Resurrect", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorResurrect, "Minor Resurrect Spell", "Minor Resurrect", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Resurrect, "Resurrect Spell", "Resurrect", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorResurrect, "Major Resurrect Spell", "Major Resurrect", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterResurrect, "Greater Resurrect Spell", "Greater Resurrect", left, bottom,  font_size, width, height);
                        

                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;



                    // ROOT
                    create_entry(parent, &asset_server, Action::LesserRoot, "Lesser Root Spell", "Lesser Root", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorRoot, "Minor Root Spell", "Minor Root", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Root, "Root Spell", "Root", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorRoot, "Major Root Spell", "Major Root", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterRoot, "Greater Root Spell", "Greater Root", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // SERUM
                    create_entry(parent, &asset_server, Action::LesserSerum, "Lesser Serum Spell", "Lesser Serum", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorSerum, "Minor Serum Spell", "Minor Serum", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Serum, "Serum Spell", "Serum", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorSerum, "Major Serum Spell", "Major Serum", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterSerum, "Greater Serum Spell", "Greater Serum", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                        

                    // STUN
                    create_entry(parent, &asset_server, Action::LesserStun, "Lesser Stun Spell", "Lesser Stun", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorStun, "Minor Stun Spell", "Minor Stun", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Stun, "Stun Spell", "Stun", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorStun, "Major Stun Spell", "Major Stun", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterStun, "Greater Stun Spell", "Greater Stun", left, bottom,  font_size, width, height);
                        


                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    
                    // VENOM
                    create_entry(parent, &asset_server, Action::LesserVenom, "Lesser Venom Spell", "Lesser Venom", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorVenom, "Minor Venom Spell", "Minor Venom", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Venom, "Venom Spell", "Venom", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorVenom, "Major Venom Spell", "Major Venom", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterVenom, "Greater Venom Spell", "Greater Venom", left, bottom,  font_size, width, height);

                    // ----------------------------------------------------
                    // -------- PAGE 4
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size = 20.0;

                    parent // PAGE 4
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, &image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 4", &asset_server, font_size));
                        })
                        .insert(PageNumbers(PageNumber::Four))
                        ;
                });
        });      
}


pub fn build_assign_hotbar_window_page_4(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut left = 5.0;
    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
    let width = OPTIONS_HOTBAR_SLOT_WIDTH;
    let height = OPTIONS_HOTBAR_SLOT_HEIGHT;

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
        .insert(Name::new("AssignHotbarWindow"))
        .insert(AssignHotbarWindow)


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

                    
                    // ABILTIES

                    // BLEED
                    create_entry(parent, &asset_server, Action::LesserBleed, "Lesser Bleed Ability", "Lesser Bleed", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorBleed, "Minor Bleed Ability", "Minor Bleed", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Bleed, "Bleed Ability", "Bleed", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorBleed, "Major Bleed Ability", "Major Bleed", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterBleed, "Greater Bleed Ability", "Greater Bleed", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    
                    
                    // CRUSH
                    create_entry(parent, &asset_server, Action::LesserCrush, "Lesser Crush Ability", "Lesser Crush", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorCrush, "Minor Crush Ability", "Minor Crush", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Crush, "Crush Ability", "Crush", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorCrush, "Major Crush Ability", "Major Crush", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterCrush, "Greater Crush Ability", "Greater Crush", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;

                    
                    // EXHAUST
                    create_entry(parent, &asset_server, Action::LesserExhaust, "Lesser Exhaust Ability", "Lesser Exhaust", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorExhaust, "Minor Exhaust Ability", "Minor Exhaust", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Exhaust, "Exhaust Ability", "Exhaust", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorExhaust, "Major Exhaust Ability", "Major Exhaust", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterExhaust, "Greater Exhaust Ability", "Greater Exhaust", left, bottom,  font_size, width, height);
                    
                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // FLURRY
                    create_entry(parent, &asset_server, Action::LesserFlurry, "Lesser Flurry Ability", "Lesser Flurry", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorFlurry, "Minor Flurry Ability", "Minor Flurry", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Flurry, "Flurry Ability", "Flurry", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorFlurry, "Major Flurry Ability", "Major Flurry", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterFlurry, "Greater Flurry Ability", "Greater Flurry", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    

                    // FURY
                    create_entry(parent, &asset_server, Action::LesserFury, "Lesser Fury Ability", "Lesser Fury", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorFury, "Minor Fury Ability", "Minor Fury", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Fury, "Fury Ability", "Fury", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorFury, "Major Fury Ability", "Major Fury", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterFury, "Greater Fury Ability", "Greater Fury", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    
                    

                    // HEAVY BLOW
                    create_entry(parent, &asset_server, Action::LesserHeavyBlow, "Lesser Heavy Blow Ability", "Lesser Heavy Blow", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorHeavyBlow, "Minor Heavy Blow Ability", "Minor Heavy Blow", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::HeavyBlow, "Heavy Blow Ability", "Heavy Blow", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorHeavyBlow, "Major Heavy Blow Ability", "Major Heavy Blow", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterHeavyBlow, "Greater Heavy Blow Ability", "Greater Heavy Blow", left, bottom,  font_size, width, height);

                    
                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;



                    // INTERRUPT
                    create_entry(parent, &asset_server, Action::LesserInterrupt, "Lesser Interrupt Ability", "Lesser Interrupt", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorInterrupt, "Minor Interrupt Ability", "Minor Interrupt", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Interrupt, "Interrupt Ability", "Interrupt", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorInterrupt, "Major Interrupt Ability", "Major Interrupt", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterInterrupt, "Greater Interrupt Ability", "Greater Interrupt", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    

                    // MANA DRAIN
                    create_entry(parent, &asset_server, Action::LesserManaDrain, "Lesser Mana Drain Ability", "Lesser Mana Drain", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorManaDrain, "Minor Mana Drain Ability", "Minor Mana Drain", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::ManaDrain, "Mana Drain Ability", "Mana Drain", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorManaDrain, "Major Mana Drain Ability", "Major Mana Drain", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterManaDrain, "Greater Mana Drain Ability", "Greater Mana Drain", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    
                    

                    // PROTECT
                    create_entry(parent, &asset_server, Action::LesserProtect, "Lesser Protect Ability", "Lesser Protect", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorProtect, "Minor Protect Ability", "Minor Protect", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Protect, "Protect Ability", "Protect", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorProtect, "Major Protect Ability", "Major Protect", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterProtect, "Greater Protect Ability", "Greater Protect", left, bottom,  font_size, width, height);


                    // ----------------------------------------------------
                    // -------- PAGE 5
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size = 20.0;

                    parent // PAGE 5
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, &image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 5", &asset_server, font_size));
                        })
                        .insert(PageNumbers(PageNumber::Five))
                        ;
                
                });
        });      
}


pub fn build_assign_hotbar_window_page_5(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {

    let mut left = 5.0;
    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
    let width = OPTIONS_HOTBAR_SLOT_WIDTH;
    let height = OPTIONS_HOTBAR_SLOT_HEIGHT;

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
        .insert(Name::new("AssignHotbarWindow"))
        .insert(AssignHotbarWindow)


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

                    
                    // ABILTIES

                    // PROVOKE
                    create_entry(parent, &asset_server, Action::LesserProvoke, "Lesser Provoke Ability", "Lesser Provoke", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorProvoke, "Minor Provoke Ability", "Minor Provoke", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Provoke, "Provoke Ability", "Provoke", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorProvoke, "Major Provoke Ability", "Major Provoke", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterProvoke, "Greater Provoke Ability", "Greater Provoke", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                    
                    

                    // SLASH
                    create_entry(parent, &asset_server, Action::LesserSlash, "Lesser Slash Ability", "Lesser Slash", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorSlash, "Minor Slash Ability", "Minor Slash", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Slash, "Slash Ability", "Slash", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorSlash, "Major Slash Ability", "Major Slash", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterSlash, "Greater Slash Ability", "Greater Slash", left, bottom,  font_size, width, height);


                    // ----------------------------------------------------
                    // -------- PAGE 6
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size: f32 = 20.0;

                    parent // PAGE 6
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, &image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 6", &asset_server, font_size));
                        })
                        .insert(PageNumbers(PageNumber::Six))
                        ;
                });
        });      
}


pub fn build_assign_hotbar_window_page_6(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut left = 5.0;
    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
    let width = OPTIONS_HOTBAR_SLOT_WIDTH;
    let height = OPTIONS_HOTBAR_SLOT_HEIGHT;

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
        .insert(Name::new("AssignHotbarWindow"))
        .insert(AssignHotbarWindow)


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

                    
                    // HEALTH
                    create_entry(parent, &asset_server, Action::LesserHealth, "Lesser Health Potion", "Lesser Health", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorHealth, "Minor Health Potion", "Minor Health", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Health, "Health Potion", "Health", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorHealth, "Major Health Potion", "Major Health", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterHealth, "Greater Health Potion", "Greater Health", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // MANA
                    create_entry(parent, &asset_server, Action::LesserMana, "Lesser Mana Potion", "Lesser Mana", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorMana, "Minor Mana Potion", "Minor Mana", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Mana, "Mana Potion", "Mana", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorMana, "Major Mana Potion", "Major Mana", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterMana, "Greater Mana Potion", "Greater Mana", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                        

                    // STAMINA
                    create_entry(parent, &asset_server, Action::LesserStamina, "Lesser Stamina Potion", "Lesser Stamina", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorStamina, "Minor Stamina Potion", "Minor Stamina", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Stamina, "Stamina Potion", "Stamina", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorStamina, "Major Stamina Potion", "Major Stamina", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterStamina, "Greater Stamina Potion", "Greater Stamina", left, bottom,  font_size, width, height);
                        

                    // ----------------------------------------------------
                    // -------- NEW COLUMN
                    // ----------------------------------------------------
                    
                    left += CRAFTING_SLOT_LABEL_SPACER_WIDTH;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;

                    // DAMAGE
                    create_entry(parent, &asset_server, Action::LesserDamage, "Lesser Damage Potion", "Lesser Damage", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorDamage, "Minor Damage Potion", "Minor Damage", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Damage, "Damage Potion", "Damage", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorDamage, "Major Damage Potion", "Major Damage", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterDamage, "Greater Damage Potion", "Greater Damage", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // DEFENCE
                    create_entry(parent, &asset_server, Action::LesserDefence, "Lesser Defence Potion", "Lesser Defence", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorDefence, "Minor Defence Potion", "Minor Defence", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Defence, "Defence Potion", "Defence", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorDefence, "Major Defence Potion", "Major Defence", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterDefence, "Greater Defence Potion", "Greater Defence", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                        


                    // MAGIC DEFENCE
                    create_entry(parent, &asset_server, Action::LesserMagicDefence, "Lesser Magic Defence Potion", "Lesser Magic Defence", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorMagicDefence, "Minor Magic Defence Potion", "Minor Magic Defence", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MagicDefence, "Magic Defence Potion", "Magic Defence", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorMagicDefence, "Major Magic Defence Potion", "Major Magic Defence", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterMagicDefence, "Greater Magic Defence Potion", "Greater Magic Defence", left, bottom,  font_size, width, height);
                        

                    // ----------------------------------------------------
                    // -------- PAGE 7
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size = 20.0;

                    parent // PAGE 7
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, &image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 7", &asset_server, font_size));
                        })
                        .insert(PageNumbers(PageNumber::Seven))
                        ;
                });
        });      
}


pub fn build_assign_hotbar_window_page_7(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut left = 5.0;
    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
    let width = OPTIONS_HOTBAR_SLOT_WIDTH;
    let height = OPTIONS_HOTBAR_SLOT_HEIGHT;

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
        .insert(Name::new("AssignHotbarWindow"))
        .insert(AssignHotbarWindow)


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

                    
                    // BANDAGE
                    create_entry(parent, &asset_server, Action::Bandage, "Bandage", "Bandage", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;


                    // MEDITATE
                    create_entry(parent, &asset_server, Action::Meditate, "Meditate", "Meditate", left, bottom,  font_size, width, height);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    bottom -= 20.0;
                        

                    // REST
                    create_entry(parent, &asset_server, Action::Rest, "Rest", "Rest", left, bottom,  font_size, width, height);
                        

                    // ----------------------------------------------------
                    // -------- PAGE 1
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size = 20.0;

                    parent // PAGE 1
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, &image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 1", &asset_server, font_size));
                        })
                        .insert(PageNumbers(PageNumber::One))
                        ;
                });
        });      
}


pub fn close_assign_hotbar_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<AssignHotbarWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}


fn create_entry(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    action: Action,
    image_name: &str,
    slot_label: &str,
    left: f32,
    bottom: f32,
    font_size: f32,
    width: f32,
    height: f32,
) {
    let image_file_path = images::get_image(image_name.to_string() );
    
    parent // SPELL_SLOT
        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_file_path))
        .insert(SetHotbarSlot)
        .insert(ActionType (action))
        ;
    parent.spawn_bundle(labels::construct_label(slot_label, &asset_server, left + CRAFTING_SLOT_WIDTH +5.0, bottom +10.0, font_size));

}
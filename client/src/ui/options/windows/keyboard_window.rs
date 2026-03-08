
use std::collections::HashMap;

use bevy::prelude::*;

use crate::constants::keyboard::LocalKeyCode;
use crate::ui::ui_constants::*;

use crate::ui::components::buttons;
use crate::ui::components::labels;
use crate::ui::components::slots;

use crate::ui::options::windows::options_menu::OptionType;

use crate::constants::keyboard;

use crate::ui::options::windows::options_menu::OptionButtons;

use crate::Action;


#[derive(Component)]
pub struct KeyboardWindow;

#[derive(Component)]
pub struct KeyboardSlot;



// ----------------------------------------------
// Function builds Keyboard window

pub fn build_keyboard_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut left = 5.0;
    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;

    let font_size = 20.0;
    let width = 20.0;
    let height = 20.0;
    let image_file_path = "sprites/empty_cell.png";

    let keyboard_conf = keyboard::load_saved_keyboard_configuration("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/keyboard-conf.json");

    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(KEYBOARD_PANEL_WIDTH), Val::Px(INVENTORY_PANEL_HEIGHT_NEW - 50.0)),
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
        .insert(Name::new("KeyboardWindow"))
        .insert(KeyboardWindow)


        .with_children(|parent| {

            // Keyboard Panel: Fill background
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

                    // :: PLAYER SELECTION SLOTS
                    create_entry_without_action(parent, &asset_server, "1", "Select player 1", left, bottom,  font_size, width, height, image_file_path);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry_without_action(parent, &asset_server, "2", "Select player 2", left, bottom,  font_size, width, height, image_file_path);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry_without_action(parent, &asset_server, "3", "Select player 3", left, bottom,  font_size, width, height, image_file_path);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry_without_action(parent, &asset_server, "4", "Select player 4", left, bottom,  font_size, width, height, image_file_path);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry_without_action(parent, &asset_server, "5", "Select player 5", left, bottom,  font_size, width, height, image_file_path);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;

                    
                    // :: PLAYER MOVEMENT SLOTS
                    create_entry_without_action(parent, &asset_server, "W", "Move: Up", left, bottom,  font_size, width, height, image_file_path);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry_without_action(parent, &asset_server, "S", "Move: Down", left, bottom,  font_size, width, height, image_file_path);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry_without_action(parent, &asset_server, "A", "Move: Left", left, bottom,  font_size, width, height, image_file_path);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry_without_action(parent, &asset_server, "D", "Move: Right", left, bottom,  font_size, width, height, image_file_path);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;


                    // SPELLS
                    // :: FIRE
                    create_entry(parent, &asset_server, Action::FireTouch, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::FireDart, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::FireChannel, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Fireball, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Meteor, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Explosion, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;


                    // :: ANGER
                    create_entry(parent, &asset_server, Action::LesserAnger, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorAnger, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Anger, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorAnger, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterAnger, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;


                    // :: CALM
                    create_entry(parent, &asset_server, Action::LesserCalm, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorCalm, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Calm, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorCalm, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterCalm, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);


                    // -------------------
                    // NEW COLUMN
                    // -------------------

                    left += KEYBOARD_WIDTH_SPACER;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;


                    // :: CLARIFY
                    create_entry(parent, &asset_server, Action::LesserClarify, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorClarify, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Clarify, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorClarify, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterClarify, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: CONFUSE
                    create_entry(parent, &asset_server, Action::LesserConfuse, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorConfuse, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Confuse, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorConfuse, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterConfuse, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
            

                    // :: CURE
                    create_entry(parent, &asset_server, Action::LesserCure, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorCure, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Cure, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorCure, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterCure, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: DAMPEN
                    create_entry(parent, &asset_server, Action::LesserDampen, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorDampen, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Dampen, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorDampen, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterDampen, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: DRY
                    create_entry(parent, &asset_server, Action::LesserDry, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorDry, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Dry, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorDry, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterDry, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);


                    // -------------------
                    // NEW COLUMN
                    // -------------------

                    left += KEYBOARD_WIDTH_SPACER;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
                    

                    // :: FOCUS
                    create_entry(parent, &asset_server, Action::LesserFocus, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorFocus, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Focus, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorFocus, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterFocus, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: FORGET
                    create_entry(parent, &asset_server, Action::LesserForget, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorForget, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Forget, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorForget, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterForget, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: HATE
                    create_entry(parent, &asset_server, Action::LesserHate, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorHate, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Hate, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorHate, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterHate, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: HEAL
                    create_entry(parent, &asset_server, Action::LesserHeal, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorHeal, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Heal, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorHeal, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterHeal, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: KINDNESS
                    create_entry(parent, &asset_server, Action::LesserKindness, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorKindness, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Kindness, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorKindness, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterKindness, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);


                    // -------------------
                    // NEW COLUMN
                    // -------------------

                    left += KEYBOARD_WIDTH_SPACER;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
                    

                    // :: MESMERISE
                    create_entry(parent, &asset_server, Action::LesserMesmerise, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorMesmerise, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Mesmerise, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorMesmerise, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterMesmerise, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: PACIFY
                    create_entry(parent, &asset_server, Action::LesserPacify, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorPacify, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Pacify, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorPacify, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterPacify, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: PERVADE
                    create_entry(parent, &asset_server, Action::LesserPervade, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorPervade, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Pervade, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorPervade, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterPervade, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: POISON
                    create_entry(parent, &asset_server, Action::LesserPoison, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorPoison, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Poison, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorPoison, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterPoison, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: RECOVER
                    create_entry(parent, &asset_server, Action::LesserRecover, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorRecover, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Recover, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorRecover, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterRecover, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);


                    // -------------------
                    // NEW COLUMN
                    // -------------------

                    left += KEYBOARD_WIDTH_SPACER;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
                    

                    // :: REFLECTION
                    create_entry(parent, &asset_server, Action::LesserReflection, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorReflection, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Reflection, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorReflection, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterReflection, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: REMEMBER
                    create_entry(parent, &asset_server, Action::LesserRemember, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorRemember, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Remember, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorRemember, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterRemember, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: RESURRECT
                    create_entry(parent, &asset_server, Action::LesserResurrect, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorResurrect, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Resurrect, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorResurrect, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterResurrect, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: ROOT
                    create_entry(parent, &asset_server, Action::LesserRoot, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorRoot, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Root, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorRoot, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterRoot, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: SERUM
                    create_entry(parent, &asset_server, Action::LesserSerum, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorSerum, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Serum, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorSerum, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterSerum, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    

                    // ----------------------------------------------------
                    // -------- KEYBOARD PAGE 1 BUTTON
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
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 2", &asset_server, font_size));
                        })
                        .insert(OptionButtons(OptionType::Keyboard2))
                        ;
                    


                });
        });      
}



pub fn build_keyboard_window_2(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut left = 5.0;
    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;

    let font_size = 20.0;
    let width = 20.0;
    let height = 20.0;
    let image_file_path: &str = "sprites/empty_cell.png";


    let keyboard_conf = keyboard::load_saved_keyboard_configuration("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/keyboard-conf.json");

    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(KEYBOARD_PANEL_WIDTH), Val::Px(INVENTORY_PANEL_HEIGHT_NEW - 50.0)),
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
        .insert(Name::new("KeyboardWindow"))
        .insert(KeyboardWindow)


        .with_children(|parent| {

            // Keyboard Panel: Fill background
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


                    // :: STUN
                    create_entry(parent, &asset_server, Action::LesserStun, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorStun, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Stun, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorStun, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterStun, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;


                    // :: VENOM
                    create_entry(parent, &asset_server, Action::LesserVenom, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorVenom, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Venom, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorVenom, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterVenom, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: HEALTH POTION
                    create_entry(parent, &asset_server, Action::LesserHealth, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorHealth, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Health, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorHealth, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterHealth, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;


                    // :: MANA POTION
                    create_entry(parent, &asset_server, Action::LesserMana, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorMana, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Mana, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorMana, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterMana, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    
 
                    // :: STAMINA POTION
                    create_entry(parent, &asset_server, Action::LesserStamina, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorStamina, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Stamina, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorStamina, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterStamina, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);


                    // -------------------
                    // NEW COLUMN
                    // -------------------

                    left += KEYBOARD_WIDTH_SPACER;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
                    

                    // :: DAMAGE POTION
                    create_entry(parent, &asset_server, Action::LesserDamage, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorDamage, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Damage, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorDamage, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterDamage, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: DEFENCE POTION
                    create_entry(parent, &asset_server, Action::LesserDefence, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorDefence, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Defence, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorDefence, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterDefence, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;

 
                    // :: MAGIC DEFENCE POTION
                    create_entry(parent, &asset_server, Action::LesserMagicDefence, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorMagicDefence, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MagicDefence, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorMagicDefence, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterMagicDefence, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // ABILTIES
                    // :: BLEED
                    create_entry(parent, &asset_server, Action::LesserBleed, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorBleed, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Bleed, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorBleed, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterBleed, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: CRUSH
                    create_entry(parent, &asset_server, Action::LesserCrush, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorCrush, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Crush, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorCrush, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterCrush, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);


                    // -------------------
                    // NEW COLUMN
                    // -------------------

                    left += KEYBOARD_WIDTH_SPACER;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
                    

                    // :: EXHAUST
                    create_entry(parent, &asset_server, Action::LesserExhaust, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorExhaust, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Exhaust, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorExhaust, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterExhaust, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: FLURRY
                    create_entry(parent, &asset_server, Action::LesserFlurry, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorFlurry, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Flurry, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorFlurry, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterFlurry, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;


                    // :: FURY
                    create_entry(parent, &asset_server, Action::LesserFury, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorFury, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Fury, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorFury, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterFury, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;


                    // :: HEAVY BLOW
                    create_entry(parent, &asset_server, Action::LesserHeavyBlow, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorHeavyBlow, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::HeavyBlow, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorHeavyBlow, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterHeavyBlow, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: INTERRUPT
                    create_entry(parent, &asset_server, Action::LesserInterrupt, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorInterrupt, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Interrupt, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorInterrupt, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterInterrupt, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);


                    // -------------------
                    // NEW COLUMN
                    // -------------------

                    left += KEYBOARD_WIDTH_SPACER;
                    bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
                    

                    // :: MANA DRAIN
                    create_entry(parent, &asset_server, Action::LesserManaDrain, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorManaDrain, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::ManaDrain, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorManaDrain, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterManaDrain, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: PROTECT
                    create_entry(parent, &asset_server, Action::LesserProtect, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorProtect, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Protect, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorProtect, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterProtect, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    

                    // :: PROVOKE
                    create_entry(parent, &asset_server, Action::LesserProvoke, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorProvoke, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Provoke, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorProvoke, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterProvoke, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    bottom -= KEYBOARD_SLOT_HEIGHT;


                    // :: SLASH
                    create_entry(parent, &asset_server, Action::LesserSlash, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MinorSlash, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::Slash, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::MajorSlash, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);
                    bottom -= KEYBOARD_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, Action::GreaterSlash, left, bottom,  font_size, width, height, image_file_path, &keyboard_conf);


                    // ----------------------------------------------------
                    // -------- KEYBOARD PAGE 1 BUTTON
                    // ----------------------------------------------------

                    bottom = 5.0;
                    left = 695.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size = 20.0;

                    parent // ABILITY_PAGE_1_BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PAGE 1", &asset_server, font_size));
                        })
                        .insert(OptionButtons(OptionType::Keyboard))
                        ;



                });
        });      
}


pub fn close_keyboard_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<KeyboardWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}

fn create_entry(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    action: Action,
    left: f32,
    bottom: f32,
    font_size: f32,
    width: f32,
    height: f32,
    image_file_path: &str,
    keyboard_conf: &HashMap<LocalKeyCode, Action>,
) {
    parent // KEYBOARD_SLOT
        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, image_file_path))
        .with_children(|parent| {

            parent.spawn_bundle(buttons::construct_button_text( 
                keyboard::get_localkeycode_letter(&keyboard_conf, action).as_str(),     // a letter representing the KEY assigned to the ACTION
                &asset_server, font_size));
        })
        .insert(KeyboardSlot)
        .insert(action)
        ;
    parent.spawn_bundle(labels::construct_label( 
        keyboard::convert_action_to_label(action).as_str(),                             // a label of the format 'Cast: Action'
        &asset_server, left + KEYBOARD_SLOT_WIDTH + 5.0, bottom, font_size));
}


fn create_entry_without_action(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    slot_text: &str,
    slot_label: &str,
    left: f32,
    bottom: f32,
    font_size: f32,
    width: f32,
    height: f32,
    image_file_path: &str,
) {
    parent // KEYBOARD_SLOT
        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, image_file_path))
        .with_children(|parent| {
            parent.spawn_bundle(buttons::construct_button_text(slot_text, &asset_server, font_size));
        })
        .insert(KeyboardSlot)
        ;
    parent.spawn_bundle(labels::construct_label(slot_label, &asset_server, left + KEYBOARD_SLOT_WIDTH + 5.0, bottom, font_size));
}

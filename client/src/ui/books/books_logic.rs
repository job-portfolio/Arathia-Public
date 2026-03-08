
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::components::labels;
use crate::ui::components::slots;

use crate::constants::images;




// ----------------------------------------------
// Function builds spellbook slot

pub fn build_spellbook_slot(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    action_name: &str,
    left: f32,
    bottom: f32,
    is_learnt: bool
){
    let match_name = action_name.to_owned() + " Spell";
    let image_file_path = images::get_image(match_name);
    
    let learnt = match is_learnt {
        true => "Learned",
        false => "-"
    };

    let colour = match is_learnt {
        true => Color::GREEN,
        false => Color::WHITE
    };

    // commands
    parent.spawn_bundle(slots::construct_slot(&asset_server, left, bottom, BOOK_SLOT_WIDTH, BOOK_SLOT_HEIGHT, &image_file_path));
    parent.spawn_bundle(labels::construct_label(action_name, &asset_server, left + BOOK_SLOT_WIDTH + 10.0, bottom, FONT_SIZE_20));
    parent.spawn_bundle(labels::construct_label_with_colour(learnt, &asset_server, left + BOOK_SLOT_WIDTH + 200.0, bottom, FONT_SIZE_20, colour));
}



// ----------------------------------------------
// Function builds runebook slot

pub fn build_runebook_slot(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    action_name: &str,
    left: f32,
    bottom: f32,
    is_learnt: bool
){
    let match_name = action_name.to_owned() + " Ability";
    let image_file_path = images::get_image(match_name);
    
    let learnt = match is_learnt {
        true => "Learned",
        false => "-"
    };

    let colour = match is_learnt {
        true => Color::GREEN,
        false => Color::WHITE
    };

    // commands
    parent.spawn_bundle(slots::construct_slot(&asset_server, left, bottom, BOOK_SLOT_WIDTH, BOOK_SLOT_HEIGHT, &image_file_path));
    parent.spawn_bundle(labels::construct_label(action_name, &asset_server, left + BOOK_SLOT_WIDTH + 10.0, bottom, FONT_SIZE_20));
    parent.spawn_bundle(labels::construct_label_with_colour(learnt, &asset_server, left + BOOK_SLOT_WIDTH + 200.0, bottom, FONT_SIZE_20, colour));
}
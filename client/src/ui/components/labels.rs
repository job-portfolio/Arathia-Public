
use bevy::prelude::*;

use crate::battle::battle_feed;
use crate::battle::battle_feed::Colour;



// ----------------------------------------------
// Function builds a text label

pub fn construct_label(
    text: &str,
    asset_server: &Res<AssetServer>,
    left: f32,
    bottom: f32,
    font_size: f32
) -> TextBundle {

    TextBundle::from_section(
        text,
        TextStyle {
            font: asset_server.load("fonts/Symtext.ttf"),
            font_size: font_size,
            color: Color::WHITE,
        },
    )
    .with_style(Style {
        margin: UiRect::all(Val::Px(0.0)),
        position_type: PositionType::Absolute,
        position: UiRect {
            left: Val::Px(left),
            bottom: Val::Px(bottom),
            ..default()
        },
        ..default()
    })
}


// ----------------------------------------------
// Function builds a text label with colour

pub fn construct_label_with_colour(
    text: &str, 
    asset_server: &Res<AssetServer>, 
    left: f32, 
    bottom: f32, 
    font_size: f32, 
    color: Color) -> TextBundle {

    TextBundle::from_section(
        text,
        TextStyle {
            font: asset_server.load("fonts/Symtext.ttf"),
            font_size: font_size,
            color: color,
        },
    )
    .with_style(Style {
        margin: UiRect::all(Val::Px(5.0)),
        position_type: PositionType::Absolute,
        position: UiRect {
            left: Val::Px(left),
            bottom: Val::Px(bottom),
            ..default()
        },
        ..default()
    })
}



// ----------------------------------------------
// Function builds a text label with colour

pub fn construct_feed_text(text: &str, colour: &Colour, asset_server: &Res<AssetServer>, left: f32, bottom: f32, font_size: f32) -> TextBundle {

    let text_colour = battle_feed::feed_colour_conversion(colour);

    TextBundle::from_section(
        text,
        TextStyle {
            font: asset_server.load("fonts/Symtext.ttf"),
            font_size: font_size,
            color: text_colour,
        },
    )
    .with_style(Style {
        margin: UiRect::all(Val::Px(5.0)),
        position_type: PositionType::Absolute,
        position: UiRect {
            left: Val::Px(left),
            bottom: Val::Px(bottom),
            ..default()
        },
        ..default()
    })
}
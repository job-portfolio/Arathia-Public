
use bevy::prelude::*;

use crate::ui::ui_constants::*;


#[derive(Component)]
pub struct NotificationWindow;

#[derive(Component)]
pub struct NotificationButton;



// ------------------------------------------------------------------------------------------------------------------------
// Function builds a button with absolute positioning

pub fn construct_button(
    asset_server: &Res<AssetServer>,
    left: f32,
    bottom: f32,
    width: f32,
    height: f32,
    image_filepath: &str 
) -> ButtonBundle {

    ButtonBundle {
        style: Style {
            size: Size::new(Val::Px(width), Val::Px(height)),
            margin: UiRect::all(Val::Auto),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(left),
                    bottom: Val::Px(bottom),
                    ..default()
                },
            ..Default::default()
        },
        color: NORMAL_BUTTON.into(),
        image: UiImage(asset_server.load(image_filepath)),

        ..Default::default()
    }
}



// ------------------------------------------------------------------------------------------------------------------------
// Function builds a button without absolute positioning

pub fn construct_button_no_absolute(
    asset_server: &Res<AssetServer>,
    width: f32,
    height: f32,
    image_file_path: &str 
) -> ButtonBundle {
    ButtonBundle {
        style: Style {
            size: Size::new(Val::Px(width), Val::Px(height)),
            margin: UiRect::all(Val::Auto),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..Default::default()
        },
        color: NORMAL_BUTTON.into(),
        image: UiImage(asset_server.load(image_file_path)),
        ..Default::default()
    }
}



// ------------------------------------------------------------------------------------------------------------------------
// Function builds a button with scaling

pub fn construct_button_with_scaling(
    asset_server: &Res<AssetServer>,
    left: f32,
    bottom: f32,
    image: &str,
    scaling: f32
) -> ButtonBundle {

    ButtonBundle {
        style: Style {
            size: Size::new(Val::Px( PLAYER_SPRITE_WIDTH * scaling ), Val::Px( PLAYER_SPRITE_HEIGHT * scaling)),
            margin: UiRect::all(Val::Auto),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(left),
                    bottom: Val::Px(bottom),
                    ..default()
                },
            ..Default::default()
        },
        color: NORMAL_BUTTON.into(),
        image: UiImage(asset_server.load(image)),
        ..Default::default()
    }
}



// ------------------------------------------------------------------------------------------------------------------------
// Function builds text for a button.
pub fn construct_button_text(
    text: &str, 
    asset_server: &Res<AssetServer>,
    font_size: f32
) -> TextBundle {

    TextBundle::from_section(
        text,
        TextStyle {
            font: asset_server.load("fonts/Symtext.ttf"),
            font_size: font_size,
            color: Color::rgb(0.9, 0.9, 0.9),
        },
    )
}



// ------------------------------------------------------------------------------------------------------------------------
// Function builds text for a button.
pub fn construct_button_text_with_bottom(
    value: &str, 
    asset_server: &Res<AssetServer>,
    bottom: f32
) -> TextBundle {

    TextBundle::from_section(
        value,
        TextStyle {
            font: asset_server.load("fonts/Symtext.ttf"),
            font_size: 20.0,
            color: Color::rgb(0.9, 0.9, 0.9),
        },
    )
    .with_style(Style {
        position_type: PositionType::Absolute,
        position: UiRect {
            bottom: Val::Px(bottom),
            ..default()
        },
        ..default()
    })
}



// ------------------------------------------------------------------------------------------------------------------------
// Function builds arrow for the battle window

pub fn build_battle_window_arrow(
    asset_server: &Res<AssetServer>,
    left: f32,
    bottom: f32,
    image: &str,
) -> ButtonBundle {

    ButtonBundle {
        style: Style {
            size: Size::new(Val::Px( BATTLE_ARROW_WIDTH ), Val::Px( BATTLE_ARROW_HEIGHT )),
            margin: UiRect::all(Val::Auto),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(left),
                    bottom: Val::Px(bottom),
                    ..default()
                },
            ..Default::default()
        },
        color: NORMAL_BUTTON.into(),
        image: UiImage(asset_server.load(image)),
        ..Default::default()
    }
}



// ------------------------------------------------------------------------------------------------------------------------
// Function builds player sprite

pub fn build_player_sprite(
    asset_server: &Res<AssetServer>,
    left: f32,
    bottom: f32,
    image: &str,
    scaling: f32
) -> ButtonBundle {

    ButtonBundle {
        style: Style {
            size: Size::new(Val::Px( PLAYER_SPRITE_WIDTH * scaling ), Val::Px( PLAYER_SPRITE_HEIGHT * scaling)),
            margin: UiRect::all(Val::Auto),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(left),
                    bottom: Val::Px(bottom),
                    ..default()
                },
            ..Default::default()
        },
        color: NORMAL_BUTTON.into(),
        image: UiImage(asset_server.load(image)),
        ..Default::default()
    }
}



// ------------------------------------------------------------------------------------------------------------------------
// Function builds a button with absolute positioning

pub fn construct_character_portrait_button(
    asset_server: &Res<AssetServer>,
    left: f32,
    bottom: f32,
    width: f32,
    height: f32,
    image_filepath: &str 
) -> ButtonBundle {

    ButtonBundle {
        style: Style {
            size: Size::new(Val::Px(width), Val::Px(height)),
            margin: UiRect::all(Val::Auto),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(left),
                    bottom: Val::Px(bottom),
                    ..default()
                },
            ..Default::default()
        },
        color: NORMAL_BUTTON.into(),
        image: UiImage(asset_server.load(image_filepath)),

        ..Default::default()
    }
}
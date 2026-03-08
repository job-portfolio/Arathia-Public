
use bevy::prelude::*;

use crate::ui::ui_constants::*;
// INVENTORY_SLOT_WIDTH
// INVENTORY_SLOT_HEIGHT

pub fn construct_slot(
    asset_server: &Res<AssetServer>,
    left: f32,
    bottom: f32,
    width: f32,
    height: f32,
    // file_path: &String
    file_path: &str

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
        // image: UiImage(asset_server.load(file_path.as_str())),
        image: UiImage(asset_server.load(file_path)),

        ..Default::default()
    }
}
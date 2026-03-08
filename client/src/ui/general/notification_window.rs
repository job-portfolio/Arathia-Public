use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;
use crate::ui::components::labels::*;



#[derive(Component, Inspectable)]
pub struct NotificationWindow;



// ----------------------------------------------
// Function builds Item Details window

pub fn build_notification_window(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    title: &str,
    message: &str,
    colour: Color
) {
    // const NOTIFICATION_WINDOW_BOTTOM: f32 = 255.0;
    const NOTIFICATION_WINDOW_BOTTOM: f32 = 175.0;

    const NOTIFICATION_WINDOW_LEFT: f32 = SIDE_PANEL_WIDTH + INVENTORY_PANEL_WIDTH_NEW + 5.0 + 215.0;
    const NOTIFICATION_WINDOW_WIDTH: f32 = 278.0;
    const NOTIFICATION_WINDOW_HEIGHT: f32 = 80.0;
    

    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                // size: Size::new(Val::Px(278.0), Val::Px(620.0)),
                size: Size::new(Val::Px(NOTIFICATION_WINDOW_WIDTH), Val::Px(NOTIFICATION_WINDOW_HEIGHT)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(NOTIFICATION_WINDOW_LEFT),
                    bottom: Val::Px(NOTIFICATION_WINDOW_BOTTOM),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("NotificationWindow"))
        .insert(NotificationWindow)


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

                    let left = 5.0;
                    let mut bottom = NOTIFICATION_WINDOW_HEIGHT - 40.0;
                    let font_size = 15.0;

                    parent.spawn_bundle(construct_label_with_colour(title, &asset_server, left, bottom, font_size, colour));

                    bottom -= 30.0;

                    parent.spawn_bundle(construct_label_with_colour(message, &asset_server, left, bottom, font_size, Color::WHITE));

                });
        });      
}


pub fn despawn_notification_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<NotificationWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
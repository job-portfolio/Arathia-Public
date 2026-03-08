
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;

use crate::ui::overlay::overlay_ui::OverlayMenuButtons;
use crate::ui::overlay::overlay_ui::ButtonType;

#[derive(Component, Inspectable)]
pub struct BottomWindow;



// ------------------------------------------------------------------------
// Function build the bottom panel

pub fn build_bottom_panel(
    mut commands: Commands, 
    asset_server: Res<AssetServer>,
) {
    commands
        .spawn_bundle(NodeBundle { // root
            style: Style {
                size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                justify_content: JustifyContent::SpaceBetween,
                ..Default::default()
            },
            color: Color::NONE.into(),
            ..Default::default()
        })
        .insert(Name::new("BottomWindow"))
        .insert(BottomWindow)

        .with_children(|parent| {
            
            // Bottom Panel: create box
            parent 
                .spawn_bundle(NodeBundle {
                    style: Style {
                        size: Size::new(Val::Percent(100.0), Val::Px(100.0)),
                        border: UiRect::all(Val::Px(5.0)),
                        ..Default::default()
                    },
                    color: Color::rgb(0.1, 0.1, 0.1).into(),
                    ..Default::default()
                })
                .with_children(|parent| {

                    // Bottom Panel: fill background
                    parent 
                        .spawn_bundle(NodeBundle {
                            style: Style {
                                size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
                                align_items: AlignItems::FlexEnd,
                                ..Default::default()
                            },
                            color: Color::rgb(0.2, 0.2, 0.2).into(),
                            ..Default::default()
                        })
                        .with_children(|parent| {

                            let width = OVERLAY_BUTTON_WIDTH;
                            let height = OVERLAY_BUTTON_HEIGHT;
                            let image_file_path = "sprites/button.png";
                            let font_size = 30.0;

                            // PLAYER BUTTON
                            parent 
                                .spawn_bundle(buttons::construct_button_no_absolute(&asset_server, width, height, image_file_path))
                                .with_children(|parent| {
                                    parent.spawn_bundle(buttons::construct_button_text("PROFILE", &asset_server, font_size));
                                })
                                .insert(OverlayMenuButtons(ButtonType::Profile));

                            // BAG BUTTON
                            parent 
                                .spawn_bundle(buttons::construct_button_no_absolute(&asset_server, width, height, image_file_path))
                                .with_children(|parent| {
                                    parent.spawn_bundle(buttons::construct_button_text("BAG", &asset_server, font_size));
                                })
                                .insert(OverlayMenuButtons(ButtonType::Bag));

                            // BOOKS BUTTON
                            parent 
                                .spawn_bundle(buttons::construct_button_no_absolute(&asset_server, width, height, image_file_path))
                                .with_children(|parent| {
                                    parent.spawn_bundle(buttons::construct_button_text("BOOKS", &asset_server, font_size));
                                })
                                .insert(OverlayMenuButtons(ButtonType::Books));

                            // CRAFT BUTTON
                            parent 
                                .spawn_bundle(buttons::construct_button_no_absolute(&asset_server, width, height, image_file_path))
                                .with_children(|parent| {
                                    parent.spawn_bundle(buttons::construct_button_text("CRAFT", &asset_server, font_size));
                                })
                                .insert(OverlayMenuButtons(ButtonType::Craft));

                            // LEARN BUTTON
                            parent 
                                .spawn_bundle(buttons::construct_button_no_absolute(&asset_server, width, height, image_file_path))
                                .with_children(|parent| {
                                    parent.spawn_bundle(buttons::construct_button_text("LEARN", &asset_server, font_size));
                                })
                                .insert(OverlayMenuButtons(ButtonType::Learn));

                            // SHOP BUTTON
                            parent 
                                .spawn_bundle(buttons::construct_button_no_absolute(&asset_server, width, height, image_file_path))
                                .with_children(|parent| {
                                    parent.spawn_bundle(buttons::construct_button_text("SHOP", &asset_server, font_size));
                                })
                                .insert(OverlayMenuButtons(ButtonType::Shop));

                            // BATTLE BUTTON
                            parent 
                                .spawn_bundle(buttons::construct_button_no_absolute(&asset_server, width, height, image_file_path))
                                .with_children(|parent| {
                                    parent.spawn_bundle(buttons::construct_button_text("BATTLE", &asset_server, font_size));
                                })
                                .insert(OverlayMenuButtons(ButtonType::Battle));

                            // OPTION BUTTON
                            parent 
                                .spawn_bundle(buttons::construct_button_no_absolute(&asset_server, width, height, image_file_path))
                                .with_children(|parent| {
                                    parent.spawn_bundle(buttons::construct_button_text("OPTIONS", &asset_server, font_size));
                                })
                                .insert(OverlayMenuButtons(ButtonType::Options));

                            // EXIT BUTTON
                            parent 
                                .spawn_bundle(buttons::construct_button_no_absolute(&asset_server, width, height, image_file_path))
                                .with_children(|parent| {
                                    parent.spawn_bundle(buttons::construct_button_text("QUIT", &asset_server, font_size));
                                })
                                .insert(OverlayMenuButtons(ButtonType::Exit));
                        });
                });
        });
}

pub fn despawn_bottom_panel_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<BottomWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
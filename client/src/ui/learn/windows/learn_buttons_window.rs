
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::components::buttons;
use crate::ui::ui_constants::*;

use crate::ui::overlay::overlay_ui::PlayerSelected;



#[derive(Component, Inspectable)]
pub struct LearnButtonsWindow;

#[derive(Component, Inspectable)]
pub struct LearnButton;





// ----------------------------------------------
// Function buils Learn Button window for Player 1 and Player 2

pub fn build_learn_buttons_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(EQUIPMENT_PANEL_WIDTH), Val::Px(INVENTORY_PANEL_HEIGHT_NEW)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(LEARN_BUTTON_WINDOW_LEFT),
                    bottom: Val::Px(LEARN_BUTTON_WINDOW_BOTTOM),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("LearnButtonsWindow"))
        .insert(LearnButtonsWindow)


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

                    let left = PLAYER_PANEL_WIDTH_NEW + INVENTORY_PANEL_WIDTH_NEW + 150.0 - 20.0;
                    let mut bottom = 44.0;
                    let width = LEARN_BUTTON_WIDTH;
                    let height = LEARN_BUTTON_HEIGHT;
                    let image_file_path = "sprites/button.png";
                    let font_size = 15.0;

                    
                    // ----------------------------------------------------
                    // -------- PLAYER 1 LEARN BUTTON
                    // ----------------------------------------------------

                    parent 
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PLAYER 1 LEARN", &asset_server, font_size));
                        })
                        .insert(LearnButton)
                        .insert(PlayerSelected::Player1)
                        ;
                    
                    bottom -= LEARN_BUTTON_HEIGHT;


                    // ----------------------------------------------------
                    // -------- PLAYER 2 LEARN BUTTON
                    // ----------------------------------------------------

                    parent 
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PLAYER 2 LEARN", &asset_server, font_size));
                        })
                        .insert(LearnButton)
                        .insert(PlayerSelected::Player2)
                        ;
                    
                    bottom -= LEARN_BUTTON_HEIGHT;


                    // ----------------------------------------------------
                    // -------- PLAYER 3 LEARN BUTTON
                    // ----------------------------------------------------

                    parent 
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("PLAYER 3 LEARN", &asset_server, font_size));
                        })
                        .insert(LearnButton)
                        .insert(PlayerSelected::Player3)
                        ;
                });
        });      
}

pub fn despawn_learn_buttons_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<LearnButtonsWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
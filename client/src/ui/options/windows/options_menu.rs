
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;





#[derive(Component)]
pub struct OptionsWindow;

#[derive(Component)]
pub struct OptionButtons( pub OptionType );

#[derive(PartialEq, Copy, Clone)]
pub enum OptionType {
    Keyboard,
    Keyboard2,
    Hotbar,
    Music,
    Mouse,
}




// ----------------------------------------------
// Function builds Options Menu window

pub fn build_options_menu_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW - 400.0 + 123.0), Val::Px(CRAFTING_BUTTON_HEIGHT + 20.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT + INVENTORY_PANEL_HEIGHT_NEW - 60.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("OptionsWindow"))
        .insert(OptionsWindow)


        .with_children(|parent| {

            // Fill background of Options menu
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
                    let button = 0.0 + 5.0;
                    let width: f32 = CRAFTING_BUTTON_WIDTH;
                    let height: f32 = CRAFTING_BUTTON_HEIGHT;
                    let image_file_path: &str = "sprites/button.png";
                    let font_size = 20.0;

                    
                    parent // KEYBOARD BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, button, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("KEYBOARD", &asset_server, font_size));
                        })
                        .insert(OptionButtons(OptionType::Keyboard))
                        ;
                    
                    left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    

                    
                    parent // HOTBAR BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, button, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("HOTBAR", &asset_server, font_size));
                        })
                        .insert(OptionButtons(OptionType::Hotbar))
                        ;
                    
                    left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    

                    
                    parent // MOUSE BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, button, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("MOUSE", &asset_server, font_size));
                        })
                        .insert(OptionButtons(OptionType::Mouse))
                        ;
                    
                    left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // MUSIC BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, button, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("MUSIC", &asset_server, font_size));
                        })
                        .insert(OptionButtons(OptionType::Music))
                        ;
                })
                ;
        });    
}

pub fn close_options_menu_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<OptionsWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
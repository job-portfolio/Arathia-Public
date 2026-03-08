
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;



#[derive(Component, Inspectable)]
pub struct BookMenuWindow;

#[derive(Component)]
pub struct BookButtons( pub BookType );

#[derive(PartialEq, Copy, Clone)]
pub enum BookType {
    Player1SpellBook,
    Player1RuneBook,
    Player2SpellBook,
    Player2RuneBook,
    Player3SpellBook,
    Player3RuneBook,
}






// ----------------------------------------------
// Function builds Book Menu Window

pub fn build_book_menu_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(BOOK_WINDOW_MENU_WIDTH), Val::Px(BOOK_WINDOW_MENU_HEIGHT)),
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
        .insert(Name::new("BookMenuWindow"))
        .insert(BookMenuWindow)


        .with_children(|parent| {
            parent // top window: BG fill 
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
                    let bottom = 0.0 + 5.0;
                    let width = BOOK_MENU_BUTTON_WIDTH;
                    let height = BOOK_MENU_BUTTON_HEIGHT;
                    let image_file_path = "sprites/button.png";
                    let font_size = 20.0;


                    
                    parent // SPELL BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("Player 1 Spell Book", &asset_server, font_size));
                        })
                        .insert(BookButtons(BookType::Player1SpellBook))
                        ;
                    
                    left += BOOK_MENU_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // ABILITY BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("Player 1 Rune Book", &asset_server, font_size));
                        })
                        .insert(BookButtons(BookType::Player1RuneBook))
                        ;
                    
                    left += BOOK_MENU_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // SPELL BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("Player 2 Spell Book", &asset_server, font_size));
                        })
                        .insert(BookButtons(BookType::Player2SpellBook))
                        ;
                    
                    left += BOOK_MENU_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // ABILITY BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("Player 2 Rune Book", &asset_server, font_size));
                        })
                        .insert(BookButtons(BookType::Player2RuneBook))
                        ;
                    
                    left += BOOK_MENU_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;


                    parent // SPELL BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("Player 3 Spell Book", &asset_server, font_size));
                        })
                        .insert(BookButtons(BookType::Player3SpellBook))
                        ;
                    
                    left += BOOK_MENU_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // ABILITY BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("Player 3 Rune Book", &asset_server, font_size));
                        })
                        .insert(BookButtons(BookType::Player3RuneBook))
                        ;
                })
                ;
        });    
}

pub fn despawn_book_menu_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<BookMenuWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
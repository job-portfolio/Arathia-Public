
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;



#[derive(Component, Inspectable)]
pub struct ShopMenuWindow;

#[derive(Component)]
pub struct ShopButtons( pub ShopType );

#[derive(PartialEq, Copy, Clone)]
pub enum ShopType {
    Material,
    Reagent,
    Crystal,
    Soul,
}


// ----------------------------------------------
// Function build shop menu window

pub fn build_shop_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW), Val::Px(CRAFTING_BUTTON_HEIGHT + 20.0)),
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
        .insert(Name::new("ShopMenuWindow"))
        .insert(ShopMenuWindow)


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
                    let width = SHOP_MENU_BUTTON_WIDTH;
                    let height = SHOP_MENU_BUTTON_HEIGHT;
                    let image_file_path = "sprites/button.png";
                    let font_size = 20.0;

                    
                    parent // WEAPON BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("MATERIALS", &asset_server, font_size));
                        })
                        .insert(ShopButtons(ShopType::Material))
                        ;
                    
                        left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // ARMOUR BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("REAGENTS", &asset_server, font_size));
                        })
                        .insert(ShopButtons(ShopType::Reagent))
                        ;
                    
                        left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // SPELLS BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("CRYSTALS", &asset_server, font_size));
                        })
                        .insert(ShopButtons(ShopType::Crystal))
                        ;
                    
                        left += CRAFTING_BUTTON_WIDTH + CRAFTING_BUTTON_WIDTH_SPACER;
                    
                    
                    parent // ABILITIES BUTTON
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("SOULS", &asset_server, font_size));
                        })
                        .insert(ShopButtons(ShopType::Soul))
                        ;

                })
                ;
        });    
}

pub fn despawn_shop_menu(
    mut commands: Commands,
    mut window_query: Query<Entity, With<ShopMenuWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
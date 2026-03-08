
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;


#[derive(Component)]
pub struct TransactionButtons( pub TransactionType);

#[derive(PartialEq, Copy, Clone)]
pub enum TransactionType {
    Buy1,
    Buy10,
    Sell1,
    Sell10,
}


#[derive(Component, Inspectable)]
pub struct TransactionButtonWindow;



pub fn build_shop_transaction_buttons_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(EQUIPMENT_PANEL_WIDTH), Val::Px(INVENTORY_PANEL_HEIGHT_NEW)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + 0.0),
                    bottom: Val::Px(100.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("TransactionButtonWindow"))
        .insert(TransactionButtonWindow)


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

                    let mut bottom = 0.0;
                    let mut left = PLAYER_PANEL_WIDTH_NEW + INVENTORY_PANEL_WIDTH_NEW + 135.0;
                    let width = SHOP_TRANSACTION_BUTTON_WIDTH;
                    let height = SHOP_TRANSACTION_BUTTON_HEIGHT;
                    let image_file_path = "sprites/button.png";
                    let font_size = 20.0;

                    // SHOP BUTTONS

                    parent 
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("BUY 10", &asset_server, font_size));
                        })
                        .insert(TransactionButtons ( TransactionType::Buy10 ) )
                        ;
                    

                        bottom += 50.0;

                    parent 
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("BUY 1", &asset_server, font_size));
                        })
                        .insert(TransactionButtons ( TransactionType::Buy1 ) )
                        ;


                        bottom = 0.0;
                        left += 120.0;

                    parent 
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("SELL 10", &asset_server, font_size));
                        })
                        .insert(TransactionButtons ( TransactionType::Sell10 ) )
                        ;


                        bottom += 50.0;

                    parent 
                        .spawn_bundle(buttons::construct_button(&asset_server, left, bottom, width, height, image_file_path))
                        .with_children(|parent| {
                            parent.spawn_bundle(buttons::construct_button_text("SELL 1", &asset_server, font_size));
                        })
                        .insert(TransactionButtons ( TransactionType::Sell1 ) )
                        ;
                });
        });      
}

pub fn despawn_shop_transaction_buttons_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<TransactionButtonWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
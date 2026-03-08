
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::shop::shop_ui;





#[derive(Component, Inspectable)]
pub struct ReagentWindow;




// ----------------------------------------------
// Function builds list of reagents for sale

pub fn build_reagent_list(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW), Val::Px(INVENTORY_PANEL_HEIGHT_NEW)),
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
        .insert(Name::new("ReagentWindow"))
        .insert(ReagentWindow)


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
                    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
                    let width = SHOP_SLOT_WIDTH;
                    let height = SHOP_SLOT_HEIGHT;
                    let font_size = 20.0;

                    
                    // REAGENT
                    shop_ui::create_entry(parent, &asset_server, "Bayleaf",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Chickweed", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Mugwort", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Sage", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Senna", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Thistle", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Willow", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Yarrow", left, bottom,  width, height, font_size);

                });
        });  
}


pub fn close_reagent_list(
    mut commands: Commands,
    mut armour_window_query: Query<Entity, With<ReagentWindow>>
){
    // despawn the item_details_panel that currently exists
    let armour_window = armour_window_query.single_mut();
    commands.entity(armour_window).despawn_recursive();
}
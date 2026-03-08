
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::shop::shop_ui;






#[derive(Component, Inspectable)]
pub struct CrytalWindow;





// ----------------------------------------------
// Function builds list of crystals for sale

pub fn build_crystal_list(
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
        .insert(Name::new("CrytalWindow"))
        .insert(CrytalWindow)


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
                    shop_ui::create_entry(parent, &asset_server, "Amethyst",  left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Jasper", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Lapis Lazuli", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Obsidian", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Peridot", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Quartz", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Sapphire", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    shop_ui::create_entry(parent, &asset_server, "Tigers Eye", left, bottom,  width, height, font_size);
                    
                });
        });      
}


pub fn close_crystal_list(
    mut commands: Commands,
    mut spell_window_query: Query<Entity, With<CrytalWindow>>
){
    // despawn the item_details_panel that currently exists
    let spell_window = spell_window_query.single_mut();
    commands.entity(spell_window).despawn_recursive();
}
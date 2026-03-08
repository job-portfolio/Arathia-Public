

use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::inventory::inventory_logic::Inventory;
use crate::load;

use crate::ui::ui_constants::*;
use crate::ui::components::slots;

use crate::constants::images;

#[derive(Component, Inspectable)]
pub struct DismantleWindow;

#[derive(Component, Inspectable)]
pub struct DismantleSlot;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Inspectable, Component)]
pub struct SelectedDismantleItem {
    pub inventory_reference: u32,
}



// ----------------------------------------------
// Function builds Dismantle Window

pub fn build_dismantle_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    let mut sprite = TextureAtlasSprite::new(1);
    sprite.color = Color::rgb(0.3, 0.3, 0.9);
    sprite.custom_size = Some(Vec2::splat(1.0));

    let inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");

    // let x = commands
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW), Val::Px(INVENTORY_PANEL_HEIGHT_NEW)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("DismantleWindow"))
        .insert(DismantleWindow)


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

                    let mut left = 1.0;
                    let mut bottom = 1.0;
                    let width: f32 = INVENTORY_SLOT_WIDTH;
                    let height: f32 = INVENTORY_SLOT_HEIGHT;
                    let mut inventory_reference = 1;

                    let number_of_dismantle_slot_rows = 9;
                    let number_of_dismantle_slot_columns = 11;

                    for _row in 1..=number_of_dismantle_slot_rows {
                        
                        for _column in 1..=number_of_dismantle_slot_columns {
                        
                            create_dismantle_slot(parent, &asset_server, &inventory, inventory_reference, left, bottom,  width, height);
                            left += INVENTORY_SLOT_WIDTH;
                            inventory_reference += 1;
                        }

                        left = 1.0;
                        bottom += 75.0;
                        inventory_reference += 1;
                    }
                });
        });    
}

pub fn close_dismantle_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<DismantleWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}


pub fn create_dismantle_slot(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    inventory: &Inventory,
    inventory_reference: u32,
    left: f32,
    bottom: f32,
    width: f32,
    height: f32,
) {
    let image = images::get_image( inventory.get_item_with_safety(inventory_reference).name);
    
    parent // DISMANTLE SLOT
        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image ))
        .insert(DismantleSlot)
        .insert(SelectedDismantleItem { inventory_reference: inventory_reference })
        ;
}
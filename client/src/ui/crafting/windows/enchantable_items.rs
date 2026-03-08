
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::inventory::inventory_logic::Inventory;
use crate::load;

use crate::ui::ui_constants::*;
use crate::ui::components::slots;

use crate::constants::images;





#[derive(Component, Inspectable)]
pub struct EnchantableItemWindow;

#[derive(Component, Inspectable)]
pub struct EnchantableItemSlot;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Inspectable, Component)]
pub struct SelectedEnchantableItem {
    pub inventory_reference: u32,
}





// ----------------------------------------------
// Function builds a list of items that can be enchanted

pub fn build_enchantable_item_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    let mut sprite = TextureAtlasSprite::new(1);
    sprite.color = Color::rgb(0.3, 0.3, 0.9);
    sprite.custom_size = Some(Vec2::splat(1.0));

    let i: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");
    
    let inventory: Inventory = i.get_weapons_and_armour();

    let mut inventory_iterator = inventory.inventory.iter();


    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW), Val::Px(ENCHANTABLE_ITEMS_WINDOW_HEIGHT)),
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
        .insert(Name::new("EnchantableItemWindow"))
        .insert(EnchantableItemWindow)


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
                    

                    let number_of_enchantable_item_slot_rows = 6;
                    let number_of_enchantable_item_slot_columns= 11;
                    

                    for _row in 1..=number_of_enchantable_item_slot_rows {

                        for _column in 1..=number_of_enchantable_item_slot_columns {
                        
                            let inventory_reference: u32 = match inventory_iterator.next() {
                                Some(index) => *index.0,
                                None => 0
                            };
                        
                            create_enchantable_item_slot(parent, &asset_server, &inventory, inventory_reference, left, bottom,  width, height);
                            left += INVENTORY_SLOT_WIDTH;
                        }

                        left = 1.0;
                        bottom += 75.0;
                    }
                });
        });    
}

pub fn close_enchantable_item_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<EnchantableItemWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}


pub fn create_enchantable_item_slot(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    inventory: &Inventory,
    inventory_reference: u32,
    left: f32,
    bottom: f32,
    width: f32,
    height: f32,
) {
    let image = images::get_image( inventory.get_item_with_safety(inventory_reference).name );

    parent // ENCHANTABLE ITEM SLOT
        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image))
        .insert(EnchantableItemSlot)
        .insert(SelectedEnchantableItem { inventory_reference: inventory_reference })
        ;
}
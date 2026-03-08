
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::items::Item;
use crate::items::ItemType;

use crate::ui::ui_constants::*;
use crate::ui::components::buttons::*;
use crate::ui::components::labels::*;



#[derive(Component, Inspectable)]
pub struct ScrollDetailsWindow;



// -----------------------------------
// Function builds Scroll Details Window
//      NOTE:: This function is only different to Item Details because it used the identifying component "ScrollDetailsWindow" that ensure the window closes separately to "Item Details" window

pub fn build_scroll_details_window(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    item: &Item
) {
    let window_left: f32 = PLAYER_PANEL_WIDTH + INVENTORY_PANEL_WIDTH - 251.0;
    let window_bottom: f32 = BOTTOM_PANEL_HEIGHT + 75.0;
    
    let font_size = 20.0;

    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(278.0), Val::Px(620.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(window_left),
                    bottom: Val::Px(window_bottom),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("ScrollDetailsWindow"))
        .insert(ScrollDetailsWindow)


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
                    let mut bottom = 590.0;
                    let width: f32 = 20.0;
                    let height: f32 = 20.0;
                    
                    // ----------------------
                    // ITEM DETAILS

                    parent.spawn_bundle(construct_label(item.name.as_str(), &asset_server, left + 85.0, bottom, font_size));

                    bottom -= 40.0;


                    // if item.slot.as_str() == "ability" {
                    if item.item_type == ItemType::Rune {

                        // parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/name.png")) ;
                        // parent.spawn_bundle(construct_label("Name", &asset_server, left + 25.0, bottom, font_size));
                        // parent.spawn_bundle(construct_label(item.name.as_str(), &asset_server, left + 140.0, bottom, font_size));

                        
                        // bottom -= 40.0;

                        // parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/symbol.png")) ;
                        // parent.spawn_bundle(construct_label("Symbol", &asset_server, left + 25.0, bottom, font_size));
                        // parent.spawn_bundle(construct_label(item.symbol.as_str(), &asset_server, left + 140.0, bottom, font_size));

                        // bottom -= 40.0;

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/description.png")) ;
                        parent.spawn_bundle(construct_label("Description:", &asset_server, left + 25.0, bottom, font_size));

                        bottom -= 20.0;

                        parent.spawn_bundle(construct_label(item.description.as_str(), &asset_server, left + 25.0, bottom, font_size));

                        bottom -= 40.0;
                        let mut detail = format!("{}", item.level);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/level.png")) ;
                        parent.spawn_bundle(construct_label("Level", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));

                        bottom -= 40.0;
                        detail = format!("{}", item.physical_attack);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/physical-attack.png")) ;
                        parent.spawn_bundle(construct_label("Damage", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));

                        bottom -= 20.0;
                        detail = format!("{}", item.stamina);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/stamina.png")) ;
                        parent.spawn_bundle(construct_label("Stamina", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));

                        bottom -= 40.0;
                        detail = format!("{} turns", item.turns);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/mana.png")) ;
                        parent.spawn_bundle(construct_label("Duration", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));

                    } else if item.item_type == ItemType::Scroll {

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/name.png")) ;
                        parent.spawn_bundle(construct_label("Name", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(item.name.as_str(), &asset_server, left + 140.0, bottom, font_size));

                        
                        bottom -= 40.0;

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/symbol.png")) ;
                        parent.spawn_bundle(construct_label("Symbol", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(item.symbol.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 40.0;

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/description.png")) ;
                        parent.spawn_bundle(construct_label("Description:", &asset_server, left + 25.0, bottom, font_size));

                        bottom -= 20.0;

                        parent.spawn_bundle(construct_label(item.description.as_str(), &asset_server, left + 25.0, bottom, font_size));

                        bottom -= 40.0;
                        let mut detail = format!("{}", item.level);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/level.png")) ;
                        parent.spawn_bundle(construct_label("Level", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.magical_attack);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magical-attack.png")) ;
                        parent.spawn_bundle(construct_label("Damage", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.mana);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/mana.png")) ;
                        parent.spawn_bundle(construct_label("Mana cost", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 40.0;
                        detail = format!("{} turns", item.turns);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/mana.png")) ;
                        parent.spawn_bundle(construct_label("Duration", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));

                    }
                });
        });      
}

pub fn despawn_scroll_details_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<ScrollDetailsWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
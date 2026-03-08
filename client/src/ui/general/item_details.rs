use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::items;
use crate::items::Item;
use crate::items::ItemType;

use crate::ui::ui_constants::*;
use crate::ui::components::buttons::*;
use crate::ui::components::labels::*;



#[derive(Component, Inspectable)]
pub struct ItemDetailsWindow;



// ----------------------------------------------
// Function builds Item Details window

pub fn build_item_details_window(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    item: &Item
) {
    let window_left: f32 = SIDE_PANEL_WIDTH + INVENTORY_PANEL_WIDTH_NEW + 5.0 + 215.0;
    // let window_bottom: f32 = BOTTOM_PANEL_HEIGHT + 75.0;
    let window_bottom: f32 = BOTTOM_PANEL_HEIGHT + 75.0 + 50.0 + 30.0;
    
    const WINDOW_BOTTOM: f32 = 100.0 + 75.0 + 50.0 + 30.0;
    const ITEM_DETAILS_WINDOW_WIDTH: f32 = 278.0;
    const ITEM_DETAILS_WINDOW_HEIGHT: f32 = 795.0 - WINDOW_BOTTOM;
    

    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                // size: Size::new(Val::Px(278.0), Val::Px(620.0)),
                size: Size::new(Val::Px(ITEM_DETAILS_WINDOW_WIDTH), Val::Px(ITEM_DETAILS_WINDOW_HEIGHT)),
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
        .insert(Name::new("ItemDetailsWindow"))
        .insert(ItemDetailsWindow)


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
                    let mut bottom = 580.0 - 45.0 - 30.0;
                    let height = 20.0;
                    let width = 20.0;
                    let font_size = 20.0;
                    
                    // ----------------------
                    // ITEM DETAILS

                    parent.spawn_bundle(construct_label(item.name.as_str(), &asset_server, left + 85.0, bottom, font_size));

                    bottom -= 30.0;


                    if item.item_type == ItemType::Rune {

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

                    } else if item.item_type == ItemType::Potion {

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
                        parent.spawn_bundle(construct_label("Increase", &asset_server, left + 25.0, bottom, font_size));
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

                    } else if item.item_type == ItemType::Tablet {

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/description.png")) ;
                        // parent.spawn_bundle(construct_label("Description:", &asset_server, left + 25.0, bottom, font_size));

                        // bottom -= 20.0;

                        parent.spawn_bundle(construct_label(item.description.as_str(), &asset_server, left + 25.0, bottom, font_size));

                        bottom -= 40.0;
                        let mut detail = format!("{}", item.health);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/health.png")) ;
                        parent.spawn_bundle(construct_label("Health", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.mana);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/mana.png")) ;
                        parent.spawn_bundle(construct_label("Mana", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.stamina);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/stamina.png")) ;
                        parent.spawn_bundle(construct_label("Stamina", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 40.0;
                        detail = format!("{}", item.level);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/level.png")) ;
                        parent.spawn_bundle(construct_label("Level", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.experience);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/experience.png")) ;
                        parent.spawn_bundle(construct_label("Experience", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 40.0;
                        detail = format!("{}", item.physical_attack);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/physical-attack.png")) ;
                        parent.spawn_bundle(construct_label("Melee Atk", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.physical_defence);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/physical-defence.png")) ;
                        parent.spawn_bundle(construct_label("Melee Def", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.magical_attack);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magical-attack.png")) ;
                        parent.spawn_bundle(construct_label("Magic Atk", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.magical_defence);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magical-defence.png")) ;
                        parent.spawn_bundle(construct_label("Magic Def", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 40.0;
                        detail = format!("{}", item.vitality);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/vitality.png")) ;
                        parent.spawn_bundle(construct_label("Vitality", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.wisdom);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/wisdom.png")) ;
                        parent.spawn_bundle(construct_label("Wisdom", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.endurance);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/endurance.png")) ;
                        parent.spawn_bundle(construct_label("Endurance", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 40.0;
                        detail = format!("{}", item.accuracy);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/accuracy.png")) ;
                        parent.spawn_bundle(construct_label("Accuracy", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.magery);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magery.png")) ;
                        parent.spawn_bundle(construct_label("Magery", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 40.0;
                        detail = format!("{}", item.evasion);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/evasion.png")) ;
                        parent.spawn_bundle(construct_label("Evasion", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.resist);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/resist.png")) ;
                        parent.spawn_bundle(construct_label("Resist", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));
                        
                    } else if item.item_type == ItemType::Resource {

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/description.png")) ;
                        // parent.spawn_bundle(construct_label("Description:", &asset_server, left + 25.0, bottom, font_size));

                        // bottom -= 30.0;

                        parent.spawn_bundle(construct_label(item.description.as_str(), &asset_server, left + 25.0, bottom, font_size));

                    } else {

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/description.png")) ;
                        parent.spawn_bundle(construct_label("Description", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(item.description.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 30.0;
                        let mut detail = format!("{}", item.health);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/health.png")) ;
                        parent.spawn_bundle(construct_label("Health", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.mana);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/mana.png")) ;
                        parent.spawn_bundle(construct_label("Mana", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.stamina);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/stamina.png")) ;
                        parent.spawn_bundle(construct_label("Stamina", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 30.0;
                        detail = format!("{}", item.level);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/level.png")) ;
                        parent.spawn_bundle(construct_label("Level", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.experience);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/experience.png")) ;
                        parent.spawn_bundle(construct_label("Experience", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 30.0;
                        detail = items::convert_item_slot_to_string(&item);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/slot.png")) ;
                        parent.spawn_bundle(construct_label("Slot", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/proc.png")) ;
                        parent.spawn_bundle(construct_label("Proc", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(item.proc.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.quantity);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/quantity.png")) ;
                        parent.spawn_bundle(construct_label("Quantity", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 30.0;
                        detail = format!("{}", item.physical_attack);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/physical-attack.png")) ;
                        parent.spawn_bundle(construct_label("Melee Atk", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.physical_defence);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/physical-defence.png")) ;
                        parent.spawn_bundle(construct_label("Melee Def", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 30.0;
                        detail = format!("{}", item.magical_attack);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magical-attack.png")) ;
                        parent.spawn_bundle(construct_label("Magic Atk", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.magical_defence);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magical-defence.png")) ;
                        parent.spawn_bundle(construct_label("Magic Def", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 30.0;
                        detail = format!("{}", item.vitality);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/vitality.png")) ;
                        parent.spawn_bundle(construct_label("Vitality", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.wisdom);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/wisdom.png")) ;
                        parent.spawn_bundle(construct_label("Wisdom", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.endurance);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/endurance.png")) ;
                        parent.spawn_bundle(construct_label("Endurance", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 30.0;
                        detail = format!("{}", item.accuracy);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/accuracy.png")) ;
                        parent.spawn_bundle(construct_label("Accuracy", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.magery);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magery.png")) ;
                        parent.spawn_bundle(construct_label("Magery", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 30.0;
                        detail = format!("{}", item.evasion);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/evasion.png")) ;
                        parent.spawn_bundle(construct_label("Evasion", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom -= 20.0;
                        detail = format!("{}", item.resist);

                        parent.spawn_bundle(construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/resist.png")) ;
                        parent.spawn_bundle(construct_label("Resist", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));

                    }
                });
        });      
}


pub fn despawn_item_details_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<ItemDetailsWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
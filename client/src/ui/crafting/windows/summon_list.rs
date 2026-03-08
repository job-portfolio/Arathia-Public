

use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::crafting::crafting_ui;

use crate::ui::ui_constants::*;





#[derive(Component, Inspectable)]
pub struct SummonWindow;




// ----------------------------------------------
// Function builds a list of tablets that can be crafted

pub fn build_summon_list(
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
        .insert(Name::new("SummonWindow"))
        .insert(SummonWindow)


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
                    let width: f32 = 40.0;
                    let height: f32 = 40.0;
                    let font_size = 20.0;

                    
                    // SUMMONS
                    crafting_ui::create_entry(parent, &asset_server, "001 Tablet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "002 Tablet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "003 Tablet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "004 Tablet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "005 Tablet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "006 Tablet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "007 Tablet", left, bottom,  width, height, font_size);
                    bottom -= CRAFTING_SLOT_HEIGHT;
                    crafting_ui::create_entry(parent, &asset_server, "008 Tablet", left, bottom,  width, height, font_size);

                    // let mut image = images::get_image("001 Tablet".to_string());

                    // parent // SUMMON_SLOT
                    //     .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image ))
                    //     .insert(CraftingSlot)
                    //     .insert(CraftingRequirementsData { requirements: creature_01 })
                    //     ;
                    // parent.spawn_bundle(labels::construct_label("CREATURE_01", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    // bottom -= CRAFTING_SLOT_HEIGHT;
                    // image = images::get_image("002 Tablet".to_string());

                    // parent // SUMMON_SLOT
                    //     .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image ))
                    //     .insert(CraftingSlot)
                    //     .insert(CraftingRequirementsData { requirements: creature_02 })
                    //     ;
                    // parent.spawn_bundle(labels::construct_label("CREATURE_02", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    // bottom -= CRAFTING_SLOT_HEIGHT;
                    // image = images::get_image("003 Tablet".to_string());

                    // parent // SUMMON_SLOT
                    //     .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image ))
                    //     .insert(CraftingSlot)
                    //     .insert(CraftingRequirementsData { requirements: creature_03 })
                    //     ;
                    // parent.spawn_bundle(labels::construct_label("CREATURE_03", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    // bottom -= CRAFTING_SLOT_HEIGHT;
                    // image = images::get_image("004 Tablet".to_string());

                    // parent // SUMMON_SLOT
                    //     .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image ))
                    //     .insert(CraftingSlot)
                    //     .insert(CraftingRequirementsData { requirements: creature_04 })
                    //     ;
                    // parent.spawn_bundle(labels::construct_label("CREATURE_04", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    // bottom -= CRAFTING_SLOT_HEIGHT;
                    // image = images::get_image("005 Tablet".to_string());

                    // parent // SUMMON_SLOT
                    //     .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image ))
                    //     .insert(CraftingSlot)
                    //     .insert(CraftingRequirementsData { requirements: creature_05 })
                    //     ;
                    // parent.spawn_bundle(labels::construct_label("CREATURE_05", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    // bottom -= CRAFTING_SLOT_HEIGHT;
                    // image = images::get_image("006 Tablet".to_string());

                    // parent // SUMMON_SLOT
                    //     .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image ))
                    //     .insert(CraftingSlot)
                    //     .insert(CraftingRequirementsData { requirements: creature_06 })
                    //     ;
                    // parent.spawn_bundle(labels::construct_label("CREATURE_06", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    // bottom -= CRAFTING_SLOT_HEIGHT;
                    // image = images::get_image("007 Tablet".to_string());

                    // parent // SUMMON_SLOT
                    //     .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image ))
                    //     .insert(CraftingSlot)
                    //     .insert(CraftingRequirementsData { requirements: creature_07 })
                    //     ;
                    // parent.spawn_bundle(labels::construct_label("CREATURE_07", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    // bottom -= CRAFTING_SLOT_HEIGHT;
                    // image = images::get_image("008 Tablet".to_string());

                    // parent // SUMMON_SLOT
                    //     .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image ))
                    //     .insert(CraftingSlot)
                    //     .insert(CraftingRequirementsData { requirements: creature_08 })
                    //     ;
                    // parent.spawn_bundle(labels::construct_label("CREATURE_08", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));

                });
        });      
}
pub fn close_summon_list(
    mut commands: Commands,
    mut window_query: Query<Entity, With<SummonWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
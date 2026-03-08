
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::constants::images;

use crate::ui::components::labels;
use crate::ui::components::slots;

use crate::ui::crafting::crafting_logic::CraftingRequirements;
use crate::ui::crafting::crafting_logic::get_crafting_requirements;

use crate::ui::learn::learn_ui::LearnSlot;
use crate::ui::learn::learn_ui::CraftingRequirementsData;





#[derive(Component, Inspectable)]
pub struct SummonWindow;






// ----------------------------------------------
// Function buils Summon List window

pub fn build_summon_list_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    // summons
    let creature_01: CraftingRequirements = get_crafting_requirements("001");
    let creature_02: CraftingRequirements = get_crafting_requirements("002");
    let creature_03: CraftingRequirements = get_crafting_requirements("003");
    let creature_04: CraftingRequirements = get_crafting_requirements("004");
    let creature_05: CraftingRequirements = get_crafting_requirements("005");
    let creature_06: CraftingRequirements = get_crafting_requirements("006");
    let creature_07: CraftingRequirements = get_crafting_requirements("007");
    let creature_08: CraftingRequirements = get_crafting_requirements("008");
    

    let left = 5.0;
    let mut bottom = INVENTORY_PANEL_HEIGHT_NEW - 100.0;
    let width = LEARN_SLOT_WIDTH;
    let height = LEARN_SLOT_HEIGHT;

    let font_size = 20.0;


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

                    
                    // SUMMONS
                    let mut image_file_path = images::get_image("001".to_string());

                    parent // SUMMON_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_file_path ))
                        .insert(LearnSlot)
                        .insert(CraftingRequirementsData { requirements: creature_01 })
                        ;
                    parent.spawn_bundle(labels::construct_label("CREATURE_01", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    bottom -= CRAFTING_SLOT_HEIGHT;
                    image_file_path = images::get_image("002".to_string());

                    parent // SUMMON_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_file_path ))
                        .insert(LearnSlot)
                        .insert(CraftingRequirementsData { requirements: creature_02 })
                        ;
                    parent.spawn_bundle(labels::construct_label("CREATURE_02", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    bottom -= CRAFTING_SLOT_HEIGHT;
                    image_file_path = images::get_image("003".to_string());

                    parent // SUMMON_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_file_path ))
                        .insert(LearnSlot)
                        .insert(CraftingRequirementsData { requirements: creature_03 })
                        ;
                    parent.spawn_bundle(labels::construct_label("CREATURE_03", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    bottom -= CRAFTING_SLOT_HEIGHT;
                    image_file_path = images::get_image("004".to_string());

                    parent // SUMMON_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_file_path ))
                        .insert(LearnSlot)
                        .insert(CraftingRequirementsData { requirements: creature_04 })
                        ;
                    parent.spawn_bundle(labels::construct_label("CREATURE_04", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    bottom -= CRAFTING_SLOT_HEIGHT;
                    image_file_path = images::get_image("005".to_string());

                    parent // SUMMON_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_file_path ))
                        .insert(LearnSlot)
                        .insert(CraftingRequirementsData { requirements: creature_05 })
                        ;
                    parent.spawn_bundle(labels::construct_label("CREATURE_05", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    bottom -= CRAFTING_SLOT_HEIGHT;
                    image_file_path = images::get_image("006".to_string());

                    parent // SUMMON_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_file_path ))
                        .insert(LearnSlot)
                        .insert(CraftingRequirementsData { requirements: creature_06 })
                        ;
                    parent.spawn_bundle(labels::construct_label("CREATURE_06", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    bottom -= CRAFTING_SLOT_HEIGHT;
                    image_file_path = images::get_image("007".to_string());

                    parent // SUMMON_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_file_path ))
                        .insert(LearnSlot)
                        .insert(CraftingRequirementsData { requirements: creature_07 })
                        ;
                    parent.spawn_bundle(labels::construct_label("CREATURE_07", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));


                    bottom -= CRAFTING_SLOT_HEIGHT;
                    image_file_path = images::get_image("008".to_string());

                    parent // SUMMON_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_file_path ))
                        .insert(LearnSlot)
                        .insert(CraftingRequirementsData { requirements: creature_08 })
                        ;
                    parent.spawn_bundle(labels::construct_label("CREATURE_08", &asset_server, left + CRAFTING_SLOT_WIDTH + 10.0, bottom + 10.0, font_size));

                });
        });      
}


pub fn close_summon_list_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<SummonWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
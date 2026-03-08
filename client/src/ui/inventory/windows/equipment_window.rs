
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;
use crate::ui::components::labels;
use crate::ui::components::slots;

use crate::constants::images;

use crate::ui::overlay::overlay_ui::PlayerSelected;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::PLAYER_THREE;

use crate::character::Player;



#[derive(Component, Inspectable)]
pub struct EquipmentWindow;

#[derive(Component, Inspectable)]
pub struct EquipmentSlot;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Inspectable, Component)] // probably not need Debug, Clone, Eq, PartialEq, Hash,
pub struct SelectedEquipmentItem {
    pub item_slot_reference: u32
}

#[derive(Component, Inspectable)]
struct PlayerStats;



// ----------------------------------------------
// Functions builds Equipment window

pub fn create_equipment_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    player_selected: ResMut<State<PlayerSelected>>,
) {
    let mut sprite = TextureAtlasSprite::new(1);
    sprite.color = Color::rgb(0.3, 0.3, 0.9);
    sprite.custom_size = Some(Vec2::splat(1.0));


    let left_hand = 0;
    let right_hand = 1;
    let head = 2;
    let chest = 3;
    let legs = 4;
    let hands = 5;
    let feet = 6;
    let ring = 7;
    let necklace = 8;
    let belt = 9;
    let trinket = 10;
    
    let player: &Player = match player_selected.current().clone() {
        PlayerSelected::Player1 => unsafe{&PLAYER_ONE},
        PlayerSelected::Player2 => unsafe{&PLAYER_TWO},
        PlayerSelected::Player3 => unsafe{&PLAYER_THREE},
        PlayerSelected::None => unsafe{&PLAYER_ONE}
    };
    // --------------------------------------------------------------------------------


    // --------------------------------------------------------------------------------
    // Get images for players equipped items
    let item_weapon = player.get_right_hand().clone();
    let item_shield = player.get_left_hand().clone();
    let item_helmet = player.get_head().clone();
    let item_tunic = player.get_chest().clone();
    let item_gloves = player.get_hands().clone();
    let item_leggings = player.get_legs().clone();
    let item_boots = player.get_feet().clone();
    let item_ring = player.get_ring().clone();
    let item_necklace = player.get_necklace().clone();
    let item_belt = player.get_belt().clone();
    let item_trinket = player.get_trinket().clone();

    let image_weapon = images::get_image(item_weapon.name);
    let image_shield = images::get_image(item_shield.name);
    let image_helmet = images::get_image(item_helmet.name);
    let image_tunic = images::get_image(item_tunic.name);
    let image_gloves = images::get_image(item_gloves.name);
    let image_leggings = images::get_image(item_leggings.name);
    let image_boots = images::get_image(item_boots.name);
    let image_ring = images::get_image(item_ring.name);
    let image_necklace = images::get_image(item_necklace.name);
    let image_belt = images::get_image(item_belt.name);
    let image_trinket = images::get_image(item_trinket.name);

    // --------------------------------------------------------------------------------


    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(EQUIPMENT_PANEL_WIDTH), Val::Px(EQUIPMENT_PANEL_HEIGHT)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + INVENTORY_PANEL_WIDTH_NEW),
                    bottom: Val::Px(100.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("EquipmentWindow"))
        .insert(EquipmentWindow)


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
                    let mut bottom = 660.0;
                    let mut width = PROFILE_STATISTICS_TEXT_WIDTH;
                    let mut height = PROFILE_STATISTICS_TEXT_HEIGHT;
                    let mut font_size = PROFILE_STATISTICS_TEXT_HEIGHT;


                    // --------------------------
                    // Build player statistics

                    let mut heading = format!("{} Statistics", player.name);
                    
                    parent.spawn_bundle(labels::construct_label(heading.as_str(), &asset_server, left + 80.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    let mut detail = format!("{}", player.level);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/level.png")) ;
                    parent.spawn_bundle(labels::construct_label("Level", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.max_health);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/health.png")) ;
                    parent.spawn_bundle(labels::construct_label("Health", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.max_mana);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/mana.png")) ;
                    parent.spawn_bundle(labels::construct_label("Mana", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.max_stamina);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/stamina.png")) ;
                    parent.spawn_bundle(labels::construct_label("Stamina", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.physical_attack);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/physical-attack.png")) ;
                    parent.spawn_bundle(labels::construct_label("Melee Atk", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.physical_defence);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/physical-defence.png")) ;
                    parent.spawn_bundle(labels::construct_label("Melee Def", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.magical_attack);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magical-attack.png")) ;
                    parent.spawn_bundle(labels::construct_label("Magic Atk", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.magical_defence);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magical-defence.png")) ;
                    parent.spawn_bundle(labels::construct_label("Magic Def", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));

                    
                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.vitality);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/vitality.png")) ;
                    parent.spawn_bundle(labels::construct_label("Vitality", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.wisdom);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/wisdom.png")) ;
                    parent.spawn_bundle(labels::construct_label("Wisdom", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.endurance);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/endurance.png")) ;
                    parent.spawn_bundle(labels::construct_label("Endurance", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.accuracy);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/accuracy.png")) ;
                    parent.spawn_bundle(labels::construct_label("Accuracy", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.magery);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magery.png")) ;
                    parent.spawn_bundle(labels::construct_label("Magery", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.evasion);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/evasion.png")) ;
                    parent.spawn_bundle(labels::construct_label("Evasion", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.resist);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/resist.png")) ;
                    parent.spawn_bundle(labels::construct_label("Resist", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.blacksmithing);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/blacksmith.png")) ;
                    parent.spawn_bundle(labels::construct_label("Blacksmithing", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.alchemy);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/alchemy.png")) ;
                    parent.spawn_bundle(labels::construct_label("Alchemy", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= 30.0;



                    // --------------------------
                    // Build player equipment
                    width = EQUIPMENT_SLOT_WIDTH;
                    height = EQUIPMENT_SLOT_HEIGHT;
                    font_size = 20.0;


                    heading = format!("{} Equipment", player.name);
                    
                    parent.spawn_bundle(labels::construct_label(heading.as_str(), &asset_server, left + 60., bottom, font_size))
                        .insert(PlayerStats);


                        bottom -= 25.0;
                    parent // EQUIPMENT_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_shield))
                        .insert(EquipmentSlot)
                        .insert(SelectedEquipmentItem { item_slot_reference: left_hand })
                        ;
                    parent.spawn_bundle(labels::construct_label("LEFT HAND", &asset_server, left + EQUIPMENT_SLOT_WIDTH + 5.0, bottom, font_size));


                        bottom -= EQUIPMENT_SLOT_HEIGHT;

                    parent // EQUIPMENT_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_weapon))
                        .insert(EquipmentSlot)
                        .insert(SelectedEquipmentItem { item_slot_reference: right_hand })
                        ;
                    parent.spawn_bundle(labels::construct_label("RIGHT HAND", &asset_server, left + EQUIPMENT_SLOT_WIDTH + 5.0, bottom, font_size));


                        bottom -= EQUIPMENT_SLOT_HEIGHT;

                    parent // EQUIPMENT_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_helmet))
                        .insert(EquipmentSlot)
                        .insert(SelectedEquipmentItem { item_slot_reference: head })
                        ;
                    parent.spawn_bundle(labels::construct_label("HEAD", &asset_server, left + EQUIPMENT_SLOT_WIDTH + 5.0, bottom, font_size));
                    

                        bottom -= EQUIPMENT_SLOT_HEIGHT;

                    parent // EQUIPMENT_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_tunic))
                        .insert(EquipmentSlot)
                        .insert(SelectedEquipmentItem { item_slot_reference: chest })
                        ;
                    parent.spawn_bundle(labels::construct_label("CHEST", &asset_server, left + EQUIPMENT_SLOT_WIDTH + 5.0, bottom, font_size));


                        bottom -= EQUIPMENT_SLOT_HEIGHT;

                    parent // EQUIPMENT_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_leggings))
                        .insert(EquipmentSlot)
                        .insert(SelectedEquipmentItem { item_slot_reference: legs })
                        ;
                    parent.spawn_bundle(labels::construct_label("LEGS", &asset_server, left + EQUIPMENT_SLOT_WIDTH + 5.0, bottom, font_size));


                        bottom -= EQUIPMENT_SLOT_HEIGHT;

                    parent // EQUIPMENT_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_belt))
                        .insert(EquipmentSlot)
                        .insert(SelectedEquipmentItem { item_slot_reference: belt })
                        ;
                    parent.spawn_bundle(labels::construct_label("BELT", &asset_server, left + EQUIPMENT_SLOT_WIDTH + 5.0, bottom, font_size));


                        bottom -= EQUIPMENT_SLOT_HEIGHT;

                    parent // EQUIPMENT_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_gloves))
                        .insert(EquipmentSlot)
                        .insert(SelectedEquipmentItem { item_slot_reference: hands })
                        ;
                    parent.spawn_bundle(labels::construct_label("HANDS", &asset_server, left + EQUIPMENT_SLOT_WIDTH + 5.0, bottom, font_size));


                        bottom -= EQUIPMENT_SLOT_HEIGHT;

                    parent // EQUIPMENT_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_boots))
                        .insert(EquipmentSlot)
                        .insert(SelectedEquipmentItem { item_slot_reference: feet })
                        ;
                    parent.spawn_bundle(labels::construct_label("FEET", &asset_server, left + EQUIPMENT_SLOT_WIDTH + 5.0, bottom, font_size));
            

                        bottom -= EQUIPMENT_SLOT_HEIGHT;
                
                    parent // EQUIPMENT_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_necklace))
                        .insert(EquipmentSlot)
                        .insert(SelectedEquipmentItem { item_slot_reference: necklace })
                        ;
                    parent.spawn_bundle(labels::construct_label("NECKLACE", &asset_server, left + EQUIPMENT_SLOT_WIDTH + 5.0, bottom, font_size));


                        bottom -= EQUIPMENT_SLOT_HEIGHT;

                    parent // EQUIPMENT_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_ring))
                        .insert(EquipmentSlot)
                        .insert(SelectedEquipmentItem { item_slot_reference: ring })
                        ;
                    parent.spawn_bundle(labels::construct_label("RING", &asset_server, left + EQUIPMENT_SLOT_WIDTH + 5.0, bottom, font_size));


                        bottom -= EQUIPMENT_SLOT_HEIGHT;

                    parent // EQUIPMENT_SLOT
                        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, &image_trinket))
                        .insert(EquipmentSlot)
                        .insert(SelectedEquipmentItem { item_slot_reference: trinket })
                        ;
                    parent.spawn_bundle(labels::construct_label("TRINKET", &asset_server, left + EQUIPMENT_SLOT_WIDTH + 5.0, bottom, font_size));

                });
        });      
}

pub fn despawn_equipment_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<EquipmentWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
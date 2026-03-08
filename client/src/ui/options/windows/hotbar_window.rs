
use bevy::prelude::*;

use crate::Action;

use crate::ui::ui_constants::*;

use crate::constants::images;
use crate::constants::keyboard;
use crate::constants::hotbar;

use crate::ui::components::labels;
use crate::ui::components::slots;

use crate::battle::windows::hotbars::HotbarSlot;




#[derive(Component)]
pub struct HotbarWindow;

#[derive(Component)]
pub struct SlotNumber ( pub u32 );




// ----------------------------------------------
// Function build Hotbar window

pub fn build_hotbar_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(KEYBOARD_PANEL_WIDTH), Val::Px(INVENTORY_PANEL_HEIGHT_NEW)),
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
        .insert(Name::new("HotbarWindow"))
        .insert(HotbarWindow)


        .with_children(|parent| {

            // Feed Panel: Fill background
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
                    
                    let font_size = 20.0;

                    let mut left = 10.0;
                    let mut bottom = 10.0;
                    let width = OPTIONS_HOTBAR_SLOT_WIDTH;
                    let height = OPTIONS_HOTBAR_SLOT_HEIGHT;

                    let hotbar_conf = hotbar::load_saved_hotbar_configuration("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/hotbar-conf.json");



                    // let mut action = hotbar_conf.slot_1;

                    create_entry(parent, &asset_server, hotbar_conf.slot_1,  1, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_2,  2, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_3,  3, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_4,  4, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_5,  5, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_6,  6, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_7,  7, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_8,  8, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_9,  9, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_10,  10, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_11,  11, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_12,  12, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_13,  13, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_14,  14, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_15,  15, left, bottom, width, height, font_size);


                    // ---------------------------
                    // ------- NEW COLUMN --------
                    // ---------------------------

                    left += 300.0;
                    bottom = 10.0;


                    create_entry(parent, &asset_server, hotbar_conf.slot_16,  16, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_17,  17, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_18,  18, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_19,  19, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_20,  20, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_21,  21, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_22,  22, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_23,  23, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_24,  24, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_25,  25, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_26,  26, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_27,  27, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_28,  28, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_29,  29, left, bottom, width, height, font_size);
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    create_entry(parent, &asset_server, hotbar_conf.slot_30,  30, left, bottom, width, height, font_size);


                    // ---------------------------
                    // --------- HEADING ---------
                    // ---------------------------

                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    bottom += OPTIONS_HOTBAR_SLOT_HEIGHT;
                    left = 10.0;

                    parent.spawn_bundle(labels::construct_label("Please click the hotbar button you would like to change", &asset_server, left, bottom, font_size));
                    
                });
        });      
}

pub fn close_hotbar_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<HotbarWindow>>
){
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}

fn create_entry(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    action: Action,
    slot_number: u32,
    left: f32,
    bottom: f32,
    width: f32,
    height: f32,
    font_size: f32,
) {
    parent // HOTBAR
        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, images::get_image_from_action(action) ))
        .insert(HotbarSlot)
        .insert(SlotNumber (slot_number) )
        ;
    parent.spawn_bundle(labels::construct_label( 
            keyboard::convert_action_to_label(action).as_str(),                             // a label of the format 'Cast: Action'
            &asset_server, left + OPTIONS_HOTBAR_SLOT_WIDTH + 5.0, bottom + 10.0, font_size));
}
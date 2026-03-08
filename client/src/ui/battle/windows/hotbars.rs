
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::components::slots;

use crate::constants::images;
use crate::constants::hotbar;

use crate::Action;




#[derive(Component)]
pub struct HotbarWindow;

#[derive(Component)]
pub struct HotbarSlot;


#[derive(Component)]
pub struct ActionType(pub Action);








// ----------------------------------------------
// Function builds Hotbar window

pub fn build_hotbar_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(100.0), Val::Px(INVENTORY_PANEL_HEIGHT_NEW)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(PLAYER_PANEL_WIDTH_NEW + INVENTORY_PANEL_WIDTH_NEW),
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
                    
                    let mut left = 0.0;
                    let mut bottom = 0.0;
                    let width = HOTBAR_SLOT_WIDTH;
                    let height = HOTBAR_SLOT_HEIGHT;

                    let hotbar_conf = hotbar::load_saved_hotbar_configuration("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/hotbar-conf.json");

                    create_entry(parent, &asset_server, hotbar_conf.slot_1, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_2, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_3, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_4, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_5, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_6, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_7, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_8, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_9, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_11, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_11, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_12, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_13, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_14, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_15, left, bottom, width, height);


                    // ---------------------------
                    // ------- NEW COLUMN --------
                    // ---------------------------

                    left += HOTBAR_SLOT_WIDTH;
                    bottom = 0.0;


                    create_entry(parent, &asset_server, hotbar_conf.slot_11, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_17, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_18, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_19, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_20, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_21, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_22, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_23, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_24, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_25, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_26, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_27, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_28, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_29, left, bottom, width, height);
                    bottom += HOTBAR_SLOT_WIDTH;
                    create_entry(parent, &asset_server, hotbar_conf.slot_30, left, bottom, width, height);
                    
                });
        });      
}

pub fn despawn_hotbar_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<HotbarWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}


fn create_entry(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    action: Action,
    left: f32,
    bottom: f32,
    width: f32,
    height: f32,
) {
    parent // HOTBAR
        .spawn_bundle(slots::construct_slot(&asset_server, left, bottom, width, height, images::get_image_from_action(action) ))
        .insert(HotbarSlot)
        .insert(ActionType (action))
        ;
}
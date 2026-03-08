
use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;
use crate::ui::components::labels;
use crate::constants::images;

use crate::ui::inventory::inventory_logic::Inventory;
use crate::load;

#[derive(Component)]
pub struct ResourceWindow;



pub fn build_resource_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(180.0), Val::Px(710.0)),
                position_type: PositionType::Absolute,
                position: UiRect {
                    left: Val::Px(0.0),
                    bottom: Val::Px(BOTTOM_PANEL_HEIGHT),
                    ..default()
                },
                border: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            color: Color::rgb(0.1, 0.1, 0.1).into(),
            ..Default::default()
        })
        .insert(Name::new("ResourceWindow"))
        .insert(ResourceWindow)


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

                    let inventory: Inventory = load::load_saved_inventory("/Users/silent/Documents/Github/Arathia/Arathia/assets/save/Inventory.json");

                    let left = 9.0;
                    let mut bottom = 5.0;
                    let width: f32 = RESOURCE_BUTTON_WIDTH;
                    let height: f32 = RESOURCE_BUTTON_HEIGHT;
                    let font_size= 20.0;
                    
                    
                    // ----------------------
                    // MATERIALS

                    let mut resource_quantity = format!("{}", inventory.get_cloth()) ;
                    let mut image_file_path = images::get_image("Cloth".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Cloth", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_silk()) ;
                    image_file_path = images::get_image("Silk".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Silk", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_leather()) ;
                    image_file_path = images::get_image("Leather".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Leather", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_wood()) ;
                    image_file_path = images::get_image("Wood".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Wood", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_bronze()) ;
                    image_file_path = images::get_image("Bronze".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Bronze", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_iron()) ;
                    image_file_path = images::get_image("Iron".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Iron", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_gold()) ;
                    image_file_path = images::get_image("Gold".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Gold", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_dragonscale()) ;
                    image_file_path = images::get_image("Dragonscale".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Dragonscale", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 27.0;


                    // ----------------------
                    // SOULS

                    resource_quantity = format!("{}", inventory.get_undead()) ;
                    image_file_path = images::get_image("Undead Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Undead", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_beast()) ;
                    image_file_path = images::get_image("Beast Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Beast", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_dragon()) ;
                    image_file_path = images::get_image("Dragon Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Dragon", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_humanoid()) ;
                    image_file_path = images::get_image("Humanoid Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Humanoid", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_elemental()) ;
                    image_file_path = images::get_image("Elemental Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Elemental", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_aquatic()) ;
                    image_file_path = images::get_image("Aquatic Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Aquatic", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_demon()) ;
                    image_file_path = images::get_image("Demon Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Demon", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_dark()) ;
                    image_file_path = images::get_image("Dark Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Dark", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 27.0;


                    // ----------------------
                    // CRYSTALS

                    resource_quantity = format!("{}", inventory.get_amethyst()) ;
                    image_file_path = images::get_image("Amethyst".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Amethyst", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_jasper()) ;
                    image_file_path = images::get_image("Jasper".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Jasper", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_lapis_lazuli()) ;
                    image_file_path = images::get_image("Lapis Lazuli".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Lapis Lazuli", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_obsidian()) ;
                    image_file_path = images::get_image("Obsidian".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Obsidian", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_peridot()) ;
                    image_file_path = images::get_image("Peridot".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Peridot", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_quartz()) ;
                    image_file_path = images::get_image("Quartz".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Quartz", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_sapphire()) ;
                    image_file_path = images::get_image("Sapphire".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Sapphire", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_tigers_eye()) ;
                    image_file_path = images::get_image("Tigers Eye".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Tigers Eye", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 27.0;


                    // ----------------------
                    // REAGENTS

                    resource_quantity = format!("{}", inventory.get_bayleaf()) ;
                    image_file_path = images::get_image("Bayleaf".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Bayleaf", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_chickweed()) ;
                    image_file_path = images::get_image("Chickweed".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Chickweed", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_mugwort()) ;
                    image_file_path = images::get_image("Mugwort".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Mugwort", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_sage()) ;
                    image_file_path = images::get_image("Sage".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Sage", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_senna()) ;
                    image_file_path = images::get_image("Senna".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Senna", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_thistle()) ;
                    image_file_path = images::get_image("Thistle".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Thistle", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_willow()) ;
                    image_file_path = images::get_image("Willow".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Willow", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", inventory.get_yarrow()) ;
                    image_file_path = images::get_image("Yarrow".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image_file_path)) ;
                    parent.spawn_bundle(labels::construct_label("Yarrow", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 27.0;

                    // ----------------------
                    // COINS

                    resource_quantity = format!("{}", inventory.get_coins()) ;

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/coins.png")) ;
                    parent.spawn_bundle(labels::construct_label("RATH", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                });
        });      
}

pub fn despawn_resource_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<ResourceWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
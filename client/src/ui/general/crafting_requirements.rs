use bevy::prelude::*;

use crate::ui::crafting::crafting_logic::CraftingRequirements;

use crate::ui::ui_constants::*;
use crate::ui::components::labels;
use crate::ui::components::buttons;

use crate::constants::images;

use bevy_inspector_egui::Inspectable;



#[derive(Component, Inspectable)] 
pub struct CraftingRequirementsWindow;



// ----------------------------------------------
// CraftingRequirements panel

pub fn build_crafting_requirements_window(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    crafting_requirements: &CraftingRequirements
) {
    let window_left = SIDE_PANEL_WIDTH + INVENTORY_PANEL_WIDTH_NEW + 5.0;
    let window_bottom = BOTTOM_PANEL_HEIGHT;

    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(180.0), Val::Px(680.0)),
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
        .insert(Name::new("CraftingRequirementsWindow"))
        .insert(CraftingRequirementsWindow)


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

                    let left: f32 = 5.0;
                    let mut bottom: f32 = 5.0;
                    let width = 20.0;
                    let height = 20.0;
                    let font_size: f32 = 20.0;
                    
                    // ----------------------
                    // MATERIALS

                    let mut resource_quantity = format!("{}", crafting_requirements.get_cloth()) ;
                    let mut image: String = images::get_image("Cloth".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Cloth", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_silk()) ;
                    image = images::get_image("Silk".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Silk", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_leather()) ;
                    image = images::get_image("Leather".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Leather", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_wood()) ;
                    image = images::get_image("Wood".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Wood", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_bronze()) ;
                    image = images::get_image("Bronze".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Bronze", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_iron()) ;
                    image = images::get_image("Iron".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Iron", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_gold()) ;
                    image = images::get_image("Gold".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Gold", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_dragonscale()) ;
                    image = images::get_image("Dragonscale".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Dragonscale", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 27.0;


                    // ----------------------
                    // SOULS

                    resource_quantity = format!("{}", crafting_requirements.get_undead()) ;
                    image = images::get_image("Undead Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Undead", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_beast()) ;
                    image = images::get_image("Beast Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Beast", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_dragon()) ;
                    image = images::get_image("Dragon Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Dragon", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_humanoid()) ;
                    image = images::get_image("Humanoid Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Humanoid", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_elemental()) ;
                    image = images::get_image("Elemental Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Elemental", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_aquatic()) ;
                    image = images::get_image("Aquatic Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Aquatic", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_demon()) ;
                    image = images::get_image("Demon Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Demon", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_dark()) ;
                    image = images::get_image("Dark Soul".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Dark", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 27.0;


                    // ----------------------
                    // CRYSTALS

                    resource_quantity = format!("{}", crafting_requirements.get_amethyst()) ;
                    image = images::get_image("Amethyst".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Amethyst", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_jasper()) ;
                    image = images::get_image("Jasper".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Jasper", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_lapis_lazuli()) ;
                    image = images::get_image("Lapis Lazuli".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Lapis Lazuli", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_obsidian()) ;
                    image = images::get_image("Obsidian".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Obsidian", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_peridot()) ;
                    image = images::get_image("Peridot".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Peridot", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_quartz()) ;
                    image = images::get_image("Quartz".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Quartz", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_sapphire()) ;
                    image = images::get_image("Saphhire".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Sapphire", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_tigers_eye()) ;
                    image = images::get_image("Tiger Eye".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Tigers Eye", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 27.0;


                    // ----------------------
                    // REAGENTS

                    resource_quantity = format!("{}", crafting_requirements.get_bayleaf()) ;
                    image = images::get_image("Bayleaf".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Bayleaf", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_chickweed()) ;
                    image = images::get_image("Chickweed".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Chickweed", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_mugwort()) ;
                    image = images::get_image("Mugwort".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Mugwort", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_sage()) ;
                    image = images::get_image("Sage".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Sage", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_senna()) ;
                    image = images::get_image("Senna".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Senna", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_thistle()) ;
                    image = images::get_image("Thistle".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Thistle", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_willow()) ;
                    image = images::get_image("Willow".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Willow", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", crafting_requirements.get_yarrow()) ;
                    image = images::get_image("Yarrow".to_string());

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, &image)) ;
                    parent.spawn_bundle(labels::construct_label("Yarrow", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));

                });
        });      
}

pub fn despawn_crafting_requirements_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<CraftingRequirementsWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
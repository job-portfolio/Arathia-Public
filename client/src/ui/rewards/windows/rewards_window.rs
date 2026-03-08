
use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;
use crate::ui::components::labels;

use crate::ui::inventory::inventory_logic::Inventory;
use crate::load;
use crate::items::Item;
use crate::ui::rewards::rewards_logic::Experience;
use crate::constants::images;



#[derive(Component, Inspectable)]
pub struct RewardWindow;

#[derive(Component, Inspectable)]
pub struct ToNexusButton;




// ----------------------------------------------
// Function build the rewards window

pub fn build_reward_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW), Val::Px(INVENTORY_PANEL_HEIGHT_NEW)),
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
        .insert(Name::new("RewardWindow"))
        .insert(RewardWindow)


        .with_children(|parent| {

            // Fill background of Options menu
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

                    let drops: Inventory = load::load_drops("/Users/silent/Documents/Github/Arathia/Arathia/client/state/drops-state.json");

                    let experience: Experience = load::load_state_experience("/Users/silent/Documents/Github/Arathia/Arathia/client/state/experience-state.json");

                    let mut left = 9.0;
                    let mut bottom = 5.0;
                    let font_size = 20.0;

                    let mut resource_quantity = format!("") ;
                    println!("build_reward_window: resource quantity is never read: {}", resource_quantity);
                    
                    // ----------------------
                    // MATERIALS

                    if drops.get_cloth() != 0 {
                        resource_quantity = format!("{}", drops.get_cloth()) ;
                        let image_file_path = images::get_image("Cloth".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Cloth", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }
                

                    if drops.get_silk() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_silk()) ;
                        let image_file_path = images::get_image("Silk".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Silk", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_leather() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_leather()) ;
                        let image_file_path = images::get_image("Leather".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Leather", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_wood() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_wood()) ;
                        let image_file_path = images::get_image("Wood".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Wood", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_bronze() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_bronze()) ;
                        let image_file_path = images::get_image("Bronze".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Bronze", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_iron() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_iron()) ;
                        let image_file_path = images::get_image("Iron".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Iron", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_gold() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_gold()) ;
                        let image_file_path = images::get_image("Gold".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Gold", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_dragonscale() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_dragonscale()) ;
                        let image_file_path = images::get_image("Dragonscale".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Dragonscale", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }

                    if drops.get_cloth() != 0 && 
                        drops.get_silk() != 0 && 
                        drops.get_leather() != 0 &&
                        drops.get_wood() != 0 && 
                        drops.get_bronze() != 0 && 
                        drops.get_iron() != 0 && 
                        drops.get_gold() != 0 && 
                        drops.get_dragonscale() != 0 {}
                    {
                        bottom += 20.0;
                        parent.spawn_bundle(labels::construct_label("Materials", &asset_server, left, bottom, font_size));
                    }


                    bottom += 27.0;


                    // ----------------------
                    // SOULS

                    if drops.get_undead() != 0 {
                        resource_quantity = format!("{}", drops.get_undead()) ;
                        let image_file_path = images::get_image("Undead Soul".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Undead Soul", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }

                    if drops.get_beast() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_beast()) ;
                        let image_file_path = images::get_image("Beast Soul".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Beast Soul", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }

                    if drops.get_dragon() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_dragon()) ;
                        let image_file_path = images::get_image("Dragon Soul".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Dragon Soul", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }

                    if drops.get_humanoid() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_humanoid()) ;
                        let image_file_path = images::get_image("Humanoid Soul".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Humanoid Soul", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }

                    if drops.get_elemental() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_elemental()) ;
                        let image_file_path = images::get_image("Elemental Soul".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Elemental Soul", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }

                    if drops.get_aquatic() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_aquatic()) ;
                        let image_file_path = images::get_image("Aquatic Soul".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Aquatic Soul", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_demon() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_demon()) ;
                        let image_file_path = images::get_image("Demon Soul".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Demon Soul", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_dark() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_dark()) ;
                        let image_file_path = images::get_image("Dark Soul".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Dark Soul", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }

                    
                    if drops.get_aquatic() != 0 && 
                        drops.get_beast() != 0 && 
                        drops.get_dark() != 0 &&
                        drops.get_demon() != 0 && 
                        drops.get_dragon() != 0 && 
                        drops.get_elemental() != 0 && 
                        drops.get_humanoid() != 0 && 
                        drops.get_undead() != 0 {}
                    {
                        bottom += 20.0;
                        parent.spawn_bundle(labels::construct_label("Souls", &asset_server, left, bottom, font_size));

                        bottom += 27.0;
                    }


                    // ----------------------
                    // CRYSTALS

                    if drops.get_amethyst() != 0 {
                        resource_quantity = format!("{}", drops.get_amethyst()) ;
                        let image_file_path = images::get_image("Amethyst".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Amethyst", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_jasper() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_jasper()) ;
                        let image_file_path = images::get_image("Jasper".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Jasper", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_lapis_lazuli() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_lapis_lazuli()) ;
                        let image_file_path = images::get_image("Lapis Lazuli".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Lapis Lazuli", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }

                    if drops.get_obsidian() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_obsidian()) ;
                        let image_file_path = images::get_image("Obsidian".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Obsidian", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_peridot() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_peridot()) ;
                        let image_file_path = images::get_image("Peridot".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Peridot", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_quartz() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_quartz()) ;
                        let image_file_path = images::get_image("Quartz".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Quartz", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_sapphire() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_sapphire()) ;
                        let image_file_path = images::get_image("Sapphire".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Sapphire", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_tigers_eye() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_tigers_eye()) ;
                        let image_file_path = images::get_image("Tigers Eye".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Tigers Eye", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }

                    
                    if drops.get_amethyst() != 0 && 
                        drops.get_jasper() != 0 && 
                        drops.get_lapis_lazuli() != 0 &&
                        drops.get_obsidian() != 0 && 
                        drops.get_peridot() != 0 && 
                        drops.get_quartz() != 0 && 
                        drops.get_sapphire() != 0 && 
                        drops.get_tigers_eye() != 0 {}
                    {
                        bottom += 20.0;
                        parent.spawn_bundle(labels::construct_label("Crystals", &asset_server, left, bottom, font_size));

                        bottom += 27.0;
                    }


                    // ----------------------
                    // REAGENTS

                    if drops.get_bayleaf() != 0 {
                        resource_quantity = format!("{}", drops.get_bayleaf()) ;
                        let image_file_path = images::get_image("Bayleaf".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Bayleaf", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_chickweed() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_chickweed()) ;
                        let image_file_path = images::get_image("Chickweed".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Chickweed", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_mugwort() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_mugwort()) ;
                        let image_file_path = images::get_image("Mugwort".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Mugwort", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_sage() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_sage()) ;
                        let image_file_path = images::get_image("Sage".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Sage", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_senna() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_senna()) ;
                        let image_file_path = images::get_image("Senna".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Senna", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_thistle() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_thistle()) ;
                        let image_file_path = images::get_image("Thistle".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Thistle", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_willow() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_willow()) ;
                        let image_file_path = images::get_image("Willow".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Willow", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }


                    if drops.get_yarrow() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_yarrow()) ;
                        let image_file_path = images::get_image("Yarrow".to_string());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label("Yarrow", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));
                    }

                    if drops.get_bayleaf() != 0 && 
                        drops.get_chickweed() != 0 && 
                        drops.get_mugwort() != 0 &&
                        drops.get_sage() != 0 && 
                        drops.get_senna() != 0 && 
                        drops.get_thistle() != 0 && 
                        drops.get_willow() != 0 && 
                        drops.get_yarrow() != 0 {}
                    {
                        bottom += 20.0;
                        parent.spawn_bundle(labels::construct_label("Reagents", &asset_server, left, bottom, font_size));

                        bottom += 27.0;
                    }

                    

                    // ----------------------
                    // ITEM 3
                    if drops.get_item_with_safety(3) != Item::empty_item() {
                        bottom += 20.0;

                        let item = drops.get_item_with_safety(3);
                        let image_file_path = images::get_image(item.name.clone());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label(item.name.as_str(), &asset_server, left + 25.0, bottom, font_size));
                    }

                    // ITEM 3
                    if drops.get_item_with_safety(2) != Item::empty_item() {
                        bottom += 20.0;

                        let item = drops.get_item_with_safety(2);
                        let image_file_path = images::get_image(item.name.clone());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label(item.name.as_str(), &asset_server, left + 25.0, bottom, font_size));
                    }

                    // ITEM 1
                    if drops.get_item_with_safety(1) != Item::empty_item() {
                        bottom += 20.0;

                        let item = drops.get_item_with_safety(1);
                        let image_file_path = images::get_image(item.name.clone());

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, image_file_path.as_str())) ;
                        parent.spawn_bundle(labels::construct_label(item.name.as_str(), &asset_server, left + 25.0, bottom, font_size));
                    }

                    // ITEM HEADING
                    if drops.get_item_with_safety(1) != Item::empty_item() {

                        bottom += 20.0;
                        parent.spawn_bundle(labels::construct_label("Items", &asset_server, left, bottom, font_size));
                        
                        bottom += 27.0;
                    }



                    // ----------------------
                    // COINS
                    if drops.get_coins() != 0 {
                        bottom += 20.0;
                        resource_quantity = format!("{}", drops.get_coins()) ;

                        parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, "icons/coins.png")) ;
                        parent.spawn_bundle(labels::construct_label("RATH", &asset_server, left + 25.0, bottom, font_size));
                        parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 140.0, bottom, font_size));


                        bottom += 20.0;
                        parent.spawn_bundle(labels::construct_label("RATH", &asset_server, left, bottom, font_size));
                        
                        bottom += 27.0;
                    }

                    
                    // ----------------------
                    // EXPERIENCE
                    bottom += 20.0;
                    resource_quantity = format!("{}", experience.get_experience()) ;

                    parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, "icons/experience.png")) ;
                    parent.spawn_bundle(labels::construct_label("Player 2 Experience", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 225.0, bottom, font_size));


                    bottom += 20.0;
                    resource_quantity = format!("{}", experience.get_experience()) ;

                    parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, left, bottom, "icons/experience.png")) ;
                    parent.spawn_bundle(labels::construct_label("Player 1 Experience", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, left + 225.0, bottom, font_size));
                    
                    bottom += 20.0;
                    parent.spawn_bundle(labels::construct_label("Character Progression", &asset_server, left, bottom, font_size));


                    // ----------------------
                    // EXIT
                    bottom = 5.0;
                    left = 250.0;
                    let width = CONTINUE_TO_OVERWORLD_WIDTH;
                    let height = CONTINUE_TO_OVERWORLD_HEIGHT;
                    let image_file_path = "sprites/button.png";
                    let font_size = 20.0;

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, image_file_path))
                    .with_children(|parent| {
                        parent.spawn_bundle(buttons::construct_button_text("Continue to nexus...", &asset_server, font_size));
                    })
                    .insert(ToNexusButton)
                    ;

                    // create ok button
                        // create button system
                            // when ok button clicked, set GameState:Overworld
                    

                    
                })
                ;
        });    
}

pub fn despawn_reward_window(
    mut commands: Commands,
    mut window_query: Query<Entity, With<RewardWindow>>
){
    // despawn the item_details_panel that currently exists
    let entity = window_query.single_mut();
    commands.entity(entity).despawn_recursive();
}
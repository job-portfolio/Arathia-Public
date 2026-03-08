
use bevy::prelude::*;
use crate::arathia::GameState;

use crate::ui::rewards::windows::rewards_window;
use crate::ui::rewards::systems::to_nexus_button_system;




pub struct RewardPlugin;

impl Plugin for RewardPlugin {
    fn build(&self, app: &mut App) {

        app
            .add_system(to_nexus_button_system::build_to_nexus_button_system)

            .add_system_set(
                SystemSet::on_enter(GameState::Reward)
                    .with_system(rewards_window::build_reward_window)
            )

            .add_system_set(
                SystemSet::on_exit(GameState::Reward)
                    .with_system(rewards_window::despawn_reward_window)
            )
            ;
    }
}



// // ----------------------------------------------
// // Reward Window

// pub fn build_reward_window(
//     mut commands: Commands,
//     asset_server: Res<AssetServer>
// ) {
//     commands 
//         .spawn_bundle(NodeBundle {
//             style: Style {
//                 size: Size::new(Val::Px(INVENTORY_PANEL_WIDTH_NEW), Val::Px(INVENTORY_PANEL_HEIGHT_NEW)),
//                 position_type: PositionType::Absolute,
//                 position: UiRect {
//                     left: Val::Px(PLAYER_PANEL_WIDTH_NEW),
//                     bottom: Val::Px(BOTTOM_PANEL_HEIGHT),
//                     ..default()
//                 },
//                 border: UiRect::all(Val::Px(5.0)),
//                 ..default()
//             },
//             color: Color::rgb(0.1, 0.1, 0.1).into(),
//             ..Default::default()
//         })
//         .insert(Name::new("RewardWindow"))
//         .insert(RewardWindow)


//         .with_children(|parent| {

//             // Fill background of Options menu
//             parent 
//                 .spawn_bundle(NodeBundle {
//                     style: Style {
//                         size: Size::new(Val::Percent(100.0), Val::Percent(100.0)),
//                         ..Default::default()
//                     },
//                     color: Color::rgb(0.2, 0.2, 0.2).into(),
//                     ..Default::default()
//                 })
//                 .with_children(|parent| {

//                     let drops: Inventory = load::load_drops("/Users/silent/Documents/Github/Arathia/Arathia/client/state/drops-state.json");

//                     let experience: Experience = load::load_state_experience("/Users/silent/Documents/Github/Arathia/Arathia/client/state/experience-state.json");

//                     let mut absolute_left = 9.0;
//                     let mut absolute_bottom = 5.0;
//                     let font_size = 20.0;

//                     let mut resource_quantity = format!("") ;
//                     println!("build_reward_window: resource quantity is never read: {}", resource_quantity);
                    
//                     // ----------------------
//                     // MATERIALS

//                     if drops.get_cloth() != 0 {
//                         resource_quantity = format!("{}", drops.get_cloth()) ;
//                         let image_file_path = images::get_image("Cloth".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Cloth", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }
                

//                     if drops.get_silk() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_silk()) ;
//                         let image_file_path = images::get_image("Silk".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Silk", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_leather() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_leather()) ;
//                         let image_file_path = images::get_image("Leather".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Leather", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_wood() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_wood()) ;
//                         let image_file_path = images::get_image("Wood".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Wood", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_bronze() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_bronze()) ;
//                         let image_file_path = images::get_image("Bronze".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Bronze", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_iron() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_iron()) ;
//                         let image_file_path = images::get_image("Iron".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Iron", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_gold() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_gold()) ;
//                         let image_file_path = images::get_image("Gold".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Gold", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_dragonscale() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_dragonscale()) ;
//                         let image_file_path = images::get_image("Dragonscale".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Dragonscale", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }

//                     if drops.get_cloth() != 0 && 
//                         drops.get_silk() != 0 && 
//                         drops.get_leather() != 0 &&
//                         drops.get_wood() != 0 && 
//                         drops.get_bronze() != 0 && 
//                         drops.get_iron() != 0 && 
//                         drops.get_gold() != 0 && 
//                         drops.get_dragonscale() != 0 {}
//                     {
//                         absolute_bottom += 20.0;
//                         parent.spawn_bundle(labels::construct_label("Materials", &asset_server, absolute_left, absolute_bottom, font_size));
//                     }


//                     absolute_bottom += 27.0;


//                     // ----------------------
//                     // SOULS

//                     if drops.get_undead() != 0 {
//                         resource_quantity = format!("{}", drops.get_undead()) ;
//                         let image_file_path = images::get_image("Undead Soul".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Undead Soul", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }

//                     if drops.get_beast() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_beast()) ;
//                         let image_file_path = images::get_image("Beast Soul".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Beast Soul", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }

//                     if drops.get_dragon() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_dragon()) ;
//                         let image_file_path = images::get_image("Dragon Soul".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Dragon Soul", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }

//                     if drops.get_humanoid() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_humanoid()) ;
//                         let image_file_path = images::get_image("Humanoid Soul".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Humanoid Soul", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }

//                     if drops.get_elemental() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_elemental()) ;
//                         let image_file_path = images::get_image("Elemental Soul".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Elemental Soul", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }

//                     if drops.get_aquatic() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_aquatic()) ;
//                         let image_file_path = images::get_image("Aquatic Soul".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Aquatic Soul", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_demon() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_demon()) ;
//                         let image_file_path = images::get_image("Demon Soul".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Demon Soul", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_dark() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_dark()) ;
//                         let image_file_path = images::get_image("Dark Soul".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Dark Soul", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }

                    
//                     if drops.get_aquatic() != 0 && 
//                         drops.get_beast() != 0 && 
//                         drops.get_dark() != 0 &&
//                         drops.get_demon() != 0 && 
//                         drops.get_dragon() != 0 && 
//                         drops.get_elemental() != 0 && 
//                         drops.get_humanoid() != 0 && 
//                         drops.get_undead() != 0 {}
//                     {
//                         absolute_bottom += 20.0;
//                         parent.spawn_bundle(labels::construct_label("Souls", &asset_server, absolute_left, absolute_bottom, font_size));

//                         absolute_bottom += 27.0;
//                     }


//                     // ----------------------
//                     // CRYSTALS

//                     if drops.get_amethyst() != 0 {
//                         resource_quantity = format!("{}", drops.get_amethyst()) ;
//                         let image_file_path = images::get_image("Amethyst".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Amethyst", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_jasper() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_jasper()) ;
//                         let image_file_path = images::get_image("Jasper".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Jasper", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_lapis_lazuli() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_lapis_lazuli()) ;
//                         let image_file_path = images::get_image("Lapis Lazuli".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Lapis Lazuli", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }

//                     if drops.get_obsidian() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_obsidian()) ;
//                         let image_file_path = images::get_image("Obsidian".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Obsidian", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_peridot() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_peridot()) ;
//                         let image_file_path = images::get_image("Peridot".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Peridot", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_quartz() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_quartz()) ;
//                         let image_file_path = images::get_image("Quartz".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Quartz", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_sapphire() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_sapphire()) ;
//                         let image_file_path = images::get_image("Sapphire".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Sapphire", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_tigers_eye() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_tigers_eye()) ;
//                         let image_file_path = images::get_image("Tigers Eye".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Tigers Eye", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }

                    
//                     if drops.get_amethyst() != 0 && 
//                         drops.get_jasper() != 0 && 
//                         drops.get_lapis_lazuli() != 0 &&
//                         drops.get_obsidian() != 0 && 
//                         drops.get_peridot() != 0 && 
//                         drops.get_quartz() != 0 && 
//                         drops.get_sapphire() != 0 && 
//                         drops.get_tigers_eye() != 0 {}
//                     {
//                         absolute_bottom += 20.0;
//                         parent.spawn_bundle(labels::construct_label("Crystals", &asset_server, absolute_left, absolute_bottom, font_size));

//                         absolute_bottom += 27.0;
//                     }


//                     // ----------------------
//                     // REAGENTS

//                     if drops.get_bayleaf() != 0 {
//                         resource_quantity = format!("{}", drops.get_bayleaf()) ;
//                         let image_file_path = images::get_image("Bayleaf".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Bayleaf", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_chickweed() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_chickweed()) ;
//                         let image_file_path = images::get_image("Chickweed".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Chickweed", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_mugwort() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_mugwort()) ;
//                         let image_file_path = images::get_image("Mugwort".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Mugwort", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_sage() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_sage()) ;
//                         let image_file_path = images::get_image("Sage".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Sage", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_senna() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_senna()) ;
//                         let image_file_path = images::get_image("Senna".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Senna", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_thistle() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_thistle()) ;
//                         let image_file_path = images::get_image("Thistle".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Thistle", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_willow() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_willow()) ;
//                         let image_file_path = images::get_image("Willow".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Willow", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }


//                     if drops.get_yarrow() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_yarrow()) ;
//                         let image_file_path = images::get_image("Yarrow".to_string());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label("Yarrow", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));
//                     }

//                     if drops.get_bayleaf() != 0 && 
//                         drops.get_chickweed() != 0 && 
//                         drops.get_mugwort() != 0 &&
//                         drops.get_sage() != 0 && 
//                         drops.get_senna() != 0 && 
//                         drops.get_thistle() != 0 && 
//                         drops.get_willow() != 0 && 
//                         drops.get_yarrow() != 0 {}
//                     {
//                         absolute_bottom += 20.0;
//                         parent.spawn_bundle(labels::construct_label("Reagents", &asset_server, absolute_left, absolute_bottom, font_size));

//                         absolute_bottom += 27.0;
//                     }

                    

//                     // ----------------------
//                     // ITEM 3
//                     if drops.get_item_with_safety(3) != Item::empty_item() {
//                         absolute_bottom += 20.0;

//                         let item = drops.get_item_with_safety(3);
//                         let image_file_path = images::get_image(item.name.clone());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label(item.name.as_str(), &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                     }

//                     // ITEM 3
//                     if drops.get_item_with_safety(2) != Item::empty_item() {
//                         absolute_bottom += 20.0;

//                         let item = drops.get_item_with_safety(2);
//                         let image_file_path = images::get_image(item.name.clone());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label(item.name.as_str(), &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                     }

//                     // ITEM 1
//                     if drops.get_item_with_safety(1) != Item::empty_item() {
//                         absolute_bottom += 20.0;

//                         let item = drops.get_item_with_safety(1);
//                         let image_file_path = images::get_image(item.name.clone());

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, image_file_path.as_str())) ;
//                         parent.spawn_bundle(labels::construct_label(item.name.as_str(), &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                     }

//                     // ITEM HEADING
//                     if drops.get_item_with_safety(1) != Item::empty_item() {

//                         absolute_bottom += 20.0;
//                         parent.spawn_bundle(labels::construct_label("Items", &asset_server, absolute_left, absolute_bottom, font_size));
                        
//                         absolute_bottom += 27.0;
//                     }



//                     // ----------------------
//                     // COINS
//                     if drops.get_coins() != 0 {
//                         absolute_bottom += 20.0;
//                         resource_quantity = format!("{}", drops.get_coins()) ;

//                         parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, "icons/coins.png")) ;
//                         parent.spawn_bundle(labels::construct_label("RATH", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                         parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 140.0, absolute_bottom, font_size));


//                         absolute_bottom += 20.0;
//                         parent.spawn_bundle(labels::construct_label("RATH", &asset_server, absolute_left, absolute_bottom, font_size));
                        
//                         absolute_bottom += 27.0;
//                     }

                    
//                     // ----------------------
//                     // EXPERIENCE
//                     absolute_bottom += 20.0;
//                     resource_quantity = format!("{}", experience.get_experience()) ;

//                     parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, "icons/experience.png")) ;
//                     parent.spawn_bundle(labels::construct_label("Player 2 Experience", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                     parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 225.0, absolute_bottom, font_size));


//                     absolute_bottom += 20.0;
//                     resource_quantity = format!("{}", experience.get_experience()) ;

//                     parent.spawn_bundle(buttons::construct_button_no_absolute( &asset_server, absolute_left, absolute_bottom, "icons/experience.png")) ;
//                     parent.spawn_bundle(labels::construct_label("Player 1 Experience", &asset_server, absolute_left + 25.0, absolute_bottom, font_size));
//                     parent.spawn_bundle(labels::construct_label(resource_quantity.as_str(), &asset_server, absolute_left + 225.0, absolute_bottom, font_size));
                    
//                     absolute_bottom += 20.0;
//                     parent.spawn_bundle(labels::construct_label("Character Progression", &asset_server, absolute_left, absolute_bottom, font_size));


//                     // ----------------------
//                     // EXIT
//                     absolute_bottom = 5.0;
//                     absolute_left = 250.0;
//                     parent.spawn_bundle(build_continue_to_overworld_button( &asset_server, absolute_left, absolute_bottom))
//                     .with_children(|parent| {
//                         parent.spawn_bundle(build_to_overworld_text("Continue to overworld...", &asset_server));
//                     })
//                     .insert(ToOverWorldButton)
//                     ;

//                     // create ok button
//                         // create button system
//                             // when ok button clicked, set GameState:Overworld
                    

                    
//                 })
//                 ;
//         });    
// }

// fn despawn_reward_window(
//     mut commands: Commands,
//     mut window_query: Query<Entity, With<RewardWindow>>
// ){
//     // despawn the item_details_panel that currently exists
//     let entity = window_query.single_mut();
//     commands.entity(entity).despawn_recursive();
// }

// fn build_continue_to_overworld_button(
//     asset_server: &Res<AssetServer>,
//     left: f32,
//     bottom: f32
// ) -> ButtonBundle {

//     ButtonBundle {
//         style: Style {
//             size: Size::new(Val::Px(300.0), Val::Px(INVENTORY_SLOT_HEIGHT)),
//             margin: UiRect::all(Val::Auto),
//             justify_content: JustifyContent::Center,
//             align_items: AlignItems::Center,
//             position_type: PositionType::Absolute,
//                 position: UiRect {
//                     left: Val::Px(left),
//                     bottom: Val::Px(bottom),
//                     ..default()
//                 },
//             ..Default::default()
//         },
//         color: NORMAL_BUTTON.into(),
//         image: UiImage(asset_server.load("sprites/button.png")),
//         ..Default::default()
//     }
// }

// fn build_to_overworld_text(value: &str, asset_server: &Res<AssetServer>) -> TextBundle {

//     TextBundle::from_section(
//         value,
//         TextStyle {
//             font: asset_server.load("fonts/Symtext.ttf"),
//             font_size: 20.0,
//             color: Color::rgb(0.9, 0.9, 0.9),
//         },
//     )
// }


// fn build_to_overworld_button_system(
//     mut interaction_query: Query<
//         (&Interaction, &mut UiColor),
//         (Changed<Interaction>, With<Button>, With<ToOverWorldButton>)>,
//         mut game_state: ResMut<State<GameState>>,
// ) {
//     for (interaction, mut color) in interaction_query.iter_mut() {

//         match *interaction {

//             Interaction::Clicked => {
                
//                 *color = PRESSED_BUTTON.into();

//                 println!("build_to_overworld_button_system: Clicked!");

//                 // set GameState to Battle
//                 if game_state.current().clone() != GameState::Overworld {
//                     game_state.set(GameState::Overworld).expect("build_to_overworld_button_system failed to change GameState to Overworld");
//                 }

//                 unsafe {
//                     END_OF_BATTLE = false;
//                 }
//             }
//             Interaction::Hovered => {
//                 *color = HOVERED_BUTTON.into();
//             }
//             Interaction::None => {
//                 *color = NORMAL_BUTTON.into();
//             }
//         }
//     }
// }


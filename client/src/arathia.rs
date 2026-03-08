//I personally like the consistency of "field: value" more than removing the copy
#![allow(clippy::redundant_field_names)]

use crate::ui::ui_constants::*;

use crate::ui_audio::AudioManagerPlugin;
use bevy::prelude::*;
use bevy::render::camera::ScalingMode;
use bevy::window::WindowMode;

use crate::AsciiPlugin;
use crate::DebugPlugin;
use crate::GraphicsPlugin;
use crate::NineSpritePlugin;
use crate::PlayerPlugin;

use crate::NexusPlugin;

use crate::Realm0Plugin;
use crate::Realm1Plugin;
use crate::Realm2Plugin;
use crate::Realm3Plugin;
use crate::Realm4Plugin;
use crate::Realm5Plugin;
use crate::Realm6Plugin;
use crate::Realm7Plugin;
use crate::Realm8Plugin;

use crate::Realm0Floor1Plugin;
use crate::Realm0Floor2Plugin;
use crate::Realm0Floor3Plugin;
use crate::Realm0Floor4Plugin;
use crate::Realm0Floor5Plugin;

use crate::Realm1Floor1Plugin;
use crate::Realm1Floor2Plugin;
use crate::Realm1Floor3Plugin;
use crate::Realm1Floor4Plugin;
use crate::Realm1Floor5Plugin;
use crate::Realm1Floor6Plugin;
use crate::Realm1Floor7Plugin;
use crate::Realm1Floor8Plugin;
use crate::Realm1Floor9Plugin;
use crate::Realm1Floor10Plugin;

use crate::Realm2Floor1Plugin;
use crate::Realm2Floor2Plugin;
use crate::Realm2Floor3Plugin;
use crate::Realm2Floor4Plugin;
use crate::Realm2Floor5Plugin;
use crate::Realm2Floor6Plugin;
use crate::Realm2Floor7Plugin;
use crate::Realm2Floor8Plugin;
use crate::Realm2Floor9Plugin;
use crate::Realm2Floor10Plugin;

use crate::Realm3Floor1Plugin;
use crate::Realm3Floor2Plugin;
use crate::Realm3Floor3Plugin;
use crate::Realm3Floor4Plugin;
use crate::Realm3Floor5Plugin;
use crate::Realm3Floor6Plugin;
use crate::Realm3Floor7Plugin;
use crate::Realm3Floor8Plugin;
use crate::Realm3Floor9Plugin;
use crate::Realm3Floor10Plugin;

use crate::Realm4Floor1Plugin;
use crate::Realm4Floor2Plugin;
use crate::Realm4Floor3Plugin;
use crate::Realm4Floor4Plugin;
use crate::Realm4Floor5Plugin;
use crate::Realm4Floor6Plugin;
use crate::Realm4Floor7Plugin;
use crate::Realm4Floor8Plugin;
use crate::Realm4Floor9Plugin;
use crate::Realm4Floor10Plugin;

use crate::Realm5Floor1Plugin;
use crate::Realm5Floor2Plugin;
use crate::Realm5Floor3Plugin;
use crate::Realm5Floor4Plugin;
use crate::Realm5Floor5Plugin;
use crate::Realm5Floor6Plugin;
use crate::Realm5Floor7Plugin;
use crate::Realm5Floor8Plugin;
use crate::Realm5Floor9Plugin;
use crate::Realm5Floor10Plugin;

use crate::Realm6Floor1Plugin;
use crate::Realm6Floor2Plugin;
use crate::Realm6Floor3Plugin;
use crate::Realm6Floor4Plugin;
use crate::Realm6Floor5Plugin;
use crate::Realm6Floor6Plugin;
use crate::Realm6Floor7Plugin;
use crate::Realm6Floor8Plugin;
use crate::Realm6Floor9Plugin;
use crate::Realm6Floor10Plugin;

use crate::Realm7Floor1Plugin;
use crate::Realm7Floor2Plugin;
use crate::Realm7Floor3Plugin;
use crate::Realm7Floor4Plugin;
use crate::Realm7Floor5Plugin;
use crate::Realm7Floor6Plugin;
use crate::Realm7Floor7Plugin;
use crate::Realm7Floor8Plugin;
use crate::Realm7Floor9Plugin;
use crate::Realm7Floor10Plugin;

use crate::Realm8Floor1Plugin;
use crate::Realm8Floor2Plugin;
use crate::Realm8Floor3Plugin;
use crate::Realm8Floor4Plugin;
use crate::Realm8Floor5Plugin;
use crate::Realm8Floor6Plugin;
use crate::Realm8Floor7Plugin;
use crate::Realm8Floor8Plugin;
use crate::Realm8Floor9Plugin;
use crate::Realm8Floor10Plugin;

use crate::CraftingPlugin;
use crate::OverlayPlugin;
use crate::ShopPlugin;
use crate::RewardPlugin;
use crate::ProfilePlugin;
use crate::OptionsPlugin;
use crate::LearnPlugin;
use crate::InventoryPlugin;
use crate::BattlePlugin;
use crate::SplashScreenPlugin;
use crate::CharacterCreationPlugin;
use crate::BooksPlugin;




#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum GameState {
    SplashScreen,
    CharacterCreation,

    Nexus,

    TrainingArena,

    RealmBeast,
    RealmDark,
    RealmAquatic,
    RealmElemental,
    RealmDemon,
    RealmHumanoid,
    RealmUndead,
    RealmDragon,

    TrainingArenaFloor1,
    TrainingArenaFloor2,
    TrainingArenaFloor3,
    TrainingArenaFloor4,
    TrainingArenaFloor5,

    RealmBeastFloor1,
    RealmBeastFloor2,
    RealmBeastFloor3,
    RealmBeastFloor4,
    RealmBeastFloor5,
    RealmBeastFloor6,
    RealmBeastFloor7,
    RealmBeastFloor8,
    RealmBeastFloor9,
    RealmBeastFloor10,

    RealmDarkFloor1,
    RealmDarkFloor2,
    RealmDarkFloor3,
    RealmDarkFloor4,
    RealmDarkFloor5,
    RealmDarkFloor6,
    RealmDarkFloor7,
    RealmDarkFloor8,
    RealmDarkFloor9,
    RealmDarkFloor10,

    RealmAquaticFloor1,
    RealmAquaticFloor2,
    RealmAquaticFloor3,
    RealmAquaticFloor4,
    RealmAquaticFloor5,
    RealmAquaticFloor6,
    RealmAquaticFloor7,
    RealmAquaticFloor8,
    RealmAquaticFloor9,
    RealmAquaticFloor10,

    RealmElementalFloor1,
    RealmElementalFloor2,
    RealmElementalFloor3,
    RealmElementalFloor4,
    RealmElementalFloor5,
    RealmElementalFloor6,
    RealmElementalFloor7,
    RealmElementalFloor8,
    RealmElementalFloor9,
    RealmElementalFloor10,

    RealmDemonFloor1,
    RealmDemonFloor2,
    RealmDemonFloor3,
    RealmDemonFloor4,
    RealmDemonFloor5,
    RealmDemonFloor6,
    RealmDemonFloor7,
    RealmDemonFloor8,
    RealmDemonFloor9,
    RealmDemonFloor10,

    RealmHumanoidFloor1,
    RealmHumanoidFloor2,
    RealmHumanoidFloor3,
    RealmHumanoidFloor4,
    RealmHumanoidFloor5,
    RealmHumanoidFloor6,
    RealmHumanoidFloor7,
    RealmHumanoidFloor8,
    RealmHumanoidFloor9,
    RealmHumanoidFloor10,

    RealmUndeadFloor1,
    RealmUndeadFloor2,
    RealmUndeadFloor3,
    RealmUndeadFloor4,
    RealmUndeadFloor5,
    RealmUndeadFloor6,
    RealmUndeadFloor7,
    RealmUndeadFloor8,
    RealmUndeadFloor9,
    RealmUndeadFloor10,

    RealmDragonFloor1,
    RealmDragonFloor2,
    RealmDragonFloor3,
    RealmDragonFloor4,
    RealmDragonFloor5,
    RealmDragonFloor6,
    RealmDragonFloor7,
    RealmDragonFloor8,
    RealmDragonFloor9,
    RealmDragonFloor10,

    
    Profile,
    Inventory,
    Crafting,
    Learning,
    Battle,
    Options,
    Reward,
    Shop,
    Books
}


pub fn start_game() {
    
    let height = 900.0;

    App::new()
        .insert_resource(ClearColor(CLEAR))
        .insert_resource(Msaa { samples: 1 })
        .insert_resource(WindowDescriptor {
            width: height * RESOLUTION,
            height: height,
            title: "Tales of Arathia".to_string(),
            resizable: false,
            mode: WindowMode::Windowed,
            ..Default::default()
        })
        .add_plugins(DefaultPlugins)
        //.add_system(play_single_sound)
        .add_state(GameState::SplashScreen)
        // .add_state(GameState::Overworld)
        .add_plugin(SplashScreenPlugin)
        .add_plugin(CharacterCreationPlugin)
        .add_plugin(AudioManagerPlugin)
        .add_plugin(DebugPlugin)

        .add_plugin(NexusPlugin)
        .add_plugin(Realm0Plugin)
        .add_plugin(Realm1Plugin)
        .add_plugin(Realm2Plugin)
        .add_plugin(Realm3Plugin)
        .add_plugin(Realm4Plugin)
        .add_plugin(Realm5Plugin)
        .add_plugin(Realm6Plugin)
        .add_plugin(Realm7Plugin)
        .add_plugin(Realm8Plugin)

        .add_plugin(Realm0Floor1Plugin)
        .add_plugin(Realm0Floor2Plugin)
        .add_plugin(Realm0Floor3Plugin)
        .add_plugin(Realm0Floor4Plugin)
        .add_plugin(Realm0Floor5Plugin)

        .add_plugin(Realm1Floor1Plugin)
        .add_plugin(Realm1Floor2Plugin)
        .add_plugin(Realm1Floor3Plugin)
        .add_plugin(Realm1Floor4Plugin)
        .add_plugin(Realm1Floor5Plugin)
        .add_plugin(Realm1Floor6Plugin)
        .add_plugin(Realm1Floor7Plugin)
        .add_plugin(Realm1Floor8Plugin)
        .add_plugin(Realm1Floor9Plugin)
        .add_plugin(Realm1Floor10Plugin)

        .add_plugin(Realm2Floor1Plugin)
        .add_plugin(Realm2Floor2Plugin)
        .add_plugin(Realm2Floor3Plugin)
        .add_plugin(Realm2Floor4Plugin)
        .add_plugin(Realm2Floor5Plugin)
        .add_plugin(Realm2Floor6Plugin)
        .add_plugin(Realm2Floor7Plugin)
        .add_plugin(Realm2Floor8Plugin)
        .add_plugin(Realm2Floor9Plugin)
        .add_plugin(Realm2Floor10Plugin)

        .add_plugin(Realm3Floor1Plugin)
        .add_plugin(Realm3Floor2Plugin)
        .add_plugin(Realm3Floor3Plugin)
        .add_plugin(Realm3Floor4Plugin)
        .add_plugin(Realm3Floor5Plugin)
        .add_plugin(Realm3Floor6Plugin)
        .add_plugin(Realm3Floor7Plugin)
        .add_plugin(Realm3Floor8Plugin)
        .add_plugin(Realm3Floor9Plugin)
        .add_plugin(Realm3Floor10Plugin)

        .add_plugin(Realm4Floor1Plugin)
        .add_plugin(Realm4Floor2Plugin)
        .add_plugin(Realm4Floor3Plugin)
        .add_plugin(Realm4Floor4Plugin)
        .add_plugin(Realm4Floor5Plugin)
        .add_plugin(Realm4Floor6Plugin)
        .add_plugin(Realm4Floor7Plugin)
        .add_plugin(Realm4Floor8Plugin)
        .add_plugin(Realm4Floor9Plugin)
        .add_plugin(Realm4Floor10Plugin)

        .add_plugin(Realm5Floor1Plugin)
        .add_plugin(Realm5Floor2Plugin)
        .add_plugin(Realm5Floor3Plugin)
        .add_plugin(Realm5Floor4Plugin)
        .add_plugin(Realm5Floor5Plugin)
        .add_plugin(Realm5Floor6Plugin)
        .add_plugin(Realm5Floor7Plugin)
        .add_plugin(Realm5Floor8Plugin)
        .add_plugin(Realm5Floor9Plugin)
        .add_plugin(Realm5Floor10Plugin)

        .add_plugin(Realm6Floor1Plugin)
        .add_plugin(Realm6Floor2Plugin)
        .add_plugin(Realm6Floor3Plugin)
        .add_plugin(Realm6Floor4Plugin)
        .add_plugin(Realm6Floor5Plugin)
        .add_plugin(Realm6Floor6Plugin)
        .add_plugin(Realm6Floor7Plugin)
        .add_plugin(Realm6Floor8Plugin)
        .add_plugin(Realm6Floor9Plugin)
        .add_plugin(Realm6Floor10Plugin)

        .add_plugin(Realm7Floor1Plugin)
        .add_plugin(Realm7Floor2Plugin)
        .add_plugin(Realm7Floor3Plugin)
        .add_plugin(Realm7Floor4Plugin)
        .add_plugin(Realm7Floor5Plugin)
        .add_plugin(Realm7Floor6Plugin)
        .add_plugin(Realm7Floor7Plugin)
        .add_plugin(Realm7Floor8Plugin)
        .add_plugin(Realm7Floor9Plugin)
        .add_plugin(Realm7Floor10Plugin)

        .add_plugin(Realm8Floor1Plugin)
        .add_plugin(Realm8Floor2Plugin)
        .add_plugin(Realm8Floor3Plugin)
        .add_plugin(Realm8Floor4Plugin)
        .add_plugin(Realm8Floor5Plugin)
        .add_plugin(Realm8Floor6Plugin)
        .add_plugin(Realm8Floor7Plugin)
        .add_plugin(Realm8Floor8Plugin)
        .add_plugin(Realm8Floor9Plugin)
        .add_plugin(Realm8Floor10Plugin)

        .add_plugin(PlayerPlugin)

        .add_plugin(InventoryPlugin)
        .add_plugin(CraftingPlugin)
        .add_plugin(LearnPlugin)
        .add_plugin(BattlePlugin)
        .add_plugin(OptionsPlugin)
        .add_plugin(ProfilePlugin)
        .add_plugin(RewardPlugin)
        .add_plugin(ShopPlugin)
        .add_plugin(OverlayPlugin)
        .add_plugin(BooksPlugin)

        .add_plugin(NineSpritePlugin)
        .add_plugin(AsciiPlugin)
        .add_plugin(GraphicsPlugin)

        .add_startup_system(spawn_camera)
        .add_system(frame_limiter)
        .run()
        ;
}



// Janky but keeps my laptop from hitting 400fps and using 100% cpu
// https://github.com/bevyengine/bevy/issues/1343
fn frame_limiter() {
    use std::{thread, time};
    thread::sleep(time::Duration::from_millis(10));
}


fn spawn_camera(mut commands: Commands) {

    let mut camera = Camera2dBundle::default();
    camera.projection.scaling_mode = ScalingMode::None;
    camera.projection.top = 1.0;
    camera.projection.bottom = -1.0;
    camera.projection.right = 1.0 * RESOLUTION;
    camera.projection.left = -1.0 * RESOLUTION;
    commands.spawn_bundle(camera);
}

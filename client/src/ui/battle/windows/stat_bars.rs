use std::marker::PhantomData;

use bevy::prelude::*;

use bevy_stat_bars::*;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;
use crate::CREATURE_ONE;
use crate::CREATURE_TWO;
use crate::CREATURE_THREE;



#[derive(Component)]
pub struct StatusBar;




// ----------------------------------
// Stat bar tests

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct WizardCharacter;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct Stat<T>
where
    T: Component,
{
    pub value: f32,
    pub max: f32,
    #[reflect(ignore)]
    phantom: PhantomData<T>,
}

impl<T> Default for Stat<T>
where
    T: Component,
{
    fn default() -> Self {
        Self {
            value: 10.0,
            max: 10.0,
            phantom: PhantomData,
        }
    }
}

impl<T> Stat<T>
where
    T: Component,
{
    fn _new_full(value: f32) -> Self {
        assert!(0. < value);
        Self {
            value,
            max: value,
            ..Default::default()
        }
    }
}

impl<T> Stat<T>
where
    T: Component,
{
    pub fn update(value: f32, max: f32) -> Self {
        // println!("UPDATE: value is {} || max is {}", value, max);
        // assert!(0. < value);
        Self {
            value,
            max: max,
            ..Default::default()
        }
    }
}

impl<T> std::ops::AddAssign<f32> for Stat<T>
where
    T: Component,
{
    fn add_assign(&mut self, rhs: f32) {
        self.value = (self.value + rhs).clamp(0.0, self.max);
    }
}

impl<T> std::ops::SubAssign<f32> for Stat<T>
where
    T: Component,
{
    fn sub_assign(&mut self, rhs: f32) {
        self.value = (self.value - rhs).clamp(0.0, self.max);
    }
}

impl<T> StatbarObservable for Stat<T>
where
    T: Component,
{
    fn get_statbar_value(&self) -> f32 {
        self.value / self.max
    }
}

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct HealthValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct MagicValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct StaminaValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct ExperienceValue;

pub type Health = Stat<HealthValue>;
pub type Magic = Stat<MagicValue>;
pub type Stamina = Stat<StaminaValue>;
pub type Experience = Stat<ExperienceValue>;







// ----------------------------------------------
// Function buils Stat Bars

pub fn build_status_bars(
    mut commands: Commands, 
    asset_server: Res<AssetServer>,
) {
    let player_1_translation = Vec3::new(2.5, -0.9, 990.0);
    let player_2_translation = Vec3::new(2.7, -0.9, 990.0);

    let creature_1_translation = Vec3::new(2.4, -0.7, 990.0);
    let creature_2_translation = Vec3::new(2.6, -0.7, 990.0);
    let creature_3_translation = Vec3::new(2.8, -0.7, 990.0);

    let player_1_displacement_health = Vec2::new(-2.79, 1.08);
    let player_1_displacement_mana = Vec2::new(-2.79, 1.051);
    let player_1_displacement_stamina = Vec2::new(-2.79, 1.02);

    let player_2_displacement_health = Vec2::new(-2.99, 0.57);
    let player_2_displacement_mana = Vec2::new(-2.99, 0.57 - 0.029);
    let player_2_displacement_stamina = Vec2::new(-2.99, 0.57 - 0.029 - 0.029);

    let creature_1_displacement_health = Vec2::new(-2.04, 1.32);
    let creature_1_displacement_mana = Vec2::new(-2.04, 1.32 - 0.029);
    let creature_1_displacement_stamina = Vec2::new(-2.04, 1.32 - 0.029 - 0.029);

    let creature_2_displacement_health = Vec2::new(-1.62, 1.32);
    let creature_2_displacement_mana = Vec2::new(-1.62, 1.32 - 0.029);
    let creature_2_displacement_stamina = Vec2::new(-1.62, 1.32 - 0.029 - 0.029);

    let creature_3_displacement_health = Vec2::new(-1.2, 1.32);
    let creature_3_displacement_mana = Vec2::new(-1.2, 1.32 - 0.029);
    let creature_3_displacement_stamina = Vec2::new(-1.2, 1.32 - 0.029 - 0.029);

    let length = 0.17;
    let thickness = 0.02;


    // Load Player 1
    unsafe {
        if PLAYER_ONE.enhanced_stats.health != 0 {

            let max_health = PLAYER_ONE.max_health as f32;
            let health = PLAYER_ONE.enhanced_stats.health as f32;

            let max_mana = PLAYER_ONE.max_mana as f32;
            let mana = PLAYER_ONE.enhanced_stats.mana as f32;

            let max_stamina = PLAYER_ONE.max_stamina as f32;
            let stamina = PLAYER_ONE.enhanced_stats.stamina as f32;

            commands
                .spawn_bundle(SpriteBundle {
                    sprite: Sprite {
                        custom_size: Some(0.1 * Vec2::ONE),
                        ..Default::default()
                    },
                    texture: asset_server.load("wizard.png"),
                    transform: Transform {
                        translation: player_1_translation,
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .insert_bundle((
                    WizardCharacter,
                    Health::update(health, max_health),
                    Magic::update(mana, max_mana),
                    Stamina::update(stamina, max_stamina),
                    Statbar::<Health> {
                        empty_color: Color::rgb(0., 0.1, 0.),
                        length: length,
                        thickness: thickness,
                        displacement: player_1_displacement_health,
                        ..Default::default()
                    },
                    StatbarColorSwitch::<Health>::new(0.33, Color::RED, Color::rgb(0., 0.8, 0.)),
                    Statbar::<Magic> {
                        empty_color: Color::rgb(0.1, 0.0, 0.1),
                        length: length,
                        thickness: thickness,
                        displacement: player_1_displacement_mana,
                        ..Default::default()
                    },
                    StatbarColorLerp::<Magic>::new(Color::rgb(0.5, 0.0, 0.5), Color::FUCHSIA),
                    Statbar::<Stamina> {
                        empty_color: Color::rgb(0., 0.1, 0.),
                        length: length,
                        thickness: thickness,
                        displacement: player_1_displacement_stamina,
                        ..Default::default()
                    },
                    StatbarColorSwitch::<Stamina>::new(0.33, Color::BLACK, Color::YELLOW),
                ))
                .insert(Name::new("StatusBar"))
                .insert(StatusBar)
                ;
        } else {
            commands
                .spawn_bundle(SpriteBundle {
                    sprite: Sprite {
                        custom_size: Some(0.1 * Vec2::ONE),
                        ..Default::default()
                    },
                    texture: asset_server.load("wizard.png"),
                    transform: Transform {
                        translation: player_1_translation,
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .insert(StatusBar)
                ;
        }
    }



    // Load Player 2
    unsafe {
        if PLAYER_TWO.enhanced_stats.health != 0 {

            let max_health = PLAYER_TWO.max_health as f32;
            let health = PLAYER_TWO.enhanced_stats.health as f32;

            let max_mana = PLAYER_TWO.max_mana as f32;
            let mana = PLAYER_TWO.enhanced_stats.mana as f32;

            let max_stamina = PLAYER_TWO.max_stamina as f32;
            let stamina = PLAYER_TWO.enhanced_stats.stamina as f32;

            commands
                .spawn_bundle(SpriteBundle {
                    sprite: Sprite {
                        custom_size: Some(0.1 * Vec2::ONE),
                        ..Default::default()
                    },
                    texture: asset_server.load("wizard.png"),
                    transform: Transform {
                        translation: player_2_translation,
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .insert_bundle((
                    WizardCharacter,
                    Health::update(health, max_health),
                    Magic::update(mana, max_mana),
                    Stamina::update(stamina, max_stamina),
                    Statbar::<Health> {
                        empty_color: Color::rgb(0., 0.1, 0.),
                        length: length,
                        thickness: thickness,
                        displacement: player_2_displacement_health,
                        ..Default::default()
                    },
                    StatbarColorSwitch::<Health>::new(0.33, Color::RED, Color::rgb(0., 0.8, 0.)),
                    Statbar::<Magic> {
                        empty_color: Color::rgb(0.1, 0.0, 0.1),
                        length: length,
                        thickness: thickness,
                        displacement: player_2_displacement_mana,
                        ..Default::default()
                    },
                    StatbarColorLerp::<Magic>::new(Color::rgb(0.5, 0.0, 0.5), Color::FUCHSIA),
                    Statbar::<Stamina> {
                        empty_color: Color::rgb(0., 0.1, 0.),
                        length: length,
                        thickness: thickness,
                        displacement: player_2_displacement_stamina,
                        ..Default::default()
                    },
                    StatbarColorSwitch::<Stamina>::new(0.33, Color::BLACK, Color::YELLOW),
                ))
                .insert(Name::new("StatusBar"))
                .insert(StatusBar)
                ;
        } else {
            commands
                .spawn_bundle(SpriteBundle {
                    sprite: Sprite {
                        custom_size: Some(0.1 * Vec2::ONE),
                        ..Default::default()
                    },
                    texture: asset_server.load("wizard.png"),
                    transform: Transform {
                        translation: player_2_translation,
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .insert(StatusBar)
                ;
        }
    }

    // Load Creature 1
    unsafe {
        if CREATURE_ONE.enhanced_stats.health != 0 {

            let max_health = CREATURE_ONE.max_health as f32;
            let health = CREATURE_ONE.enhanced_stats.health as f32;

            let max_mana = CREATURE_ONE.max_mana as f32;
            let mana = CREATURE_ONE.enhanced_stats.mana as f32;

            let max_stamina = CREATURE_ONE.max_stamina as f32;
            let stamina = CREATURE_ONE.enhanced_stats.stamina as f32;

            commands
                .spawn_bundle(SpriteBundle {
                    sprite: Sprite {
                        custom_size: Some(0.1 * Vec2::ONE),
                        ..Default::default()
                    },
                    texture: asset_server.load("wizard.png"),
                    transform: Transform {
                        translation: creature_1_translation,
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .insert_bundle((
                    WizardCharacter,
                    Health::update(health, max_health),
                    Magic::update(mana, max_mana),
                    Stamina::update(stamina, max_stamina),
                    Statbar::<Health> {
                        empty_color: Color::rgb(0., 0.1, 0.),
                        length: length,
                        thickness: thickness,
                        displacement: creature_1_displacement_health,
                        ..Default::default()
                    },
                    StatbarColorSwitch::<Health>::new(0.33, Color::RED, Color::rgb(0., 0.8, 0.)),
                    Statbar::<Magic> {
                        empty_color: Color::rgb(0.1, 0.0, 0.1),
                        length: length,
                        thickness: thickness,
                        displacement: creature_1_displacement_mana,
                        ..Default::default()
                    },
                    StatbarColorLerp::<Magic>::new(Color::rgb(0.5, 0.0, 0.5), Color::FUCHSIA),
                    Statbar::<Stamina> {
                        empty_color: Color::rgb(0., 0.1, 0.),
                        length: length,
                        thickness: thickness,
                        displacement: creature_1_displacement_stamina,
                        ..Default::default()
                    },
                    StatbarColorSwitch::<Stamina>::new(0.33, Color::BLACK, Color::YELLOW),
                ))
                .insert(Name::new("StatusBar"))
                .insert(StatusBar)
                ;
        } else {
            commands
                .spawn_bundle(SpriteBundle {
                    sprite: Sprite {
                        custom_size: Some(0.1 * Vec2::ONE),
                        ..Default::default()
                    },
                    texture: asset_server.load("wizard.png"),
                    transform: Transform {
                        translation: Vec3::new(2.5, -0.9, 990.0),
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .insert(StatusBar)
                ;
        }
    }


    // Load Creature 2
    unsafe {
        if CREATURE_TWO.enhanced_stats.health != 0 {

            let max_health = CREATURE_TWO.max_health as f32;
            let health = CREATURE_TWO.enhanced_stats.health as f32;

            let max_mana = CREATURE_TWO.max_mana as f32;
            let mana = CREATURE_TWO.enhanced_stats.mana as f32;

            let max_stamina = CREATURE_TWO.max_stamina as f32;
            let stamina = CREATURE_TWO.enhanced_stats.stamina as f32;

            commands
                .spawn_bundle(SpriteBundle {
                    sprite: Sprite {
                        custom_size: Some(0.1 * Vec2::ONE),
                        ..Default::default()
                    },
                    texture: asset_server.load("wizard.png"),
                    transform: Transform {
                        translation: creature_2_translation,
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .insert_bundle((
                    WizardCharacter,
                    Health::update(health, max_health),
                    Magic::update(mana, max_mana),
                    Stamina::update(stamina, max_stamina),
                    Statbar::<Health> {
                        empty_color: Color::rgb(0., 0.1, 0.),
                        length: length,
                        thickness: thickness,
                        displacement: creature_2_displacement_health,
                        ..Default::default()
                    },
                    StatbarColorSwitch::<Health>::new(0.33, Color::RED, Color::rgb(0., 0.8, 0.)),
                    Statbar::<Magic> {
                        empty_color: Color::rgb(0.1, 0.0, 0.1),
                        length: length,
                        thickness: thickness,
                        displacement: creature_2_displacement_mana,
                        ..Default::default()
                    },
                    StatbarColorLerp::<Magic>::new(Color::rgb(0.5, 0.0, 0.5), Color::FUCHSIA),
                    Statbar::<Stamina> {
                        empty_color: Color::rgb(0., 0.1, 0.),
                        length: length,
                        thickness: thickness,
                        displacement: creature_2_displacement_stamina,
                        ..Default::default()
                    },
                    StatbarColorSwitch::<Stamina>::new(0.33, Color::BLACK, Color::YELLOW),
                ))
                .insert(Name::new("StatusBar"))
                .insert(StatusBar)
                ;
        } else {
            commands
                .spawn_bundle(SpriteBundle {
                    sprite: Sprite {
                        custom_size: Some(0.1 * Vec2::ONE),
                        ..Default::default()
                    },
                    texture: asset_server.load("wizard.png"),
                    transform: Transform {
                        translation: Vec3::new(2.5, -0.9, 990.0),
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .insert(StatusBar)
                ;
        }
    }

    // Load Creature 3
    unsafe {
        if CREATURE_THREE.enhanced_stats.health != 0 {

            let max_health = CREATURE_THREE.max_health as f32;
            let health = CREATURE_THREE.enhanced_stats.health as f32;

            let max_mana = CREATURE_THREE.max_mana as f32;
            let mana = CREATURE_THREE.enhanced_stats.mana as f32;

            let max_stamina = CREATURE_THREE.max_stamina as f32;
            let stamina = CREATURE_THREE.enhanced_stats.stamina as f32;

            commands
                .spawn_bundle(SpriteBundle {
                    sprite: Sprite {
                        custom_size: Some(0.1 * Vec2::ONE),
                        ..Default::default()
                    },
                    texture: asset_server.load("wizard.png"),
                    transform: Transform {
                        translation: creature_3_translation,
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .insert_bundle((
                    WizardCharacter,
                    Health::update(health, max_health),
                    Magic::update(mana, max_mana),
                    Stamina::update(stamina, max_stamina),
                    Statbar::<Health> {
                        empty_color: Color::rgb(0., 0.1, 0.),
                        length: length,
                        thickness: thickness,
                        displacement: creature_3_displacement_health,
                        ..Default::default()
                    },
                    StatbarColorSwitch::<Health>::new(0.33, Color::RED, Color::rgb(0., 0.8, 0.)),
                    Statbar::<Magic> {
                        empty_color: Color::rgb(0.1, 0.0, 0.1),
                        length: length,
                        thickness: thickness,
                        displacement: creature_3_displacement_mana,
                        ..Default::default()
                    },
                    StatbarColorLerp::<Magic>::new(Color::rgb(0.5, 0.0, 0.5), Color::FUCHSIA),
                    Statbar::<Stamina> {
                        empty_color: Color::rgb(0., 0.1, 0.),
                        length: length,
                        thickness: thickness,
                        displacement: creature_3_displacement_stamina,
                        ..Default::default()
                    },
                    StatbarColorSwitch::<Stamina>::new(0.33, Color::BLACK, Color::YELLOW),
                ))
                .insert(Name::new("StatusBar"))
                .insert(StatusBar)
                ;
        } else {
            commands
                .spawn_bundle(SpriteBundle {
                    sprite: Sprite {
                        custom_size: Some(0.1 * Vec2::ONE),
                        ..Default::default()
                    },
                    texture: asset_server.load("wizard.png"),
                    transform: Transform {
                        translation: Vec3::new(2.5, -0.9, 990.0),
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .insert(StatusBar)
                ;
        }
    }
}

pub fn despawn_status_bars(
    mut commands: Commands, 
    mut status_bar_query: Query<Entity, With<StatusBar>>,
) {
    for entity in status_bar_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
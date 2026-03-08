
use bevy::prelude::*;
use bevy_stat_bars::*;
use std::marker::PhantomData;

use crate::ui::ui_constants::*;

use crate::ui::components::labels;

use crate::ui::profile::profile_ui::ProfileState;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;

use crate::character::Player;
use crate::skills;




#[derive(Component)]
pub struct ProfileBar;

#[derive(Component)]
pub struct ProfileBarLabel;




// -------- Stat bar --------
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
struct HealthValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
struct MagicValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
struct StaminaValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct ExperienceValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct StrengthValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct IntellectValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct DexterityValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct MageryDamageValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct MageryHealingValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct AccuracyValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct BlacksmithValue;

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct AlchemyValue;

// #[derive(Component, Default, Reflect)]
// #[reflect(Component)]
// pub struct SpellcraftingValue;

// #[derive(Component, Default, Reflect)]
// #[reflect(Component)]
// pub struct RunecarvingValue;

pub type Experience = Stat<ExperienceValue>;
pub type Strength = Stat<StrengthValue>;
pub type Intellect = Stat<IntellectValue>;
pub type Dexterity = Stat<DexterityValue>;
pub type MageryDamage = Stat<MageryDamageValue>;
pub type MageryHealing = Stat<MageryHealingValue>;
pub type Accuracy = Stat<AccuracyValue>;
pub type Blacksmith = Stat<BlacksmithValue>;
pub type Alchemy = Stat<AlchemyValue>;
// pub type Spellcrafting = Stat<SpellcraftingValue>;
// pub type Runecarving = Stat<RunecarvingValue>;
// -------- Stat bar end --------




pub fn build_bars(
    mut commands: Commands, 
    asset_server: Res<AssetServer>,
    profile_state: ResMut<State<ProfileState>>,
) {
    let player: &Player = match profile_state.current().clone() {
        ProfileState::Player1 => unsafe{&PLAYER_ONE},
        ProfileState::Player2 => unsafe{&PLAYER_TWO},
        ProfileState::None => unsafe{&PLAYER_ONE}
    };

    let wizard_sprite_translation = Vec3::new(0.5, 0.6, 990.0);

    let font_size = 20.0;

    let button_absolute_left = 530.0;
    let mut button_absolute_bottom = BOTTOM_PANEL_HEIGHT + 650.0;

    // DRAW STAT BARS LABELS TO THE SCREEN


    // EXPERIENCE
    commands.spawn_bundle(labels::construct_label_with_colour("Experience", &asset_server, button_absolute_left, button_absolute_bottom, font_size, Color::rgb(0.9, 0.9, 0.9)))
        .insert(ProfileBarLabel);

    let experience_current = player.experience as f32;
    let experience_to_next_level = skills::get_experience_required_for_next_level(player.level as u32);

    let detail = format!("{} / {}", experience_current, experience_to_next_level);

    commands.spawn_bundle(labels::construct_label_with_colour(detail.as_str(), &asset_server, button_absolute_left + 530.0, button_absolute_bottom, font_size, Color::BLACK))
        .insert(ProfileBarLabel);

    button_absolute_bottom -= 40.0;


    // STRENGTH
    commands.spawn_bundle(labels::construct_label_with_colour("Strength", &asset_server, button_absolute_left, button_absolute_bottom, font_size, Color::rgb(0.9, 0.9, 0.9)))
        .insert(ProfileBarLabel);

    let strength_current = player.base_stats.strength as u32;

    let mut damage_required_for_next_level = skills::get_experience_required_for_next_primary_stat(strength_current);
    let mut damage_required_for_previous_level = skills::get_experience_required_for_next_primary_stat(strength_current - 1);

    let physical_damage_current = player.physical_damage as f32;

    let start_value_strength = physical_damage_current - damage_required_for_previous_level;
    let end_value_strength = damage_required_for_next_level - damage_required_for_previous_level;

    let mut detail = format!("{} / {}",  start_value_strength, end_value_strength);

    commands.spawn_bundle(labels::construct_label_with_colour(detail.as_str(), &asset_server, button_absolute_left + 530.0, button_absolute_bottom, font_size, Color::BLACK))
        .insert(ProfileBarLabel);

    button_absolute_bottom -= 40.0;


    // INTELLECT
    commands.spawn_bundle(labels::construct_label_with_colour("Intellect", &asset_server, button_absolute_left, button_absolute_bottom, font_size, Color::rgb(0.9, 0.9, 0.9)))
        .insert(ProfileBarLabel);

    let intellect_current = player.base_stats.intellect as u32;

    damage_required_for_next_level = skills::get_experience_required_for_next_primary_stat(intellect_current);
    damage_required_for_previous_level = skills::get_experience_required_for_next_primary_stat(intellect_current - 1);

    let magical_damage_current = player.magical_damage as f32;

    let start_value_intellect = magical_damage_current - damage_required_for_previous_level;
    let end_value_intellect = damage_required_for_next_level - damage_required_for_previous_level;

    detail = format!("{} / {}",  start_value_intellect, end_value_intellect);

    commands.spawn_bundle(labels::construct_label_with_colour(detail.as_str(), &asset_server, button_absolute_left + 530.0, button_absolute_bottom, font_size, Color::BLACK))
        .insert(ProfileBarLabel);

    button_absolute_bottom -= 40.0;


    // DEXTERITY
    commands.spawn_bundle(labels::construct_label_with_colour("Dexterity", &asset_server, button_absolute_left, button_absolute_bottom, font_size, Color::rgb(0.9, 0.9, 0.9)))
        .insert(ProfileBarLabel);

    let dexterity_current = player.base_stats.dexterity as u32;

    damage_required_for_next_level = skills::get_experience_required_for_next_primary_stat(dexterity_current);
    damage_required_for_previous_level = skills::get_experience_required_for_next_primary_stat(dexterity_current - 1);

    let absorbed_damage_current = player.absorbed_damage as f32;

    let start_value_dexterity = absorbed_damage_current - damage_required_for_previous_level;
    let end_value_dexterity = damage_required_for_next_level - damage_required_for_previous_level;

    detail = format!("{} / {}",  start_value_dexterity, end_value_dexterity);

    commands.spawn_bundle(labels::construct_label_with_colour(detail.as_str(), &asset_server, button_absolute_left + 530.0, button_absolute_bottom, font_size, Color::BLACK))
        .insert(ProfileBarLabel);

    button_absolute_bottom -= 40.0;


    // MAGERY DAMAGE
    commands.spawn_bundle(labels::construct_label_with_colour("Magery (DMG)", &asset_server, button_absolute_left, button_absolute_bottom, font_size, Color::rgb(0.9, 0.9, 0.9)))
        .insert(ProfileBarLabel);

    let magery_current = player.base_stats.magery as u32;

    let hits_required_for_next_level = skills::get_experience_required_for_next_secondary_stat(magery_current);
    let hits_required_for_previous_level = skills::get_experience_required_for_next_secondary_stat(magery_current - 1);

    let hits_current = player.magical_hits as f32;

    let start_value_magery_damage = hits_current - hits_required_for_previous_level;
    let end_value_magery_damage = hits_required_for_next_level - hits_required_for_previous_level;

    detail = format!("{} / {}",  start_value_magery_damage, end_value_magery_damage);

    commands.spawn_bundle(labels::construct_label_with_colour(detail.as_str(), &asset_server, button_absolute_left + 530.0, button_absolute_bottom, font_size, Color::BLACK))
        .insert(ProfileBarLabel);
    
    button_absolute_bottom -= 40.0;


    // MAGERY Healing
    commands.spawn_bundle(labels::construct_label_with_colour("Magery (Heal)", &asset_server, button_absolute_left, button_absolute_bottom, font_size, Color::rgb(0.9, 0.9, 0.9)))
        .insert(ProfileBarLabel);

    let magery_current = player.base_stats.magery as u32;

    let hits_required_for_next_level = skills::get_experience_required_for_next_secondary_stat(magery_current);
    let hits_required_for_previous_level = skills::get_experience_required_for_next_secondary_stat(magery_current - 1);

    let hits_current = player.healed_hits as f32;

    let start_value_magery_heal = hits_current - hits_required_for_previous_level;
    let end_value_magery_heal = hits_required_for_next_level - hits_required_for_previous_level;

    detail = format!("{} / {}",  start_value_magery_heal, end_value_magery_heal);

    commands.spawn_bundle(labels::construct_label_with_colour(detail.as_str(), &asset_server, button_absolute_left + 530.0, button_absolute_bottom, font_size, Color::BLACK))
        .insert(ProfileBarLabel);
    
    button_absolute_bottom -= 40.0;


    // ACCURACY
    commands.spawn_bundle(labels::construct_label_with_colour("Accuracy", &asset_server, button_absolute_left, button_absolute_bottom, font_size, Color::rgb(0.9, 0.9, 0.9)))
        .insert(ProfileBarLabel);

    let accuracy_current = player.base_stats.accuracy as u32;

    let hits_required_for_next_level = skills::get_experience_required_for_next_secondary_stat(accuracy_current);
    let hits_required_for_previous_level = skills::get_experience_required_for_next_secondary_stat(accuracy_current - 1);

    let hits_current = player.physical_hits as f32;

    let start_value_accuracy = hits_current - hits_required_for_previous_level;
    let end_value_accuracy = hits_required_for_next_level - hits_required_for_previous_level;

    detail = format!("{} / {}",  start_value_accuracy, end_value_accuracy);

    commands.spawn_bundle(labels::construct_label_with_colour(detail.as_str(), &asset_server, button_absolute_left + 530.0, button_absolute_bottom, font_size, Color::BLACK))
        .insert(ProfileBarLabel);

    button_absolute_bottom -= 40.0;


    // BLACKSMITH
    commands.spawn_bundle(labels::construct_label_with_colour("Blacksmith", &asset_server, button_absolute_left, button_absolute_bottom, font_size, Color::rgb(0.9, 0.9, 0.9)))
        .insert(ProfileBarLabel);

    let blacksmith_current = player.base_stats.blacksmithing as u32;

    let crafts_required_for_next_level = skills::get_experience_required_for_next_crafting_stat(blacksmith_current);
    let crafts_required_for_previous_level = skills::get_experience_required_for_next_crafting_stat(blacksmith_current - 1);

    let crafts_current = player.blacksmithing_count as f32;

    let start_value_blacksmith = crafts_current - crafts_required_for_previous_level;
    let end_value_blacksmith = crafts_required_for_next_level - crafts_required_for_previous_level;

    detail = format!("{} / {}",  start_value_blacksmith, end_value_blacksmith);

    commands.spawn_bundle(labels::construct_label_with_colour(detail.as_str(), &asset_server, button_absolute_left + 530.0, button_absolute_bottom, font_size, Color::BLACK))
        .insert(ProfileBarLabel);

    button_absolute_bottom -= 40.0;


    // ALCHEMY
    commands.spawn_bundle(labels::construct_label_with_colour("Alchemy", &asset_server, button_absolute_left, button_absolute_bottom, font_size, Color::rgb(0.9, 0.9, 0.9)))
        .insert(ProfileBarLabel);

    let alchemy_current = player.base_stats.alchemy as u32;

    let crafts_required_for_next_level = skills::get_experience_required_for_next_crafting_stat(alchemy_current);
    let crafts_required_for_previous_level = skills::get_experience_required_for_next_crafting_stat(alchemy_current - 1);

    let crafts_current = player.alchemy_count as f32;

    let start_value_alchemy = crafts_current - crafts_required_for_previous_level;
    let end_value_alchemy = crafts_required_for_next_level - crafts_required_for_previous_level;

    detail = format!("{} / {}",  start_value_alchemy, end_value_alchemy);

    commands.spawn_bundle(labels::construct_label_with_colour(detail.as_str(), &asset_server, button_absolute_left + 530.0, button_absolute_bottom, font_size, Color::BLACK))
        .insert(ProfileBarLabel);


    // DRAW STAT BARS TO THE SCREEN
    commands
        .spawn_bundle(SpriteBundle {
            sprite: Sprite {
                custom_size: Some(0.1 * Vec2::ONE),
                ..Default::default()
            },
            texture: asset_server.load("wizard.png"),
            transform: Transform {
                translation: wizard_sprite_translation,
                ..Default::default()
            },
            ..Default::default()
        })
        .insert_bundle((
            WizardCharacter,

            Experience::update(experience_current, experience_to_next_level),
            Strength::update(start_value_strength, end_value_strength),
            Intellect::update(start_value_intellect, end_value_intellect),
            Dexterity::update(start_value_dexterity, end_value_dexterity),

            Statbar::<Experience> {
                empty_color: Color::WHITE,
                length: 2.0,
                thickness: 0.05,
                displacement: Vec2::new(1.4, -0.1),
                ..Default::default()
            },
            StatbarColorSwitch::<Experience>::new(0.33, Color::FUCHSIA, Color::FUCHSIA),

            Statbar::<Strength> {
                empty_color: Color::WHITE,
                length: 2.0,
                thickness: 0.05,
                displacement: Vec2::new(1.4, -0.19),
                ..Default::default()
            },
            StatbarColorSwitch::<Strength>::new(0.33, Color::FUCHSIA, Color::FUCHSIA),

            Statbar::<Intellect> {
                empty_color: Color::WHITE,
                length: 2.0,
                thickness: 0.05,
                displacement: Vec2::new(1.4, -0.28),
                ..Default::default()
            },
            StatbarColorSwitch::<Intellect>::new(0.33, Color::FUCHSIA, Color::FUCHSIA),

            Statbar::<Dexterity> {
                empty_color: Color::WHITE,
                length: 2.0,
                thickness: 0.05,
                displacement: Vec2::new(1.4, -0.37),
                ..Default::default()
            },
            StatbarColorSwitch::<Dexterity>::new(0.33, Color::FUCHSIA, Color::FUCHSIA),
        ))

        .insert_bundle((
            WizardCharacter,

            MageryDamage::update(start_value_magery_damage, end_value_magery_damage),
            MageryHealing::update(start_value_magery_heal, end_value_magery_heal),
            Accuracy::update(start_value_accuracy, end_value_accuracy),

            Statbar::<MageryDamage> {
                empty_color: Color::WHITE,
                length: 2.0,
                thickness: 0.05,
                displacement: Vec2::new(1.4, -0.46),
                ..Default::default()
            },
            StatbarColorSwitch::<MageryDamage>::new(0.33, Color::FUCHSIA, Color::FUCHSIA),

            Statbar::<MageryHealing> {
                empty_color: Color::WHITE,
                length: 2.0,
                thickness: 0.05,
                displacement: Vec2::new(1.4, -0.55),
                ..Default::default()
            },
            StatbarColorSwitch::<MageryHealing>::new(0.33, Color::FUCHSIA, Color::FUCHSIA),

            Statbar::<Accuracy> {
                empty_color: Color::WHITE,
                length: 2.0,
                thickness: 0.05,
                displacement: Vec2::new(1.4, -0.64),
                ..Default::default()
            },
            StatbarColorSwitch::<Accuracy>::new(0.33, Color::FUCHSIA, Color::FUCHSIA),
            
        ))
        .insert(Name::new("ProfileBar"))
        .insert(ProfileBar)

        .insert_bundle((
            WizardCharacter,

            Blacksmith::update(start_value_blacksmith, end_value_blacksmith),
            Alchemy::update(start_value_alchemy, end_value_alchemy),

            Statbar::<Blacksmith> {
                empty_color: Color::WHITE,
                length: 2.0,
                thickness: 0.05,
                displacement: Vec2::new(1.4, -0.73),
                ..Default::default()
            },
            StatbarColorSwitch::<Blacksmith>::new(0.33, Color::FUCHSIA, Color::FUCHSIA),

            Statbar::<Alchemy> {
                empty_color: Color::WHITE,
                length: 2.0,
                thickness: 0.05,
                displacement: Vec2::new(1.4, -0.82),
                ..Default::default()
            },
            StatbarColorSwitch::<Alchemy>::new(0.33, Color::FUCHSIA, Color::FUCHSIA),
        ))
        .insert(Name::new("ProfileBar"))
        .insert(ProfileBar)
        ;
}

pub fn close_bars(
    mut commands: Commands,
    mut profile_bar_query: Query<Entity, With<ProfileBar>>
){
    // despawn multiple ProfileBar entities
    for entity in profile_bar_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}

pub fn close_bar_labels(
    mut commands: Commands,
    mut profile_bar_label_query: Query<Entity, With<ProfileBarLabel>>
){
    // despawn multiple ProfileBar entities
    for entity in profile_bar_label_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}
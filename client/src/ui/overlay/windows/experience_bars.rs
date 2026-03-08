

use bevy::prelude::*;
use bevy_inspector_egui::Inspectable;
use bevy_stat_bars::*;

use crate::skills;

use crate::battle::windows::stat_bars::WizardCharacter;
use crate::ui::overlay::overlay_ui::Experience;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;


#[derive(Component, Inspectable)]
pub struct ExperienceBar;



fn _build_experience_bar(
    mut commands: Commands, 
    asset_server: Res<AssetServer>,
) {
    let player_1_translation = Vec3::new(2.5, -0.5, 990.0);
    let player_2_translation = Vec3::new(2.7, -0.5, 990.0);

    // Load Player 1
    unsafe{
        let experience_current = PLAYER_ONE.experience as f32;
        let experience_to_next_level = skills::get_experience_required_for_next_level(PLAYER_ONE.level as u32);
    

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
                Experience::update(experience_current, experience_to_next_level),
                Statbar::<Experience> {
                    empty_color: Color::rgb(0., 0.1, 0.),
                    length: 0.1,
                    thickness: 0.01,
                    displacement: 0.1 * Vec2::Y,
                    ..Default::default()
                },
                StatbarColorSwitch::<Experience>::new(0.33, Color::WHITE, Color::FUCHSIA),
            ))
            .insert(Name::new("ExperienceBar"))
            .insert(ExperienceBar)
            ;
    }

    // Load Player 2
    unsafe {
        let experience_current = PLAYER_TWO.experience as f32;
        let experience_to_next_level = skills::get_experience_required_for_next_level(PLAYER_TWO.level as u32);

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
                Experience::update(experience_current, experience_to_next_level),
                Statbar::<Experience> {
                    empty_color: Color::rgb(0., 0.1, 0.),
                    length: 0.1,
                    thickness: 0.01,
                    displacement: 0.1 * Vec2::Y,
                    ..Default::default()
                },
                StatbarColorSwitch::<Experience>::new(0.33, Color::WHITE, Color::FUCHSIA),
            ))
            .insert(Name::new("ExperienceBar"))
            .insert(ExperienceBar)
            ;
        }
}

use bevy::prelude::*;

use crate::ui::ui_constants::*;

use crate::ui::components::buttons;
use crate::ui::components::labels;

use crate::ui::profile::profile_ui::ProfileState;

use crate::PLAYER_ONE;
use crate::PLAYER_TWO;

use crate::character::Player;



#[derive(Component)]
pub struct SkillsWindow;





// ----------------------------------------------
// Function build Profile Statistics window

pub fn build_profile_statistics_window(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    profile_state: ResMut<State<ProfileState>>,
) {
    let window_left = 175.0;
    let window_bottom = BOTTOM_PANEL_HEIGHT;

    commands 
        .spawn_bundle(NodeBundle {
            style: Style {
                size: Size::new(Val::Px(350.0), Val::Px(680.0)),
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
        .insert(Name::new("SkillsWindow"))
        .insert(SkillsWindow)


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

                    let left = 10.0;
                    let mut bottom = 640.0;
                    let width = PROFILE_STATISTICS_TEXT_WIDTH;
                    let height = PROFILE_STATISTICS_TEXT_HEIGHT;
                    let font_size = PROFILE_STATISTICS_TEXT_HEIGHT;
                    
                    // ----------------------
                    // PLAYER PROFILE

                    let player: &Player = match profile_state.current().clone() {
                        ProfileState::Player1 => unsafe{&PLAYER_ONE},
                        ProfileState::Player2 => unsafe{&PLAYER_TWO},
                        ProfileState::None => unsafe{&PLAYER_ONE}
                    };

                    // --------------------------
                    // Build player core statistics

                    let mut heading = format!("{} Core Statistics", player.name);

                    parent.spawn_bundle(labels::construct_label(heading.as_str(), &asset_server, left + 60.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT + 7.0;
                    let mut detail = format!("{}", player.level);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/level.png")) ;
                    parent.spawn_bundle(labels::construct_label("Level", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    // detail = format!("{}", player.experience);

                    // parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/experience.png")) ;
                    // parent.spawn_bundle(labels::construct_label("Experience", &asset_server, left + 25.0, bottom, font_size));
                    // parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.max_health);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/health.png")) ;
                    parent.spawn_bundle(labels::construct_label("Health", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.max_mana);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/mana.png")) ;
                    parent.spawn_bundle(labels::construct_label("Mana", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.max_stamina);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/stamina.png")) ;
                    parent.spawn_bundle(labels::construct_label("Stamina", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.physical_attack);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/physical-attack.png")) ;
                    parent.spawn_bundle(labels::construct_label("Melee Atk", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.physical_defence);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/physical-defence.png")) ;
                    parent.spawn_bundle(labels::construct_label("Melee Def", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.magical_attack);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magical-attack.png")) ;
                    parent.spawn_bundle(labels::construct_label("Magic Atk", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.magical_defence);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magical-defence.png")) ;
                    parent.spawn_bundle(labels::construct_label("Magic Def", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.vitality);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/vitality.png")) ;
                    parent.spawn_bundle(labels::construct_label("Vitality", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.wisdom);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/wisdom.png")) ;
                    parent.spawn_bundle(labels::construct_label("Wisdom", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.endurance);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/endurance.png")) ;
                    parent.spawn_bundle(labels::construct_label("Endurance", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.accuracy);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/accuracy.png")) ;
                    parent.spawn_bundle(labels::construct_label("Accuracy", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.magery);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magery.png")) ;
                    parent.spawn_bundle(labels::construct_label("Magery", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.evasion);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/evasion.png")) ;
                    parent.spawn_bundle(labels::construct_label("Evasion", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.resist);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/resist.png")) ;
                    parent.spawn_bundle(labels::construct_label("Resist", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.blacksmithing);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/blacksmith.png")) ;
                    parent.spawn_bundle(labels::construct_label("Blacksmithing", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.base_stats.alchemy);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/alchemy.png")) ;
                    parent.spawn_bundle(labels::construct_label("Alchemy", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));

                
                    bottom -= 30.0;

                    // --------------------------
                    // Build player statistics

                    heading = format!("{} Statistics", player.name);

                    parent.spawn_bundle(labels::construct_label(heading.as_str(), &asset_server, left + 80.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT + 7.0;
                    detail = format!("{}", player.level);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/level.png")) ;
                    parent.spawn_bundle(labels::construct_label("Level", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    // detail = format!("{}", player.experience);

                    // parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/experience.png")) ;
                    // parent.spawn_bundle(labels::construct_label("Experience", &asset_server, left + 25.0, bottom, font_size));
                    // parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.max_health);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/health.png")) ;
                    parent.spawn_bundle(labels::construct_label("Health", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.max_mana);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/mana.png")) ;
                    parent.spawn_bundle(labels::construct_label("Mana", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.max_stamina);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/stamina.png")) ;
                    parent.spawn_bundle(labels::construct_label("Stamina", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.physical_attack);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/physical-attack.png")) ;
                    parent.spawn_bundle(labels::construct_label("Melee Atk", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.physical_defence);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/physical-defence.png")) ;
                    parent.spawn_bundle(labels::construct_label("Melee Def", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.magical_attack);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magical-attack.png")) ;
                    parent.spawn_bundle(labels::construct_label("Magic Atk", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.magical_defence);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magical-defence.png")) ;
                    parent.spawn_bundle(labels::construct_label("Magic Def", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.vitality);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/vitality.png")) ;
                    parent.spawn_bundle(labels::construct_label("Vitality", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.wisdom);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/wisdom.png")) ;
                    parent.spawn_bundle(labels::construct_label("Wisdom", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.endurance);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/endurance.png")) ;
                    parent.spawn_bundle(labels::construct_label("Endurance", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.accuracy);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/accuracy.png")) ;
                    parent.spawn_bundle(labels::construct_label("Accuracy", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.magery);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/magery.png")) ;
                    parent.spawn_bundle(labels::construct_label("Magery", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.evasion);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/evasion.png")) ;
                    parent.spawn_bundle(labels::construct_label("Evasion", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.resist);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/resist.png")) ;
                    parent.spawn_bundle(labels::construct_label("Resist", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    // bottom -= 40.0;
                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.blacksmithing);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/blacksmith.png")) ;
                    parent.spawn_bundle(labels::construct_label("Blacksmithing", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));


                    bottom -= PROFILE_STATISTICS_TEXT_HEIGHT;
                    detail = format!("{}", player.enhanced_stats.alchemy);

                    parent.spawn_bundle(buttons::construct_button( &asset_server, left, bottom, width, height, "icons/item-stats/alchemy.png")) ;
                    parent.spawn_bundle(labels::construct_label("Alchemy", &asset_server, left + 25.0, bottom, font_size));
                    parent.spawn_bundle(labels::construct_label(detail.as_str(), &asset_server, left + 140.0, bottom, font_size));

                });
        });      
}


pub fn close_profile_statistics_window(
    mut commands: Commands, 
    mut window_query: Query<Entity, With<SkillsWindow>>,
) {
    for entity in window_query.iter_mut(){
        commands.entity(entity).despawn_recursive();
    }
}